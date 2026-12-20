#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmv_rt::*;
use nmv_std::*;
use nmv_std_array::*;
use nmv_std_char_cyc::*;
use nmv_std_cmp::*;
use nmv_std_crypto::*;
use nmv_std_eq::*;
use nmv_std_f64::*;
use nmv_std_int::*;
use nmv_std_json::*;
use nmv_std_set::*;
use nmv_std_utf8::*;
use nmv_strata_kernel_agents_cyc_1::*;
use nmv_strata_kernel_agents_cyc_2::*;
use nmv_strata_kernel_agents_cyc_3::*;
use nmv_strata_kernel_aggregates::*;
use nmv_strata_kernel_approvals::*;
use nmv_strata_kernel_automation::*;
use nmv_strata_kernel_blocks::*;
use nmv_strata_kernel_canon::*;
use nmv_strata_kernel_capabilities::*;
use nmv_strata_kernel_debug_cyc_1::*;
use nmv_strata_kernel_debug_cyc_2::*;
use nmv_strata_kernel_debug_cyc_3::*;
use nmv_strata_kernel_declared_types::*;
use nmv_strata_kernel_intent::*;
use nmv_strata_kernel_json::*;
use nmv_strata_kernel_ledger_policy::*;
use nmv_strata_kernel_limits::*;
use nmv_strata_kernel_model::*;
use nmv_strata_kernel_normalise::*;
use nmv_strata_kernel_products::*;
use nmv_strata_kernel_search::*;
use nmv_strata_kernel_segments::*;
use nmv_strata_kernel_state::*;
use nmv_strata_kernel_templates::*;
use nmv_strata_kernel_types::*;
use nmv_strata_kernel_ui::*;
use nmv_strata_types_1::*;
use nmv_strata_types_2::*;
use nmv_strata_types_3::*;

#[derive(Clone)]
pub struct Tstd_Tuple2_8f05bd60 {
pub f_0: Arc<Vec<Tstd_Tuple2_2095af4f>>,
pub f_1: Arc<Vec<Tstrata_kernel_transition_Violation>>,
}

impl Tstd_Tuple2_8f05bd60 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_8f05bd60 { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_be592a6f {
pub f_0: Tstd_Set_af8caed9,
pub f_1: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>,
}

impl Tstd_Tuple2_be592a6f {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_be592a6f { f_0: Tstd_Set_af8caed9 { f_0: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple3_9e400f66 {
pub f_0: Big,
pub f_1: Arc<Vec<Tstd_Tuple2_2095af4f>>,
pub f_2: Arc<Vec<Tstrata_kernel_transition_Violation>>,
}

impl Tstd_Tuple3_9e400f66 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple3_9e400f66 { f_0: Big::default(), f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_rewrite_Read {
C0(Tstd_Tuple2_8f02d251),
C1(Tstd_Tuple2_8f02d251, Tstd_Tuple2_8f02d251),
}
#[derive(Clone)]
pub struct Tstrata_kernel_rewrite_Read { pub v: Arc<__nm_Tstrata_kernel_rewrite_Read> }

impl Tstrata_kernel_rewrite_Read {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(Tstd_Tuple2_8f02d251 { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_FieldId { f_0: Arc::new(String::new()) } })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_54386b6a {
C0(Tstd_Tuple2_8f05bd60),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_54386b6a { pub v: Arc<__nm_Tstrata_types_Result_54386b6a> }

impl Tstrata_types_Result_54386b6a {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_54386b6a { v: Arc::new(__nm_Tstrata_types_Result_54386b6a::C0(Tstd_Tuple2_8f05bd60 { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()) })) } }
}

pub fn k_std_array_all_30c02516_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>, mut a1: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut r_5: u8 = 0u8;
t_0 = 1u8;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.all");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
if (t_0) != 0 {
r_5 = (&*(a0.clone()))(t_1);
} else {
r_5 = 0u8;
}
t_0 = r_5;
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_remove_at_6c2a93c6_u(mut a0: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>, mut a1: Big) -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.remove_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = Big::S(1i64);
t_4 = __nm_badd(a1.clone(), t_3);
t_5 = __nm_bofu((((a0.len() as u64)) as u128));
t_6 = __nm_bsub(t_5, a1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_10 = __nm_arr_slice("std.array.remove_at", a0, ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
return k_std_array_concat_ad94fd56_u(t_2, t_10);
}

pub fn k_std_set_remove_878118dc_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Set_af8caed9, mut a2: Tstrata_kernel_dependencies_DependentId) -> Tstd_Set_af8caed9 {
let mut t_1: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Tstrata_kernel_dependencies_DependentId { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId>);
let mut t_2: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut x_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut r_8: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
t_1 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Tstrata_kernel_dependencies_DependentId { k_std_set_remove_878118dc_u_l_0(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId>) };
t_2 = k_std_set_elements_1e0e2f82(a1.clone());
x_3 = k_std_array_bsearch_eee6da52_u(a0, t_1, t_2, a2);
t_4 = Big::S(0i64);
t_5 = __nm_ble(t_4, x_3.clone());
if (t_5) != 0 {
t_6 = k_std_set_elements_1e0e2f82(a1);
t_7 = k_std_array_remove_at_6c2a93c6_u(t_6, x_3);
r_8 = Tstd_Set_af8caed9 { f_0: t_7 };
} else {
r_8 = a1;
}
return r_8;
}

pub fn k_std_set_remove_878118dc_u_l_0(mut a0: Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId {
return a0;
}

pub fn k_strata_kernel_computed_store_9b29c6db_u(mut a0: Tstrata_types_Record, mut a1: Tstd_Map_53439446) -> Tstrata_types_Record {
let mut t_0: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_2: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut t_7: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_8: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut r_9: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
t_0 = k_std_map_entries_53c3aff2(a1);
t_1 = a0;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.computed.store");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
t_6 = k_strata_kernel_types_Value_is_null_1f043704(t_2.f_1.clone());
if (t_6) != 0 {
t_7 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_9 = k_std_map_remove_2e3a8cee_u(t_7, t_1.f_6, t_2.f_0);
} else {
t_8 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_9 = k_std_map_insert_a112722b_u(t_8, t_1.f_6, t_2.f_0, t_2.f_1);
}
t_1 = Tstrata_types_Record { f_0: t_1.f_0, f_1: t_1.f_1, f_2: t_1.f_2, f_3: t_1.f_3, f_4: t_1.f_4, f_5: t_1.f_5, f_6: r_9 };
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_computed_values_d7eb0ede_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeDef, mut a2: Tstrata_types_Record, mut a3: Tstrata_types_Principal, mut a4: Tstd_Set_a4e5261e, mut a5: Tstrata_types_Timestamp) -> Tstrata_types_Result_9baf6166 {
let mut t_0: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_1: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_2: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_3: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_4: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_5: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_7: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut t_8: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut t_9: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut v_13: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_15: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_16: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_17: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_18: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_19: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_20: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_21: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_34: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_48: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_49: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_50: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_51: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut r_52: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut v_53: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_54: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a2)) };
t_1 = k_strata_kernel_computed_values_d7eb0ede_u_k6ceab0b1();
t_2 = k_strata_kernel_computed_values_d7eb0ede_u_k6ceab0b1();
t_3 = k_std_map_empty_a5915e25();
t_4 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a0)) };
x_5 = Tstrata_kernel_expr_Env { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: a5, f_5: a3, f_6: a4, f_7: t_4 };
t_6 = k_std_map_values_e3472a93(a1.f_2);
t_7 = k_strata_kernel_computed_values_d7eb0ede_u_k991953fb();
t_8 = t_7;
t_10 = 0u64;
t_11 = (t_6.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.computed.values");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = t_6[__nm_ix(t_10)].clone();
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9baf6166::C0(__f0) => {
v_13 = __f0;
{ let __nm_s = t_9.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_52 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C0(v_13)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_14 = __f0;
t_15 = k_strata_kernel_expr_eval_1a19cd7b_u(v_14.clone(), x_5.clone());
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_16 = __f0;
t_17 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_18 = k_std_map_insert_a112722b_u(t_17, v_13, t_9.f_0, v_16);
r_51 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C0(t_18)) };
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_19 = __f0;
t_20 = k_strata_kernel_rules_missing_error_4c4b271b_u(v_14.clone(), x_5.clone());
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
t_21 = k_strata_kernel_computed_values_d7eb0ede_u_k838b5a10();
t_22 = k_strata_kernel_computed_values_d7eb0ede_u_k785d2b0c();
t_23 = a1.f_0.f_0.clone();
t_24 = k_strata_kernel_computed_values_d7eb0ede_u_k95bebf2a();
t_25 = t_9.f_0.f_0.clone();
t_26 = k_strata_kernel_computed_values_d7eb0ede_u_k73587774();
t_27 = k_strata_kernel_model_core_tenant_rule_lan_b91a9241(v_19.clone());
t_28 = __nm_cat(t_26, &*{t_27});
t_29 = __nm_cat(t_25, &*{t_28});
t_30 = __nm_cat(t_24, &*{t_29});
t_31 = __nm_cat(t_23, &*{t_30});
t_32 = __nm_cat(t_22, &*{t_31});
t_33 = k_strata_kernel_intent_DomainError_new_996df661_u(t_21, t_32);
t_34 = k_strata_kernel_computed_values_d7eb0ede_u_k1cd2fa4f();
t_35 = k_strata_kernel_computed_values_d7eb0ede_u_k2722833f();
t_36 = a1.f_0.f_0.clone();
t_37 = k_strata_kernel_computed_values_d7eb0ede_u_k95bebf2a();
t_38 = t_9.f_0.f_0;
t_39 = __nm_cat(t_37, &*{t_38});
t_40 = __nm_cat(t_36, &*{t_39});
t_41 = __nm_cat(t_35, &*{t_40});
t_42 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_14);
t_43 = k_strata_kernel_computed_values_d7eb0ede_u_k73587774();
t_44 = k_strata_kernel_model_core_tenant_rule_lan_b91a9241(v_19);
t_45 = __nm_cat(t_43, &*{t_44});
t_46 = __nm_cat(t_42, &*{t_45});
t_47 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_41, t_46);
t_48 = { let mut __t = t_34; let __v = t_47; __nm_push("strata.kernel.computed.values", &mut __t, __v); __t };
r_50 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_33, t_48);
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_49 = __f0;
r_50 = v_49;
}
_ => {
__nm_trap();
}
}
}
r_51 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C1(r_50)) };
}
_ => {
__nm_trap();
}
}
}
r_52 = r_51;
}
_ => {
__nm_trap();
}
}
}
r_54 = r_52;
}
__nm_Tstrata_types_Result_9baf6166::C1(__f0) => {
v_53 = __f0;
r_54 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C1(v_53)) };
}
_ => {
__nm_trap();
}
}
}
t_8 = r_54;
t_10 = (t_10).wrapping_add(1u64);
}
return t_8;
}

fn k_strata_kernel_computed_values_d7eb0ede_u_k1cd2fa4f__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_computed_values_d7eb0ede_u_k1cd2fa4f() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(17465224506799309728u64, "k_strata_kernel_computed_values_d7eb0ede_u_k1cd2fa4f", k_strata_kernel_computed_values_d7eb0ede_u_k1cd2fa4f__nm_init) }

fn k_strata_kernel_computed_values_d7eb0ede_u_k2722833f__nm_init() -> Arc<String> {
return Arc::new(String::from("computed:"));
}

pub fn k_strata_kernel_computed_values_d7eb0ede_u_k2722833f() -> Arc<String> { __nm_konst(16247677305971781725u64, "k_strata_kernel_computed_values_d7eb0ede_u_k2722833f", k_strata_kernel_computed_values_d7eb0ede_u_k2722833f__nm_init) }

fn k_strata_kernel_computed_values_d7eb0ede_u_k6ceab0b1__nm_init() -> Tstd_Option_f8e46209 {
return Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}

pub fn k_strata_kernel_computed_values_d7eb0ede_u_k6ceab0b1() -> Tstd_Option_f8e46209 { __nm_konst(16416375207799909420u64, "k_strata_kernel_computed_values_d7eb0ede_u_k6ceab0b1", k_strata_kernel_computed_values_d7eb0ede_u_k6ceab0b1__nm_init) }

fn k_strata_kernel_computed_values_d7eb0ede_u_k73587774__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_computed_values_d7eb0ede_u_k73587774() -> Arc<String> { __nm_konst(17111805924790231947u64, "k_strata_kernel_computed_values_d7eb0ede_u_k73587774", k_strata_kernel_computed_values_d7eb0ede_u_k73587774__nm_init) }

fn k_strata_kernel_computed_values_d7eb0ede_u_k785d2b0c__nm_init() -> Arc<String> {
return Arc::new(String::from("computed "));
}

pub fn k_strata_kernel_computed_values_d7eb0ede_u_k785d2b0c() -> Arc<String> { __nm_konst(746831853977685891u64, "k_strata_kernel_computed_values_d7eb0ede_u_k785d2b0c", k_strata_kernel_computed_values_d7eb0ede_u_k785d2b0c__nm_init) }

fn k_strata_kernel_computed_values_d7eb0ede_u_k838b5a10__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
}

pub fn k_strata_kernel_computed_values_d7eb0ede_u_k838b5a10() -> Tstrata_types_ErrorKind { __nm_konst(18320225360707662064u64, "k_strata_kernel_computed_values_d7eb0ede_u_k838b5a10", k_strata_kernel_computed_values_d7eb0ede_u_k838b5a10__nm_init) }

fn k_strata_kernel_computed_values_d7eb0ede_u_k95bebf2a__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_computed_values_d7eb0ede_u_k95bebf2a() -> Arc<String> { __nm_konst(4319689020462256390u64, "k_strata_kernel_computed_values_d7eb0ede_u_k95bebf2a", k_strata_kernel_computed_values_d7eb0ede_u_k95bebf2a__nm_init) }

fn k_strata_kernel_computed_values_d7eb0ede_u_k991953fb__nm_init() -> Tstrata_types_Result_9baf6166 {
let mut t_0: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
t_0 = k_std_map_empty_4af37d18();
return Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C0(t_0)) };
}

pub fn k_strata_kernel_computed_values_d7eb0ede_u_k991953fb() -> Tstrata_types_Result_9baf6166 { __nm_konst(15577971403155862268u64, "k_strata_kernel_computed_values_d7eb0ede_u_k991953fb", k_strata_kernel_computed_values_d7eb0ede_u_k991953fb__nm_init) }

pub fn k_strata_kernel_dependencies_DependentId_e_fda2d344_u(mut a0: Tstrata_kernel_dependencies_DependentId, mut a1: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut v_0: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_1: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_2: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_3: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_4: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_5: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_17: Big = Big::default();
let mut x_18: Big = Big::default();
let mut v_19: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_20: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_21: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_22: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_23: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_24: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_26: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_27: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_28: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_30: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_31: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_32: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_33: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_34: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_36: Big = Big::default();
let mut x_37: Big = Big::default();
let mut t_38: u8 = 0u8;
let mut v_39: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_40: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_41: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_42: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_43: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_44: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_45: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_46: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_47: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_48: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_49: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_50: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_51: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_52: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_53: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_54: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_55: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_57: u8 = 0u8;
let mut v_58: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_59: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_60: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_61: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_62: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_63: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_64: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_65: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_66: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_67: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_68: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_69: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_70: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_71: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_72: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_73: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_74: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_75: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_76: u8 = 0u8;
let mut v_77: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_78: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_79: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_80: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_81: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_82: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_83: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_84: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_85: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_86: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_87: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_88: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_89: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_90: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_91: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_92: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_93: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_94: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_95: u8 = 0u8;
let mut v_96: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_97: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_98: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_99: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_100: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_101: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_102: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_103: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_104: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_105: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_106: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_107: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_108: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_109: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_110: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_111: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_112: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_113: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_114: u8 = 0u8;
let mut v_115: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_116: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_117: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_118: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_119: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_120: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_121: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_122: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_123: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_124: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_125: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_126: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_127: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_128: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_129: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_130: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_131: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_132: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_133: u8 = 0u8;
let mut v_134: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_135: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_136: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_137: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_138: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_139: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_140: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_141: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_142: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_143: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_144: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_145: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_146: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_147: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_148: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_149: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_150: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_151: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_152: u8 = 0u8;
let mut v_153: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_154: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_155: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_156: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_157: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_158: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_159: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_160: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_161: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_162: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_163: u8 = 0u8;
let mut r_164: u8 = 0u8;
let mut v_165: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_166: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_167: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_168: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_169: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_170: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_171: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_172: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_173: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_174: u8 = 0u8;
let mut v_175: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_176: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_177: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_178: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_179: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_180: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_181: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_182: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_183: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_184: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_185: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_186: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_187: u8 = 0u8;
let mut r_188: u8 = 0u8;
let mut v_189: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_190: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_191: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_192: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_193: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_194: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_195: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_196: u8 = 0u8;
let mut v_197: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_198: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_199: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_200: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_201: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_202: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_203: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_204: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_205: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_206: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_207: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_208: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_209: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_210: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_211: u8 = 0u8;
let mut r_212: u8 = 0u8;
let mut v_213: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_214: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_215: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_216: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_217: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_218: u8 = 0u8;
let mut v_219: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_220: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_221: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_222: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_223: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_224: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_225: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_226: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_227: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_228: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_229: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_230: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_231: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_232: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_233: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_234: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_235: u8 = 0u8;
let mut r_236: u8 = 0u8;
let mut v_237: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_238: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_239: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_240: u8 = 0u8;
let mut v_241: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_242: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_243: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_244: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_245: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_246: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_247: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_248: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_249: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_250: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_251: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_252: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_253: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_254: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_255: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_256: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_257: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_258: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_259: u8 = 0u8;
let mut r_260: u8 = 0u8;
let mut v_261: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_262: u8 = 0u8;
let mut v_263: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_264: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_265: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_266: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_267: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_268: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_269: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_270: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_271: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_272: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_273: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_274: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_275: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_276: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_277: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_278: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_279: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_280: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_281: u8 = 0u8;
let mut r_282: u8 = 0u8;
let mut r_283: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_0 = __f0.clone();
r_17 = Big::S(0i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_1 = __f0.clone();
r_17 = Big::S(1i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_2 = __f0.clone();
r_17 = Big::S(2i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_3 = __f0.clone();
r_17 = Big::S(3i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_4 = __f0.clone();
r_17 = Big::S(4i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_5 = __f0.clone();
r_17 = Big::S(5i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
r_17 = Big::S(6i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
r_17 = Big::S(7i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
r_17 = Big::S(8i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
r_17 = Big::S(9i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
r_17 = Big::S(10i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_16 = __f0.clone();
r_17 = Big::S(11i64);
}
_ => {
__nm_trap();
}
}
}
x_18 = r_17;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_19 = __f0.clone();
r_36 = Big::S(0i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_20 = __f0.clone();
r_36 = Big::S(1i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_21 = __f0.clone();
r_36 = Big::S(2i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_22 = __f0.clone();
r_36 = Big::S(3i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_23 = __f0.clone();
r_36 = Big::S(4i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_24 = __f0.clone();
r_36 = Big::S(5i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
r_36 = Big::S(6i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_27 = __f0.clone();
v_28 = __f1.clone();
r_36 = Big::S(7i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
r_36 = Big::S(8i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_31 = __f0.clone();
v_32 = __f1.clone();
r_36 = Big::S(9i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
r_36 = Big::S(10i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_35 = __f0.clone();
r_36 = Big::S(11i64);
}
_ => {
__nm_trap();
}
}
}
x_37 = r_36;
t_38 = __nm_beq(x_18, x_37);
if (t_38) != 0 {
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_39 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_40 = __f0;
r_57 = k_strata_types_QueryId_eq_87ddd27b_u(v_39, v_40);
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_41 = __f0;
r_57 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_42 = __f0;
r_57 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_43 = __f0;
r_57 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_44 = __f0;
r_57 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_45 = __f0;
r_57 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_46 = __f0;
v_47 = __f1;
r_57 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_48 = __f0;
v_49 = __f1;
r_57 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_50 = __f0;
v_51 = __f1;
r_57 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_52 = __f0;
v_53 = __f1;
r_57 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_54 = __f0;
v_55 = __f1;
r_57 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_56 = __f0;
r_57 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_282 = r_57;
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_58 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_59 = __f0;
r_76 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_60 = __f0;
r_76 = k_strata_types_PolicyId_eq_5f0816e1_u(v_58, v_60);
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_61 = __f0;
r_76 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_62 = __f0;
r_76 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_63 = __f0;
r_76 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_64 = __f0;
r_76 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_65 = __f0;
v_66 = __f1;
r_76 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_67 = __f0;
v_68 = __f1;
r_76 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_69 = __f0;
v_70 = __f1;
r_76 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_71 = __f0;
v_72 = __f1;
r_76 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_73 = __f0;
v_74 = __f1;
r_76 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_75 = __f0;
r_76 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_282 = r_76;
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_77 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_78 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_79 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_80 = __f0;
r_95 = k_strata_types_WorkflowId_eq_48098d37_u(v_77, v_80);
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_81 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_82 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_83 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_84 = __f0;
v_85 = __f1;
r_95 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_86 = __f0;
v_87 = __f1;
r_95 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_88 = __f0;
v_89 = __f1;
r_95 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_90 = __f0;
v_91 = __f1;
r_95 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_92 = __f0;
v_93 = __f1;
r_95 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_94 = __f0;
r_95 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_282 = r_95;
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_96 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_97 = __f0;
r_114 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_98 = __f0;
r_114 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_99 = __f0;
r_114 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_100 = __f0;
r_114 = k_strata_types_TriggerId_eq_bd3e3219_u(v_96, v_100);
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_101 = __f0;
r_114 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_102 = __f0;
r_114 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_103 = __f0;
v_104 = __f1;
r_114 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_105 = __f0;
v_106 = __f1;
r_114 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_107 = __f0;
v_108 = __f1;
r_114 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_109 = __f0;
v_110 = __f1;
r_114 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_111 = __f0;
v_112 = __f1;
r_114 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_113 = __f0;
r_114 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_282 = r_114;
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_115 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_116 = __f0;
r_133 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_117 = __f0;
r_133 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_118 = __f0;
r_133 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_119 = __f0;
r_133 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_120 = __f0;
r_133 = k_strata_types_WorkflowId_eq_48098d37_u(v_115, v_120);
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_121 = __f0;
r_133 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_122 = __f0;
v_123 = __f1;
r_133 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_124 = __f0;
v_125 = __f1;
r_133 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_126 = __f0;
v_127 = __f1;
r_133 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_128 = __f0;
v_129 = __f1;
r_133 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_130 = __f0;
v_131 = __f1;
r_133 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_132 = __f0;
r_133 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_282 = r_133;
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_134 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_135 = __f0;
r_152 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_136 = __f0;
r_152 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_137 = __f0;
r_152 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_138 = __f0;
r_152 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_139 = __f0;
r_152 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_140 = __f0;
r_152 = k_strata_types_ViewId_eq_65b841fe_u(v_134, v_140);
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_141 = __f0;
v_142 = __f1;
r_152 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_143 = __f0;
v_144 = __f1;
r_152 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_145 = __f0;
v_146 = __f1;
r_152 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_147 = __f0;
v_148 = __f1;
r_152 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_149 = __f0;
v_150 = __f1;
r_152 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_151 = __f0;
r_152 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_282 = r_152;
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_153 = __f0;
v_154 = __f1;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_155 = __f0;
r_174 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_156 = __f0;
r_174 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_157 = __f0;
r_174 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_158 = __f0;
r_174 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_159 = __f0;
r_174 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_160 = __f0;
r_174 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_161 = __f0;
v_162 = __f1;
t_163 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_153, v_161);
if (t_163) != 0 {
r_164 = k_strata_types_ConstraintId_eq_b198476f_u(v_154, v_162);
} else {
r_164 = 0u8;
}
r_174 = r_164;
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_165 = __f0;
v_166 = __f1;
r_174 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_167 = __f0;
v_168 = __f1;
r_174 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_169 = __f0;
v_170 = __f1;
r_174 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_171 = __f0;
v_172 = __f1;
r_174 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_173 = __f0;
r_174 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_282 = r_174;
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_175 = __f0;
v_176 = __f1;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_177 = __f0;
r_196 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_178 = __f0;
r_196 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_179 = __f0;
r_196 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_180 = __f0;
r_196 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_181 = __f0;
r_196 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_182 = __f0;
r_196 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_183 = __f0;
v_184 = __f1;
r_196 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_185 = __f0;
v_186 = __f1;
t_187 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_175, v_185);
if (t_187) != 0 {
r_188 = k_strata_types_ConstraintId_eq_b198476f_u(v_176, v_186);
} else {
r_188 = 0u8;
}
r_196 = r_188;
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_189 = __f0;
v_190 = __f1;
r_196 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_191 = __f0;
v_192 = __f1;
r_196 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_193 = __f0;
v_194 = __f1;
r_196 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_195 = __f0;
r_196 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_282 = r_196;
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_197 = __f0;
v_198 = __f1;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_199 = __f0;
r_218 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_200 = __f0;
r_218 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_201 = __f0;
r_218 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_202 = __f0;
r_218 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_203 = __f0;
r_218 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_204 = __f0;
r_218 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_205 = __f0;
v_206 = __f1;
r_218 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_207 = __f0;
v_208 = __f1;
r_218 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_209 = __f0;
v_210 = __f1;
t_211 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_197, v_209);
if (t_211) != 0 {
r_212 = k_strata_types_FieldId_eq_929a38f5_u(v_198, v_210);
} else {
r_212 = 0u8;
}
r_218 = r_212;
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_213 = __f0;
v_214 = __f1;
r_218 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_215 = __f0;
v_216 = __f1;
r_218 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_217 = __f0;
r_218 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_282 = r_218;
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_219 = __f0;
v_220 = __f1;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_221 = __f0;
r_240 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_222 = __f0;
r_240 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_223 = __f0;
r_240 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_224 = __f0;
r_240 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_225 = __f0;
r_240 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_226 = __f0;
r_240 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_227 = __f0;
v_228 = __f1;
r_240 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_229 = __f0;
v_230 = __f1;
r_240 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_231 = __f0;
v_232 = __f1;
r_240 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_233 = __f0;
v_234 = __f1;
t_235 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_219, v_233);
if (t_235) != 0 {
r_236 = k_strata_types_FieldId_eq_929a38f5_u(v_220, v_234);
} else {
r_236 = 0u8;
}
r_240 = r_236;
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_237 = __f0;
v_238 = __f1;
r_240 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_239 = __f0;
r_240 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_282 = r_240;
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_241 = __f0;
v_242 = __f1;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_243 = __f0;
r_262 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_244 = __f0;
r_262 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_245 = __f0;
r_262 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_246 = __f0;
r_262 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_247 = __f0;
r_262 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_248 = __f0;
r_262 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_249 = __f0;
v_250 = __f1;
r_262 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_251 = __f0;
v_252 = __f1;
r_262 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_253 = __f0;
v_254 = __f1;
r_262 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_255 = __f0;
v_256 = __f1;
r_262 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_257 = __f0;
v_258 = __f1;
t_259 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_241, v_257);
if (t_259) != 0 {
r_260 = k_strata_types_FieldId_eq_929a38f5_u(v_242, v_258);
} else {
r_260 = 0u8;
}
r_262 = r_260;
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_261 = __f0;
r_262 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_282 = r_262;
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_263 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_264 = __f0;
r_281 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_265 = __f0;
r_281 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_266 = __f0;
r_281 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_267 = __f0;
r_281 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_268 = __f0;
r_281 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_269 = __f0;
r_281 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_270 = __f0;
v_271 = __f1;
r_281 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_272 = __f0;
v_273 = __f1;
r_281 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_274 = __f0;
v_275 = __f1;
r_281 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_276 = __f0;
v_277 = __f1;
r_281 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_278 = __f0;
v_279 = __f1;
r_281 = 0u8;
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_280 = __f0;
r_281 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_263, v_280);
}
_ => {
__nm_trap();
}
}
}
r_282 = r_281;
}
_ => {
__nm_trap();
}
}
}
r_283 = r_282;
} else {
r_283 = 0u8;
}
return r_283;
}

pub fn k_strata_kernel_duties_apply_7a459ef0_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SchemaChange) -> Tstd_Tuple2_19b4253f {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut t_2: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_5: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_8: Arc<String> = Arc::new(String::new());
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_11: u8 = 0u8;
let mut t_12: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_15: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_18: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_20: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_21: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_22: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_23: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_24: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_25: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_26: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_27: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_28: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_29: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_30: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_31: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_32: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_33: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_34: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_35: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_36: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_37: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_38: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_39: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_40: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_41: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_42: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_43: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_44: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_45: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_46: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_47: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_48: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_49: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_50: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_51: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_52: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_53: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_54: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_55: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_56: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_57: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_59: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_60: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_61: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_62: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_63: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_64: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_65: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_66: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_67: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_68: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_69: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_70: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_71: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_72: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_73: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_74: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_75: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_76: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_78: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_79: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_81: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_83: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_84: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_85: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_86: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_87: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_88: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_89: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_90: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_91: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_92: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_93: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_94: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_95: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_96: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_97: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_98: u8 = 0u8;
let mut t_99: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_100: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_101: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_102: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_103: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_104: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_105: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_106: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_107: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_108: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_109: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_110: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_111: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_112: Arc<String> = Arc::new(String::new());
let mut t_113: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_114: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_115: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_116: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_117: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_118: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_119: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_120: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_121: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_122: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_123: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_124: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_125: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_126: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_127: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_128: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_129: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_130: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_131: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_132: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_133: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_134: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_135: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_136: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_137: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_138: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_139: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_140: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_141: Arc<String> = Arc::new(String::new());
let mut v_142: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_143: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_144: Arc<String> = Arc::new(String::new());
let mut t_145: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_146: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_147: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_148: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_149: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_150: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_153: Arc<dyn Fn(Tstrata_kernel_duties_Separation) -> u8> = (Arc::new(|_p0: Tstrata_kernel_duties_Separation| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_duties_Separation) -> u8>);
let mut t_154: Arc<Vec<Tstrata_kernel_duties_Separation>> = Arc::new(Vec::new());
let mut t_155: u8 = 0u8;
let mut t_156: Arc<String> = Arc::new(String::new());
let mut t_157: Arc<String> = Arc::new(String::new());
let mut t_158: Arc<String> = Arc::new(String::new());
let mut t_159: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_160: Tstd_Map_f76c967d = Tstd_Map_f76c967d::__nm_zero();
let mut r_161: Tstd_Map_f76c967d = Tstd_Map_f76c967d::__nm_zero();
let mut x_162: Tstd_Map_f76c967d = Tstd_Map_f76c967d::__nm_zero();
let mut t_163: Arc<String> = Arc::new(String::new());
let mut t_164: Arc<String> = Arc::new(String::new());
let mut t_165: Arc<String> = Arc::new(String::new());
let mut t_166: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_167: Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SeparationId| -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>>);
let mut t_168: Tstd_Map_f76c967d = Tstd_Map_f76c967d::__nm_zero();
let mut t_169: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_170: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_171: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_172: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_175: Arc<dyn Fn(Tstrata_kernel_duties_Separation) -> u8> = (Arc::new(|_p0: Tstrata_kernel_duties_Separation| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_duties_Separation) -> u8>);
let mut t_176: Arc<Vec<Tstrata_kernel_duties_Separation>> = Arc::new(Vec::new());
let mut t_177: u8 = 0u8;
let mut t_178: Arc<String> = Arc::new(String::new());
let mut t_179: Arc<String> = Arc::new(String::new());
let mut t_180: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_181: Arc<String> = Arc::new(String::new());
let mut t_182: Arc<String> = Arc::new(String::new());
let mut t_183: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_184: Tstd_Map_f76c967d = Tstd_Map_f76c967d::__nm_zero();
let mut t_185: Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SeparationId| -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>>);
let mut t_186: u8 = 0u8;
let mut t_187: Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SeparationId| -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>>);
let mut x_188: Tstd_Map_f76c967d = Tstd_Map_f76c967d::__nm_zero();
let mut t_189: Arc<String> = Arc::new(String::new());
let mut t_190: Arc<String> = Arc::new(String::new());
let mut t_191: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_192: Big = Big::default();
let mut t_193: Big = Big::default();
let mut t_194: u8 = 0u8;
let mut r_195: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_196: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_197: Arc<String> = Arc::new(String::new());
let mut t_198: Arc<String> = Arc::new(String::new());
let mut t_199: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_200: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut r_201: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut r_202: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut r_203: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
t_2 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_2, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_3 = __f0;
v_4 = __f1;
t_5 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_5, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_6 = __f0;
v_7 = __f1;
v_8 = __f2;
v_9 = __f3;
v_10 = __f4;
v_11 = __f5;
t_12 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_12, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_13 = __f0;
v_14 = __f1;
t_15 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_15, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_16 = __f0;
v_17 = __f1;
t_18 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_18, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_19 = __f0;
v_20 = __f1;
t_21 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_21, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_22 = __f0;
t_23 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_23, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_24 = __f0;
v_25 = __f1;
t_26 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_26, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_27 = __f0;
t_28 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_28, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_29 = __f0;
t_30 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_30, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_31 = __f0;
t_32 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_32, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_33 = __f0;
t_34 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_34, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_35 = __f0;
t_36 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_36, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_37 = __f0;
t_38 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_38, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_39 = __f0;
t_40 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_40, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_41 = __f0;
t_42 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_42, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_43 = __f0;
t_44 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_44, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_45 = __f0;
t_46 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_46, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_47 = __f0;
t_48 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_48, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_49 = __f0;
t_50 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_50, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_51 = __f0;
t_52 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_52, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_53 = __f0;
t_54 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_54, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_55 = __f0;
v_56 = __f1;
t_57 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_57, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_58 = __f0;
v_59 = __f1;
t_60 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_60, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_61 = __f0;
t_62 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_62, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_63 = __f0;
t_64 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_64, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_65 = __f0;
t_66 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_66, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_67 = __f0;
t_68 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_68, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_69 = __f0;
t_70 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_70, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_71 = __f0;
t_72 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_72, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_73 = __f0;
t_74 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_74, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_75 = __f0;
t_76 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_76, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_77 = __f0;
v_78 = __f1;
t_79 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_79, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_80 = __f0;
t_81 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_81, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_82 = __f0;
v_83 = __f1;
t_84 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_84, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_85 = __f0;
t_86 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_86, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_87 = __f0;
v_88 = __f1;
t_89 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_89, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_90 = __f0;
t_91 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_91, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_92 = __f0;
v_93 = __f1;
t_94 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_94, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_95 = __f0;
t_96 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_96, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_97 = __f0;
v_98 = __f1;
t_99 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_99, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_100 = __f0;
t_101 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_101, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_102 = __f0;
t_103 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_103, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_104 = __f0;
t_105 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_105, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_106 = __f0;
t_107 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_107, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_108 = __f0;
t_109 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_109, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_110 = __f0;
t_111 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_111, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_112 = __f0;
t_113 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_113, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_114 = __f0;
t_115 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_115, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_116 = __f0;
t_117 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_117, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_118 = __f0;
v_119 = __f1;
t_120 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_120, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_121 = __f0;
t_122 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_122, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_123 = __f0;
t_124 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_124, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_125 = __f0;
v_126 = __f1;
v_127 = __f2;
t_128 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_128, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_129 = __f0;
v_130 = __f1;
v_131 = __f2;
v_132 = __f3;
t_133 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_133, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_134 = __f0;
v_135 = __f1;
v_136 = __f2;
v_137 = __f3;
v_138 = __f4;
v_139 = __f5;
t_140 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_140, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_141 = __f0;
v_142 = __f1;
t_143 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_143, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_144 = __f0;
t_145 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_145, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_146 = __f0;
t_147 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_147, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_148 = __f0;
t_149 = k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f();
r_203 = Tstd_Tuple2_19b4253f { f_0: t_149, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_150 = __f0;
t_153 = { let __c0 = v_150.f_0.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_duties_Separation| -> u8 { k_strata_kernel_duties_apply_7a459ef0_u_l_151(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_duties_Separation) -> u8>) };
t_154 = k_strata_kernel_duties_SEPARATIONS_54ab75b5(0u8);
t_155 = k_std_array_any_59c014e0_u(t_153, t_154);
if (t_155) != 0 {
t_156 = v_150.f_0.f_0;
t_157 = k_strata_kernel_duties_apply_7a459ef0_u_k875d8d19();
t_158 = __nm_cat(t_156, &*{t_157});
t_159 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_158)) };
r_171 = Tstd_Tuple2_19b4253f { f_0: t_159, f_1: a0 };
} else {
{ let __nm_s = a0.f_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a89b1db4::C0 => {
r_161 = k_std_map_empty_e79d73a8();
}
__nm_Tstd_Option_a89b1db4::C1(__f0) => {
v_160 = __f0;
r_161 = v_160;
}
_ => {
__nm_trap();
}
}
}
x_162 = r_161;
t_163 = k_strata_kernel_duties_apply_7a459ef0_u_kb7cb8b3f();
t_164 = v_150.f_0.f_0.clone();
t_165 = __nm_cat(t_163, &*{t_164});
t_166 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_165)) };
t_167 = { (Arc::new(move |_a0: Tstrata_types_SeparationId| -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering> { k_strata_types_SeparationId_cmp_674b3f4b(_a0) }) as Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>>) };
t_168 = k_std_map_insert_fcfffe62_u(t_167, x_162, v_150.f_0.clone(), v_150.clone());
t_169 = Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C1(t_168)) };
t_170 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: t_169 };
r_171 = Tstd_Tuple2_19b4253f { f_0: t_166, f_1: t_170 };
}
r_203 = r_171;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_172 = __f0;
t_175 = { let __c0 = v_172.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_duties_Separation| -> u8 { k_strata_kernel_duties_apply_7a459ef0_u_l_173(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_duties_Separation) -> u8>) };
t_176 = k_strata_kernel_duties_SEPARATIONS_54ab75b5(0u8);
t_177 = k_std_array_any_59c014e0_u(t_175, t_176);
if (t_177) != 0 {
t_178 = k_strata_kernel_duties_apply_7a459ef0_u_kd40389c9();
t_179 = __nm_cat(v_172.f_0, &*{t_178});
t_180 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_179)) };
r_202 = Tstd_Tuple2_19b4253f { f_0: t_180, f_1: a0 };
} else {
{ let __nm_s = a0.f_24.clone();
match &*__nm_s.v {
__nm_Tstd_Option_a89b1db4::C0 => {
t_181 = k_strata_kernel_duties_apply_7a459ef0_u_k98a14ee4();
t_182 = __nm_cat(t_181, &*{v_172.f_0});
t_183 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_182)) };
r_201 = Tstd_Tuple2_19b4253f { f_0: t_183, f_1: a0 };
}
__nm_Tstd_Option_a89b1db4::C1(__f0) => {
v_184 = __f0.clone();
t_185 = { (Arc::new(move |_a0: Tstrata_types_SeparationId| -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering> { k_strata_types_SeparationId_cmp_674b3f4b(_a0) }) as Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>>) };
t_186 = k_std_map_has_9bc28bfd_u(t_185, v_184.clone(), v_172.clone());
if (t_186) != 0 {
t_187 = { (Arc::new(move |_a0: Tstrata_types_SeparationId| -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering> { k_strata_types_SeparationId_cmp_674b3f4b(_a0) }) as Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>>) };
x_188 = k_std_map_remove_01df0bef_u(t_187, v_184, v_172.clone());
t_189 = k_strata_kernel_duties_apply_7a459ef0_u_kc7a8e9be();
t_190 = __nm_cat(t_189, &*{v_172.f_0});
t_191 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_190)) };
t_192 = k_std_map_size_5f135411(x_188.clone());
t_193 = Big::S(0i64);
t_194 = __nm_beq(t_192, t_193);
if (t_194) != 0 {
r_195 = k_strata_kernel_duties_apply_7a459ef0_u_k777fdd9c();
} else {
r_195 = Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C1(x_188)) };
}
t_196 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: r_195 };
r_200 = Tstd_Tuple2_19b4253f { f_0: t_191, f_1: t_196 };
} else {
t_197 = k_strata_kernel_duties_apply_7a459ef0_u_k98a14ee4();
t_198 = __nm_cat(t_197, &*{v_172.f_0});
t_199 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_198)) };
r_200 = Tstd_Tuple2_19b4253f { f_0: t_199, f_1: a0 };
}
r_201 = r_200;
}
_ => {
__nm_trap();
}
}
}
r_202 = r_201;
}
r_203 = r_202;
}
_ => {
__nm_trap();
}
}
}
return r_203;
}

fn k_strata_kernel_duties_apply_7a459ef0_u_k777fdd9c__nm_init() -> Tstd_Option_a89b1db4 {
return Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) };
}

pub fn k_strata_kernel_duties_apply_7a459ef0_u_k777fdd9c() -> Tstd_Option_a89b1db4 { __nm_konst(12952085016023264202u64, "k_strata_kernel_duties_apply_7a459ef0_u_k777fdd9c", k_strata_kernel_duties_apply_7a459ef0_u_k777fdd9c__nm_init) }

fn k_strata_kernel_duties_apply_7a459ef0_u_k875d8d19__nm_init() -> Arc<String> {
return Arc::new(String::from(" is a separation of the platform, which a tenant does not declare again"));
}

pub fn k_strata_kernel_duties_apply_7a459ef0_u_k875d8d19() -> Arc<String> { __nm_konst(2181482735366854353u64, "k_strata_kernel_duties_apply_7a459ef0_u_k875d8d19", k_strata_kernel_duties_apply_7a459ef0_u_k875d8d19__nm_init) }

fn k_strata_kernel_duties_apply_7a459ef0_u_k98a14ee4__nm_init() -> Arc<String> {
return Arc::new(String::from("no separation "));
}

pub fn k_strata_kernel_duties_apply_7a459ef0_u_k98a14ee4() -> Arc<String> { __nm_konst(5488729400161401443u64, "k_strata_kernel_duties_apply_7a459ef0_u_k98a14ee4", k_strata_kernel_duties_apply_7a459ef0_u_k98a14ee4__nm_init) }

fn k_strata_kernel_duties_apply_7a459ef0_u_kb7cb8b3f__nm_init() -> Arc<String> {
return Arc::new(String::from("define separation "));
}

pub fn k_strata_kernel_duties_apply_7a459ef0_u_kb7cb8b3f() -> Arc<String> { __nm_konst(16284795350614169404u64, "k_strata_kernel_duties_apply_7a459ef0_u_kb7cb8b3f", k_strata_kernel_duties_apply_7a459ef0_u_kb7cb8b3f__nm_init) }

fn k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("not a change of a separation")))) };
}

pub fn k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f() -> Tstrata_types_Result_bf59562b { __nm_konst(1909190365300200139u64, "k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f", k_strata_kernel_duties_apply_7a459ef0_u_kc595e75f__nm_init) }

fn k_strata_kernel_duties_apply_7a459ef0_u_kc7a8e9be__nm_init() -> Arc<String> {
return Arc::new(String::from("remove separation "));
}

pub fn k_strata_kernel_duties_apply_7a459ef0_u_kc7a8e9be() -> Arc<String> { __nm_konst(5919334230306597294u64, "k_strata_kernel_duties_apply_7a459ef0_u_kc7a8e9be", k_strata_kernel_duties_apply_7a459ef0_u_kc7a8e9be__nm_init) }

fn k_strata_kernel_duties_apply_7a459ef0_u_kd40389c9__nm_init() -> Arc<String> {
return Arc::new(String::from(" is a separation of the platform, which is not removed"));
}

pub fn k_strata_kernel_duties_apply_7a459ef0_u_kd40389c9() -> Arc<String> { __nm_konst(4659826901384910865u64, "k_strata_kernel_duties_apply_7a459ef0_u_kd40389c9", k_strata_kernel_duties_apply_7a459ef0_u_kd40389c9__nm_init) }

pub fn k_strata_kernel_duties_apply_7a459ef0_u_l_151(mut cp_152: Arc<String>, mut a0: Tstrata_kernel_duties_Separation) -> u8 {
return __nm_seq(&*{a0.f_0}, &*{cp_152});
}

pub fn k_strata_kernel_duties_apply_7a459ef0_u_l_173(mut cp_174: Arc<String>, mut a0: Tstrata_kernel_duties_Separation) -> u8 {
return __nm_seq(&*{a0.f_0}, &*{cp_174});
}

pub fn k_strata_kernel_evolution_recode_6acddfe3_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_types_Value, mut a2: Tstrata_types_Timestamp) -> Tstrata_types_Result_fb6d630f {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_2: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Tstrata_types_Result_7a93bc8b = Tstrata_types_Result_7a93bc8b::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_6: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_7: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_8: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_9: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_10: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_11: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_12: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_13: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_14: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_15: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_16: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_17: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_18: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_19: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut x_20: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_21: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_22: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_23: Arc<String> = Arc::new(String::new());
let mut r_24: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_25: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_26: Arc<String> = Arc::new(String::new());
let mut r_27: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_28: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_29: Arc<String> = Arc::new(String::new());
let mut r_30: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
t_0 = k_strata_kernel_evolution_recode_6acddfe3_u_kd217c4cb();
t_1 = k_strata_kernel_model_FieldId_new_e8fb91f0(t_0);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_2 = __f0;
t_3 = k_strata_kernel_evolution_recode_6acddfe3_u_kf280a12f();
t_4 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(t_3);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
v_5 = __f0;
t_6 = Tstrata_types_RecordId { f_0: 0u64 };
t_7 = k_strata_kernel_evolution_recode_6acddfe3_u_k3b6a2859();
t_8 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_9 = k_std_map_empty_4af37d18();
t_10 = k_std_map_insert_a112722b_u(t_8, t_9, v_2, a1);
x_11 = Tstrata_types_Record { f_0: t_6, f_1: v_5, f_2: 1u64, f_3: t_7, f_4: a2.clone(), f_5: a2.clone(), f_6: t_10 };
t_12 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_11)) };
t_13 = k_strata_kernel_evolution_recode_6acddfe3_u_k7c36bb4c();
t_14 = k_strata_kernel_evolution_recode_6acddfe3_u_k7c36bb4c();
t_15 = k_std_map_empty_a5915e25();
t_16 = k_strata_kernel_evolution_recode_6acddfe3_u_k9dbcf081();
t_17 = k_std_set_empty_1c7e9b02();
t_18 = k_strata_kernel_evolution_recode_6acddfe3_u_k67d3e8e6();
x_19 = Tstrata_kernel_expr_Env { f_0: t_12, f_1: t_13, f_2: t_14, f_3: t_15, f_4: a2, f_5: t_16, f_6: t_17, f_7: t_18 };
x_20 = k_strata_kernel_expr_eval_1a19cd7b_u(a0, x_19);
{ let __nm_s = x_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_21 = __f0;
r_24 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(v_21)) };
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_22 = __f0;
t_23 = k_strata_kernel_model_core_tenant_rule_lan_b91a9241(v_22);
r_24 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_23)) };
}
_ => {
__nm_trap();
}
}
}
r_27 = r_24;
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
v_25 = __f0;
t_26 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_25);
r_27 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_26)) };
}
_ => {
__nm_trap();
}
}
}
r_30 = r_27;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_28 = __f0;
t_29 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_28);
r_30 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_29)) };
}
_ => {
__nm_trap();
}
}
}
return r_30;
}

fn k_strata_kernel_evolution_recode_6acddfe3_u_k3b6a2859__nm_init() -> Tstd_Option_1e1b3699 {
return Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}

pub fn k_strata_kernel_evolution_recode_6acddfe3_u_k3b6a2859() -> Tstd_Option_1e1b3699 { __nm_konst(16857109835800023744u64, "k_strata_kernel_evolution_recode_6acddfe3_u_k3b6a2859", k_strata_kernel_evolution_recode_6acddfe3_u_k3b6a2859__nm_init) }

fn k_strata_kernel_evolution_recode_6acddfe3_u_k67d3e8e6__nm_init() -> Tstd_Option_af2ab5ca {
return Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) };
}

pub fn k_strata_kernel_evolution_recode_6acddfe3_u_k67d3e8e6() -> Tstd_Option_af2ab5ca { __nm_konst(6561571367150835071u64, "k_strata_kernel_evolution_recode_6acddfe3_u_k67d3e8e6", k_strata_kernel_evolution_recode_6acddfe3_u_k67d3e8e6__nm_init) }

fn k_strata_kernel_evolution_recode_6acddfe3_u_k7c36bb4c__nm_init() -> Tstd_Option_f8e46209 {
return Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}

pub fn k_strata_kernel_evolution_recode_6acddfe3_u_k7c36bb4c() -> Tstd_Option_f8e46209 { __nm_konst(17209378907443529216u64, "k_strata_kernel_evolution_recode_6acddfe3_u_k7c36bb4c", k_strata_kernel_evolution_recode_6acddfe3_u_k7c36bb4c__nm_init) }

fn k_strata_kernel_evolution_recode_6acddfe3_u_k9dbcf081__nm_init() -> Tstrata_types_Principal {
return Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) };
}

pub fn k_strata_kernel_evolution_recode_6acddfe3_u_k9dbcf081() -> Tstrata_types_Principal { __nm_konst(8986038589711083101u64, "k_strata_kernel_evolution_recode_6acddfe3_u_k9dbcf081", k_strata_kernel_evolution_recode_6acddfe3_u_k9dbcf081__nm_init) }

fn k_strata_kernel_evolution_recode_6acddfe3_u_kd217c4cb__nm_init() -> Arc<String> {
return Arc::new(String::from("value"));
}

pub fn k_strata_kernel_evolution_recode_6acddfe3_u_kd217c4cb() -> Arc<String> { __nm_konst(16365758927994133901u64, "k_strata_kernel_evolution_recode_6acddfe3_u_kd217c4cb", k_strata_kernel_evolution_recode_6acddfe3_u_kd217c4cb__nm_init) }

fn k_strata_kernel_evolution_recode_6acddfe3_u_kf280a12f__nm_init() -> Arc<String> {
return Arc::new(String::from("recode"));
}

pub fn k_strata_kernel_evolution_recode_6acddfe3_u_kf280a12f() -> Arc<String> { __nm_konst(18068423125909362705u64, "k_strata_kernel_evolution_recode_6acddfe3_u_kf280a12f", k_strata_kernel_evolution_recode_6acddfe3_u_kf280a12f__nm_init) }

pub fn k_strata_kernel_holds_apply_6e433a96_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SchemaChange) -> Tstd_Tuple2_19b4253f {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut t_2: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_5: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_8: Arc<String> = Arc::new(String::new());
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_11: u8 = 0u8;
let mut t_12: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_15: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_18: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_20: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_21: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_22: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_23: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_24: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_25: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_26: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_27: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_28: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_29: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_30: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_31: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_32: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_33: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_34: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_35: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_36: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_37: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_38: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_39: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_40: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_41: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_42: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_43: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_44: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_45: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_46: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_47: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_48: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_49: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_50: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_51: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_52: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_53: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_54: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_55: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_56: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_57: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_59: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_60: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_61: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_62: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_63: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_64: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_65: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_66: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_67: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_68: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_69: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_70: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_71: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_72: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_73: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_74: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_75: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_76: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_78: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_79: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_81: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_83: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_84: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_85: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_86: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_87: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_88: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_89: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_90: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_91: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_92: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_93: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_94: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_95: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_96: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_97: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_98: u8 = 0u8;
let mut t_99: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_100: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_101: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_102: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_103: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_104: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_105: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_106: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_107: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_108: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_109: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_110: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_111: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_112: Arc<String> = Arc::new(String::new());
let mut t_113: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_114: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_115: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_116: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_117: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_118: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_119: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_120: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_121: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_122: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_123: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_124: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_125: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_126: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_127: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_128: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_129: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_130: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_131: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_132: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_133: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_134: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_135: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_136: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_137: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_138: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_139: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_140: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_141: Arc<String> = Arc::new(String::new());
let mut v_142: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_143: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_144: Arc<String> = Arc::new(String::new());
let mut t_145: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_146: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_147: Tstd_Map_b34b1416 = Tstd_Map_b34b1416::__nm_zero();
let mut r_148: Tstd_Map_b34b1416 = Tstd_Map_b34b1416::__nm_zero();
let mut x_149: Tstd_Map_b34b1416 = Tstd_Map_b34b1416::__nm_zero();
let mut t_150: Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_HoldRuleId| -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>>);
let mut x_151: Tstd_Map_b34b1416 = Tstd_Map_b34b1416::__nm_zero();
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: Arc<String> = Arc::new(String::new());
let mut x_154: Arc<String> = Arc::new(String::new());
let mut t_155: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_156: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_157: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_158: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut x_159: Arc<String> = Arc::new(String::new());
let mut t_160: Arc<String> = Arc::new(String::new());
let mut x_161: Arc<String> = Arc::new(String::new());
let mut x_162: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut v_163: Tstd_Map_b34b1416 = Tstd_Map_b34b1416::__nm_zero();
let mut t_164: Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_HoldRuleId| -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>>);
let mut r_165: u8 = 0u8;
let mut x_166: u8 = 0u8;
let mut v_167: Tstd_Map_b34b1416 = Tstd_Map_b34b1416::__nm_zero();
let mut t_168: Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_HoldRuleId| -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>>);
let mut r_169: Tstd_Map_b34b1416 = Tstd_Map_b34b1416::__nm_zero();
let mut x_170: Tstd_Map_b34b1416 = Tstd_Map_b34b1416::__nm_zero();
let mut t_171: Big = Big::default();
let mut t_172: Big = Big::default();
let mut t_173: u8 = 0u8;
let mut r_174: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut x_175: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_176: Arc<String> = Arc::new(String::new());
let mut t_177: Arc<String> = Arc::new(String::new());
let mut t_178: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_179: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_180: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_181: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_182: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_183: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_184: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_185: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_186: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
t_2 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_2, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_3 = __f0;
v_4 = __f1;
t_5 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_5, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_6 = __f0;
v_7 = __f1;
v_8 = __f2;
v_9 = __f3;
v_10 = __f4;
v_11 = __f5;
t_12 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_12, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_13 = __f0;
v_14 = __f1;
t_15 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_15, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_16 = __f0;
v_17 = __f1;
t_18 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_18, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_19 = __f0;
v_20 = __f1;
t_21 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_21, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_22 = __f0;
t_23 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_23, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_24 = __f0;
v_25 = __f1;
t_26 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_26, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_27 = __f0;
t_28 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_28, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_29 = __f0;
t_30 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_30, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_31 = __f0;
t_32 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_32, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_33 = __f0;
t_34 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_34, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_35 = __f0;
t_36 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_36, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_37 = __f0;
t_38 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_38, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_39 = __f0;
t_40 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_40, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_41 = __f0;
t_42 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_42, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_43 = __f0;
t_44 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_44, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_45 = __f0;
t_46 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_46, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_47 = __f0;
t_48 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_48, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_49 = __f0;
t_50 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_50, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_51 = __f0;
t_52 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_52, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_53 = __f0;
t_54 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_54, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_55 = __f0;
v_56 = __f1;
t_57 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_57, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_58 = __f0;
v_59 = __f1;
t_60 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_60, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_61 = __f0;
t_62 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_62, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_63 = __f0;
t_64 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_64, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_65 = __f0;
t_66 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_66, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_67 = __f0;
t_68 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_68, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_69 = __f0;
t_70 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_70, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_71 = __f0;
t_72 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_72, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_73 = __f0;
t_74 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_74, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_75 = __f0;
t_76 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_76, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_77 = __f0;
v_78 = __f1;
t_79 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_79, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_80 = __f0;
t_81 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_81, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_82 = __f0;
v_83 = __f1;
t_84 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_84, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_85 = __f0;
t_86 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_86, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_87 = __f0;
v_88 = __f1;
t_89 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_89, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_90 = __f0;
t_91 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_91, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_92 = __f0;
v_93 = __f1;
t_94 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_94, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_95 = __f0;
t_96 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_96, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_97 = __f0;
v_98 = __f1;
t_99 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_99, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_100 = __f0;
t_101 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_101, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_102 = __f0;
t_103 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_103, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_104 = __f0;
t_105 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_105, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_106 = __f0;
t_107 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_107, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_108 = __f0;
t_109 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_109, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_110 = __f0;
t_111 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_111, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_112 = __f0;
t_113 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_113, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_114 = __f0;
t_115 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_115, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_116 = __f0;
t_117 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_117, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_118 = __f0;
v_119 = __f1;
t_120 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_120, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_121 = __f0;
t_122 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_122, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_123 = __f0;
t_124 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_124, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_125 = __f0;
v_126 = __f1;
v_127 = __f2;
t_128 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_128, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_129 = __f0;
v_130 = __f1;
v_131 = __f2;
v_132 = __f3;
t_133 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_133, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_134 = __f0;
v_135 = __f1;
v_136 = __f2;
v_137 = __f3;
v_138 = __f4;
v_139 = __f5;
t_140 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_140, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_141 = __f0;
v_142 = __f1;
t_143 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_143, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_144 = __f0;
t_145 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_145, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_146 = __f0;
{ let __nm_s = a0.f_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ad3387a8::C0 => {
r_148 = k_std_map_empty_2c7b9743();
}
__nm_Tstd_Option_ad3387a8::C1(__f0) => {
v_147 = __f0;
r_148 = v_147;
}
_ => {
__nm_trap();
}
}
}
x_149 = r_148;
t_150 = { (Arc::new(move |_a0: Tstrata_types_HoldRuleId| -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering> { k_strata_types_HoldRuleId_cmp_8eca5ded(_a0) }) as Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>>) };
x_151 = k_std_map_insert_8b46477e_u(t_150, x_149, v_146.f_0.clone(), v_146.clone());
t_152 = k_strata_kernel_holds_apply_6e433a96_u_kf12c7491();
t_153 = v_146.f_0.f_0;
x_154 = __nm_cat(t_152, &*{t_153});
t_155 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(x_154)) };
t_156 = Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C1(x_151)) };
t_157 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: t_156, f_23: a0.f_23, f_24: a0.f_24 };
r_186 = Tstd_Tuple2_19b4253f { f_0: t_155, f_1: t_157 };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_158 = __f0;
x_159 = v_158.f_0.clone();
t_160 = k_strata_kernel_holds_apply_6e433a96_u_k98fc0a21();
x_161 = __nm_cat(t_160, &*{x_159.clone()});
x_162 = a0.f_22.clone();
{ let __nm_s = x_162.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ad3387a8::C0 => {
r_165 = 0u8;
}
__nm_Tstd_Option_ad3387a8::C1(__f0) => {
v_163 = __f0.clone();
t_164 = { (Arc::new(move |_a0: Tstrata_types_HoldRuleId| -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering> { k_strata_types_HoldRuleId_cmp_8eca5ded(_a0) }) as Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>>) };
r_165 = k_std_map_has_549458a0_u(t_164, v_163, v_158.clone());
}
_ => {
__nm_trap();
}
}
}
x_166 = r_165;
{ let __nm_s = x_162;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ad3387a8::C0 => {
r_169 = k_std_map_empty_2c7b9743();
}
__nm_Tstd_Option_ad3387a8::C1(__f0) => {
v_167 = __f0;
t_168 = { (Arc::new(move |_a0: Tstrata_types_HoldRuleId| -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering> { k_strata_types_HoldRuleId_cmp_8eca5ded(_a0) }) as Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>>) };
r_169 = k_std_map_remove_17d352f2_u(t_168, v_167, v_158);
}
_ => {
__nm_trap();
}
}
}
x_170 = r_169;
t_171 = Big::S(0i64);
t_172 = k_std_map_size_859c9dce(x_170.clone());
t_173 = __nm_blt(t_171, t_172);
if (t_173) != 0 {
r_174 = Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C1(x_170)) };
} else {
r_174 = k_strata_kernel_holds_apply_6e433a96_u_kee2d8acb();
}
x_175 = r_174;
if (x_166) != 0 {
t_176 = k_strata_kernel_holds_apply_6e433a96_u_kaf56fb70();
t_177 = __nm_cat(t_176, &*{x_159});
t_178 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_177)) };
t_179 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: x_175, f_23: a0.f_23, f_24: a0.f_24 };
r_181 = Tstd_Tuple2_19b4253f { f_0: t_178, f_1: t_179 };
} else {
t_180 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(x_161)) };
r_181 = Tstd_Tuple2_19b4253f { f_0: t_180, f_1: a0 };
}
r_186 = r_181;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_182 = __f0;
t_183 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_183, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_184 = __f0;
t_185 = k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9();
r_186 = Tstd_Tuple2_19b4253f { f_0: t_185, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_186;
}

fn k_strata_kernel_holds_apply_6e433a96_u_k98fc0a21__nm_init() -> Arc<String> {
return Arc::new(String::from("no hold rule "));
}

pub fn k_strata_kernel_holds_apply_6e433a96_u_k98fc0a21() -> Arc<String> { __nm_konst(7796855035683965258u64, "k_strata_kernel_holds_apply_6e433a96_u_k98fc0a21", k_strata_kernel_holds_apply_6e433a96_u_k98fc0a21__nm_init) }

fn k_strata_kernel_holds_apply_6e433a96_u_kaf56fb70__nm_init() -> Arc<String> {
return Arc::new(String::from("remove hold rule "));
}

pub fn k_strata_kernel_holds_apply_6e433a96_u_kaf56fb70() -> Arc<String> { __nm_konst(14024119696143142428u64, "k_strata_kernel_holds_apply_6e433a96_u_kaf56fb70", k_strata_kernel_holds_apply_6e433a96_u_kaf56fb70__nm_init) }

fn k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("not a change of a hold rule")))) };
}

pub fn k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9() -> Tstrata_types_Result_bf59562b { __nm_konst(6865895062125473601u64, "k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9", k_strata_kernel_holds_apply_6e433a96_u_ke8043cf9__nm_init) }

fn k_strata_kernel_holds_apply_6e433a96_u_kee2d8acb__nm_init() -> Tstd_Option_ad3387a8 {
return Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) };
}

pub fn k_strata_kernel_holds_apply_6e433a96_u_kee2d8acb() -> Tstd_Option_ad3387a8 { __nm_konst(7612542288682067723u64, "k_strata_kernel_holds_apply_6e433a96_u_kee2d8acb", k_strata_kernel_holds_apply_6e433a96_u_kee2d8acb__nm_init) }

fn k_strata_kernel_holds_apply_6e433a96_u_kf12c7491__nm_init() -> Arc<String> {
return Arc::new(String::from("define hold rule "));
}

pub fn k_strata_kernel_holds_apply_6e433a96_u_kf12c7491() -> Arc<String> { __nm_konst(7989289699196676733u64, "k_strata_kernel_holds_apply_6e433a96_u_kf12c7491", k_strata_kernel_holds_apply_6e433a96_u_kf12c7491__nm_init) }

pub fn k_strata_kernel_rewrite_Sub_cell_e41aa3ff(mut a0: Tstrata_kernel_rewrite_Sub) -> Tstd_Tuple2_8f02d251 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut r_2: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_5: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_8: Arc<String> = Arc::new(String::new());
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_11: u8 = 0u8;
let mut r_12: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_15: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut r_18: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_20: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut r_21: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_22: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut r_23: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_24: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_25: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut r_26: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_27: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut r_28: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_29: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut r_30: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_31: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut r_32: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_33: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut r_34: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_35: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut r_36: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_37: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_38: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_39: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut r_40: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_41: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut r_42: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_43: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut r_44: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_45: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut r_46: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_47: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut r_48: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_49: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut r_50: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_51: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut r_52: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_53: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut r_54: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_55: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_56: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut r_57: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_59: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut r_60: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_61: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut r_62: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_63: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_64: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_65: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut r_66: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_67: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut r_68: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_69: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut r_70: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_71: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut r_72: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_73: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut r_74: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_75: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut r_76: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_78: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut r_79: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_81: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_83: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut r_84: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_85: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_86: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_87: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_88: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_89: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_90: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_91: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_92: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_93: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_94: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_95: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_96: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_97: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_98: u8 = 0u8;
let mut r_99: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_100: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut r_101: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_102: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut r_103: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_104: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut r_105: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_106: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut r_107: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_108: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut r_109: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_110: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut r_111: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_112: Arc<String> = Arc::new(String::new());
let mut r_113: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_114: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut r_115: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_116: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut r_117: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_118: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_119: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_120: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_121: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_122: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_123: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_124: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_125: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_126: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_127: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_128: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_129: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_130: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_131: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_132: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_133: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_134: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_135: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_136: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_137: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut r_138: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_139: Arc<String> = Arc::new(String::new());
let mut v_140: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut r_141: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_142: Arc<String> = Arc::new(String::new());
let mut r_143: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_144: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut r_145: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_146: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut r_147: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_148: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut r_149: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_150: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_151: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut r_152: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
{ let __nm_s = a0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_2;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_3 = __f0;
v_4 = __f1;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_5;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_6 = __f0;
v_7 = __f1;
v_8 = __f2;
v_9 = __f3;
v_10 = __f4;
v_11 = __f5;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_12;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_13 = __f0;
v_14 = __f1;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_15;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_16 = __f0;
v_17 = __f1;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_18;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_19 = __f0;
v_20 = __f1;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_21;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_22 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_23;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_24 = __f0;
v_25 = __f1;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_26;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_27 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_28;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_29 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_30;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_31 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_32;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_33 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_34;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_35 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_36;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_37 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_38;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_39 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_40;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_41 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_42;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_43 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_44;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_45 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_46;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_47 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_48;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_49 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_50;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_51 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_52;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_53 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_54;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_55 = __f0;
v_56 = __f1;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_57;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_58 = __f0;
v_59 = __f1;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_60;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_61 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_62;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_63 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_64;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_65 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_66;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_67 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_68;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_69 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_70;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_71 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_72;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_73 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_74;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_75 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_76;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_77 = __f0;
v_78 = __f1;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_79;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_80 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_81;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_82 = __f0;
v_83 = __f1;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_84;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_85 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_86;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_87 = __f0;
v_88 = __f1;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_89;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_90 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_91;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_92 = __f0;
v_93 = __f1;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_94;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_95 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_96;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_97 = __f0;
v_98 = __f1;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_99;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_100 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_101;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_102 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_103;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_104 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_105;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_106 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_107;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_108 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_109;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_110 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_111;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_112 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_113;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_114 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_115;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_116 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_117;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_118 = __f0;
v_119 = __f1;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_120;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_121 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_122;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_123 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_124;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_125 = __f0;
v_126 = __f1;
v_127 = __f2;
r_152 = Tstd_Tuple2_8f02d251 { f_0: v_125, f_1: v_126 };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_128 = __f0;
v_129 = __f1;
v_130 = __f2;
v_131 = __f3;
r_152 = Tstd_Tuple2_8f02d251 { f_0: v_128, f_1: v_129 };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_132 = __f0;
v_133 = __f1;
v_134 = __f2;
v_135 = __f3;
v_136 = __f4;
v_137 = __f5;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_138;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_139 = __f0;
v_140 = __f1;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_141;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_142 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_143;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_144 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_145;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_146 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_147;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_148 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_149;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_150 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_151;
}
_ => {
__nm_trap();
}
}
}
return r_152;
}

pub fn k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstd_Option_e247e6e2, mut a2: Tstrata_types_Expr) -> Tstrata_types_Result_51e0da99 {
let mut t_0: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_2: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_3: Arc<String> = Arc::new(String::new());
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_6: u8 = 0u8;
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut t_10: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_11: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_12: Arc<String> = Arc::new(String::new());
let mut r_13: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut t_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_15: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_16: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_17: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_18: Arc<String> = Arc::new(String::new());
let mut v_19: Arc<String> = Arc::new(String::new());
let mut t_20: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_22: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_23: Arc<String> = Arc::new(String::new());
let mut v_24: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_25: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_26: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_27: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_28: Arc<String> = Arc::new(String::new());
let mut v_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_30: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_31: u8 = 0u8;
let mut v_32: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_33: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_34: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_35: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_36: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_37: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_38: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_39: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_40: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_41: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_42: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_43: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_44: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_45: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_46: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_47: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_48: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_49: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_50: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_51: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_52: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_53: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_54: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_55: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_56: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_57: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_58: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_59: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_60: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_61: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_62: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_63: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_64: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_65: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_66: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_67: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_68: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_69: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_70: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_71: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_72: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_73: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_74: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_75: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_76: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_77: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_79: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_80: u8 = 0u8;
let mut v_81: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_82: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_83: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_84: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_85: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_86: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_87: Arc<String> = Arc::new(String::new());
let mut v_88: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_89: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_90: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_91: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_92: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_93: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_94: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_95: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_96: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_97: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_98: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_99: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_100: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_101: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_102: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_103: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_104: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_105: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_106: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_107: Arc<String> = Arc::new(String::new());
let mut v_108: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_109: Arc<String> = Arc::new(String::new());
let mut v_110: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_111: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_112: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_113: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_114: u8 = 0u8;
let mut t_115: u8 = 0u8;
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: u8 = 0u8;
let mut t_118: u8 = 0u8;
let mut v_119: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_120: Arc<String> = Arc::new(String::new());
let mut r_121: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_122: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_123: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_124: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_125: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_126: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_127: Arc<String> = Arc::new(String::new());
let mut v_128: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_129: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_130: u8 = 0u8;
let mut r_131: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_132: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_133: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_134: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_135: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_136: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut r_137: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_138: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_139: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut r_140: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_141: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut r_142: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_143: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_144: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut r_145: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_146: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut r_147: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_148: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut r_149: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_150: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut r_151: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_152: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut r_153: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_154: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut r_155: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_156: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_157: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_158: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut r_159: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_160: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut r_161: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_162: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut r_163: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_164: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut r_165: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_166: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut r_167: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_168: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut r_169: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_170: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut r_171: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_172: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut r_173: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_174: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_175: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut r_176: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_177: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_178: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut r_179: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_180: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut r_181: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_182: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_183: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_184: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut r_185: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_186: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut r_187: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_188: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut r_189: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_190: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut r_191: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_192: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut r_193: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_194: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut r_195: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_196: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_197: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut r_198: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_199: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_200: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_201: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_202: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut r_203: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_204: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_205: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_206: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_207: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_208: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_209: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_210: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_211: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_212: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_213: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_214: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_215: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_216: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_217: u8 = 0u8;
let mut r_218: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_219: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut r_220: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_221: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut r_222: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_223: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut r_224: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_225: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut r_226: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_227: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut r_228: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_229: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut r_230: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_231: Arc<String> = Arc::new(String::new());
let mut r_232: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_233: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut r_234: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_235: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut r_236: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_237: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_238: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_239: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_240: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_241: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_242: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_243: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_244: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_245: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_246: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_247: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_248: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_249: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_250: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_251: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_252: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_253: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_254: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_255: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_256: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_257: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut r_258: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_259: Arc<String> = Arc::new(String::new());
let mut v_260: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut r_261: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_262: Arc<String> = Arc::new(String::new());
let mut r_263: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_264: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut r_265: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_266: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut r_267: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_268: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut r_269: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_270: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_271: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_272: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_273: Arc<String> = Arc::new(String::new());
let mut t_274: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_275: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_276: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_277: u8 = 0u8;
let mut t_278: Arc<String> = Arc::new(String::new());
let mut t_279: u8 = 0u8;
let mut t_280: u8 = 0u8;
let mut v_281: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_282: Arc<String> = Arc::new(String::new());
let mut r_283: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_284: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_285: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_286: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_287: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_288: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_289: Arc<String> = Arc::new(String::new());
let mut v_290: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_291: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_292: u8 = 0u8;
let mut r_293: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_294: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_295: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_296: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_297: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_298: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut r_299: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_300: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_301: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut r_302: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_303: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut r_304: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_305: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_306: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut r_307: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_308: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut r_309: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_310: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut r_311: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_312: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut r_313: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_314: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut r_315: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_316: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut r_317: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_318: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_319: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_320: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut r_321: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_322: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut r_323: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_324: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut r_325: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_326: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut r_327: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_328: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut r_329: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_330: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut r_331: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_332: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut r_333: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_334: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut r_335: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_336: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_337: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut r_338: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_339: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_340: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut r_341: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_342: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut r_343: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_344: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_345: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_346: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut r_347: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_348: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut r_349: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_350: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut r_351: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_352: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut r_353: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_354: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut r_355: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_356: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut r_357: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_358: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_359: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut r_360: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_361: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_362: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_363: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_364: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut r_365: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_366: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_367: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_368: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_369: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_370: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_371: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_372: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_373: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_374: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_375: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_376: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_377: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_378: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_379: u8 = 0u8;
let mut r_380: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_381: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut r_382: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_383: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut r_384: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_385: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut r_386: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_387: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut r_388: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_389: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut r_390: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_391: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut r_392: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_393: Arc<String> = Arc::new(String::new());
let mut r_394: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_395: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut r_396: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_397: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut r_398: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_399: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_400: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_401: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_402: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_403: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_404: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_405: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_406: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_407: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_408: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_409: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_410: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_411: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_412: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_413: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_414: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_415: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_416: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_417: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_418: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_419: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut r_420: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_421: Arc<String> = Arc::new(String::new());
let mut v_422: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut r_423: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_424: Arc<String> = Arc::new(String::new());
let mut r_425: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_426: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut r_427: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_428: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut r_429: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_430: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut r_431: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_432: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_433: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_434: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_435: Arc<String> = Arc::new(String::new());
let mut t_436: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_437: u8 = 0u8;
let mut t_438: Arc<String> = Arc::new(String::new());
let mut t_439: u8 = 0u8;
let mut t_440: u8 = 0u8;
let mut t_441: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_442: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_443: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_444: u8 = 0u8;
let mut t_445: Arc<String> = Arc::new(String::new());
let mut t_446: u8 = 0u8;
let mut t_447: u8 = 0u8;
let mut t_448: u8 = 0u8;
let mut t_449: Arc<String> = Arc::new(String::new());
let mut t_450: Arc<String> = Arc::new(String::new());
let mut t_451: Arc<String> = Arc::new(String::new());
let mut t_452: Arc<String> = Arc::new(String::new());
let mut t_453: Arc<String> = Arc::new(String::new());
let mut t_454: Arc<String> = Arc::new(String::new());
let mut t_455: Arc<String> = Arc::new(String::new());
let mut t_456: Arc<String> = Arc::new(String::new());
let mut t_457: Arc<String> = Arc::new(String::new());
let mut t_458: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_459: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_460: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_461: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_462: Arc<String> = Arc::new(String::new());
let mut v_463: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_464: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_465: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_466: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_467: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_468: Arc<String> = Arc::new(String::new());
let mut r_469: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_470: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_471: Tstrata_types_Result_0cdf51ad = Tstrata_types_Result_0cdf51ad::__nm_zero();
let mut v_472: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_473: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_474: Arc<String> = Arc::new(String::new());
let mut r_475: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_476: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_477: Tstrata_types_Result_0cdf51ad = Tstrata_types_Result_0cdf51ad::__nm_zero();
let mut v_478: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_479: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_480: Arc<String> = Arc::new(String::new());
let mut r_481: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_482: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_483: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_484: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_485: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_486: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_487: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_488: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_489: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_490: Arc<String> = Arc::new(String::new());
let mut r_491: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_492: Arc<String> = Arc::new(String::new());
let mut r_493: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_494: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_495: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_496: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_497: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_498: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_499: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_500: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_501: Arc<String> = Arc::new(String::new());
let mut r_502: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_503: Arc<String> = Arc::new(String::new());
let mut r_504: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_505: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_506: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_507: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_508: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_509: Arc<String> = Arc::new(String::new());
let mut r_510: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_511: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_512: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_513: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_514: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_515: Arc<String> = Arc::new(String::new());
let mut r_516: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_517: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_518: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_519: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_520: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_521: Arc<String> = Arc::new(String::new());
let mut r_522: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_523: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_524: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_525: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_526: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_527: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_528: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_529: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_530: Arc<String> = Arc::new(String::new());
let mut r_531: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_532: Arc<String> = Arc::new(String::new());
let mut r_533: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_534: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_535: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_536: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_537: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_538: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_539: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_540: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_541: Arc<String> = Arc::new(String::new());
let mut r_542: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_543: Arc<String> = Arc::new(String::new());
let mut r_544: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_545: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_546: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_547: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_548: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_549: Arc<String> = Arc::new(String::new());
let mut r_550: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_551: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_552: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_553: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_554: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_555: Arc<String> = Arc::new(String::new());
let mut r_556: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_557: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_558: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_559: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_560: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_561: Arc<String> = Arc::new(String::new());
let mut r_562: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_563: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_564: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_565: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_566: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_567: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_568: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_569: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_570: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_571: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_572: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_573: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_574: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_575: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_576: Arc<String> = Arc::new(String::new());
let mut r_577: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_578: Arc<String> = Arc::new(String::new());
let mut r_579: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_580: Arc<String> = Arc::new(String::new());
let mut r_581: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_582: Arc<String> = Arc::new(String::new());
let mut r_583: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_584: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_585: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_586: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_587: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_588: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_589: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_590: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_591: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_592: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_593: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_594: Arc<String> = Arc::new(String::new());
let mut r_595: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_596: Arc<String> = Arc::new(String::new());
let mut r_597: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_598: Arc<String> = Arc::new(String::new());
let mut r_599: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_600: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_601: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_602: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_603: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_604: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_605: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_606: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_607: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_608: Arc<String> = Arc::new(String::new());
let mut r_609: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_610: Arc<String> = Arc::new(String::new());
let mut r_611: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_612: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_613: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_614: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_615: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_616: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_617: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_618: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_619: Arc<String> = Arc::new(String::new());
let mut r_620: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_621: Arc<String> = Arc::new(String::new());
let mut r_622: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_623: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_624: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_625: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_626: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_627: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_628: Arc<String> = Arc::new(String::new());
let mut r_629: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_630: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_631: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_632: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_633: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_634: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_635: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_636: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_637: Arc<String> = Arc::new(String::new());
let mut r_638: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_639: Arc<String> = Arc::new(String::new());
let mut r_640: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_641: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_642: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_643: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_644: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_645: Arc<String> = Arc::new(String::new());
let mut r_646: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut r_647: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
t_0 = k_strata_kernel_rewrite_Sub_cell_e41aa3ff(a0.clone());
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_1 = __f0.clone();
r_647 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(a2)) };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(v_2, v_3)) };
r_16 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_4)) };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_5 = __f0;
t_6 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_5, t_0.f_0);
t_7 = t_0.f_1.f_0;
t_8 = __nm_seq(&*{v_3.clone()}, &*{t_7});
t_9 = ((t_6) & (t_8));
if (t_9) != 0 {
t_10 = k_strata_kernel_rewrite_Sub_var_2c295283_u(a0, v_2, v_3);
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_11 = __f0;
r_13 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(v_11)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_12 = __f0;
r_13 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_12)) };
}
_ => {
__nm_trap();
}
}
}
r_15 = r_13;
} else {
t_14 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(v_2, v_3)) };
r_15 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_14)) };
}
r_16 = r_15;
}
_ => {
__nm_trap();
}
}
}
r_647 = r_16;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
v_19 = __f2.clone();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
t_20 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C2(v_17, v_18, v_19)) };
r_461 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_20)) };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_21 = __f0;
{ let __nm_s = a0.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_22 = __f0.clone();
v_23 = __f1.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_24 = __f0.clone();
v_25 = __f1.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_26 = __f0.clone();
v_27 = __f1.clone();
v_28 = __f2.clone();
v_29 = __f3.clone();
v_30 = __f4.clone();
v_31 = __f5.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_34 = __f0.clone();
v_35 = __f1.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_38 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_39 = __f0.clone();
v_40 = __f1.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_41 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_42 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_43 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_44 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_45 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_46 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_47 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_48 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_49 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_50 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_51 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_52 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_53 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_54 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_55 = __f0.clone();
v_56 = __f1.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_59 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_60 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_61 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_62 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_63 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_64 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_65 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_66 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_67 = __f0.clone();
v_68 = __f1.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_69 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_70 = __f0.clone();
v_71 = __f1.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_72 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_73 = __f0.clone();
v_74 = __f1.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_75 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_76 = __f0.clone();
v_77 = __f1.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_78 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_79 = __f0.clone();
v_80 = __f1.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_81 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_82 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_83 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_84 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_85 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_86 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_87 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_88 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_89 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_90 = __f0.clone();
v_91 = __f1.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_92 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_93 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_94 = __f0.clone();
v_95 = __f1.clone();
v_96 = __f2.clone();
r_114 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_97 = __f0.clone();
v_98 = __f1.clone();
v_99 = __f2.clone();
v_100 = __f3.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_101 = __f0.clone();
v_102 = __f1.clone();
v_103 = __f2.clone();
v_104 = __f3.clone();
v_105 = __f4.clone();
v_106 = __f5.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_107 = __f0.clone();
v_108 = __f1.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_109 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_110 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_111 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_112 = __f0.clone();
r_114 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_113 = __f0.clone();
r_114 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_114) != 0 {
t_115 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_21.clone(), t_0.f_0.clone());
t_116 = t_0.f_1.f_0.clone();
t_117 = __nm_seq(&*{v_18.clone()}, &*{t_116});
t_118 = ((t_115) & (t_117));
if (t_118) != 0 {
{ let __nm_s = a0.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_119 = __f0.clone();
v_120 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_121;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_122 = __f0.clone();
v_123 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_124;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_125 = __f0.clone();
v_126 = __f1.clone();
v_127 = __f2.clone();
v_128 = __f3.clone();
v_129 = __f4.clone();
v_130 = __f5.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_131;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_132 = __f0.clone();
v_133 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_134;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_135 = __f0.clone();
v_136 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_137;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_138 = __f0.clone();
v_139 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_140;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_141 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_142;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_143 = __f0.clone();
v_144 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_145;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_146 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_147;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_148 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_149;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_150 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_151;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_152 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_153;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_154 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_155;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_156 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_157;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_158 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_159;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_160 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_161;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_162 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_163;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_164 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_165;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_166 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_167;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_168 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_169;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_170 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_171;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_172 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_173;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_174 = __f0.clone();
v_175 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_176;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_177 = __f0.clone();
v_178 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_179;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_180 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_181;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_182 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_183;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_184 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_185;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_186 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_187;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_188 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_189;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_190 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_191;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_192 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_193;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_194 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_195;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_196 = __f0.clone();
v_197 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_198;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_199 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_200;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_201 = __f0.clone();
v_202 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_203;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_204 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_205;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_206 = __f0.clone();
v_207 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_208;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_209 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_210;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_211 = __f0.clone();
v_212 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_213;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_214 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_215;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_216 = __f0.clone();
v_217 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_218;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_219 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_220;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_221 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_222;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_223 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_224;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_225 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_226;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_227 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_228;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_229 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_230;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_231 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_232;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_233 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_234;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_235 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_236;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_237 = __f0.clone();
v_238 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_239;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_240 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_241;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_242 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_243;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_244 = __f0.clone();
v_245 = __f1.clone();
v_246 = __f2.clone();
r_272 = v_246;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_247 = __f0.clone();
v_248 = __f1.clone();
v_249 = __f2.clone();
v_250 = __f3.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_251;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_252 = __f0.clone();
v_253 = __f1.clone();
v_254 = __f2.clone();
v_255 = __f3.clone();
v_256 = __f4.clone();
v_257 = __f5.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_258;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_259 = __f0.clone();
v_260 = __f1.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_261;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_262 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_263;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_264 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_265;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_266 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_267;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_268 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_269;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_270 = __f0.clone();
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_271;
}
_ => {
__nm_trap();
}
}
}
r_273 = r_272.f_0;
} else {
r_273 = v_18.clone();
}
t_274 = Tstrata_types_FieldId { f_0: v_18 };
t_275 = k_strata_kernel_rewrite_reached_63eaa4d7_u(a0.f_1, v_21, t_274);
{ let __nm_s = t_275;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_277 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_276 = __f0;
r_277 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_276, t_0.f_0);
}
_ => {
__nm_trap();
}
}
}
t_278 = t_0.f_1.f_0;
t_279 = __nm_seq(&*{v_19.clone()}, &*{t_278});
t_280 = ((r_277) & (t_279));
if (t_280) != 0 {
{ let __nm_s = a0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_281 = __f0;
v_282 = __f1;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_283;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_284 = __f0;
v_285 = __f1;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_286;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_287 = __f0;
v_288 = __f1;
v_289 = __f2;
v_290 = __f3;
v_291 = __f4;
v_292 = __f5;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_293;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_294 = __f0;
v_295 = __f1;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_296;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_297 = __f0;
v_298 = __f1;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_299;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_300 = __f0;
v_301 = __f1;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_302;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_303 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_304;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_305 = __f0;
v_306 = __f1;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_307;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_308 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_309;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_310 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_311;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_312 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_313;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_314 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_315;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_316 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_317;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_318 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_319;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_320 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_321;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_322 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_323;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_324 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_325;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_326 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_327;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_328 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_329;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_330 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_331;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_332 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_333;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_334 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_335;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_336 = __f0;
v_337 = __f1;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_338;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_339 = __f0;
v_340 = __f1;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_341;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_342 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_343;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_344 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_345;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_346 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_347;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_348 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_349;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_350 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_351;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_352 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_353;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_354 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_355;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_356 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_357;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_358 = __f0;
v_359 = __f1;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_360;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_361 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_362;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_363 = __f0;
v_364 = __f1;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_365;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_366 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_367;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_368 = __f0;
v_369 = __f1;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_370;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_371 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_372;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_373 = __f0;
v_374 = __f1;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_375;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_376 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_377;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_378 = __f0;
v_379 = __f1;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_380;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_381 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_382;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_383 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_384;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_385 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_386;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_387 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_388;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_389 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_390;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_391 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_392;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_393 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_394;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_395 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_396;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_397 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_398;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_399 = __f0;
v_400 = __f1;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_401;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_402 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_403;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_404 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_405;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_406 = __f0;
v_407 = __f1;
v_408 = __f2;
r_434 = v_408;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_409 = __f0;
v_410 = __f1;
v_411 = __f2;
v_412 = __f3;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_413;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_414 = __f0;
v_415 = __f1;
v_416 = __f2;
v_417 = __f3;
v_418 = __f4;
v_419 = __f5;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_420;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_421 = __f0;
v_422 = __f1;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_423;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_424 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_425;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_426 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_427;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_428 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_429;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_430 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_431;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_432 = __f0;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_433;
}
_ => {
__nm_trap();
}
}
}
r_435 = r_434.f_0;
} else {
r_435 = v_19;
}
t_436 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C2(v_17, r_273, r_435)) };
r_460 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_436)) };
} else {
t_437 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_21.clone(), t_0.f_0.clone());
t_438 = t_0.f_1.f_0.clone();
t_439 = __nm_seq(&*{v_18.clone()}, &*{t_438});
t_440 = ((t_437) & (t_439));
t_441 = Tstrata_types_FieldId { f_0: v_18.clone() };
t_442 = k_strata_kernel_rewrite_reached_63eaa4d7_u(a0.f_1, v_21, t_441);
{ let __nm_s = t_442;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_444 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_443 = __f0;
r_444 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_443, t_0.f_0.clone());
}
_ => {
__nm_trap();
}
}
}
t_445 = t_0.f_1.f_0.clone();
t_446 = __nm_seq(&*{v_19.clone()}, &*{t_445});
t_447 = ((r_444) & (t_446));
t_448 = ((t_440) | (t_447));
if (t_448) != 0 {
t_449 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_k65f69db5();
t_450 = t_0.f_0.f_0;
t_451 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_k00cb8eee();
t_452 = t_0.f_1.f_0;
t_453 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_kfe7a19da();
t_454 = __nm_cat(t_452, &*{t_453});
t_455 = __nm_cat(t_451, &*{t_454});
t_456 = __nm_cat(t_450, &*{t_455});
t_457 = __nm_cat(t_449, &*{t_456});
r_459 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(t_457)) };
} else {
t_458 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C2(v_17, v_18, v_19)) };
r_459 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_458)) };
}
r_460 = r_459;
}
r_461 = r_460;
}
_ => {
__nm_trap();
}
}
}
r_647 = r_461;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_462 = __f0.clone();
r_647 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(a2)) };
}
__nm_Tstrata_types_Expr::C4 => {
r_647 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(a2)) };
}
__nm_Tstrata_types_Expr::C5 => {
r_647 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(a2)) };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_463 = __f0.clone();
r_647 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(a2)) };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_464 = __f0.clone();
t_465 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_464);
{ let __nm_s = t_465;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_466 = __f0;
t_467 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C7(v_466)) };
r_469 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_467)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_468 = __f0;
r_469 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_468)) };
}
_ => {
__nm_trap();
}
}
}
r_647 = r_469;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_470 = __f0.clone();
t_471 = k_strata_kernel_rewrite_Sub_exprs_e14eed72_u(a0, a1, v_470);
{ let __nm_s = t_471;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0cdf51ad::C0(__f0) => {
v_472 = __f0;
t_473 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C8(v_472)) };
r_475 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_473)) };
}
__nm_Tstrata_types_Result_0cdf51ad::C1(__f0) => {
v_474 = __f0;
r_475 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_474)) };
}
_ => {
__nm_trap();
}
}
}
r_647 = r_475;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_476 = __f0.clone();
t_477 = k_strata_kernel_rewrite_Sub_exprs_e14eed72_u(a0, a1, v_476);
{ let __nm_s = t_477;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0cdf51ad::C0(__f0) => {
v_478 = __f0;
t_479 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C9(v_478)) };
r_481 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_479)) };
}
__nm_Tstrata_types_Result_0cdf51ad::C1(__f0) => {
v_480 = __f0;
r_481 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_480)) };
}
_ => {
__nm_trap();
}
}
}
r_647 = r_481;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_482 = __f0.clone();
v_483 = __f1.clone();
v_484 = __f2.clone();
t_485 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_483);
{ let __nm_s = t_485;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_486 = __f0;
t_487 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_484);
{ let __nm_s = t_487;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_488 = __f0;
t_489 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(v_482, v_486, v_488)) };
r_491 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_489)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_490 = __f0;
r_491 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_490)) };
}
_ => {
__nm_trap();
}
}
}
r_493 = r_491;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_492 = __f0;
r_493 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_492)) };
}
_ => {
__nm_trap();
}
}
}
r_647 = r_493;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_494 = __f0.clone();
v_495 = __f1.clone();
t_496 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_494);
{ let __nm_s = t_496;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_497 = __f0;
t_498 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_495);
{ let __nm_s = t_498;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_499 = __f0;
t_500 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C11(v_497, v_499)) };
r_502 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_500)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_501 = __f0;
r_502 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_501)) };
}
_ => {
__nm_trap();
}
}
}
r_504 = r_502;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_503 = __f0;
r_504 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_503)) };
}
_ => {
__nm_trap();
}
}
}
r_647 = r_504;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_505 = __f0.clone();
t_506 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_505);
{ let __nm_s = t_506;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_507 = __f0;
t_508 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C12(v_507)) };
r_510 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_508)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_509 = __f0;
r_510 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_509)) };
}
_ => {
__nm_trap();
}
}
}
r_647 = r_510;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_511 = __f0.clone();
t_512 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_511);
{ let __nm_s = t_512;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_513 = __f0;
t_514 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C13(v_513)) };
r_516 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_514)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_515 = __f0;
r_516 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_515)) };
}
_ => {
__nm_trap();
}
}
}
r_647 = r_516;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_517 = __f0.clone();
t_518 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_517);
{ let __nm_s = t_518;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_519 = __f0;
t_520 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C14(v_519)) };
r_522 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_520)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_521 = __f0;
r_522 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_521)) };
}
_ => {
__nm_trap();
}
}
}
r_647 = r_522;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_523 = __f0.clone();
v_524 = __f1.clone();
t_525 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_523);
{ let __nm_s = t_525;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_526 = __f0;
t_527 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_524);
{ let __nm_s = t_527;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_528 = __f0;
t_529 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C15(v_526, v_528)) };
r_531 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_529)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_530 = __f0;
r_531 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_530)) };
}
_ => {
__nm_trap();
}
}
}
r_533 = r_531;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_532 = __f0;
r_533 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_532)) };
}
_ => {
__nm_trap();
}
}
}
r_647 = r_533;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_534 = __f0.clone();
v_535 = __f1.clone();
t_536 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_534);
{ let __nm_s = t_536;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_537 = __f0;
t_538 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_535);
{ let __nm_s = t_538;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_539 = __f0;
t_540 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C16(v_537, v_539)) };
r_542 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_540)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_541 = __f0;
r_542 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_541)) };
}
_ => {
__nm_trap();
}
}
}
r_544 = r_542;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_543 = __f0;
r_544 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_543)) };
}
_ => {
__nm_trap();
}
}
}
r_647 = r_544;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_545 = __f0.clone();
t_546 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_545);
{ let __nm_s = t_546;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_547 = __f0;
t_548 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C17(v_547)) };
r_550 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_548)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_549 = __f0;
r_550 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_549)) };
}
_ => {
__nm_trap();
}
}
}
r_647 = r_550;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_551 = __f0.clone();
t_552 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_551);
{ let __nm_s = t_552;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_553 = __f0;
t_554 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C18(v_553)) };
r_556 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_554)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_555 = __f0;
r_556 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_555)) };
}
_ => {
__nm_trap();
}
}
}
r_647 = r_556;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_557 = __f0.clone();
t_558 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_557);
{ let __nm_s = t_558;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_559 = __f0;
t_560 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C19(v_559)) };
r_562 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_560)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_561 = __f0;
r_562 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_561)) };
}
_ => {
__nm_trap();
}
}
}
r_647 = r_562;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_563 = __f0.clone();
v_564 = __f1.clone();
v_565 = __f2.clone();
v_566 = __f3.clone();
t_567 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_563);
{ let __nm_s = t_567;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_568 = __f0;
t_569 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_564);
{ let __nm_s = t_569;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_570 = __f0;
t_571 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_565);
{ let __nm_s = t_571;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_572 = __f0;
t_573 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_566);
{ let __nm_s = t_573;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_574 = __f0;
t_575 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C20(v_568, v_570, v_572, v_574)) };
r_577 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_575)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_576 = __f0;
r_577 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_576)) };
}
_ => {
__nm_trap();
}
}
}
r_579 = r_577;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_578 = __f0;
r_579 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_578)) };
}
_ => {
__nm_trap();
}
}
}
r_581 = r_579;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_580 = __f0;
r_581 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_580)) };
}
_ => {
__nm_trap();
}
}
}
r_583 = r_581;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_582 = __f0;
r_583 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_582)) };
}
_ => {
__nm_trap();
}
}
}
r_647 = r_583;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_584 = __f0.clone();
v_585 = __f1.clone();
v_586 = __f2.clone();
t_587 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_584);
{ let __nm_s = t_587;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_588 = __f0;
t_589 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_585);
{ let __nm_s = t_589;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_590 = __f0;
t_591 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_586);
{ let __nm_s = t_591;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_592 = __f0;
t_593 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C21(v_588, v_590, v_592)) };
r_595 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_593)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_594 = __f0;
r_595 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_594)) };
}
_ => {
__nm_trap();
}
}
}
r_597 = r_595;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_596 = __f0;
r_597 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_596)) };
}
_ => {
__nm_trap();
}
}
}
r_599 = r_597;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_598 = __f0;
r_599 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_598)) };
}
_ => {
__nm_trap();
}
}
}
r_647 = r_599;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_600 = __f0.clone();
v_601 = __f1.clone();
v_602 = __f2.clone();
t_603 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_601);
{ let __nm_s = t_603;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_604 = __f0;
t_605 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_602);
{ let __nm_s = t_605;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_606 = __f0;
t_607 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C22(v_600, v_604, v_606)) };
r_609 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_607)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_608 = __f0;
r_609 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_608)) };
}
_ => {
__nm_trap();
}
}
}
r_611 = r_609;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_610 = __f0;
r_611 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_610)) };
}
_ => {
__nm_trap();
}
}
}
r_647 = r_611;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_612 = __f0.clone();
v_613 = __f1.clone();
t_614 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_612);
{ let __nm_s = t_614;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_615 = __f0;
t_616 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_613);
{ let __nm_s = t_616;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_617 = __f0;
t_618 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C23(v_615, v_617)) };
r_620 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_618)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_619 = __f0;
r_620 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_619)) };
}
_ => {
__nm_trap();
}
}
}
r_622 = r_620;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_621 = __f0;
r_622 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_621)) };
}
_ => {
__nm_trap();
}
}
}
r_647 = r_622;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_623 = __f0.clone();
v_624 = __f1.clone();
t_625 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_624);
{ let __nm_s = t_625;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_626 = __f0;
t_627 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C24(v_623, v_626)) };
r_629 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_627)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_628 = __f0;
r_629 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_628)) };
}
_ => {
__nm_trap();
}
}
}
r_647 = r_629;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_630 = __f0.clone();
v_631 = __f1.clone();
t_632 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_630);
{ let __nm_s = t_632;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_633 = __f0;
t_634 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_631);
{ let __nm_s = t_634;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_635 = __f0;
t_636 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C25(v_633, v_635)) };
r_638 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_636)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_637 = __f0;
r_638 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_637)) };
}
_ => {
__nm_trap();
}
}
}
r_640 = r_638;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_639 = __f0;
r_640 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_639)) };
}
_ => {
__nm_trap();
}
}
}
r_647 = r_640;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_641 = __f0.clone();
t_642 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_641);
{ let __nm_s = t_642;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_643 = __f0;
t_644 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C26(v_643)) };
r_646 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_644)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_645 = __f0;
r_646 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_645)) };
}
_ => {
__nm_trap();
}
}
}
r_647 = r_646;
}
_ => {
__nm_trap();
}
}
}
return r_647;
}

fn k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_k00cb8eee__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_k00cb8eee() -> Arc<String> { __nm_konst(4912269633027867032u64, "k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_k00cb8eee", k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_k00cb8eee__nm_init) }

fn k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_k65f69db5__nm_init() -> Arc<String> {
return Arc::new(String::from("reads "));
}

pub fn k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_k65f69db5() -> Arc<String> { __nm_konst(11119380650995584085u64, "k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_k65f69db5", k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_k65f69db5__nm_init) }

fn k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_kfe7a19da__nm_init() -> Arc<String> {
return Arc::new(String::from(" through a reference, which would take two steps after the move"));
}

pub fn k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_kfe7a19da() -> Arc<String> { __nm_konst(17094365553027562709u64, "k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_kfe7a19da", k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_kfe7a19da__nm_init) }

pub fn k_strata_kernel_rewrite_Sub_exprs_e14eed72_u(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstd_Option_e247e6e2, mut a2: Arc<Vec<Tstrata_types_Expr>>) -> Tstrata_types_Result_0cdf51ad {
let mut t_0: Tstrata_types_Result_0cdf51ad = Tstrata_types_Result_0cdf51ad::__nm_zero();
let mut t_1: Tstrata_types_Result_0cdf51ad = Tstrata_types_Result_0cdf51ad::__nm_zero();
let mut t_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut v_6: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_7: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_8: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_10: Arc<String> = Arc::new(String::new());
let mut r_11: Tstrata_types_Result_0cdf51ad = Tstrata_types_Result_0cdf51ad::__nm_zero();
let mut v_12: Arc<String> = Arc::new(String::new());
let mut r_13: Tstrata_types_Result_0cdf51ad = Tstrata_types_Result_0cdf51ad::__nm_zero();
t_0 = k_strata_kernel_rewrite_Sub_exprs_e14eed72_u_kb95a1c6c();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a2.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.rewrite.Sub.exprs");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a2[__nm_ix(t_3)].clone();
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0cdf51ad::C0(__f0) => {
v_6 = __f0;
t_7 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), t_2);
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_8 = __f0;
t_9 = { let mut __t = v_6; let __v = v_8; __nm_push("strata.kernel.rewrite.Sub.exprs", &mut __t, __v); __t };
r_11 = Tstrata_types_Result_0cdf51ad { v: Arc::new(__nm_Tstrata_types_Result_0cdf51ad::C0(t_9)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_10 = __f0;
r_11 = Tstrata_types_Result_0cdf51ad { v: Arc::new(__nm_Tstrata_types_Result_0cdf51ad::C1(v_10)) };
}
_ => {
__nm_trap();
}
}
}
r_13 = r_11;
}
__nm_Tstrata_types_Result_0cdf51ad::C1(__f0) => {
v_12 = __f0;
r_13 = Tstrata_types_Result_0cdf51ad { v: Arc::new(__nm_Tstrata_types_Result_0cdf51ad::C1(v_12)) };
}
_ => {
__nm_trap();
}
}
}
t_1 = r_13;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_kernel_rewrite_Sub_exprs_e14eed72_u_kb95a1c6c__nm_init() -> Tstrata_types_Result_0cdf51ad {
let mut t_0: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_Expr>::new());
return Tstrata_types_Result_0cdf51ad { v: Arc::new(__nm_Tstrata_types_Result_0cdf51ad::C0(t_0)) };
}

pub fn k_strata_kernel_rewrite_Sub_exprs_e14eed72_u_kb95a1c6c() -> Tstrata_types_Result_0cdf51ad { __nm_konst(14291034370855111384u64, "k_strata_kernel_rewrite_Sub_exprs_e14eed72_u_kb95a1c6c", k_strata_kernel_rewrite_Sub_exprs_e14eed72_u_kb95a1c6c__nm_init) }

pub fn k_strata_kernel_rewrite_Sub_keys_e509b134_u(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstd_Option_e247e6e2, mut a3: Tstd_Map_43abfc77) -> Tstrata_types_Result_335fe3b6 {
let mut t_0: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Result_335fe3b6 = Tstrata_types_Result_335fe3b6::__nm_zero();
let mut t_2: Tstrata_types_Result_335fe3b6 = Tstrata_types_Result_335fe3b6::__nm_zero();
let mut t_3: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut v_7: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_8: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_9: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_10: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_11: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_12: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_13: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_14: Arc<String> = Arc::new(String::new());
let mut r_15: Tstrata_types_Result_335fe3b6 = Tstrata_types_Result_335fe3b6::__nm_zero();
let mut v_16: Arc<String> = Arc::new(String::new());
let mut r_17: Tstrata_types_Result_335fe3b6 = Tstrata_types_Result_335fe3b6::__nm_zero();
let mut v_18: Arc<String> = Arc::new(String::new());
let mut r_19: Tstrata_types_Result_335fe3b6 = Tstrata_types_Result_335fe3b6::__nm_zero();
t_0 = k_std_map_entries_72a575c4(a3);
t_1 = k_strata_kernel_rewrite_Sub_keys_e509b134_u_k254f5198();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.rewrite.Sub.keys");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_335fe3b6::C0(__f0) => {
v_7 = __f0;
t_8 = k_strata_kernel_rewrite_Sub_name_5656b156_u(a0.clone(), a1.clone(), t_3.f_0);
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_9 = __f0;
t_10 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a2.clone(), t_3.f_1);
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_11 = __f0;
t_12 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_13 = k_std_map_insert_51512a07_u(t_12, v_7, v_9, v_11);
r_15 = Tstrata_types_Result_335fe3b6 { v: Arc::new(__nm_Tstrata_types_Result_335fe3b6::C0(t_13)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_14 = __f0;
r_15 = Tstrata_types_Result_335fe3b6 { v: Arc::new(__nm_Tstrata_types_Result_335fe3b6::C1(v_14)) };
}
_ => {
__nm_trap();
}
}
}
r_17 = r_15;
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_16 = __f0;
r_17 = Tstrata_types_Result_335fe3b6 { v: Arc::new(__nm_Tstrata_types_Result_335fe3b6::C1(v_16)) };
}
_ => {
__nm_trap();
}
}
}
r_19 = r_17;
}
__nm_Tstrata_types_Result_335fe3b6::C1(__f0) => {
v_18 = __f0;
r_19 = Tstrata_types_Result_335fe3b6 { v: Arc::new(__nm_Tstrata_types_Result_335fe3b6::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_19;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

fn k_strata_kernel_rewrite_Sub_keys_e509b134_u_k254f5198__nm_init() -> Tstrata_types_Result_335fe3b6 {
let mut t_0: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
t_0 = k_std_map_empty_d25071cb();
return Tstrata_types_Result_335fe3b6 { v: Arc::new(__nm_Tstrata_types_Result_335fe3b6::C0(t_0)) };
}

pub fn k_strata_kernel_rewrite_Sub_keys_e509b134_u_k254f5198() -> Tstrata_types_Result_335fe3b6 { __nm_konst(15829633293263279306u64, "k_strata_kernel_rewrite_Sub_keys_e509b134_u_k254f5198", k_strata_kernel_rewrite_Sub_keys_e509b134_u_k254f5198__nm_init) }

pub fn k_strata_kernel_rewrite_Sub_name_5656b156_u(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_FieldId) -> Tstrata_types_Result_fda84735 {
let mut t_0: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut v_24: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_25: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_26: Arc<String> = Arc::new(String::new());
let mut v_27: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_28: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_29: u8 = 0u8;
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut v_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_38: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut v_46: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_47: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<String> = Arc::new(String::new());
let mut v_55: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_56: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut v_64: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut v_72: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_73: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut v_81: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut v_89: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut v_97: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut v_105: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_106: Arc<String> = Arc::new(String::new());
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Arc<String> = Arc::new(String::new());
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Arc<String> = Arc::new(String::new());
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Arc<String> = Arc::new(String::new());
let mut v_113: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<String> = Arc::new(String::new());
let mut v_121: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: Arc<String> = Arc::new(String::new());
let mut t_124: Arc<String> = Arc::new(String::new());
let mut t_125: Arc<String> = Arc::new(String::new());
let mut t_126: Arc<String> = Arc::new(String::new());
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut v_129: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_130: Arc<String> = Arc::new(String::new());
let mut t_131: Arc<String> = Arc::new(String::new());
let mut t_132: Arc<String> = Arc::new(String::new());
let mut t_133: Arc<String> = Arc::new(String::new());
let mut t_134: Arc<String> = Arc::new(String::new());
let mut t_135: Arc<String> = Arc::new(String::new());
let mut t_136: Arc<String> = Arc::new(String::new());
let mut v_137: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_138: Arc<String> = Arc::new(String::new());
let mut t_139: Arc<String> = Arc::new(String::new());
let mut t_140: Arc<String> = Arc::new(String::new());
let mut t_141: Arc<String> = Arc::new(String::new());
let mut t_142: Arc<String> = Arc::new(String::new());
let mut t_143: Arc<String> = Arc::new(String::new());
let mut t_144: Arc<String> = Arc::new(String::new());
let mut v_145: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_146: Arc<String> = Arc::new(String::new());
let mut t_147: Arc<String> = Arc::new(String::new());
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Arc<String> = Arc::new(String::new());
let mut t_150: Arc<String> = Arc::new(String::new());
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: Arc<String> = Arc::new(String::new());
let mut v_153: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_154: Arc<String> = Arc::new(String::new());
let mut t_155: Arc<String> = Arc::new(String::new());
let mut t_156: Arc<String> = Arc::new(String::new());
let mut t_157: Arc<String> = Arc::new(String::new());
let mut t_158: Arc<String> = Arc::new(String::new());
let mut t_159: Arc<String> = Arc::new(String::new());
let mut t_160: Arc<String> = Arc::new(String::new());
let mut v_161: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_162: Arc<String> = Arc::new(String::new());
let mut t_163: Arc<String> = Arc::new(String::new());
let mut t_164: Arc<String> = Arc::new(String::new());
let mut t_165: Arc<String> = Arc::new(String::new());
let mut t_166: Arc<String> = Arc::new(String::new());
let mut t_167: Arc<String> = Arc::new(String::new());
let mut t_168: Arc<String> = Arc::new(String::new());
let mut v_169: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_170: Arc<String> = Arc::new(String::new());
let mut t_171: Arc<String> = Arc::new(String::new());
let mut t_172: Arc<String> = Arc::new(String::new());
let mut t_173: Arc<String> = Arc::new(String::new());
let mut t_174: Arc<String> = Arc::new(String::new());
let mut t_175: Arc<String> = Arc::new(String::new());
let mut t_176: Arc<String> = Arc::new(String::new());
let mut v_177: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_178: Arc<String> = Arc::new(String::new());
let mut t_179: Arc<String> = Arc::new(String::new());
let mut t_180: Arc<String> = Arc::new(String::new());
let mut t_181: Arc<String> = Arc::new(String::new());
let mut t_182: Arc<String> = Arc::new(String::new());
let mut t_183: Arc<String> = Arc::new(String::new());
let mut t_184: Arc<String> = Arc::new(String::new());
let mut v_185: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_186: Arc<String> = Arc::new(String::new());
let mut t_187: Arc<String> = Arc::new(String::new());
let mut t_188: Arc<String> = Arc::new(String::new());
let mut t_189: Arc<String> = Arc::new(String::new());
let mut t_190: Arc<String> = Arc::new(String::new());
let mut t_191: Arc<String> = Arc::new(String::new());
let mut t_192: Arc<String> = Arc::new(String::new());
let mut v_193: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_194: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_195: Arc<String> = Arc::new(String::new());
let mut t_196: Arc<String> = Arc::new(String::new());
let mut t_197: Arc<String> = Arc::new(String::new());
let mut t_198: Arc<String> = Arc::new(String::new());
let mut t_199: Arc<String> = Arc::new(String::new());
let mut t_200: Arc<String> = Arc::new(String::new());
let mut t_201: Arc<String> = Arc::new(String::new());
let mut v_202: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_203: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_204: Arc<String> = Arc::new(String::new());
let mut t_205: Arc<String> = Arc::new(String::new());
let mut t_206: Arc<String> = Arc::new(String::new());
let mut t_207: Arc<String> = Arc::new(String::new());
let mut t_208: Arc<String> = Arc::new(String::new());
let mut t_209: Arc<String> = Arc::new(String::new());
let mut t_210: Arc<String> = Arc::new(String::new());
let mut v_211: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_212: Arc<String> = Arc::new(String::new());
let mut t_213: Arc<String> = Arc::new(String::new());
let mut t_214: Arc<String> = Arc::new(String::new());
let mut t_215: Arc<String> = Arc::new(String::new());
let mut t_216: Arc<String> = Arc::new(String::new());
let mut t_217: Arc<String> = Arc::new(String::new());
let mut t_218: Arc<String> = Arc::new(String::new());
let mut v_219: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_220: Arc<String> = Arc::new(String::new());
let mut t_221: Arc<String> = Arc::new(String::new());
let mut t_222: Arc<String> = Arc::new(String::new());
let mut t_223: Arc<String> = Arc::new(String::new());
let mut t_224: Arc<String> = Arc::new(String::new());
let mut t_225: Arc<String> = Arc::new(String::new());
let mut t_226: Arc<String> = Arc::new(String::new());
let mut v_227: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_228: Arc<String> = Arc::new(String::new());
let mut t_229: Arc<String> = Arc::new(String::new());
let mut t_230: Arc<String> = Arc::new(String::new());
let mut t_231: Arc<String> = Arc::new(String::new());
let mut t_232: Arc<String> = Arc::new(String::new());
let mut t_233: Arc<String> = Arc::new(String::new());
let mut t_234: Arc<String> = Arc::new(String::new());
let mut v_235: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_236: Arc<String> = Arc::new(String::new());
let mut t_237: Arc<String> = Arc::new(String::new());
let mut t_238: Arc<String> = Arc::new(String::new());
let mut t_239: Arc<String> = Arc::new(String::new());
let mut t_240: Arc<String> = Arc::new(String::new());
let mut t_241: Arc<String> = Arc::new(String::new());
let mut t_242: Arc<String> = Arc::new(String::new());
let mut v_243: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_244: Arc<String> = Arc::new(String::new());
let mut t_245: Arc<String> = Arc::new(String::new());
let mut t_246: Arc<String> = Arc::new(String::new());
let mut t_247: Arc<String> = Arc::new(String::new());
let mut t_248: Arc<String> = Arc::new(String::new());
let mut t_249: Arc<String> = Arc::new(String::new());
let mut t_250: Arc<String> = Arc::new(String::new());
let mut v_251: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_252: Arc<String> = Arc::new(String::new());
let mut t_253: Arc<String> = Arc::new(String::new());
let mut t_254: Arc<String> = Arc::new(String::new());
let mut t_255: Arc<String> = Arc::new(String::new());
let mut t_256: Arc<String> = Arc::new(String::new());
let mut t_257: Arc<String> = Arc::new(String::new());
let mut t_258: Arc<String> = Arc::new(String::new());
let mut v_259: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_260: Arc<String> = Arc::new(String::new());
let mut t_261: Arc<String> = Arc::new(String::new());
let mut t_262: Arc<String> = Arc::new(String::new());
let mut t_263: Arc<String> = Arc::new(String::new());
let mut t_264: Arc<String> = Arc::new(String::new());
let mut t_265: Arc<String> = Arc::new(String::new());
let mut t_266: Arc<String> = Arc::new(String::new());
let mut v_267: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_268: Arc<String> = Arc::new(String::new());
let mut t_269: Arc<String> = Arc::new(String::new());
let mut t_270: Arc<String> = Arc::new(String::new());
let mut t_271: Arc<String> = Arc::new(String::new());
let mut t_272: Arc<String> = Arc::new(String::new());
let mut t_273: Arc<String> = Arc::new(String::new());
let mut t_274: Arc<String> = Arc::new(String::new());
let mut v_275: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_276: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_277: Arc<String> = Arc::new(String::new());
let mut t_278: Arc<String> = Arc::new(String::new());
let mut t_279: Arc<String> = Arc::new(String::new());
let mut t_280: Arc<String> = Arc::new(String::new());
let mut t_281: Arc<String> = Arc::new(String::new());
let mut t_282: Arc<String> = Arc::new(String::new());
let mut t_283: Arc<String> = Arc::new(String::new());
let mut v_284: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_285: Arc<String> = Arc::new(String::new());
let mut t_286: Arc<String> = Arc::new(String::new());
let mut t_287: Arc<String> = Arc::new(String::new());
let mut t_288: Arc<String> = Arc::new(String::new());
let mut t_289: Arc<String> = Arc::new(String::new());
let mut t_290: Arc<String> = Arc::new(String::new());
let mut t_291: Arc<String> = Arc::new(String::new());
let mut v_292: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_293: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_294: Arc<String> = Arc::new(String::new());
let mut t_295: Arc<String> = Arc::new(String::new());
let mut t_296: Arc<String> = Arc::new(String::new());
let mut t_297: Arc<String> = Arc::new(String::new());
let mut t_298: Arc<String> = Arc::new(String::new());
let mut t_299: Arc<String> = Arc::new(String::new());
let mut t_300: Arc<String> = Arc::new(String::new());
let mut v_301: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_302: Arc<String> = Arc::new(String::new());
let mut t_303: Arc<String> = Arc::new(String::new());
let mut t_304: Arc<String> = Arc::new(String::new());
let mut t_305: Arc<String> = Arc::new(String::new());
let mut t_306: Arc<String> = Arc::new(String::new());
let mut t_307: Arc<String> = Arc::new(String::new());
let mut t_308: Arc<String> = Arc::new(String::new());
let mut v_309: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_310: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_311: Arc<String> = Arc::new(String::new());
let mut t_312: Arc<String> = Arc::new(String::new());
let mut t_313: Arc<String> = Arc::new(String::new());
let mut t_314: Arc<String> = Arc::new(String::new());
let mut t_315: Arc<String> = Arc::new(String::new());
let mut t_316: Arc<String> = Arc::new(String::new());
let mut t_317: Arc<String> = Arc::new(String::new());
let mut v_318: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_319: Arc<String> = Arc::new(String::new());
let mut t_320: Arc<String> = Arc::new(String::new());
let mut t_321: Arc<String> = Arc::new(String::new());
let mut t_322: Arc<String> = Arc::new(String::new());
let mut t_323: Arc<String> = Arc::new(String::new());
let mut t_324: Arc<String> = Arc::new(String::new());
let mut t_325: Arc<String> = Arc::new(String::new());
let mut v_326: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_327: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_328: Arc<String> = Arc::new(String::new());
let mut t_329: Arc<String> = Arc::new(String::new());
let mut t_330: Arc<String> = Arc::new(String::new());
let mut t_331: Arc<String> = Arc::new(String::new());
let mut t_332: Arc<String> = Arc::new(String::new());
let mut t_333: Arc<String> = Arc::new(String::new());
let mut t_334: Arc<String> = Arc::new(String::new());
let mut v_335: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_336: Arc<String> = Arc::new(String::new());
let mut t_337: Arc<String> = Arc::new(String::new());
let mut t_338: Arc<String> = Arc::new(String::new());
let mut t_339: Arc<String> = Arc::new(String::new());
let mut t_340: Arc<String> = Arc::new(String::new());
let mut t_341: Arc<String> = Arc::new(String::new());
let mut t_342: Arc<String> = Arc::new(String::new());
let mut v_343: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_344: u8 = 0u8;
let mut t_345: Arc<String> = Arc::new(String::new());
let mut t_346: Arc<String> = Arc::new(String::new());
let mut t_347: Arc<String> = Arc::new(String::new());
let mut t_348: Arc<String> = Arc::new(String::new());
let mut t_349: Arc<String> = Arc::new(String::new());
let mut t_350: Arc<String> = Arc::new(String::new());
let mut t_351: Arc<String> = Arc::new(String::new());
let mut v_352: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_353: Arc<String> = Arc::new(String::new());
let mut t_354: Arc<String> = Arc::new(String::new());
let mut t_355: Arc<String> = Arc::new(String::new());
let mut t_356: Arc<String> = Arc::new(String::new());
let mut t_357: Arc<String> = Arc::new(String::new());
let mut t_358: Arc<String> = Arc::new(String::new());
let mut t_359: Arc<String> = Arc::new(String::new());
let mut v_360: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_361: Arc<String> = Arc::new(String::new());
let mut t_362: Arc<String> = Arc::new(String::new());
let mut t_363: Arc<String> = Arc::new(String::new());
let mut t_364: Arc<String> = Arc::new(String::new());
let mut t_365: Arc<String> = Arc::new(String::new());
let mut t_366: Arc<String> = Arc::new(String::new());
let mut t_367: Arc<String> = Arc::new(String::new());
let mut v_368: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_369: Arc<String> = Arc::new(String::new());
let mut t_370: Arc<String> = Arc::new(String::new());
let mut t_371: Arc<String> = Arc::new(String::new());
let mut t_372: Arc<String> = Arc::new(String::new());
let mut t_373: Arc<String> = Arc::new(String::new());
let mut t_374: Arc<String> = Arc::new(String::new());
let mut t_375: Arc<String> = Arc::new(String::new());
let mut v_376: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_377: Arc<String> = Arc::new(String::new());
let mut t_378: Arc<String> = Arc::new(String::new());
let mut t_379: Arc<String> = Arc::new(String::new());
let mut t_380: Arc<String> = Arc::new(String::new());
let mut t_381: Arc<String> = Arc::new(String::new());
let mut t_382: Arc<String> = Arc::new(String::new());
let mut t_383: Arc<String> = Arc::new(String::new());
let mut v_384: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_385: Arc<String> = Arc::new(String::new());
let mut t_386: Arc<String> = Arc::new(String::new());
let mut t_387: Arc<String> = Arc::new(String::new());
let mut t_388: Arc<String> = Arc::new(String::new());
let mut t_389: Arc<String> = Arc::new(String::new());
let mut t_390: Arc<String> = Arc::new(String::new());
let mut t_391: Arc<String> = Arc::new(String::new());
let mut v_392: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_393: Arc<String> = Arc::new(String::new());
let mut t_394: Arc<String> = Arc::new(String::new());
let mut t_395: Arc<String> = Arc::new(String::new());
let mut t_396: Arc<String> = Arc::new(String::new());
let mut t_397: Arc<String> = Arc::new(String::new());
let mut t_398: Arc<String> = Arc::new(String::new());
let mut t_399: Arc<String> = Arc::new(String::new());
let mut v_400: Arc<String> = Arc::new(String::new());
let mut t_401: Arc<String> = Arc::new(String::new());
let mut t_402: Arc<String> = Arc::new(String::new());
let mut t_403: Arc<String> = Arc::new(String::new());
let mut t_404: Arc<String> = Arc::new(String::new());
let mut t_405: Arc<String> = Arc::new(String::new());
let mut t_406: Arc<String> = Arc::new(String::new());
let mut t_407: Arc<String> = Arc::new(String::new());
let mut v_408: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_409: Arc<String> = Arc::new(String::new());
let mut t_410: Arc<String> = Arc::new(String::new());
let mut t_411: Arc<String> = Arc::new(String::new());
let mut t_412: Arc<String> = Arc::new(String::new());
let mut t_413: Arc<String> = Arc::new(String::new());
let mut t_414: Arc<String> = Arc::new(String::new());
let mut t_415: Arc<String> = Arc::new(String::new());
let mut v_416: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_417: Arc<String> = Arc::new(String::new());
let mut t_418: Arc<String> = Arc::new(String::new());
let mut t_419: Arc<String> = Arc::new(String::new());
let mut t_420: Arc<String> = Arc::new(String::new());
let mut t_421: Arc<String> = Arc::new(String::new());
let mut t_422: Arc<String> = Arc::new(String::new());
let mut t_423: Arc<String> = Arc::new(String::new());
let mut v_424: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_425: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_426: Arc<String> = Arc::new(String::new());
let mut t_427: Arc<String> = Arc::new(String::new());
let mut t_428: Arc<String> = Arc::new(String::new());
let mut t_429: Arc<String> = Arc::new(String::new());
let mut t_430: Arc<String> = Arc::new(String::new());
let mut t_431: Arc<String> = Arc::new(String::new());
let mut t_432: Arc<String> = Arc::new(String::new());
let mut v_433: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_434: Arc<String> = Arc::new(String::new());
let mut t_435: Arc<String> = Arc::new(String::new());
let mut t_436: Arc<String> = Arc::new(String::new());
let mut t_437: Arc<String> = Arc::new(String::new());
let mut t_438: Arc<String> = Arc::new(String::new());
let mut t_439: Arc<String> = Arc::new(String::new());
let mut t_440: Arc<String> = Arc::new(String::new());
let mut v_441: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_442: Arc<String> = Arc::new(String::new());
let mut t_443: Arc<String> = Arc::new(String::new());
let mut t_444: Arc<String> = Arc::new(String::new());
let mut t_445: Arc<String> = Arc::new(String::new());
let mut t_446: Arc<String> = Arc::new(String::new());
let mut t_447: Arc<String> = Arc::new(String::new());
let mut t_448: Arc<String> = Arc::new(String::new());
let mut v_449: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_450: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_451: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_452: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_453: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_454: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_455: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_456: Arc<String> = Arc::new(String::new());
let mut t_457: Arc<String> = Arc::new(String::new());
let mut t_458: Arc<String> = Arc::new(String::new());
let mut t_459: Arc<String> = Arc::new(String::new());
let mut t_460: Arc<String> = Arc::new(String::new());
let mut t_461: Arc<String> = Arc::new(String::new());
let mut t_462: Arc<String> = Arc::new(String::new());
let mut v_463: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_464: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_465: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_466: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_467: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_468: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_469: Arc<String> = Arc::new(String::new());
let mut t_470: Arc<String> = Arc::new(String::new());
let mut t_471: Arc<String> = Arc::new(String::new());
let mut t_472: Arc<String> = Arc::new(String::new());
let mut t_473: Arc<String> = Arc::new(String::new());
let mut t_474: Arc<String> = Arc::new(String::new());
let mut t_475: Arc<String> = Arc::new(String::new());
let mut v_476: Arc<String> = Arc::new(String::new());
let mut v_477: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_478: Arc<String> = Arc::new(String::new());
let mut t_479: Arc<String> = Arc::new(String::new());
let mut t_480: Arc<String> = Arc::new(String::new());
let mut t_481: Arc<String> = Arc::new(String::new());
let mut t_482: Arc<String> = Arc::new(String::new());
let mut t_483: Arc<String> = Arc::new(String::new());
let mut t_484: Arc<String> = Arc::new(String::new());
let mut v_485: Arc<String> = Arc::new(String::new());
let mut t_486: Arc<String> = Arc::new(String::new());
let mut t_487: Arc<String> = Arc::new(String::new());
let mut t_488: Arc<String> = Arc::new(String::new());
let mut t_489: Arc<String> = Arc::new(String::new());
let mut t_490: Arc<String> = Arc::new(String::new());
let mut t_491: Arc<String> = Arc::new(String::new());
let mut t_492: Arc<String> = Arc::new(String::new());
let mut v_493: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_494: Arc<String> = Arc::new(String::new());
let mut t_495: Arc<String> = Arc::new(String::new());
let mut t_496: Arc<String> = Arc::new(String::new());
let mut t_497: Arc<String> = Arc::new(String::new());
let mut t_498: Arc<String> = Arc::new(String::new());
let mut t_499: Arc<String> = Arc::new(String::new());
let mut t_500: Arc<String> = Arc::new(String::new());
let mut v_501: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_502: Arc<String> = Arc::new(String::new());
let mut t_503: Arc<String> = Arc::new(String::new());
let mut t_504: Arc<String> = Arc::new(String::new());
let mut t_505: Arc<String> = Arc::new(String::new());
let mut t_506: Arc<String> = Arc::new(String::new());
let mut t_507: Arc<String> = Arc::new(String::new());
let mut t_508: Arc<String> = Arc::new(String::new());
let mut v_509: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_510: Arc<String> = Arc::new(String::new());
let mut t_511: Arc<String> = Arc::new(String::new());
let mut t_512: Arc<String> = Arc::new(String::new());
let mut t_513: Arc<String> = Arc::new(String::new());
let mut t_514: Arc<String> = Arc::new(String::new());
let mut t_515: Arc<String> = Arc::new(String::new());
let mut t_516: Arc<String> = Arc::new(String::new());
let mut v_517: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_518: Arc<String> = Arc::new(String::new());
let mut t_519: Arc<String> = Arc::new(String::new());
let mut t_520: Arc<String> = Arc::new(String::new());
let mut t_521: Arc<String> = Arc::new(String::new());
let mut t_522: Arc<String> = Arc::new(String::new());
let mut t_523: Arc<String> = Arc::new(String::new());
let mut t_524: Arc<String> = Arc::new(String::new());
let mut r_525: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut r_526: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
t_0 = k_strata_kernel_rewrite_Sub_cell_e41aa3ff(a0.clone());
t_1 = k_strata_types_ObjectTypeId_eq_ee014195_u(a1.clone(), t_0.f_0);
t_2 = ((t_1) ^ (1u8));
t_3 = k_strata_types_FieldId_eq_929a38f5_u(a2.clone(), t_0.f_1);
t_4 = ((t_3) ^ (1u8));
t_5 = ((t_2) | (t_4));
if (t_5) != 0 {
r_526 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C0(a2)) };
} else {
{ let __nm_s = a0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_6 = __f0;
v_7 = __f1;
t_8 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_9 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_10 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_11 = __nm_cat(a2.f_0, &*{t_10});
t_12 = __nm_cat(t_9, &*{t_11});
t_13 = __nm_cat(a1.f_0, &*{t_12});
t_14 = __nm_cat(t_8, &*{t_13});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_14)) };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_15 = __f0;
v_16 = __f1;
t_17 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_18 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_19 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_20 = __nm_cat(a2.f_0, &*{t_19});
t_21 = __nm_cat(t_18, &*{t_20});
t_22 = __nm_cat(a1.f_0, &*{t_21});
t_23 = __nm_cat(t_17, &*{t_22});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_23)) };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_24 = __f0;
v_25 = __f1;
v_26 = __f2;
v_27 = __f3;
v_28 = __f4;
v_29 = __f5;
t_30 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_31 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_32 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_33 = __nm_cat(a2.f_0, &*{t_32});
t_34 = __nm_cat(t_31, &*{t_33});
t_35 = __nm_cat(a1.f_0, &*{t_34});
t_36 = __nm_cat(t_30, &*{t_35});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_36)) };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_37 = __f0;
v_38 = __f1;
t_39 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_40 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_41 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_42 = __nm_cat(a2.f_0, &*{t_41});
t_43 = __nm_cat(t_40, &*{t_42});
t_44 = __nm_cat(a1.f_0, &*{t_43});
t_45 = __nm_cat(t_39, &*{t_44});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_45)) };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_46 = __f0;
v_47 = __f1;
t_48 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_49 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_50 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_51 = __nm_cat(a2.f_0, &*{t_50});
t_52 = __nm_cat(t_49, &*{t_51});
t_53 = __nm_cat(a1.f_0, &*{t_52});
t_54 = __nm_cat(t_48, &*{t_53});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_54)) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_55 = __f0;
v_56 = __f1;
t_57 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_58 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_59 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_60 = __nm_cat(a2.f_0, &*{t_59});
t_61 = __nm_cat(t_58, &*{t_60});
t_62 = __nm_cat(a1.f_0, &*{t_61});
t_63 = __nm_cat(t_57, &*{t_62});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_63)) };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_64 = __f0;
t_65 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_66 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_67 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_68 = __nm_cat(a2.f_0, &*{t_67});
t_69 = __nm_cat(t_66, &*{t_68});
t_70 = __nm_cat(a1.f_0, &*{t_69});
t_71 = __nm_cat(t_65, &*{t_70});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_71)) };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_72 = __f0;
v_73 = __f1;
t_74 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_75 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_76 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_77 = __nm_cat(a2.f_0, &*{t_76});
t_78 = __nm_cat(t_75, &*{t_77});
t_79 = __nm_cat(a1.f_0, &*{t_78});
t_80 = __nm_cat(t_74, &*{t_79});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_80)) };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_81 = __f0;
t_82 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_83 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_84 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_85 = __nm_cat(a2.f_0, &*{t_84});
t_86 = __nm_cat(t_83, &*{t_85});
t_87 = __nm_cat(a1.f_0, &*{t_86});
t_88 = __nm_cat(t_82, &*{t_87});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_88)) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_89 = __f0;
t_90 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_91 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_92 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_93 = __nm_cat(a2.f_0, &*{t_92});
t_94 = __nm_cat(t_91, &*{t_93});
t_95 = __nm_cat(a1.f_0, &*{t_94});
t_96 = __nm_cat(t_90, &*{t_95});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_96)) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_97 = __f0;
t_98 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_99 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_100 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_101 = __nm_cat(a2.f_0, &*{t_100});
t_102 = __nm_cat(t_99, &*{t_101});
t_103 = __nm_cat(a1.f_0, &*{t_102});
t_104 = __nm_cat(t_98, &*{t_103});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_104)) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_105 = __f0;
t_106 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_107 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_108 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_109 = __nm_cat(a2.f_0, &*{t_108});
t_110 = __nm_cat(t_107, &*{t_109});
t_111 = __nm_cat(a1.f_0, &*{t_110});
t_112 = __nm_cat(t_106, &*{t_111});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_112)) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_113 = __f0;
t_114 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_115 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_116 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_117 = __nm_cat(a2.f_0, &*{t_116});
t_118 = __nm_cat(t_115, &*{t_117});
t_119 = __nm_cat(a1.f_0, &*{t_118});
t_120 = __nm_cat(t_114, &*{t_119});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_120)) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_121 = __f0;
t_122 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_123 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_124 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_125 = __nm_cat(a2.f_0, &*{t_124});
t_126 = __nm_cat(t_123, &*{t_125});
t_127 = __nm_cat(a1.f_0, &*{t_126});
t_128 = __nm_cat(t_122, &*{t_127});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_128)) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_129 = __f0;
t_130 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_131 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_132 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_133 = __nm_cat(a2.f_0, &*{t_132});
t_134 = __nm_cat(t_131, &*{t_133});
t_135 = __nm_cat(a1.f_0, &*{t_134});
t_136 = __nm_cat(t_130, &*{t_135});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_136)) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_137 = __f0;
t_138 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_139 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_140 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_141 = __nm_cat(a2.f_0, &*{t_140});
t_142 = __nm_cat(t_139, &*{t_141});
t_143 = __nm_cat(a1.f_0, &*{t_142});
t_144 = __nm_cat(t_138, &*{t_143});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_144)) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_145 = __f0;
t_146 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_147 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_148 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_149 = __nm_cat(a2.f_0, &*{t_148});
t_150 = __nm_cat(t_147, &*{t_149});
t_151 = __nm_cat(a1.f_0, &*{t_150});
t_152 = __nm_cat(t_146, &*{t_151});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_152)) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_153 = __f0;
t_154 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_155 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_156 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_157 = __nm_cat(a2.f_0, &*{t_156});
t_158 = __nm_cat(t_155, &*{t_157});
t_159 = __nm_cat(a1.f_0, &*{t_158});
t_160 = __nm_cat(t_154, &*{t_159});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_160)) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_161 = __f0;
t_162 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_163 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_164 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_165 = __nm_cat(a2.f_0, &*{t_164});
t_166 = __nm_cat(t_163, &*{t_165});
t_167 = __nm_cat(a1.f_0, &*{t_166});
t_168 = __nm_cat(t_162, &*{t_167});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_168)) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_169 = __f0;
t_170 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_171 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_172 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_173 = __nm_cat(a2.f_0, &*{t_172});
t_174 = __nm_cat(t_171, &*{t_173});
t_175 = __nm_cat(a1.f_0, &*{t_174});
t_176 = __nm_cat(t_170, &*{t_175});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_176)) };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_177 = __f0;
t_178 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_179 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_180 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_181 = __nm_cat(a2.f_0, &*{t_180});
t_182 = __nm_cat(t_179, &*{t_181});
t_183 = __nm_cat(a1.f_0, &*{t_182});
t_184 = __nm_cat(t_178, &*{t_183});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_184)) };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_185 = __f0;
t_186 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_187 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_188 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_189 = __nm_cat(a2.f_0, &*{t_188});
t_190 = __nm_cat(t_187, &*{t_189});
t_191 = __nm_cat(a1.f_0, &*{t_190});
t_192 = __nm_cat(t_186, &*{t_191});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_192)) };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_193 = __f0;
v_194 = __f1;
t_195 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_196 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_197 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_198 = __nm_cat(a2.f_0, &*{t_197});
t_199 = __nm_cat(t_196, &*{t_198});
t_200 = __nm_cat(a1.f_0, &*{t_199});
t_201 = __nm_cat(t_195, &*{t_200});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_201)) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_202 = __f0;
v_203 = __f1;
t_204 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_205 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_206 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_207 = __nm_cat(a2.f_0, &*{t_206});
t_208 = __nm_cat(t_205, &*{t_207});
t_209 = __nm_cat(a1.f_0, &*{t_208});
t_210 = __nm_cat(t_204, &*{t_209});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_210)) };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_211 = __f0;
t_212 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_213 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_214 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_215 = __nm_cat(a2.f_0, &*{t_214});
t_216 = __nm_cat(t_213, &*{t_215});
t_217 = __nm_cat(a1.f_0, &*{t_216});
t_218 = __nm_cat(t_212, &*{t_217});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_218)) };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_219 = __f0;
t_220 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_221 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_222 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_223 = __nm_cat(a2.f_0, &*{t_222});
t_224 = __nm_cat(t_221, &*{t_223});
t_225 = __nm_cat(a1.f_0, &*{t_224});
t_226 = __nm_cat(t_220, &*{t_225});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_226)) };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_227 = __f0;
t_228 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_229 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_230 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_231 = __nm_cat(a2.f_0, &*{t_230});
t_232 = __nm_cat(t_229, &*{t_231});
t_233 = __nm_cat(a1.f_0, &*{t_232});
t_234 = __nm_cat(t_228, &*{t_233});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_234)) };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_235 = __f0;
t_236 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_237 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_238 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_239 = __nm_cat(a2.f_0, &*{t_238});
t_240 = __nm_cat(t_237, &*{t_239});
t_241 = __nm_cat(a1.f_0, &*{t_240});
t_242 = __nm_cat(t_236, &*{t_241});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_242)) };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_243 = __f0;
t_244 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_245 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_246 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_247 = __nm_cat(a2.f_0, &*{t_246});
t_248 = __nm_cat(t_245, &*{t_247});
t_249 = __nm_cat(a1.f_0, &*{t_248});
t_250 = __nm_cat(t_244, &*{t_249});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_250)) };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_251 = __f0;
t_252 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_253 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_254 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_255 = __nm_cat(a2.f_0, &*{t_254});
t_256 = __nm_cat(t_253, &*{t_255});
t_257 = __nm_cat(a1.f_0, &*{t_256});
t_258 = __nm_cat(t_252, &*{t_257});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_258)) };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_259 = __f0;
t_260 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_261 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_262 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_263 = __nm_cat(a2.f_0, &*{t_262});
t_264 = __nm_cat(t_261, &*{t_263});
t_265 = __nm_cat(a1.f_0, &*{t_264});
t_266 = __nm_cat(t_260, &*{t_265});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_266)) };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_267 = __f0;
t_268 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_269 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_270 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_271 = __nm_cat(a2.f_0, &*{t_270});
t_272 = __nm_cat(t_269, &*{t_271});
t_273 = __nm_cat(a1.f_0, &*{t_272});
t_274 = __nm_cat(t_268, &*{t_273});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_274)) };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_275 = __f0;
v_276 = __f1;
t_277 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_278 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_279 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_280 = __nm_cat(a2.f_0, &*{t_279});
t_281 = __nm_cat(t_278, &*{t_280});
t_282 = __nm_cat(a1.f_0, &*{t_281});
t_283 = __nm_cat(t_277, &*{t_282});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_283)) };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_284 = __f0;
t_285 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_286 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_287 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_288 = __nm_cat(a2.f_0, &*{t_287});
t_289 = __nm_cat(t_286, &*{t_288});
t_290 = __nm_cat(a1.f_0, &*{t_289});
t_291 = __nm_cat(t_285, &*{t_290});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_291)) };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_292 = __f0;
v_293 = __f1;
t_294 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_295 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_296 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_297 = __nm_cat(a2.f_0, &*{t_296});
t_298 = __nm_cat(t_295, &*{t_297});
t_299 = __nm_cat(a1.f_0, &*{t_298});
t_300 = __nm_cat(t_294, &*{t_299});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_300)) };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_301 = __f0;
t_302 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_303 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_304 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_305 = __nm_cat(a2.f_0, &*{t_304});
t_306 = __nm_cat(t_303, &*{t_305});
t_307 = __nm_cat(a1.f_0, &*{t_306});
t_308 = __nm_cat(t_302, &*{t_307});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_308)) };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_309 = __f0;
v_310 = __f1;
t_311 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_312 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_313 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_314 = __nm_cat(a2.f_0, &*{t_313});
t_315 = __nm_cat(t_312, &*{t_314});
t_316 = __nm_cat(a1.f_0, &*{t_315});
t_317 = __nm_cat(t_311, &*{t_316});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_317)) };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_318 = __f0;
t_319 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_320 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_321 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_322 = __nm_cat(a2.f_0, &*{t_321});
t_323 = __nm_cat(t_320, &*{t_322});
t_324 = __nm_cat(a1.f_0, &*{t_323});
t_325 = __nm_cat(t_319, &*{t_324});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_325)) };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_326 = __f0;
v_327 = __f1;
t_328 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_329 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_330 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_331 = __nm_cat(a2.f_0, &*{t_330});
t_332 = __nm_cat(t_329, &*{t_331});
t_333 = __nm_cat(a1.f_0, &*{t_332});
t_334 = __nm_cat(t_328, &*{t_333});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_334)) };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_335 = __f0;
t_336 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_337 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_338 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_339 = __nm_cat(a2.f_0, &*{t_338});
t_340 = __nm_cat(t_337, &*{t_339});
t_341 = __nm_cat(a1.f_0, &*{t_340});
t_342 = __nm_cat(t_336, &*{t_341});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_342)) };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_343 = __f0;
v_344 = __f1;
t_345 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_346 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_347 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_348 = __nm_cat(a2.f_0, &*{t_347});
t_349 = __nm_cat(t_346, &*{t_348});
t_350 = __nm_cat(a1.f_0, &*{t_349});
t_351 = __nm_cat(t_345, &*{t_350});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_351)) };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_352 = __f0;
t_353 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_354 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_355 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_356 = __nm_cat(a2.f_0, &*{t_355});
t_357 = __nm_cat(t_354, &*{t_356});
t_358 = __nm_cat(a1.f_0, &*{t_357});
t_359 = __nm_cat(t_353, &*{t_358});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_359)) };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_360 = __f0;
t_361 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_362 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_363 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_364 = __nm_cat(a2.f_0, &*{t_363});
t_365 = __nm_cat(t_362, &*{t_364});
t_366 = __nm_cat(a1.f_0, &*{t_365});
t_367 = __nm_cat(t_361, &*{t_366});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_367)) };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_368 = __f0;
t_369 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_370 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_371 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_372 = __nm_cat(a2.f_0, &*{t_371});
t_373 = __nm_cat(t_370, &*{t_372});
t_374 = __nm_cat(a1.f_0, &*{t_373});
t_375 = __nm_cat(t_369, &*{t_374});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_375)) };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_376 = __f0;
t_377 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_378 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_379 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_380 = __nm_cat(a2.f_0, &*{t_379});
t_381 = __nm_cat(t_378, &*{t_380});
t_382 = __nm_cat(a1.f_0, &*{t_381});
t_383 = __nm_cat(t_377, &*{t_382});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_383)) };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_384 = __f0;
t_385 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_386 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_387 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_388 = __nm_cat(a2.f_0, &*{t_387});
t_389 = __nm_cat(t_386, &*{t_388});
t_390 = __nm_cat(a1.f_0, &*{t_389});
t_391 = __nm_cat(t_385, &*{t_390});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_391)) };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_392 = __f0;
t_393 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_394 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_395 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_396 = __nm_cat(a2.f_0, &*{t_395});
t_397 = __nm_cat(t_394, &*{t_396});
t_398 = __nm_cat(a1.f_0, &*{t_397});
t_399 = __nm_cat(t_393, &*{t_398});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_399)) };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_400 = __f0;
t_401 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_402 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_403 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_404 = __nm_cat(a2.f_0, &*{t_403});
t_405 = __nm_cat(t_402, &*{t_404});
t_406 = __nm_cat(a1.f_0, &*{t_405});
t_407 = __nm_cat(t_401, &*{t_406});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_407)) };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_408 = __f0;
t_409 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_410 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_411 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_412 = __nm_cat(a2.f_0, &*{t_411});
t_413 = __nm_cat(t_410, &*{t_412});
t_414 = __nm_cat(a1.f_0, &*{t_413});
t_415 = __nm_cat(t_409, &*{t_414});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_415)) };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_416 = __f0;
t_417 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_418 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_419 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_420 = __nm_cat(a2.f_0, &*{t_419});
t_421 = __nm_cat(t_418, &*{t_420});
t_422 = __nm_cat(a1.f_0, &*{t_421});
t_423 = __nm_cat(t_417, &*{t_422});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_423)) };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_424 = __f0;
v_425 = __f1;
t_426 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_427 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_428 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_429 = __nm_cat(a2.f_0, &*{t_428});
t_430 = __nm_cat(t_427, &*{t_429});
t_431 = __nm_cat(a1.f_0, &*{t_430});
t_432 = __nm_cat(t_426, &*{t_431});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_432)) };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_433 = __f0;
t_434 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_435 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_436 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_437 = __nm_cat(a2.f_0, &*{t_436});
t_438 = __nm_cat(t_435, &*{t_437});
t_439 = __nm_cat(a1.f_0, &*{t_438});
t_440 = __nm_cat(t_434, &*{t_439});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_440)) };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_441 = __f0;
t_442 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_443 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_444 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_445 = __nm_cat(a2.f_0, &*{t_444});
t_446 = __nm_cat(t_443, &*{t_445});
t_447 = __nm_cat(a1.f_0, &*{t_446});
t_448 = __nm_cat(t_442, &*{t_447});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_448)) };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_449 = __f0;
v_450 = __f1;
v_451 = __f2;
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C0(v_451)) };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_452 = __f0;
v_453 = __f1;
v_454 = __f2;
v_455 = __f3;
t_456 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_457 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_458 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_459 = __nm_cat(a2.f_0, &*{t_458});
t_460 = __nm_cat(t_457, &*{t_459});
t_461 = __nm_cat(a1.f_0, &*{t_460});
t_462 = __nm_cat(t_456, &*{t_461});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_462)) };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_463 = __f0;
v_464 = __f1;
v_465 = __f2;
v_466 = __f3;
v_467 = __f4;
v_468 = __f5;
t_469 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_470 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_471 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_472 = __nm_cat(a2.f_0, &*{t_471});
t_473 = __nm_cat(t_470, &*{t_472});
t_474 = __nm_cat(a1.f_0, &*{t_473});
t_475 = __nm_cat(t_469, &*{t_474});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_475)) };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_476 = __f0;
v_477 = __f1;
t_478 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_479 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_480 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_481 = __nm_cat(a2.f_0, &*{t_480});
t_482 = __nm_cat(t_479, &*{t_481});
t_483 = __nm_cat(a1.f_0, &*{t_482});
t_484 = __nm_cat(t_478, &*{t_483});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_484)) };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_485 = __f0;
t_486 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_487 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_488 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_489 = __nm_cat(a2.f_0, &*{t_488});
t_490 = __nm_cat(t_487, &*{t_489});
t_491 = __nm_cat(a1.f_0, &*{t_490});
t_492 = __nm_cat(t_486, &*{t_491});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_492)) };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_493 = __f0;
t_494 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_495 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_496 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_497 = __nm_cat(a2.f_0, &*{t_496});
t_498 = __nm_cat(t_495, &*{t_497});
t_499 = __nm_cat(a1.f_0, &*{t_498});
t_500 = __nm_cat(t_494, &*{t_499});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_500)) };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_501 = __f0;
t_502 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_503 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_504 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_505 = __nm_cat(a2.f_0, &*{t_504});
t_506 = __nm_cat(t_503, &*{t_505});
t_507 = __nm_cat(a1.f_0, &*{t_506});
t_508 = __nm_cat(t_502, &*{t_507});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_508)) };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_509 = __f0;
t_510 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_511 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_512 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_513 = __nm_cat(a2.f_0, &*{t_512});
t_514 = __nm_cat(t_511, &*{t_513});
t_515 = __nm_cat(a1.f_0, &*{t_514});
t_516 = __nm_cat(t_510, &*{t_515});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_516)) };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_517 = __f0;
t_518 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_519 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_520 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_521 = __nm_cat(a2.f_0, &*{t_520});
t_522 = __nm_cat(t_519, &*{t_521});
t_523 = __nm_cat(a1.f_0, &*{t_522});
t_524 = __nm_cat(t_518, &*{t_523});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_524)) };
}
_ => {
__nm_trap();
}
}
}
r_526 = r_525;
}
return r_526;
}

fn k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088__nm_init() -> Arc<String> {
return Arc::new(String::from(" as a field of its own record, which it is no longer after the move"));
}

pub fn k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088() -> Arc<String> { __nm_konst(3459858540103775897u64, "k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088", k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088__nm_init) }

fn k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45() -> Arc<String> { __nm_konst(5199634959876637893u64, "k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45", k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45__nm_init) }

fn k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388__nm_init() -> Arc<String> {
return Arc::new(String::from("reads "));
}

pub fn k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388() -> Arc<String> { __nm_konst(12378880673415390599u64, "k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388", k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388__nm_init) }

pub fn k_strata_kernel_rewrite_Sub_names_354c63c7_u(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstrata_types_ObjectTypeId, mut a2: Arc<Vec<Tstrata_types_FieldId>>) -> Tstrata_types_Result_45087c4d {
let mut t_0: Tstrata_types_Result_45087c4d = Tstrata_types_Result_45087c4d::__nm_zero();
let mut t_1: Tstrata_types_Result_45087c4d = Tstrata_types_Result_45087c4d::__nm_zero();
let mut t_2: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut v_6: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_7: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_8: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_10: Arc<String> = Arc::new(String::new());
let mut r_11: Tstrata_types_Result_45087c4d = Tstrata_types_Result_45087c4d::__nm_zero();
let mut v_12: Arc<String> = Arc::new(String::new());
let mut r_13: Tstrata_types_Result_45087c4d = Tstrata_types_Result_45087c4d::__nm_zero();
t_0 = k_strata_kernel_rewrite_Sub_names_354c63c7_u_kd3038d03();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a2.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.rewrite.Sub.names");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a2[__nm_ix(t_3)].clone();
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
v_6 = __f0;
t_7 = k_strata_kernel_rewrite_Sub_name_5656b156_u(a0.clone(), a1.clone(), t_2);
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_8 = __f0;
t_9 = { let mut __t = v_6; let __v = v_8; __nm_push("strata.kernel.rewrite.Sub.names", &mut __t, __v); __t };
r_11 = Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C0(t_9)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_10 = __f0;
r_11 = Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C1(v_10)) };
}
_ => {
__nm_trap();
}
}
}
r_13 = r_11;
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
v_12 = __f0;
r_13 = Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C1(v_12)) };
}
_ => {
__nm_trap();
}
}
}
t_1 = r_13;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_kernel_rewrite_Sub_names_354c63c7_u_kd3038d03__nm_init() -> Tstrata_types_Result_45087c4d {
let mut t_0: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
return Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C0(t_0)) };
}

pub fn k_strata_kernel_rewrite_Sub_names_354c63c7_u_kd3038d03() -> Tstrata_types_Result_45087c4d { __nm_konst(11965833169367649257u64, "k_strata_kernel_rewrite_Sub_names_354c63c7_u_kd3038d03", k_strata_kernel_rewrite_Sub_names_354c63c7_u_kd3038d03__nm_init) }

pub fn k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstd_Option_e247e6e2, mut a2: Tstd_Option_28e54c83) -> Tstrata_types_Result_9f986ba3 {
let mut v_0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_1: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_3: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_4: Arc<String> = Arc::new(String::new());
let mut r_5: Tstrata_types_Result_9f986ba3 = Tstrata_types_Result_9f986ba3::__nm_zero();
let mut r_6: Tstrata_types_Result_9f986ba3 = Tstrata_types_Result_9f986ba3::__nm_zero();
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_6 = k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u_k54cfbd76();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_0);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_2 = __f0;
t_3 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(v_2)) };
r_5 = Tstrata_types_Result_9f986ba3 { v: Arc::new(__nm_Tstrata_types_Result_9f986ba3::C0(t_3)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_4 = __f0;
r_5 = Tstrata_types_Result_9f986ba3 { v: Arc::new(__nm_Tstrata_types_Result_9f986ba3::C1(v_4)) };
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

fn k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u_k54cfbd76__nm_init() -> Tstrata_types_Result_9f986ba3 {
let mut t_0: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
t_0 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
return Tstrata_types_Result_9f986ba3 { v: Arc::new(__nm_Tstrata_types_Result_9f986ba3::C0(t_0)) };
}

pub fn k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u_k54cfbd76() -> Tstrata_types_Result_9f986ba3 { __nm_konst(14749328580651022748u64, "k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u_k54cfbd76", k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u_k54cfbd76__nm_init) }

pub fn k_strata_kernel_rewrite_Sub_text_a353f413_u(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstrata_types_ObjectTypeId, mut a2: Arc<String>) -> Tstrata_types_Result_bf59562b {
let mut t_0: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_1: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_2: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_3: Arc<String> = Arc::new(String::new());
let mut r_4: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
t_0 = Tstrata_types_FieldId { f_0: a2 };
t_1 = k_strata_kernel_rewrite_Sub_name_5656b156_u(a0, a1, t_0);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_2 = __f0;
r_4 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_2.f_0)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_3 = __f0;
r_4 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_3)) };
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_rewrite_Sub_var_2c295283_u(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstrata_types_Scope, mut a2: Arc<String>) -> Tstrata_types_Result_51e0da99 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut t_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_5: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_8: Arc<String> = Arc::new(String::new());
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_11: u8 = 0u8;
let mut t_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_15: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_18: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_20: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_21: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_22: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_23: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_24: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_25: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_26: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_27: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_28: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_29: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_30: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_31: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_32: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_33: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_35: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_36: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_37: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_39: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_41: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_43: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_45: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_46: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_47: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_49: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_50: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_51: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_52: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_53: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_54: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_55: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_56: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_57: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_59: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_60: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_61: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_62: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_63: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_64: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_65: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_66: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_67: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_68: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_69: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_70: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_71: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_72: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_73: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_74: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_75: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_76: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_78: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_79: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_81: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_83: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_84: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_85: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_86: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_87: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_88: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_89: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_90: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_91: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_92: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_93: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_94: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_95: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_96: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_97: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_98: u8 = 0u8;
let mut t_99: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_100: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_101: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_102: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_103: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_104: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_105: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_106: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_107: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_108: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_109: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_110: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_111: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_112: Arc<String> = Arc::new(String::new());
let mut t_113: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_114: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_115: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_116: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_117: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_118: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_119: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_120: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_121: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_122: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_123: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_124: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_125: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_126: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_127: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_128: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_129: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_130: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_131: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_132: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_133: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_134: Tstrata_kernel_rewrite_Read = Tstrata_kernel_rewrite_Read::__nm_zero();
let mut v_135: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_136: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_137: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_138: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_139: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_140: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_141: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_142: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_143: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_144: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_145: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_146: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_147: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_148: Arc<String> = Arc::new(String::new());
let mut v_149: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_150: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_151: Arc<String> = Arc::new(String::new());
let mut t_152: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_153: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_154: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_155: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_156: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_157: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_158: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_159: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_160: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_161: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
{ let __nm_s = a0.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_2)) };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
t_5 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_5)) };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
v_8 = __f2.clone();
v_9 = __f3.clone();
v_10 = __f4.clone();
v_11 = __f5.clone();
t_12 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_12)) };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
t_15 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_15)) };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
t_18 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_18)) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
t_21 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_21)) };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_22 = __f0.clone();
t_23 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_23)) };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_24 = __f0.clone();
v_25 = __f1.clone();
t_26 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_26)) };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_27 = __f0.clone();
t_28 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_28)) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_29 = __f0.clone();
t_30 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_30)) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_31 = __f0.clone();
t_32 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_32)) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_33 = __f0.clone();
t_34 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_34)) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_35 = __f0.clone();
t_36 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_36)) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_37 = __f0.clone();
t_38 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_38)) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_39 = __f0.clone();
t_40 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_40)) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_41 = __f0.clone();
t_42 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_42)) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_43 = __f0.clone();
t_44 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_44)) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_45 = __f0.clone();
t_46 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_46)) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_47 = __f0.clone();
t_48 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_48)) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_49 = __f0.clone();
t_50 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_50)) };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_51 = __f0.clone();
t_52 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_52)) };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_53 = __f0.clone();
t_54 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_54)) };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_55 = __f0.clone();
v_56 = __f1.clone();
t_57 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_57)) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
t_60 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_60)) };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_61 = __f0.clone();
t_62 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_62)) };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_63 = __f0.clone();
t_64 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_64)) };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_65 = __f0.clone();
t_66 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_66)) };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_67 = __f0.clone();
t_68 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_68)) };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_69 = __f0.clone();
t_70 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_70)) };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_71 = __f0.clone();
t_72 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_72)) };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_73 = __f0.clone();
t_74 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_74)) };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_75 = __f0.clone();
t_76 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_76)) };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_77 = __f0.clone();
v_78 = __f1.clone();
t_79 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_79)) };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_80 = __f0.clone();
t_81 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_81)) };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_82 = __f0.clone();
v_83 = __f1.clone();
t_84 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_84)) };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_85 = __f0.clone();
t_86 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_86)) };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_87 = __f0.clone();
v_88 = __f1.clone();
t_89 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_89)) };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_90 = __f0.clone();
t_91 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_91)) };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_92 = __f0.clone();
v_93 = __f1.clone();
t_94 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_94)) };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_95 = __f0.clone();
t_96 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_96)) };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_97 = __f0.clone();
v_98 = __f1.clone();
t_99 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_99)) };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_100 = __f0.clone();
t_101 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_101)) };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_102 = __f0.clone();
t_103 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_103)) };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_104 = __f0.clone();
t_105 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_105)) };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_106 = __f0.clone();
t_107 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_107)) };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_108 = __f0.clone();
t_109 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_109)) };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_110 = __f0.clone();
t_111 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_111)) };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_112 = __f0.clone();
t_113 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_113)) };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_114 = __f0.clone();
t_115 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_115)) };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_116 = __f0.clone();
t_117 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_117)) };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_118 = __f0.clone();
v_119 = __f1.clone();
t_120 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_120)) };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_121 = __f0.clone();
t_122 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_122)) };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_123 = __f0.clone();
t_124 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_124)) };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_125 = __f0.clone();
v_126 = __f1.clone();
v_127 = __f2.clone();
t_128 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, v_127.f_0)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_128)) };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_129 = __f0.clone();
v_130 = __f1.clone();
v_131 = __f2.clone();
v_132 = __f3.clone();
t_133 = Tstrata_types_FieldId { f_0: a2.clone() };
t_134 = k_strata_kernel_rewrite_cell_sub_d8b381f3_u(a0.f_0, a0.f_1, v_129, t_133);
{ let __nm_s = t_134;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_rewrite_Read::C0(__f0) => {
v_135 = __f0;
t_136 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_140 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_136)) };
}
__nm_Tstrata_kernel_rewrite_Read::C1(__f0, __f1) => {
v_137 = __f0;
v_138 = __f1;
t_139 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C2(a1, v_131.f_0, v_132.f_0)) };
r_140 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_139)) };
}
_ => {
__nm_trap();
}
}
}
r_161 = r_140;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_141 = __f0.clone();
v_142 = __f1.clone();
v_143 = __f2.clone();
v_144 = __f3.clone();
v_145 = __f4.clone();
v_146 = __f5.clone();
t_147 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_147)) };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_148 = __f0.clone();
v_149 = __f1.clone();
t_150 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_150)) };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_151 = __f0.clone();
t_152 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_152)) };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_153 = __f0.clone();
t_154 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_154)) };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_155 = __f0.clone();
t_156 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_156)) };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_157 = __f0.clone();
t_158 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_158)) };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_159 = __f0.clone();
t_160 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_160)) };
}
_ => {
__nm_trap();
}
}
}
return r_161;
}

pub fn k_strata_kernel_rewrite_automation_base_1bd62740_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_WorkflowId) -> Tstd_Option_e247e6e2 {
let mut v_0: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut t_1: Arc<Vec<Tstd_Tuple2_54c62a41>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_4: Tstd_Tuple2_54c62a41 = Tstd_Tuple2_54c62a41::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_9: u8 = 0u8;
let mut t_10: Tstrata_types_TriggerEvent = Tstrata_types_TriggerEvent::__nm_zero();
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_16: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_17: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_18: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_19: Tstrata_types_ScheduleId = Tstrata_types_ScheduleId::__nm_zero();
let mut v_20: Arc<String> = Arc::new(String::new());
let mut v_21: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut r_22: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_23: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_24: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut r_25: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut r_26: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut x_27: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_28: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_29: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: u8 = 0u8;
let mut t_33: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_34: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_35: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_39: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
{ let __nm_s = a0.f_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_26 = k_strata_kernel_rewrite_automation_base_1bd62740_u_ka2bc0178();
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
v_0 = __f0;
t_1 = k_std_map_entries_df1ad85a(v_0);
t_2 = k_strata_kernel_rewrite_automation_base_1bd62740_u_ka2bc0178();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.rewrite.automation_base");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = t_4.f_1.f_3.clone();
t_9 = k_strata_types_WorkflowId_eq_48098d37_u(t_8, a1.clone());
if (t_9) != 0 {
t_10 = t_4.f_1.f_1;
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TriggerEvent::C0(__f0) => {
v_11 = __f0;
r_22 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_11)) };
}
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
v_12 = __f0;
v_13 = __f1;
r_22 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_12)) };
}
__nm_Tstrata_types_TriggerEvent::C2(__f0) => {
v_14 = __f0;
r_22 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_14)) };
}
__nm_Tstrata_types_TriggerEvent::C3(__f0) => {
v_15 = __f0;
r_22 = k_strata_kernel_rewrite_automation_base_1bd62740_u_k98777bcf();
}
__nm_Tstrata_types_TriggerEvent::C4(__f0) => {
v_16 = __f0;
r_22 = k_strata_kernel_rewrite_automation_base_1bd62740_u_k98777bcf();
}
__nm_Tstrata_types_TriggerEvent::C5(__f0) => {
v_17 = __f0;
r_22 = k_strata_kernel_rewrite_automation_base_1bd62740_u_k98777bcf();
}
__nm_Tstrata_types_TriggerEvent::C6(__f0) => {
v_18 = __f0;
r_22 = k_strata_kernel_rewrite_automation_base_1bd62740_u_k98777bcf();
}
__nm_Tstrata_types_TriggerEvent::C7(__f0) => {
v_19 = __f0;
r_22 = k_strata_kernel_rewrite_automation_base_1bd62740_u_k98777bcf();
}
__nm_Tstrata_types_TriggerEvent::C8(__f0) => {
v_20 = __f0;
r_22 = k_strata_kernel_rewrite_automation_base_1bd62740_u_k98777bcf();
}
__nm_Tstrata_types_TriggerEvent::C9(__f0) => {
v_21 = __f0;
r_22 = k_strata_kernel_rewrite_automation_base_1bd62740_u_k98777bcf();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_24 = t_3;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_23 = __f0;
r_24 = { let mut __t = t_3; let __v = v_23; __nm_push("strata.kernel.rewrite.automation_base", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_25 = r_24;
} else {
r_25 = t_3;
}
t_3 = r_25;
t_5 = (t_5).wrapping_add(1u64);
}
r_26 = t_3;
}
_ => {
__nm_trap();
}
}
}
x_27 = r_26;
t_28 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_29 = k_std_set_of_array_d9fc5f50_u(t_28, x_27.clone());
t_30 = k_std_set_size_6b6855a1(t_29);
t_31 = Big::S(1i64);
t_32 = __nm_beq(t_30, t_31);
if (t_32) != 0 {
t_33 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_34 = k_std_set_of_array_d9fc5f50_u(t_33, x_27);
t_35 = k_std_set_elements_f0e6db89(t_34);
t_36 = Big::S(0i64);
t_37 = __nm_bofu((((t_35.len() as u64)) as u128));
if (((__nm_blt(t_36.clone(), Big::S(0i64))) | (__nm_ble(t_37, t_36.clone())))) != 0 {
__nm_fail("strata.kernel.rewrite.automation_base", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_38 = {t_35}[__nm_ix(((__nm_btos(t_36)) as u64))].clone();
r_39 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_38)) };
} else {
r_39 = k_strata_kernel_rewrite_automation_base_1bd62740_u_k98777bcf();
}
return r_39;
}

fn k_strata_kernel_rewrite_automation_base_1bd62740_u_k98777bcf__nm_init() -> Tstd_Option_e247e6e2 {
return Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}

pub fn k_strata_kernel_rewrite_automation_base_1bd62740_u_k98777bcf() -> Tstd_Option_e247e6e2 { __nm_konst(9983090788901418803u64, "k_strata_kernel_rewrite_automation_base_1bd62740_u_k98777bcf", k_strata_kernel_rewrite_automation_base_1bd62740_u_k98777bcf__nm_init) }

fn k_strata_kernel_rewrite_automation_base_1bd62740_u_ka2bc0178__nm_init() -> Arc<Vec<Tstrata_types_ObjectTypeId>> {
return Arc::new(Vec::<Tstrata_types_ObjectTypeId>::new());
}

pub fn k_strata_kernel_rewrite_automation_base_1bd62740_u_ka2bc0178() -> Arc<Vec<Tstrata_types_ObjectTypeId>> { __nm_konst(8868704034404737318u64, "k_strata_kernel_rewrite_automation_base_1bd62740_u_ka2bc0178", k_strata_kernel_rewrite_automation_base_1bd62740_u_ka2bc0178__nm_init) }

pub fn k_strata_kernel_rewrite_carry_fields_53719a60_u(mut a0: Arc<Vec<Tstrata_types_SchemaChange>>, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstd_Map_53439446, mut a3: Tstrata_types_Timestamp) -> Tstrata_types_Result_8ff63fca {
let mut t_0: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut t_1: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut t_2: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut v_6: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_8: Arc<String> = Arc::new(String::new());
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_13: Arc<String> = Arc::new(String::new());
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_16: u8 = 0u8;
let mut v_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_18: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_20: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_22: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_23: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_24: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_25: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_26: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_27: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_28: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_29: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_30: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_31: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_32: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_33: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_34: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_35: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_36: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_37: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_38: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_39: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_40: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_41: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_42: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_43: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_44: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_45: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_46: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_47: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_48: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_49: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_50: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_51: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_52: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_53: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_54: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_55: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_56: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_57: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_59: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_60: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_61: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_62: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_63: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_64: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_65: u8 = 0u8;
let mut v_66: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_67: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_68: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_69: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_70: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_71: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_72: Arc<String> = Arc::new(String::new());
let mut v_73: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_74: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_75: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_76: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_79: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_80: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_81: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_82: u8 = 0u8;
let mut t_83: u8 = 0u8;
let mut t_84: u8 = 0u8;
let mut t_85: u8 = 0u8;
let mut t_86: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_87: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_88: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_89: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_90: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_91: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_92: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut r_93: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut r_94: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut v_95: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_96: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_97: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_98: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_99: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_100: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_101: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_102: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_103: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_104: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_105: u8 = 0u8;
let mut t_106: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_107: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_108: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_109: u8 = 0u8;
let mut t_110: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_111: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_112: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_113: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<String> = Arc::new(String::new());
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Arc<String> = Arc::new(String::new());
let mut r_123: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut r_124: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut r_125: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut r_126: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut v_127: Arc<String> = Arc::new(String::new());
let mut v_128: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_129: Arc<String> = Arc::new(String::new());
let mut v_130: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_131: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_132: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_133: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_134: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut v_135: Arc<String> = Arc::new(String::new());
let mut r_136: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
t_0 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(a2)) };
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.rewrite.carry_fields");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8ff63fca::C0(__f0) => {
v_6 = __f0;
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_7 = __f0;
v_8 = __f1;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_9 = __f0;
v_10 = __f1;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_11 = __f0;
v_12 = __f1;
v_13 = __f2;
v_14 = __f3;
v_15 = __f4;
v_16 = __f5;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_17 = __f0;
v_18 = __f1;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_19 = __f0;
v_20 = __f1;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_21 = __f0;
v_22 = __f1;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_23 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_24 = __f0;
v_25 = __f1;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_26 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_27 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_28 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_29 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_30 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_31 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_32 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_33 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_34 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_35 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_36 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_37 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_38 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_39 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_40 = __f0;
v_41 = __f1;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_42 = __f0;
v_43 = __f1;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_44 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_45 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_46 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_47 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_48 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_49 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_50 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_51 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_52 = __f0;
v_53 = __f1;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_54 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_55 = __f0;
v_56 = __f1;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_57 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_58 = __f0;
v_59 = __f1;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_60 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_61 = __f0;
v_62 = __f1;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_63 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_64 = __f0;
v_65 = __f1;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_66 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_67 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_68 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_69 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_70 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_71 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_72 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_73 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_74 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_75 = __f0;
v_76 = __f1;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_77 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_78 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_79 = __f0;
v_80 = __f1;
v_81 = __f2;
t_82 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_79, a1.clone());
t_83 = k_strata_types_FieldId_eq_929a38f5_u(v_80.clone(), v_81.clone());
t_84 = ((t_83) ^ (1u8));
t_85 = ((t_82) & (t_84));
if (t_85) != 0 {
t_86 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_87 = k_std_map_get_3d9cea3a_u(t_86, v_6.clone(), v_80.clone());
{ let __nm_s = t_87;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_93 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_88 = __f0;
t_89 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_90 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_91 = k_std_map_remove_2e3a8cee_u(t_90, v_6, v_80);
t_92 = k_std_map_insert_a112722b_u(t_89, t_91, v_81, v_88);
r_93 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(t_92)) };
}
_ => {
__nm_trap();
}
}
}
r_94 = r_93;
} else {
r_94 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
r_134 = r_94;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_95 = __f0;
v_96 = __f1;
v_97 = __f2;
v_98 = __f3;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_99 = __f0;
v_100 = __f1;
v_101 = __f2;
v_102 = __f3;
v_103 = __f4;
v_104 = __f5;
t_105 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_99, a1.clone());
if (t_105) != 0 {
t_106 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_107 = k_std_map_get_3d9cea3a_u(t_106, v_6.clone(), v_100.clone());
{ let __nm_s = t_107;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_125 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_108 = __f0;
t_109 = k_strata_kernel_types_Value_is_null_1f043704(v_108.clone());
if (t_109) != 0 {
r_124 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
} else {
t_110 = k_strata_kernel_evolution_recode_6acddfe3_u(v_102, v_108, a3.clone());
{ let __nm_s = t_110;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
v_111 = __f0;
t_112 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_113 = k_std_map_insert_a112722b_u(t_112, v_6, v_100, v_111);
r_123 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(t_113)) };
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
v_114 = __f0;
t_115 = k_strata_kernel_rewrite_carry_fields_53719a60_u_k45e668a8();
t_116 = k_strata_kernel_rewrite_carry_fields_53719a60_u_k1dd002ff();
t_117 = k_strata_kernel_rewrite_carry_fields_53719a60_u_k219d9636();
t_118 = __nm_cat(t_117, &*{v_114});
t_119 = __nm_cat(v_100.f_0, &*{t_118});
t_120 = __nm_cat(t_116, &*{t_119});
t_121 = __nm_cat(a1.f_0.clone(), &*{t_120});
t_122 = __nm_cat(t_115, &*{t_121});
r_123 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C1(t_122)) };
}
_ => {
__nm_trap();
}
}
}
r_124 = r_123;
}
r_125 = r_124;
}
_ => {
__nm_trap();
}
}
}
r_126 = r_125;
} else {
r_126 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
r_134 = r_126;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_127 = __f0;
v_128 = __f1;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_129 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_130 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_131 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_132 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_133 = __f0;
r_134 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
_ => {
__nm_trap();
}
}
}
r_136 = r_134;
}
__nm_Tstrata_types_Result_8ff63fca::C1(__f0) => {
v_135 = __f0;
r_136 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C1(v_135)) };
}
_ => {
__nm_trap();
}
}
}
t_1 = r_136;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_kernel_rewrite_carry_fields_53719a60_u_k1dd002ff__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_rewrite_carry_fields_53719a60_u_k1dd002ff() -> Arc<String> { __nm_konst(10355038072822307288u64, "k_strata_kernel_rewrite_carry_fields_53719a60_u_k1dd002ff", k_strata_kernel_rewrite_carry_fields_53719a60_u_k1dd002ff__nm_init) }

fn k_strata_kernel_rewrite_carry_fields_53719a60_u_k219d9636__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_rewrite_carry_fields_53719a60_u_k219d9636() -> Arc<String> { __nm_konst(3835627221037091360u64, "k_strata_kernel_rewrite_carry_fields_53719a60_u_k219d9636", k_strata_kernel_rewrite_carry_fields_53719a60_u_k219d9636__nm_init) }

fn k_strata_kernel_rewrite_carry_fields_53719a60_u_k45e668a8__nm_init() -> Arc<String> {
return Arc::new(String::from("re-encoding "));
}

pub fn k_strata_kernel_rewrite_carry_fields_53719a60_u_k45e668a8() -> Arc<String> { __nm_konst(2872309497768147009u64, "k_strata_kernel_rewrite_carry_fields_53719a60_u_k45e668a8", k_strata_kernel_rewrite_carry_fields_53719a60_u_k45e668a8__nm_init) }

pub fn k_strata_kernel_rewrite_cell_sub_d8b381f3_u(mut a0: Tstrata_types_SchemaChange, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_FieldId) -> Tstrata_kernel_rewrite_Read {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut t_2: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_5: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_8: Arc<String> = Arc::new(String::new());
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_11: u8 = 0u8;
let mut t_12: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_15: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_18: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_20: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_21: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_22: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_23: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_24: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_25: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_26: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_27: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_28: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_29: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_30: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_31: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_32: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_33: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_34: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_35: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_36: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_37: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_38: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_39: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_40: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_41: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_42: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_43: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_44: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_45: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_46: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_47: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_48: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_49: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_50: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_51: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_52: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_53: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_54: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_55: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_56: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_57: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_59: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_60: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_61: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_62: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_63: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_64: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_65: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_66: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_67: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_68: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_69: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_70: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_71: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_72: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_73: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_74: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_75: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_76: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_78: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_79: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_81: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_83: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_84: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_85: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_86: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_87: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_88: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_89: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_90: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_91: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_92: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_93: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_94: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_95: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_96: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_97: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_98: u8 = 0u8;
let mut t_99: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_100: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_101: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_102: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_103: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_104: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_105: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_106: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_107: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_108: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_109: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_110: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_111: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_112: Arc<String> = Arc::new(String::new());
let mut t_113: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_114: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_115: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_116: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_117: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_118: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_119: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_120: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_121: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_122: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_123: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_124: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_125: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_126: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_127: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_128: u8 = 0u8;
let mut t_129: u8 = 0u8;
let mut t_130: u8 = 0u8;
let mut t_131: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_132: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut r_133: Tstrata_kernel_rewrite_Read = Tstrata_kernel_rewrite_Read::__nm_zero();
let mut v_134: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_135: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_136: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_137: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_138: u8 = 0u8;
let mut t_139: u8 = 0u8;
let mut t_140: u8 = 0u8;
let mut t_141: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_142: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_143: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_144: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_145: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut r_146: Tstrata_kernel_rewrite_Read = Tstrata_kernel_rewrite_Read::__nm_zero();
let mut t_147: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut r_148: Tstrata_kernel_rewrite_Read = Tstrata_kernel_rewrite_Read::__nm_zero();
let mut v_149: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_150: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_151: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_152: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_153: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_154: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_155: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_156: Arc<String> = Arc::new(String::new());
let mut v_157: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_158: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_159: Arc<String> = Arc::new(String::new());
let mut t_160: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_161: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_162: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_163: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_164: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_165: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_166: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut v_167: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_168: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut r_169: Tstrata_kernel_rewrite_Read = Tstrata_kernel_rewrite_Read::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
t_2 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_2)) };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_3 = __f0;
v_4 = __f1;
t_5 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_5)) };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_6 = __f0;
v_7 = __f1;
v_8 = __f2;
v_9 = __f3;
v_10 = __f4;
v_11 = __f5;
t_12 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_12)) };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_13 = __f0;
v_14 = __f1;
t_15 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_15)) };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_16 = __f0;
v_17 = __f1;
t_18 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_18)) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_19 = __f0;
v_20 = __f1;
t_21 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_21)) };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_22 = __f0;
t_23 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_23)) };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_24 = __f0;
v_25 = __f1;
t_26 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_26)) };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_27 = __f0;
t_28 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_28)) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_29 = __f0;
t_30 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_30)) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_31 = __f0;
t_32 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_32)) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_33 = __f0;
t_34 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_34)) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_35 = __f0;
t_36 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_36)) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_37 = __f0;
t_38 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_38)) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_39 = __f0;
t_40 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_40)) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_41 = __f0;
t_42 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_42)) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_43 = __f0;
t_44 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_44)) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_45 = __f0;
t_46 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_46)) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_47 = __f0;
t_48 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_48)) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_49 = __f0;
t_50 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_50)) };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_51 = __f0;
t_52 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_52)) };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_53 = __f0;
t_54 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_54)) };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_55 = __f0;
v_56 = __f1;
t_57 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_57)) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_58 = __f0;
v_59 = __f1;
t_60 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_60)) };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_61 = __f0;
t_62 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_62)) };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_63 = __f0;
t_64 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_64)) };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_65 = __f0;
t_66 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_66)) };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_67 = __f0;
t_68 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_68)) };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_69 = __f0;
t_70 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_70)) };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_71 = __f0;
t_72 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_72)) };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_73 = __f0;
t_74 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_74)) };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_75 = __f0;
t_76 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_76)) };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_77 = __f0;
v_78 = __f1;
t_79 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_79)) };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_80 = __f0;
t_81 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_81)) };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_82 = __f0;
v_83 = __f1;
t_84 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_84)) };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_85 = __f0;
t_86 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_86)) };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_87 = __f0;
v_88 = __f1;
t_89 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_89)) };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_90 = __f0;
t_91 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_91)) };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_92 = __f0;
v_93 = __f1;
t_94 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_94)) };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_95 = __f0;
t_96 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_96)) };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_97 = __f0;
v_98 = __f1;
t_99 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_99)) };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_100 = __f0;
t_101 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_101)) };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_102 = __f0;
t_103 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_103)) };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_104 = __f0;
t_105 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_105)) };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_106 = __f0;
t_107 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_107)) };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_108 = __f0;
t_109 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_109)) };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_110 = __f0;
t_111 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_111)) };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_112 = __f0;
t_113 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_113)) };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_114 = __f0;
t_115 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_115)) };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_116 = __f0;
t_117 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_117)) };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_118 = __f0;
v_119 = __f1;
t_120 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_120)) };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_121 = __f0;
t_122 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_122)) };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_123 = __f0;
t_124 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_124)) };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_125 = __f0;
v_126 = __f1;
v_127 = __f2;
t_128 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_125.clone(), a2.clone());
t_129 = k_strata_types_FieldId_eq_929a38f5_u(v_126, a3.clone());
t_130 = ((t_128) & (t_129));
if (t_130) != 0 {
t_131 = Tstd_Tuple2_8f02d251 { f_0: v_125, f_1: v_127 };
r_133 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_131)) };
} else {
t_132 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_133 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_132)) };
}
r_169 = r_133;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_134 = __f0;
v_135 = __f1;
v_136 = __f2;
v_137 = __f3;
t_138 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_134.clone(), a2.clone());
t_139 = k_strata_types_FieldId_eq_929a38f5_u(v_135, a3.clone());
t_140 = ((t_138) & (t_139));
if (t_140) != 0 {
t_141 = k_strata_kernel_rewrite_reached_63eaa4d7_u(a1, v_134.clone(), v_136.clone());
{ let __nm_s = t_141;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
t_142 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_146 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_142)) };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_143 = __f0;
t_144 = Tstd_Tuple2_8f02d251 { f_0: v_134, f_1: v_136 };
t_145 = Tstd_Tuple2_8f02d251 { f_0: v_143, f_1: v_137 };
r_146 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C1(t_144, t_145)) };
}
_ => {
__nm_trap();
}
}
}
r_148 = r_146;
} else {
t_147 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_148 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_147)) };
}
r_169 = r_148;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_149 = __f0;
v_150 = __f1;
v_151 = __f2;
v_152 = __f3;
v_153 = __f4;
v_154 = __f5;
t_155 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_155)) };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_156 = __f0;
v_157 = __f1;
t_158 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_158)) };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_159 = __f0;
t_160 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_160)) };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_161 = __f0;
t_162 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_162)) };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_163 = __f0;
t_164 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_164)) };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_165 = __f0;
t_166 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_166)) };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_167 = __f0;
t_168 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_168)) };
}
_ => {
__nm_trap();
}
}
}
return r_169;
}

pub fn k_strata_kernel_rewrite_check_2872f9ec_u(mut a0: Tstrata_types_SchemaChange, mut a1: Tstrata_types_TenantSchema) -> Tstrata_types_Result_6525f067 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_6: Arc<String> = Arc::new(String::new());
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_8: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_9: u8 = 0u8;
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_16: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_17: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_18: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_19: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_20: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_21: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_22: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_23: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_24: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_25: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_26: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_27: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_28: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_29: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_30: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_31: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_32: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_33: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_34: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_36: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_37: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_38: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_39: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_40: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_41: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_42: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_43: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_44: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_45: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_46: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_47: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_48: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_49: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_50: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_51: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_52: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_53: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_54: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_55: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_57: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_58: u8 = 0u8;
let mut v_59: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_60: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_61: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_62: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_63: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_64: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_65: Arc<String> = Arc::new(String::new());
let mut v_66: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_67: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_68: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_69: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_70: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_71: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_72: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_73: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_74: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_75: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_76: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut v_79: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_80: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_81: u8 = 0u8;
let mut t_82: u8 = 0u8;
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: u8 = 0u8;
let mut t_89: u8 = 0u8;
let mut t_90: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_91: u8 = 0u8;
let mut t_92: u8 = 0u8;
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut r_100: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_101: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_102: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_103: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_104: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_105: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_106: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_107: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_108: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Arc<String> = Arc::new(String::new());
let mut v_111: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_112: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_113: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut v_119: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_120: u8 = 0u8;
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: Arc<String> = Arc::new(String::new());
let mut t_124: Arc<String> = Arc::new(String::new());
let mut t_125: Arc<String> = Arc::new(String::new());
let mut t_126: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<String> = Arc::new(String::new());
let mut t_130: Arc<String> = Arc::new(String::new());
let mut t_131: Arc<String> = Arc::new(String::new());
let mut v_132: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_133: u8 = 0u8;
let mut t_134: Arc<String> = Arc::new(String::new());
let mut t_135: Arc<String> = Arc::new(String::new());
let mut t_136: Arc<String> = Arc::new(String::new());
let mut t_137: Arc<String> = Arc::new(String::new());
let mut t_138: Arc<String> = Arc::new(String::new());
let mut t_139: Arc<String> = Arc::new(String::new());
let mut t_140: Arc<String> = Arc::new(String::new());
let mut t_141: Arc<String> = Arc::new(String::new());
let mut t_142: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_143: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_144: Arc<String> = Arc::new(String::new());
let mut t_145: Arc<String> = Arc::new(String::new());
let mut v_146: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_147: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_148: u8 = 0u8;
let mut t_149: Arc<String> = Arc::new(String::new());
let mut t_150: Arc<String> = Arc::new(String::new());
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: Arc<String> = Arc::new(String::new());
let mut t_154: Arc<String> = Arc::new(String::new());
let mut t_155: Arc<String> = Arc::new(String::new());
let mut t_156: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_157: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut r_158: u8 = 0u8;
let mut t_159: Arc<String> = Arc::new(String::new());
let mut t_160: Arc<String> = Arc::new(String::new());
let mut t_161: Arc<String> = Arc::new(String::new());
let mut t_162: Arc<String> = Arc::new(String::new());
let mut t_163: Arc<String> = Arc::new(String::new());
let mut t_164: Arc<String> = Arc::new(String::new());
let mut t_165: Arc<String> = Arc::new(String::new());
let mut t_166: Arc<String> = Arc::new(String::new());
let mut t_167: Arc<String> = Arc::new(String::new());
let mut t_168: Arc<String> = Arc::new(String::new());
let mut t_169: Arc<String> = Arc::new(String::new());
let mut t_170: Arc<String> = Arc::new(String::new());
let mut t_171: Arc<String> = Arc::new(String::new());
let mut t_172: Arc<String> = Arc::new(String::new());
let mut t_173: Arc<String> = Arc::new(String::new());
let mut t_174: Arc<String> = Arc::new(String::new());
let mut t_175: Arc<String> = Arc::new(String::new());
let mut t_176: Arc<String> = Arc::new(String::new());
let mut t_177: Arc<String> = Arc::new(String::new());
let mut t_178: Arc<String> = Arc::new(String::new());
let mut v_179: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_180: u8 = 0u8;
let mut v_181: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut r_182: u8 = 0u8;
let mut t_183: u8 = 0u8;
let mut t_184: Arc<String> = Arc::new(String::new());
let mut t_185: Arc<String> = Arc::new(String::new());
let mut t_186: Arc<String> = Arc::new(String::new());
let mut t_187: Arc<String> = Arc::new(String::new());
let mut t_188: Arc<String> = Arc::new(String::new());
let mut t_189: Arc<String> = Arc::new(String::new());
let mut r_190: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_191: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_192: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_193: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_194: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_195: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_196: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_197: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_198: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_199: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_200: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_201: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_202: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_203: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_204: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_205: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_206: Arc<String> = Arc::new(String::new());
let mut v_207: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_208: Arc<String> = Arc::new(String::new());
let mut v_209: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_210: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_211: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_212: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_213: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_2 = __f0;
v_3 = __f1;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_4 = __f0;
v_5 = __f1;
v_6 = __f2;
v_7 = __f3;
v_8 = __f4;
v_9 = __f5;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_10 = __f0;
v_11 = __f1;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_12 = __f0;
v_13 = __f1;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_14 = __f0;
v_15 = __f1;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_16 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_17 = __f0;
v_18 = __f1;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_19 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_20 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_21 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_22 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_23 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_24 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_25 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_26 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_27 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_28 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_29 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_30 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_31 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_32 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_33 = __f0;
v_34 = __f1;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_35 = __f0;
v_36 = __f1;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_37 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_38 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_39 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_40 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_41 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_42 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_43 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_44 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_45 = __f0;
v_46 = __f1;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_47 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_48 = __f0;
v_49 = __f1;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_50 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_51 = __f0;
v_52 = __f1;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_53 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_54 = __f0;
v_55 = __f1;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_56 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_57 = __f0;
v_58 = __f1;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_59 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_60 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_61 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_62 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_63 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_64 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_65 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_66 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_67 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_68 = __f0;
v_69 = __f1;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_70 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_71 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_72 = __f0;
v_73 = __f1;
v_74 = __f2;
t_75 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_76 = k_std_map_get_72d7be2b_u(t_75, a1.f_1, v_72.clone());
{ let __nm_s = t_76;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_77 = k_strata_kernel_rewrite_check_2872f9ec_u_k3d4ea542();
t_78 = __nm_cat(t_77, &*{v_72.f_0});
r_102 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_78)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_79 = __f0;
t_80 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_81 = k_std_map_has_e02d1ba1_u(t_80, v_79.f_2.clone(), v_73.clone());
t_82 = ((t_81) ^ (1u8));
if (t_82) != 0 {
t_83 = k_strata_kernel_rewrite_check_2872f9ec_u_k665b1d6e();
t_84 = k_strata_kernel_rewrite_check_2872f9ec_u_kd74e66ca();
t_85 = __nm_cat(t_84, &*{v_73.f_0});
t_86 = __nm_cat(v_72.f_0, &*{t_85});
t_87 = __nm_cat(t_83, &*{t_86});
r_101 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_87)) };
} else {
t_88 = k_strata_types_FieldId_eq_929a38f5_u(v_73, v_74.clone());
t_89 = ((t_88) ^ (1u8));
t_90 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_91 = k_std_map_has_e02d1ba1_u(t_90, v_79.f_2, v_74.clone());
t_92 = ((t_89) & (t_91));
if (t_92) != 0 {
t_93 = k_strata_kernel_rewrite_check_2872f9ec_u_kaf11415f();
t_94 = k_strata_kernel_rewrite_check_2872f9ec_u_kd74e66ca();
t_95 = k_strata_kernel_rewrite_check_2872f9ec_u_ke489729a();
t_96 = __nm_cat(v_74.f_0, &*{t_95});
t_97 = __nm_cat(t_94, &*{t_96});
t_98 = __nm_cat(v_72.f_0, &*{t_97});
t_99 = __nm_cat(t_93, &*{t_98});
r_100 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_99)) };
} else {
r_100 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
r_101 = r_100;
}
r_102 = r_101;
}
_ => {
__nm_trap();
}
}
}
r_213 = r_102;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_103 = __f0;
v_104 = __f1;
v_105 = __f2;
v_106 = __f3;
t_107 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_108 = k_std_map_get_72d7be2b_u(t_107, a1.f_1.clone(), v_103.clone());
{ let __nm_s = t_108;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_109 = k_strata_kernel_rewrite_check_2872f9ec_u_k3d4ea542();
t_110 = __nm_cat(t_109, &*{v_103.f_0});
r_199 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_110)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_111 = __f0;
t_112 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_113 = k_std_map_get_57f6cd71_u(t_112, v_111.f_2, v_104.clone());
{ let __nm_s = t_113;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_114 = k_strata_kernel_rewrite_check_2872f9ec_u_k665b1d6e();
t_115 = k_strata_kernel_rewrite_check_2872f9ec_u_kd74e66ca();
t_116 = __nm_cat(t_115, &*{v_104.f_0});
t_117 = __nm_cat(v_103.f_0, &*{t_116});
t_118 = __nm_cat(t_114, &*{t_117});
r_198 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_118)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_119 = __f0;
t_120 = k_strata_types_FieldId_eq_929a38f5_u(v_104.clone(), v_105.clone());
if (t_120) != 0 {
t_121 = k_strata_kernel_rewrite_check_2872f9ec_u_kd74e66ca();
t_122 = k_strata_kernel_rewrite_check_2872f9ec_u_k098d72be();
t_123 = __nm_cat(v_104.f_0, &*{t_122});
t_124 = __nm_cat(t_121, &*{t_123});
t_125 = __nm_cat(v_103.f_0, &*{t_124});
r_197 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_125)) };
} else {
t_126 = k_strata_kernel_rewrite_reached_63eaa4d7_u(a1.clone(), v_103.clone(), v_105.clone());
{ let __nm_s = t_126;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
t_127 = k_strata_kernel_rewrite_check_2872f9ec_u_kd74e66ca();
t_128 = k_strata_kernel_rewrite_check_2872f9ec_u_k3497cd2c();
t_129 = __nm_cat(v_105.f_0, &*{t_128});
t_130 = __nm_cat(t_127, &*{t_129});
t_131 = __nm_cat(v_103.f_0, &*{t_130});
r_196 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_131)) };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_132 = __f0;
t_133 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_132.clone(), v_103.clone());
if (t_133) != 0 {
t_134 = k_strata_kernel_rewrite_check_2872f9ec_u_kd74e66ca();
t_135 = k_strata_kernel_rewrite_check_2872f9ec_u_kf38a1310();
t_136 = k_strata_kernel_rewrite_check_2872f9ec_u_k490bf00a();
t_137 = __nm_cat(v_103.f_0.clone(), &*{t_136});
t_138 = __nm_cat(t_135, &*{t_137});
t_139 = __nm_cat(v_105.f_0, &*{t_138});
t_140 = __nm_cat(t_134, &*{t_139});
t_141 = __nm_cat(v_103.f_0, &*{t_140});
r_195 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_141)) };
} else {
t_142 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_143 = k_std_map_get_72d7be2b_u(t_142, a1.f_1, v_132.clone());
{ let __nm_s = t_143;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_144 = k_strata_kernel_rewrite_check_2872f9ec_u_k3d4ea542();
t_145 = __nm_cat(t_144, &*{v_132.f_0});
r_194 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_145)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_146 = __f0;
t_147 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_148 = k_std_map_has_e02d1ba1_u(t_147, v_146.f_2, v_106.clone());
if (t_148) != 0 {
t_149 = k_strata_kernel_rewrite_check_2872f9ec_u_kaf11415f();
t_150 = k_strata_kernel_rewrite_check_2872f9ec_u_kd74e66ca();
t_151 = k_strata_kernel_rewrite_check_2872f9ec_u_ke489729a();
t_152 = __nm_cat(v_106.f_0, &*{t_151});
t_153 = __nm_cat(t_150, &*{t_152});
t_154 = __nm_cat(v_132.f_0, &*{t_153});
t_155 = __nm_cat(t_149, &*{t_154});
r_193 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_155)) };
} else {
t_156 = k_strata_kernel_types_FieldType_ref_target_01044950(v_119.f_2);
{ let __nm_s = t_156;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_158 = 0u8;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_157 = __f0;
r_158 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_158) != 0 {
t_159 = k_strata_kernel_rewrite_check_2872f9ec_u_kd74e66ca();
t_160 = k_strata_kernel_rewrite_check_2872f9ec_u_kce744526();
t_161 = k_strata_kernel_rewrite_check_2872f9ec_u_kd74e66ca();
t_162 = k_strata_kernel_rewrite_check_2872f9ec_u_keb748b8d();
t_163 = __nm_cat(v_106.f_0, &*{t_162});
t_164 = __nm_cat(t_161, &*{t_163});
t_165 = __nm_cat(v_132.f_0, &*{t_164});
t_166 = __nm_cat(t_160, &*{t_165});
t_167 = __nm_cat(v_104.f_0, &*{t_166});
t_168 = __nm_cat(t_159, &*{t_167});
t_169 = __nm_cat(v_103.f_0, &*{t_168});
r_192 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_169)) };
} else {
if (v_119.f_4) != 0 {
t_170 = k_strata_kernel_rewrite_check_2872f9ec_u_kd74e66ca();
t_171 = k_strata_kernel_rewrite_check_2872f9ec_u_kccd45ffc();
t_172 = k_strata_kernel_rewrite_check_2872f9ec_u_k90961b60();
t_173 = __nm_cat(t_172, &*{v_132.f_0});
t_174 = __nm_cat(v_103.f_0.clone(), &*{t_173});
t_175 = __nm_cat(t_171, &*{t_174});
t_176 = __nm_cat(v_104.f_0, &*{t_175});
t_177 = __nm_cat(t_170, &*{t_176});
t_178 = __nm_cat(v_103.f_0, &*{t_177});
r_191 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_178)) };
} else {
{ let __nm_s = v_119.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_180 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_179 = __f0;
r_180 = 1u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = v_119.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d492c3dc::C0 => {
r_182 = 0u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_181 = __f0;
r_182 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_183 = ((r_180) | (r_182));
if (t_183) != 0 {
t_184 = k_strata_kernel_rewrite_check_2872f9ec_u_kd74e66ca();
t_185 = k_strata_kernel_rewrite_check_2872f9ec_u_ke3a8c340();
t_186 = __nm_cat(t_185, &*{v_103.f_0.clone()});
t_187 = __nm_cat(v_104.f_0, &*{t_186});
t_188 = __nm_cat(t_184, &*{t_187});
t_189 = __nm_cat(v_103.f_0, &*{t_188});
r_190 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_189)) };
} else {
r_190 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
r_191 = r_190;
}
r_192 = r_191;
}
r_193 = r_192;
}
r_194 = r_193;
}
_ => {
__nm_trap();
}
}
}
r_195 = r_194;
}
r_196 = r_195;
}
_ => {
__nm_trap();
}
}
}
r_197 = r_196;
}
r_198 = r_197;
}
_ => {
__nm_trap();
}
}
}
r_199 = r_198;
}
_ => {
__nm_trap();
}
}
}
r_213 = r_199;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_200 = __f0;
v_201 = __f1;
v_202 = __f2;
v_203 = __f3;
v_204 = __f4;
v_205 = __f5;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_206 = __f0;
v_207 = __f1;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_208 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_209 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_210 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_211 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_212 = __f0;
r_213 = k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1();
}
_ => {
__nm_trap();
}
}
}
return r_213;
}

fn k_strata_kernel_rewrite_check_2872f9ec_u_k098d72be__nm_init() -> Arc<String> {
return Arc::new(String::from(" cannot move along itself"));
}

pub fn k_strata_kernel_rewrite_check_2872f9ec_u_k098d72be() -> Arc<String> { __nm_konst(18336396201891834202u64, "k_strata_kernel_rewrite_check_2872f9ec_u_k098d72be", k_strata_kernel_rewrite_check_2872f9ec_u_k098d72be__nm_init) }

fn k_strata_kernel_rewrite_check_2872f9ec_u_k3497cd2c__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a reference to one record of another object type"));
}

pub fn k_strata_kernel_rewrite_check_2872f9ec_u_k3497cd2c() -> Arc<String> { __nm_konst(12135083173053979963u64, "k_strata_kernel_rewrite_check_2872f9ec_u_k3497cd2c", k_strata_kernel_rewrite_check_2872f9ec_u_k3497cd2c__nm_init) }

fn k_strata_kernel_rewrite_check_2872f9ec_u_k3d4ea542__nm_init() -> Arc<String> {
return Arc::new(String::from("no object type "));
}

pub fn k_strata_kernel_rewrite_check_2872f9ec_u_k3d4ea542() -> Arc<String> { __nm_konst(9788051927694809939u64, "k_strata_kernel_rewrite_check_2872f9ec_u_k3d4ea542", k_strata_kernel_rewrite_check_2872f9ec_u_k3d4ea542__nm_init) }

fn k_strata_kernel_rewrite_check_2872f9ec_u_k490bf00a__nm_init() -> Arc<String> {
return Arc::new(String::from(", the type it moves from"));
}

pub fn k_strata_kernel_rewrite_check_2872f9ec_u_k490bf00a() -> Arc<String> { __nm_konst(9559224040693069572u64, "k_strata_kernel_rewrite_check_2872f9ec_u_k490bf00a", k_strata_kernel_rewrite_check_2872f9ec_u_k490bf00a__nm_init) }

fn k_strata_kernel_rewrite_check_2872f9ec_u_k665b1d6e__nm_init() -> Arc<String> {
return Arc::new(String::from("no field "));
}

pub fn k_strata_kernel_rewrite_check_2872f9ec_u_k665b1d6e() -> Arc<String> { __nm_konst(5203947763244629321u64, "k_strata_kernel_rewrite_check_2872f9ec_u_k665b1d6e", k_strata_kernel_rewrite_check_2872f9ec_u_k665b1d6e__nm_init) }

fn k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1() -> Tstrata_types_Result_6525f067 { __nm_konst(9252601335791525643u64, "k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1", k_strata_kernel_rewrite_check_2872f9ec_u_k737da7e1__nm_init) }

fn k_strata_kernel_rewrite_check_2872f9ec_u_k90961b60__nm_init() -> Arc<String> {
return Arc::new(String::from(", which it is not among the records of "));
}

pub fn k_strata_kernel_rewrite_check_2872f9ec_u_k90961b60() -> Arc<String> { __nm_konst(57104941247475277u64, "k_strata_kernel_rewrite_check_2872f9ec_u_k90961b60", k_strata_kernel_rewrite_check_2872f9ec_u_k90961b60__nm_init) }

fn k_strata_kernel_rewrite_check_2872f9ec_u_kaf11415f__nm_init() -> Arc<String> {
return Arc::new(String::from("field "));
}

pub fn k_strata_kernel_rewrite_check_2872f9ec_u_kaf11415f() -> Arc<String> { __nm_konst(18254353031590222050u64, "k_strata_kernel_rewrite_check_2872f9ec_u_kaf11415f", k_strata_kernel_rewrite_check_2872f9ec_u_kaf11415f__nm_init) }

fn k_strata_kernel_rewrite_check_2872f9ec_u_kccd45ffc__nm_init() -> Arc<String> {
return Arc::new(String::from(" is unique among the records of "));
}

pub fn k_strata_kernel_rewrite_check_2872f9ec_u_kccd45ffc() -> Arc<String> { __nm_konst(4798386033655700446u64, "k_strata_kernel_rewrite_check_2872f9ec_u_kccd45ffc", k_strata_kernel_rewrite_check_2872f9ec_u_kccd45ffc__nm_init) }

fn k_strata_kernel_rewrite_check_2872f9ec_u_kce744526__nm_init() -> Arc<String> {
return Arc::new(String::from(" is a reference; a read through it cannot be followed to "));
}

pub fn k_strata_kernel_rewrite_check_2872f9ec_u_kce744526() -> Arc<String> { __nm_konst(8686596928236080016u64, "k_strata_kernel_rewrite_check_2872f9ec_u_kce744526", k_strata_kernel_rewrite_check_2872f9ec_u_kce744526__nm_init) }

fn k_strata_kernel_rewrite_check_2872f9ec_u_kd74e66ca__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_rewrite_check_2872f9ec_u_kd74e66ca() -> Arc<String> { __nm_konst(134762327976610053u64, "k_strata_kernel_rewrite_check_2872f9ec_u_kd74e66ca", k_strata_kernel_rewrite_check_2872f9ec_u_kd74e66ca__nm_init) }

fn k_strata_kernel_rewrite_check_2872f9ec_u_ke3a8c340__nm_init() -> Arc<String> {
return Arc::new(String::from(" carries a read rule or personal data declared over "));
}

pub fn k_strata_kernel_rewrite_check_2872f9ec_u_ke3a8c340() -> Arc<String> { __nm_konst(14597457016485289268u64, "k_strata_kernel_rewrite_check_2872f9ec_u_ke3a8c340", k_strata_kernel_rewrite_check_2872f9ec_u_ke3a8c340__nm_init) }

fn k_strata_kernel_rewrite_check_2872f9ec_u_ke489729a__nm_init() -> Arc<String> {
return Arc::new(String::from(" exists"));
}

pub fn k_strata_kernel_rewrite_check_2872f9ec_u_ke489729a() -> Arc<String> { __nm_konst(3971188359298848538u64, "k_strata_kernel_rewrite_check_2872f9ec_u_ke489729a", k_strata_kernel_rewrite_check_2872f9ec_u_ke489729a__nm_init) }

fn k_strata_kernel_rewrite_check_2872f9ec_u_keb748b8d__nm_init() -> Arc<String> {
return Arc::new(String::from(" in one step"));
}

pub fn k_strata_kernel_rewrite_check_2872f9ec_u_keb748b8d() -> Arc<String> { __nm_konst(20540397128100822u64, "k_strata_kernel_rewrite_check_2872f9ec_u_keb748b8d", k_strata_kernel_rewrite_check_2872f9ec_u_keb748b8d__nm_init) }

fn k_strata_kernel_rewrite_check_2872f9ec_u_kf38a1310__nm_init() -> Arc<String> {
return Arc::new(String::from(" points at "));
}

pub fn k_strata_kernel_rewrite_check_2872f9ec_u_kf38a1310() -> Arc<String> { __nm_konst(5959730939735605130u64, "k_strata_kernel_rewrite_check_2872f9ec_u_kf38a1310", k_strata_kernel_rewrite_check_2872f9ec_u_kf38a1310__nm_init) }

pub fn k_strata_kernel_rewrite_in_dependency_orde_5ddb6c6a_u(mut a0: Tstrata_kernel_dependencies_DependencyGraph, mut a1: Tstd_Tuple2_be592a6f) -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_19: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>);
let mut t_20: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut x_21: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: u8 = 0u8;
let mut r_25: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut x_26: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_27: Tstd_Tuple2_be592a6f = Tstd_Tuple2_be592a6f::__nm_zero();
let mut t_28: Tstd_Tuple2_be592a6f = Tstd_Tuple2_be592a6f::__nm_zero();
let mut t_29: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_30: u64 = 0u64;
let mut t_31: u64 = 0u64;
let mut t_33: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_34: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_35: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut x_36: Tstd_Tuple2_be592a6f = Tstd_Tuple2_be592a6f::__nm_zero();
let mut t_37: Tstd_Tuple2_be592a6f = Tstd_Tuple2_be592a6f::__nm_zero();
let mut r_38: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut tcp_a0: Tstrata_kernel_dependencies_DependencyGraph = Tstrata_kernel_dependencies_DependencyGraph::__nm_zero();
let mut tcp_a1: Tstd_Tuple2_be592a6f = Tstd_Tuple2_be592a6f::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.rewrite.in_dependency_order/loop0");
t_0 = k_std_set_size_103f45ab(a1.f_0.clone());
t_1 = Big::S(0i64);
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
r_38 = a1.f_1;
} else {
t_19 = { let __c0 = a0.f_0.clone(); let __c1 = a1.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> u8 { k_strata_kernel_rewrite_in_dependency_orde_5ddb6c6a_u_l_3(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>) };
t_20 = k_std_set_elements_1e0e2f82(a1.f_0.clone());
x_21 = k_std_array_filter_c2822460_u(t_19, t_20);
t_22 = __nm_bofu((((x_21.len() as u64)) as u128));
t_23 = Big::S(0i64);
t_24 = __nm_beq(t_22, t_23);
if (t_24) != 0 {
r_25 = k_std_set_elements_1e0e2f82(a1.f_0.clone());
} else {
r_25 = x_21;
}
x_26 = r_25;
t_27 = Tstd_Tuple2_be592a6f { f_0: a1.f_0, f_1: a1.f_1 };
t_28 = t_27;
t_30 = 0u64;
t_31 = (x_26.len() as u64);
'l_L_32: loop {
__nm_tick("strata.kernel.rewrite.in_dependency_order/loop0");
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
t_29 = x_26[__nm_ix(t_30)].clone();
t_33 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_34 = k_std_set_remove_878118dc_u(t_33, t_28.f_0, t_29.clone());
t_35 = { let mut __t = t_28.f_1; let __v = t_29; __nm_push("strata.kernel.rewrite.in_dependency_order/loop0", &mut __t, __v); __t };
t_28 = Tstd_Tuple2_be592a6f { f_0: t_34, f_1: t_35 };
t_30 = (t_30).wrapping_add(1u64);
}
x_36 = t_28;
t_37 = Tstd_Tuple2_be592a6f { f_0: x_36.f_0, f_1: x_36.f_1 };
tcp_a0 = a0;
tcp_a1 = t_37;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
return r_38;
}
}

pub fn k_strata_kernel_rewrite_in_dependency_orde_5ddb6c6a_u_l_3(mut cp_5: Tstd_Map_b4bd2290, mut cp_15: Tstd_Set_af8caed9, mut a0: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_4: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_6: Tstd_Option_4c40ffcd = Tstd_Option_4c40ffcd::__nm_zero();
let mut v_7: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_16: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>);
let mut t_17: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut r_18: u8 = 0u8;
t_4 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_6 = k_std_map_get_38f59e90_u(t_4, cp_5, a0.clone());
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4c40ffcd::C0 => {
r_18 = 1u8;
}
__nm_Tstd_Option_4c40ffcd::C1(__f0) => {
v_7 = __f0;
t_16 = { let __c0 = cp_15; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> u8 { k_strata_kernel_rewrite_in_dependency_orde_5ddb6c6a_u_l_8(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>) };
t_17 = k_std_set_elements_1e0e2f82(v_7.f_2);
r_18 = k_std_array_all_30c02516_u(t_16, t_17);
}
_ => {
__nm_trap();
}
}
}
return r_18;
}

pub fn k_strata_kernel_rewrite_in_dependency_orde_5ddb6c6a_u_l_8(mut cp_10: Tstd_Set_af8caed9, mut cp_13: Tstrata_kernel_dependencies_DependentId, mut a0: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_9: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_14: u8 = 0u8;
t_9 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_11 = k_std_set_has_e18df56a_u(t_9, cp_10, a0.clone());
t_12 = ((t_11) ^ (1u8));
t_14 = k_strata_kernel_dependencies_DependentId_e_fda2d344_u(a0, cp_13);
return ((t_12) | (t_14));
}

pub fn k_strata_kernel_rewrite_in_dependency_orde_d28657f9_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstd_Set_af8caed9) -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> {
let mut x_0: Tstrata_kernel_dependencies_DependencyGraph = Tstrata_kernel_dependencies_DependencyGraph::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_2: Tstd_Tuple2_be592a6f = Tstd_Tuple2_be592a6f::__nm_zero();
x_0 = k_strata_kernel_dependencies_DependencyGra_2f45dfad(a0);
t_1 = k_strata_kernel_rewrite_in_dependency_orde_d28657f9_u_k0a2ef2a4();
t_2 = Tstd_Tuple2_be592a6f { f_0: a1, f_1: t_1 };
return k_strata_kernel_rewrite_in_dependency_orde_5ddb6c6a_u(x_0, t_2);
}

fn k_strata_kernel_rewrite_in_dependency_orde_d28657f9_u_k0a2ef2a4__nm_init() -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> {
return Arc::new(Vec::<Tstrata_kernel_dependencies_DependentId>::new());
}

pub fn k_strata_kernel_rewrite_in_dependency_orde_d28657f9_u_k0a2ef2a4() -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> { __nm_konst(6812022687527340234u64, "k_strata_kernel_rewrite_in_dependency_orde_d28657f9_u_k0a2ef2a4", k_strata_kernel_rewrite_in_dependency_orde_d28657f9_u_k0a2ef2a4__nm_init) }

pub fn k_strata_kernel_rewrite_is_rewriting_185c9bca(mut a0: Tstrata_types_SchemaChange) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_6: Arc<String> = Arc::new(String::new());
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_8: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_9: u8 = 0u8;
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_16: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_17: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_18: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_19: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_20: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_21: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_22: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_23: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_24: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_25: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_26: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_27: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_28: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_29: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_30: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_31: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_32: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_33: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_34: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_36: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_37: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_38: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_39: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_40: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_41: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_42: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_43: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_44: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_45: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_46: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_47: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_48: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_49: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_50: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_51: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_52: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_53: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_54: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_55: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_57: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_58: u8 = 0u8;
let mut v_59: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_60: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_61: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_62: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_63: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_64: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_65: Arc<String> = Arc::new(String::new());
let mut v_66: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_67: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_68: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_69: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_70: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_71: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_72: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_73: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_74: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_75: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_76: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_77: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_78: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_79: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_80: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_81: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_82: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_83: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_84: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_85: Arc<String> = Arc::new(String::new());
let mut v_86: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_87: Arc<String> = Arc::new(String::new());
let mut v_88: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_89: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_90: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_91: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_92: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_2 = __f0;
v_3 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_4 = __f0;
v_5 = __f1;
v_6 = __f2;
v_7 = __f3;
v_8 = __f4;
v_9 = __f5;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_10 = __f0;
v_11 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_12 = __f0;
v_13 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_14 = __f0;
v_15 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_16 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_17 = __f0;
v_18 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_19 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_20 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_21 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_22 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_23 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_24 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_25 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_26 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_27 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_28 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_29 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_30 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_31 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_32 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_33 = __f0;
v_34 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_35 = __f0;
v_36 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_37 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_38 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_39 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_40 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_41 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_42 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_43 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_44 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_45 = __f0;
v_46 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_47 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_48 = __f0;
v_49 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_50 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_51 = __f0;
v_52 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_53 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_54 = __f0;
v_55 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_56 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_57 = __f0;
v_58 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_59 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_60 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_61 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_62 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_63 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_64 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_65 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_66 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_67 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_68 = __f0;
v_69 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_70 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_71 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_72 = __f0;
v_73 = __f1;
v_74 = __f2;
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_75 = __f0;
v_76 = __f1;
v_77 = __f2;
v_78 = __f3;
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_79 = __f0;
v_80 = __f1;
v_81 = __f2;
v_82 = __f3;
v_83 = __f4;
v_84 = __f5;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_85 = __f0;
v_86 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_87 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_88 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_89 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_90 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_91 = __f0;
r_92 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_92;
}

pub fn k_strata_kernel_rewrite_moved_def_4230bcf2_u(mut a0: Tstrata_types_FieldDef, mut a1: Tstrata_types_FieldId) -> Tstrata_types_FieldDef {
return Tstrata_types_FieldDef { f_0: a1, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9 };
}

fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k1c28fb86__nm_init() -> Arc<String> {
return Arc::new(String::from("; the value would be lost"));
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k1c28fb86() -> Arc<String> { __nm_konst(5984331223496460283u64, "k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k1c28fb86", k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k1c28fb86__nm_init) }

fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k1cbeb396__nm_init() -> Arc<String> {
return Arc::new(String::from("; make the move a change of its own"));
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k1cbeb396() -> Arc<String> { __nm_konst(4688540651312436405u64, "k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k1cbeb396", k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k1cbeb396__nm_init) }

fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k403973f9__nm_init() -> Tstrata_types_Result_eb1aed80 {
let mut t_0: Tstd_Map_df6a16c2 = Tstd_Map_df6a16c2::__nm_zero();
t_0 = k_std_map_empty_a7660f87();
return Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(t_0)) };
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k403973f9() -> Tstrata_types_Result_eb1aed80 { __nm_konst(7695266609396994332u64, "k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k403973f9", k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k403973f9__nm_init) }

fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k494a9c5a__nm_init() -> Arc<String> {
return Arc::new(String::from(" holds one"));
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k494a9c5a() -> Arc<String> { __nm_konst(18049842939650482484u64, "k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k494a9c5a", k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k494a9c5a__nm_init) }

fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k72d27126__nm_init() -> Arc<String> {
return Arc::new(String::from(": an earlier change of the list renames, moves or retypes it or "));
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k72d27126() -> Arc<String> { __nm_konst(500353063713111004u64, "k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k72d27126", k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k72d27126__nm_init) }

fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k76c17e0a__nm_init() -> Arc<String> {
return Arc::new(String::from(" points at no "));
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k76c17e0a() -> Arc<String> { __nm_konst(7522792474022814630u64, "k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k76c17e0a", k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k76c17e0a__nm_init) }

fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k79d3aad8__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k79d3aad8() -> Arc<String> { __nm_konst(14482111837535393683u64, "k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k79d3aad8", k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k79d3aad8__nm_init) }

fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k7c3c26b2__nm_init() -> Arc<String> {
return Arc::new(String::from(" point at record "));
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k7c3c26b2() -> Arc<String> { __nm_konst(9596294263398926248u64, "k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k7c3c26b2", k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k7c3c26b2__nm_init) }

fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k87e51ec7__nm_init() -> Arc<String> {
return Arc::new(String::from(" and "));
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k87e51ec7() -> Arc<String> { __nm_konst(2083657747540532728u64, "k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k87e51ec7", k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k87e51ec7__nm_init) }

fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k8be2f635__nm_init() -> Tstrata_types_Result_de2120fa {
let mut t_0: Tstd_Map_4e40862c = Tstd_Map_4e40862c::__nm_zero();
t_0 = k_std_map_empty_07745ef7();
return Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C0(t_0)) };
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k8be2f635() -> Tstrata_types_Result_de2120fa { __nm_konst(12124030131082886026u64, "k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k8be2f635", k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k8be2f635__nm_init) }

fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k8efaf551__nm_init() -> Arc<String> {
return Arc::new(String::from(" of "));
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k8efaf551() -> Arc<String> { __nm_konst(7724770834615288369u64, "k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k8efaf551", k_strata_kernel_rewrite_plan_moves_853e1f6c_u_k8efaf551__nm_init) }

fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_ka62ed61f__nm_init() -> Arc<String> {
return Arc::new(String::from(": record "));
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_ka62ed61f() -> Arc<String> { __nm_konst(14995524835994606669u64, "k_strata_kernel_rewrite_plan_moves_853e1f6c_u_ka62ed61f", k_strata_kernel_rewrite_plan_moves_853e1f6c_u_ka62ed61f__nm_init) }

fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_ka9e8c4d6__nm_init() -> Arc<String> {
return Arc::new(String::from(": records "));
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_ka9e8c4d6() -> Arc<String> { __nm_konst(7645705979148014711u64, "k_strata_kernel_rewrite_plan_moves_853e1f6c_u_ka9e8c4d6", k_strata_kernel_rewrite_plan_moves_853e1f6c_u_ka9e8c4d6__nm_init) }

fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kb144412d__nm_init() -> Arc<String> {
return Arc::new(String::from("move of "));
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kb144412d() -> Arc<String> { __nm_konst(9524147179105395600u64, "k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kb144412d", k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kb144412d__nm_init) }

fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kbc846ebe__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C19) };
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kbc846ebe() -> Tstrata_types_ErrorKind { __nm_konst(13570981343457230770u64, "k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kbc846ebe", k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kbc846ebe__nm_init) }

fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kc2ddbaf7__nm_init() -> Arc<String> {
return Arc::new(String::from(" with different values, and "));
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kc2ddbaf7() -> Arc<String> { __nm_konst(11168783683949985790u64, "k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kc2ddbaf7", k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kc2ddbaf7__nm_init) }

fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kcb9732d5__nm_init() -> Arc<String> {
return Arc::new(String::from(" holds a value but "));
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kcb9732d5() -> Arc<String> { __nm_konst(6652874548127508998u64, "k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kcb9732d5", k_strata_kernel_rewrite_plan_moves_853e1f6c_u_kcb9732d5__nm_init) }

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_l_91(mut cp_167: Tstrata_types_ObjectTypeId, mut cp_169: Tstrata_types_FieldId, mut cp_171: Tstrata_types_FieldId, mut a0: Tstrata_types_SchemaChange) -> u8 {
let mut v_92: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_93: Arc<String> = Arc::new(String::new());
let mut v_94: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_95: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_96: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_97: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_98: Arc<String> = Arc::new(String::new());
let mut v_99: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_100: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_101: u8 = 0u8;
let mut v_102: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_103: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_104: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_105: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_106: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_107: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_108: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_109: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_110: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_111: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_112: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_113: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_114: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_115: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_116: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_117: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_118: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_119: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_120: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_121: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_122: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_123: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_124: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_125: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_126: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_127: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_128: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_129: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_130: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_131: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_132: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_133: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_134: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_135: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_136: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_137: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_138: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_139: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_140: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_141: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_142: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_143: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_144: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_145: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_146: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_147: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_148: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_149: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_150: u8 = 0u8;
let mut v_151: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_152: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_153: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_154: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_155: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_156: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_157: Arc<String> = Arc::new(String::new());
let mut v_158: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_159: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_160: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_161: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_162: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_163: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_164: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_165: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_166: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_168: u8 = 0u8;
let mut t_170: u8 = 0u8;
let mut t_172: u8 = 0u8;
let mut t_173: u8 = 0u8;
let mut t_174: u8 = 0u8;
let mut t_175: u8 = 0u8;
let mut t_176: u8 = 0u8;
let mut t_177: u8 = 0u8;
let mut v_178: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_179: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_180: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_181: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_182: u8 = 0u8;
let mut t_183: u8 = 0u8;
let mut t_184: u8 = 0u8;
let mut t_185: u8 = 0u8;
let mut t_186: u8 = 0u8;
let mut t_187: u8 = 0u8;
let mut v_188: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_189: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_190: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_191: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_192: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_193: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_194: u8 = 0u8;
let mut t_195: u8 = 0u8;
let mut t_196: u8 = 0u8;
let mut t_197: u8 = 0u8;
let mut v_198: Arc<String> = Arc::new(String::new());
let mut v_199: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_200: Arc<String> = Arc::new(String::new());
let mut v_201: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_202: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_203: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_204: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_205: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_92 = __f0;
v_93 = __f1;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_94 = __f0;
v_95 = __f1;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_96 = __f0;
v_97 = __f1;
v_98 = __f2;
v_99 = __f3;
v_100 = __f4;
v_101 = __f5;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_102 = __f0;
v_103 = __f1;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_104 = __f0;
v_105 = __f1;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_106 = __f0;
v_107 = __f1;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_108 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_109 = __f0;
v_110 = __f1;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_111 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_112 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_113 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_114 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_115 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_116 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_117 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_118 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_119 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_120 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_121 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_122 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_123 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_124 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_125 = __f0;
v_126 = __f1;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_127 = __f0;
v_128 = __f1;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_129 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_130 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_131 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_132 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_133 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_134 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_135 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_136 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_137 = __f0;
v_138 = __f1;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_139 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_140 = __f0;
v_141 = __f1;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_142 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_143 = __f0;
v_144 = __f1;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_145 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_146 = __f0;
v_147 = __f1;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_148 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_149 = __f0;
v_150 = __f1;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_151 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_152 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_153 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_154 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_155 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_156 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_157 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_158 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_159 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_160 = __f0;
v_161 = __f1;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_162 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_163 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_164 = __f0;
v_165 = __f1;
v_166 = __f2;
t_168 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_164, cp_167);
t_170 = k_strata_types_FieldId_eq_929a38f5_u(v_165.clone(), cp_169.clone());
t_172 = k_strata_types_FieldId_eq_929a38f5_u(v_165, cp_171.clone());
t_173 = ((t_170) | (t_172));
t_174 = k_strata_types_FieldId_eq_929a38f5_u(v_166.clone(), cp_169);
t_175 = ((t_173) | (t_174));
t_176 = k_strata_types_FieldId_eq_929a38f5_u(v_166, cp_171);
t_177 = ((t_175) | (t_176));
r_205 = ((t_168) & (t_177));
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_178 = __f0;
v_179 = __f1;
v_180 = __f2;
v_181 = __f3;
t_182 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_178, cp_167);
t_183 = k_strata_types_FieldId_eq_929a38f5_u(v_179.clone(), cp_169);
t_184 = k_strata_types_FieldId_eq_929a38f5_u(v_179, cp_171.clone());
t_185 = ((t_183) | (t_184));
t_186 = k_strata_types_FieldId_eq_929a38f5_u(v_180, cp_171);
t_187 = ((t_185) | (t_186));
r_205 = ((t_182) & (t_187));
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_188 = __f0;
v_189 = __f1;
v_190 = __f2;
v_191 = __f3;
v_192 = __f4;
v_193 = __f5;
t_194 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_188, cp_167);
t_195 = k_strata_types_FieldId_eq_929a38f5_u(v_189.clone(), cp_169);
t_196 = k_strata_types_FieldId_eq_929a38f5_u(v_189, cp_171);
t_197 = ((t_195) | (t_196));
r_205 = ((t_194) & (t_197));
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_198 = __f0;
v_199 = __f1;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_200 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_201 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_202 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_203 = __f0;
r_205 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_204 = __f0;
r_205 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_205;
}

pub fn k_strata_kernel_rewrite_reached_63eaa4d7_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_FieldId) -> Tstd_Option_e247e6e2 {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_2: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_3: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_4: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_5: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_6: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_7: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut r_8: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_9: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_10: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_11: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_72d7be2b_u(t_0, a0.f_1, a1);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_11 = k_strata_kernel_rewrite_reached_63eaa4d7_u_kd5a7d9c9();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_2 = __f0;
t_3 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_4 = k_std_map_get_57f6cd71_u(t_3, v_2.f_2, a2);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_10 = k_strata_kernel_rewrite_reached_63eaa4d7_u_kd5a7d9c9();
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_5 = __f0;
t_6 = k_strata_kernel_types_FieldType_ref_target_01044950(v_5.f_2);
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_9 = k_strata_kernel_rewrite_reached_63eaa4d7_u_kd5a7d9c9();
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_7 = __f0;
if (v_7.f_2) != 0 {
r_8 = k_strata_kernel_rewrite_reached_63eaa4d7_u_kd5a7d9c9();
} else {
r_8 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_7.f_0)) };
}
r_9 = r_8;
}
_ => {
__nm_trap();
}
}
}
r_10 = r_9;
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
return r_11;
}

fn k_strata_kernel_rewrite_reached_63eaa4d7_u_kd5a7d9c9__nm_init() -> Tstd_Option_e247e6e2 {
return Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}

pub fn k_strata_kernel_rewrite_reached_63eaa4d7_u_kd5a7d9c9() -> Tstd_Option_e247e6e2 { __nm_konst(13012695251330004464u64, "k_strata_kernel_rewrite_reached_63eaa4d7_u_kd5a7d9c9", k_strata_kernel_rewrite_reached_63eaa4d7_u_kd5a7d9c9__nm_init) }

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u(mut a0: Tstrata_types_SchemaChange, mut a1: Tstrata_types_TenantSchema) -> Tstd_Tuple2_5af82ece {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: Tstrata_types_Result_af8d8444 = Tstrata_types_Result_af8d8444::__nm_zero();
let mut t_3: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_4: u8 = 0u8;
let mut x_5: Tstrata_kernel_rewrite_Sub = Tstrata_kernel_rewrite_Sub::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_ViewDef>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstrata_types_QueryDef>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Tstrata_types_ObjectTypeDef>> = Arc::new(Vec::new());
let mut t_11: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_12: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_13: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_14: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_15: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_16: u64 = 0u64;
let mut t_17: u64 = 0u64;
let mut t_19: Arc<Vec<Tstrata_types_ConstraintDef>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_21: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_22: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_23: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_24: u64 = 0u64;
let mut t_25: u64 = 0u64;
let mut v_27: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut v_28: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_29: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_30: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_32: u8 = 0u8;
let mut t_33: u8 = 0u8;
let mut x_34: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_35: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_36: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_37: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_38: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut x_39: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_40: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_41: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_42: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_43: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_44: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_45: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_46: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_47: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut r_48: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_49: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_50: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_51: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_52: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_53: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_54: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut r_55: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_56: Arc<String> = Arc::new(String::new());
let mut t_57: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut r_62: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut r_63: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_64: Arc<String> = Arc::new(String::new());
let mut r_65: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_66: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_67: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_68: u64 = 0u64;
let mut t_69: u64 = 0u64;
let mut v_71: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut v_72: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_73: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_74: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_75: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_76: u8 = 0u8;
let mut t_77: u8 = 0u8;
let mut x_78: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_79: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_80: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_81: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_82: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut x_83: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_84: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_85: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_86: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_87: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_88: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_89: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_90: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_91: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut r_92: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_93: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_94: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_95: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_96: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_97: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_98: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut r_99: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_100: Arc<String> = Arc::new(String::new());
let mut t_101: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut r_106: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut r_107: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_108: Arc<String> = Arc::new(String::new());
let mut r_109: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_110: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_111: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_112: u64 = 0u64;
let mut t_113: u64 = 0u64;
let mut v_115: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_116: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_117: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_118: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_119: u8 = 0u8;
let mut t_120: u8 = 0u8;
let mut x_121: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_122: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_123: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_124: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_125: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut x_126: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_127: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_128: Tstd_Option_67697896 = Tstd_Option_67697896::__nm_zero();
let mut v_129: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_130: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_131: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut r_132: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_133: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut r_134: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_135: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_136: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_137: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_138: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_139: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_140: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut r_141: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_142: Arc<String> = Arc::new(String::new());
let mut t_143: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_144: Arc<String> = Arc::new(String::new());
let mut t_145: Arc<String> = Arc::new(String::new());
let mut t_146: Arc<String> = Arc::new(String::new());
let mut t_147: Arc<String> = Arc::new(String::new());
let mut r_148: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_149: Arc<String> = Arc::new(String::new());
let mut r_150: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut x_151: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_152: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut t_153: Arc<Vec<Tstrata_types_UniqueDef>> = Arc::new(Vec::new());
let mut t_154: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_155: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_156: u64 = 0u64;
let mut t_157: u64 = 0u64;
let mut v_159: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_160: Tstrata_types_Result_45087c4d = Tstrata_types_Result_45087c4d::__nm_zero();
let mut v_161: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_162: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_163: u8 = 0u8;
let mut t_164: u8 = 0u8;
let mut x_165: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_166: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_167: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_168: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_169: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut v_170: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut x_171: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut t_172: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_173: Tstd_Option_6ec737ea = Tstd_Option_6ec737ea::__nm_zero();
let mut v_174: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_175: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_176: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut r_177: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut r_178: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_179: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut r_180: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_181: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_182: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_183: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_184: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_185: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_186: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut r_187: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_188: Arc<String> = Arc::new(String::new());
let mut t_189: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_190: Arc<String> = Arc::new(String::new());
let mut t_191: Arc<String> = Arc::new(String::new());
let mut t_192: Arc<String> = Arc::new(String::new());
let mut t_193: Arc<String> = Arc::new(String::new());
let mut r_194: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_195: Arc<String> = Arc::new(String::new());
let mut r_196: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut r_197: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_198: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut v_199: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_200: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_201: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_202: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_203: Arc<String> = Arc::new(String::new());
let mut r_204: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut r_205: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut v_206: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_207: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_208: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_209: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_210: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_211: Arc<String> = Arc::new(String::new());
let mut r_212: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut r_213: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut v_214: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_215: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_216: Tstrata_types_Result_45087c4d = Tstrata_types_Result_45087c4d::__nm_zero();
let mut v_217: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_218: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut v_219: Arc<String> = Arc::new(String::new());
let mut r_220: Tstrata_types_Result_b0cdcc13 = Tstrata_types_Result_b0cdcc13::__nm_zero();
let mut r_221: Tstrata_types_Result_b0cdcc13 = Tstrata_types_Result_b0cdcc13::__nm_zero();
let mut v_222: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut v_223: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_224: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_225: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_226: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_227: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_228: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_229: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_230: Arc<String> = Arc::new(String::new());
let mut r_231: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut r_232: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut v_233: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_234: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_235: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_236: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_237: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_238: Arc<String> = Arc::new(String::new());
let mut r_239: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut r_240: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut v_241: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_242: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_243: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut v_244: Arc<String> = Arc::new(String::new());
let mut r_245: Tstrata_types_Result_af4f4cf7 = Tstrata_types_Result_af4f4cf7::__nm_zero();
let mut v_246: Arc<String> = Arc::new(String::new());
let mut r_247: Tstrata_types_Result_af4f4cf7 = Tstrata_types_Result_af4f4cf7::__nm_zero();
let mut v_248: Arc<String> = Arc::new(String::new());
let mut r_249: Tstrata_types_Result_af4f4cf7 = Tstrata_types_Result_af4f4cf7::__nm_zero();
let mut r_250: Tstrata_types_Result_af4f4cf7 = Tstrata_types_Result_af4f4cf7::__nm_zero();
let mut v_251: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut v_252: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_253: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_254: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut v_255: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_256: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_257: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_258: Tstrata_types_RetentionStart = Tstrata_types_RetentionStart::__nm_zero();
let mut t_259: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_260: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut v_261: Arc<String> = Arc::new(String::new());
let mut r_262: Tstrata_types_Result_a483b3ec = Tstrata_types_Result_a483b3ec::__nm_zero();
let mut r_263: Tstrata_types_Result_a483b3ec = Tstrata_types_Result_a483b3ec::__nm_zero();
let mut r_264: Tstrata_types_Result_a483b3ec = Tstrata_types_Result_a483b3ec::__nm_zero();
let mut v_265: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_266: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_267: u8 = 0u8;
let mut t_268: u8 = 0u8;
let mut t_269: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_270: u8 = 0u8;
let mut t_271: u8 = 0u8;
let mut t_272: u8 = 0u8;
let mut t_273: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_274: Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> u8>> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_FieldId>>| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> u8>>);
let mut t_275: u8 = 0u8;
let mut t_276: u8 = 0u8;
let mut t_277: u8 = 0u8;
let mut t_278: Arc<dyn Fn(Tstrata_types_PublicationDef) -> Arc<dyn Fn(Tstrata_types_PublicationDef) -> u8>> = (Arc::new(|_p0: Tstrata_types_PublicationDef| -> Arc<dyn Fn(Tstrata_types_PublicationDef) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PublicationDef) -> Arc<dyn Fn(Tstrata_types_PublicationDef) -> u8>>);
let mut t_279: u8 = 0u8;
let mut t_280: u8 = 0u8;
let mut t_281: u8 = 0u8;
let mut t_282: Arc<dyn Fn(Tstrata_types_RetentionRule) -> Arc<dyn Fn(Tstrata_types_RetentionRule) -> u8>> = (Arc::new(|_p0: Tstrata_types_RetentionRule| -> Arc<dyn Fn(Tstrata_types_RetentionRule) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RetentionRule) -> Arc<dyn Fn(Tstrata_types_RetentionRule) -> u8>>);
let mut t_283: u8 = 0u8;
let mut t_284: u8 = 0u8;
let mut t_285: u8 = 0u8;
let mut x_286: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_287: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_288: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_289: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_290: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_291: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut r_292: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_293: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_294: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_295: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_296: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_297: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_298: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut r_299: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_300: Arc<String> = Arc::new(String::new());
let mut t_301: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_302: Arc<String> = Arc::new(String::new());
let mut t_303: Arc<String> = Arc::new(String::new());
let mut t_304: Arc<String> = Arc::new(String::new());
let mut t_305: Arc<String> = Arc::new(String::new());
let mut r_306: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_307: Arc<String> = Arc::new(String::new());
let mut t_308: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_309: Arc<String> = Arc::new(String::new());
let mut t_310: Arc<String> = Arc::new(String::new());
let mut t_311: Arc<String> = Arc::new(String::new());
let mut t_312: Arc<String> = Arc::new(String::new());
let mut r_313: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_314: Arc<String> = Arc::new(String::new());
let mut t_315: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_316: Arc<String> = Arc::new(String::new());
let mut t_317: Arc<String> = Arc::new(String::new());
let mut t_318: Arc<String> = Arc::new(String::new());
let mut t_319: Arc<String> = Arc::new(String::new());
let mut r_320: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_321: Arc<String> = Arc::new(String::new());
let mut t_322: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_323: Arc<String> = Arc::new(String::new());
let mut t_324: Arc<String> = Arc::new(String::new());
let mut t_325: Arc<String> = Arc::new(String::new());
let mut t_326: Arc<String> = Arc::new(String::new());
let mut r_327: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_328: Arc<String> = Arc::new(String::new());
let mut t_329: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_330: Arc<String> = Arc::new(String::new());
let mut t_331: Arc<String> = Arc::new(String::new());
let mut t_332: Arc<String> = Arc::new(String::new());
let mut t_333: Arc<String> = Arc::new(String::new());
let mut r_334: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_335: Arc<String> = Arc::new(String::new());
let mut r_336: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_337: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_338: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_339: u64 = 0u64;
let mut t_340: u64 = 0u64;
let mut v_342: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut v_343: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_344: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_345: Tstrata_types_Result_9f986ba3 = Tstrata_types_Result_9f986ba3::__nm_zero();
let mut v_346: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_347: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>);
let mut t_348: u8 = 0u8;
let mut t_349: u8 = 0u8;
let mut x_350: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_351: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>);
let mut t_352: Tstd_Option_827ff9e5 = Tstd_Option_827ff9e5::__nm_zero();
let mut v_353: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_354: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>);
let mut t_355: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut r_356: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_357: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_358: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_359: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_360: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_361: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_362: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut r_363: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_364: Arc<String> = Arc::new(String::new());
let mut t_365: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_366: Arc<String> = Arc::new(String::new());
let mut t_367: Arc<String> = Arc::new(String::new());
let mut t_368: Arc<String> = Arc::new(String::new());
let mut t_369: Arc<String> = Arc::new(String::new());
let mut r_370: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_371: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_372: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_373: Arc<String> = Arc::new(String::new());
let mut r_374: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_375: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_376: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_377: u64 = 0u64;
let mut t_378: u64 = 0u64;
let mut v_380: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_381: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_382: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_383: Tstrata_types_Result_68a988c6 = Tstrata_types_Result_68a988c6::__nm_zero();
let mut t_384: Tstrata_types_Result_68a988c6 = Tstrata_types_Result_68a988c6::__nm_zero();
let mut t_385: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_386: u64 = 0u64;
let mut t_387: u64 = 0u64;
let mut v_389: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut t_390: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_391: Tstrata_types_Result_9f986ba3 = Tstrata_types_Result_9f986ba3::__nm_zero();
let mut v_392: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_393: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_394: Tstrata_types_Result_335fe3b6 = Tstrata_types_Result_335fe3b6::__nm_zero();
let mut v_395: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_396: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_397: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut v_398: Arc<String> = Arc::new(String::new());
let mut r_399: Tstrata_types_Result_68a988c6 = Tstrata_types_Result_68a988c6::__nm_zero();
let mut v_400: Arc<String> = Arc::new(String::new());
let mut r_401: Tstrata_types_Result_68a988c6 = Tstrata_types_Result_68a988c6::__nm_zero();
let mut v_402: Arc<String> = Arc::new(String::new());
let mut r_403: Tstrata_types_Result_68a988c6 = Tstrata_types_Result_68a988c6::__nm_zero();
let mut v_404: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut x_405: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_406: u8 = 0u8;
let mut t_407: u8 = 0u8;
let mut t_408: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_409: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_410: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_411: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_412: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_413: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_414: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_415: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_416: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut r_417: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_418: Arc<String> = Arc::new(String::new());
let mut t_419: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_420: Arc<String> = Arc::new(String::new());
let mut t_421: Arc<String> = Arc::new(String::new());
let mut t_422: Arc<String> = Arc::new(String::new());
let mut t_423: Arc<String> = Arc::new(String::new());
let mut r_424: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_425: Arc<String> = Arc::new(String::new());
let mut t_426: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_427: Arc<String> = Arc::new(String::new());
let mut t_428: Arc<String> = Arc::new(String::new());
let mut t_429: Arc<String> = Arc::new(String::new());
let mut t_430: Arc<String> = Arc::new(String::new());
let mut r_431: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_432: Arc<String> = Arc::new(String::new());
let mut r_433: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_434: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_435: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_436: u64 = 0u64;
let mut t_437: u64 = 0u64;
let mut v_439: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_440: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_441: Tstrata_types_Result_9f986ba3 = Tstrata_types_Result_9f986ba3::__nm_zero();
let mut v_442: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_443: Tstrata_types_Result_0debdeea = Tstrata_types_Result_0debdeea::__nm_zero();
let mut t_444: Tstrata_types_Result_0debdeea = Tstrata_types_Result_0debdeea::__nm_zero();
let mut t_445: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_446: u64 = 0u64;
let mut t_447: u64 = 0u64;
let mut v_449: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_450: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_451: Arc<String> = Arc::new(String::new());
let mut t_452: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_453: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut v_454: Arc<String> = Arc::new(String::new());
let mut r_455: Tstrata_types_Result_0debdeea = Tstrata_types_Result_0debdeea::__nm_zero();
let mut v_456: Arc<String> = Arc::new(String::new());
let mut r_457: Tstrata_types_Result_0debdeea = Tstrata_types_Result_0debdeea::__nm_zero();
let mut v_458: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut v_459: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_460: Tstrata_types_Result_5a91c367 = Tstrata_types_Result_5a91c367::__nm_zero();
let mut t_461: Tstrata_types_Result_5a91c367 = Tstrata_types_Result_5a91c367::__nm_zero();
let mut t_462: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_463: u64 = 0u64;
let mut t_464: u64 = 0u64;
let mut v_466: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut v_467: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_468: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_469: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_470: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_471: Arc<String> = Arc::new(String::new());
let mut r_472: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut r_473: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut v_474: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_475: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_476: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_477: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_478: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_479: Arc<String> = Arc::new(String::new());
let mut r_480: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut r_481: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut v_482: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_483: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_484: Tstrata_types_Result_fda84735 = Tstrata_types_Result_fda84735::__nm_zero();
let mut v_485: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_486: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_487: Arc<String> = Arc::new(String::new());
let mut r_488: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut r_489: Tstrata_types_Result_af9d5fe1 = Tstrata_types_Result_af9d5fe1::__nm_zero();
let mut v_490: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_491: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_492: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut v_493: Arc<String> = Arc::new(String::new());
let mut r_494: Tstrata_types_Result_5a91c367 = Tstrata_types_Result_5a91c367::__nm_zero();
let mut v_495: Arc<String> = Arc::new(String::new());
let mut r_496: Tstrata_types_Result_5a91c367 = Tstrata_types_Result_5a91c367::__nm_zero();
let mut v_497: Arc<String> = Arc::new(String::new());
let mut r_498: Tstrata_types_Result_5a91c367 = Tstrata_types_Result_5a91c367::__nm_zero();
let mut v_499: Arc<String> = Arc::new(String::new());
let mut r_500: Tstrata_types_Result_5a91c367 = Tstrata_types_Result_5a91c367::__nm_zero();
let mut v_501: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_502: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut v_503: Arc<String> = Arc::new(String::new());
let mut r_504: Tstrata_types_Result_358e0e88 = Tstrata_types_Result_358e0e88::__nm_zero();
let mut r_505: Tstrata_types_Result_358e0e88 = Tstrata_types_Result_358e0e88::__nm_zero();
let mut v_506: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut v_507: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_508: Tstrata_types_Result_45087c4d = Tstrata_types_Result_45087c4d::__nm_zero();
let mut v_509: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_510: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut v_511: Arc<String> = Arc::new(String::new());
let mut r_512: Tstrata_types_Result_b0cdcc13 = Tstrata_types_Result_b0cdcc13::__nm_zero();
let mut r_513: Tstrata_types_Result_b0cdcc13 = Tstrata_types_Result_b0cdcc13::__nm_zero();
let mut v_514: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut x_515: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_516: u8 = 0u8;
let mut t_517: u8 = 0u8;
let mut t_518: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_519: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_520: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_521: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_522: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_523: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_524: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_525: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_526: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut r_527: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_528: Arc<String> = Arc::new(String::new());
let mut t_529: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_530: Arc<String> = Arc::new(String::new());
let mut t_531: Arc<String> = Arc::new(String::new());
let mut t_532: Arc<String> = Arc::new(String::new());
let mut t_533: Arc<String> = Arc::new(String::new());
let mut r_534: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_535: Arc<String> = Arc::new(String::new());
let mut t_536: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_537: Arc<String> = Arc::new(String::new());
let mut t_538: Arc<String> = Arc::new(String::new());
let mut t_539: Arc<String> = Arc::new(String::new());
let mut t_540: Arc<String> = Arc::new(String::new());
let mut r_541: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_542: Arc<String> = Arc::new(String::new());
let mut t_543: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_544: Arc<String> = Arc::new(String::new());
let mut t_545: Arc<String> = Arc::new(String::new());
let mut t_546: Arc<String> = Arc::new(String::new());
let mut t_547: Arc<String> = Arc::new(String::new());
let mut r_548: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_549: Arc<String> = Arc::new(String::new());
let mut t_550: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_551: Arc<String> = Arc::new(String::new());
let mut t_552: Arc<String> = Arc::new(String::new());
let mut t_553: Arc<String> = Arc::new(String::new());
let mut t_554: Arc<String> = Arc::new(String::new());
let mut r_555: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_556: Arc<String> = Arc::new(String::new());
let mut r_557: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_558: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_559: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_560: u64 = 0u64;
let mut t_561: u64 = 0u64;
let mut v_563: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_564: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
let mut t_565: Tstrata_types_Result_9fde56c7 = Tstrata_types_Result_9fde56c7::__nm_zero();
let mut t_566: Tstrata_types_Result_9fde56c7 = Tstrata_types_Result_9fde56c7::__nm_zero();
let mut t_567: Tstd_Tuple2_12d38a66 = Tstd_Tuple2_12d38a66::__nm_zero();
let mut t_568: u64 = 0u64;
let mut t_569: u64 = 0u64;
let mut v_571: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut t_572: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_573: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_574: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_575: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_576: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_577: Tstrata_types_Result_45087c4d = Tstrata_types_Result_45087c4d::__nm_zero();
let mut v_578: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_579: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_580: Tstrata_types_Result_45087c4d = Tstrata_types_Result_45087c4d::__nm_zero();
let mut v_581: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_582: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_583: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut t_584: u8 = 0u8;
let mut t_585: Tstd_Option_b8b0810d = Tstd_Option_b8b0810d::__nm_zero();
let mut t_586: Tstd_Option_cc8dbedf = Tstd_Option_cc8dbedf::__nm_zero();
let mut t_587: Tstd_Option_6e9b9f74 = Tstd_Option_6e9b9f74::__nm_zero();
let mut t_588: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut v_589: Arc<String> = Arc::new(String::new());
let mut r_590: Tstrata_types_Result_ef75d7ff = Tstrata_types_Result_ef75d7ff::__nm_zero();
let mut v_591: Arc<String> = Arc::new(String::new());
let mut r_592: Tstrata_types_Result_ef75d7ff = Tstrata_types_Result_ef75d7ff::__nm_zero();
let mut r_593: Tstrata_types_Result_ef75d7ff = Tstrata_types_Result_ef75d7ff::__nm_zero();
let mut v_594: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut t_595: Arc<Vec<Tstd_Tuple2_ee79482c>> = Arc::new(Vec::new());
let mut t_596: Tstrata_types_Result_ac914ddd = Tstrata_types_Result_ac914ddd::__nm_zero();
let mut t_597: Tstrata_types_Result_ac914ddd = Tstrata_types_Result_ac914ddd::__nm_zero();
let mut t_598: Tstd_Tuple2_ee79482c = Tstd_Tuple2_ee79482c::__nm_zero();
let mut t_599: u64 = 0u64;
let mut t_600: u64 = 0u64;
let mut v_602: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut v_603: Arc<String> = Arc::new(String::new());
let mut v_604: Arc<String> = Arc::new(String::new());
let mut v_605: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_606: Arc<String> = Arc::new(String::new());
let mut v_607: Arc<String> = Arc::new(String::new());
let mut t_608: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_609: Tstd_Option_52fe7aae = Tstd_Option_52fe7aae::__nm_zero();
let mut v_610: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut t_611: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_612: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_613: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut r_614: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_615: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_616: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_617: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_618: Arc<String> = Arc::new(String::new());
let mut t_619: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_620: Tstrata_types_ArgSource = Tstrata_types_ArgSource::__nm_zero();
let mut t_621: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut v_622: Arc<String> = Arc::new(String::new());
let mut r_623: Tstrata_types_Result_ac914ddd = Tstrata_types_Result_ac914ddd::__nm_zero();
let mut r_624: Tstrata_types_Result_ac914ddd = Tstrata_types_Result_ac914ddd::__nm_zero();
let mut v_625: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_626: Tstrata_types_Result_ac914ddd = Tstrata_types_Result_ac914ddd::__nm_zero();
let mut v_627: Arc<String> = Arc::new(String::new());
let mut r_628: Tstrata_types_Result_ac914ddd = Tstrata_types_Result_ac914ddd::__nm_zero();
let mut v_629: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut t_630: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut v_631: Arc<String> = Arc::new(String::new());
let mut r_632: Tstrata_types_Result_ef75d7ff = Tstrata_types_Result_ef75d7ff::__nm_zero();
let mut v_633: Arc<String> = Arc::new(String::new());
let mut r_634: Tstrata_types_Result_ef75d7ff = Tstrata_types_Result_ef75d7ff::__nm_zero();
let mut v_635: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut t_636: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_637: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut v_638: Arc<String> = Arc::new(String::new());
let mut r_639: Tstrata_types_Result_9fde56c7 = Tstrata_types_Result_9fde56c7::__nm_zero();
let mut v_640: Arc<String> = Arc::new(String::new());
let mut r_641: Tstrata_types_Result_9fde56c7 = Tstrata_types_Result_9fde56c7::__nm_zero();
let mut v_642: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut t_643: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_644: Arc<String> = Arc::new(String::new());
let mut r_645: Tstrata_types_Result_cc5ebdc6 = Tstrata_types_Result_cc5ebdc6::__nm_zero();
let mut v_646: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_647: u8 = 0u8;
let mut t_648: u8 = 0u8;
let mut t_649: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>);
let mut t_650: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_651: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_652: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_653: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_654: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_655: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_656: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_657: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut r_658: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_659: Arc<String> = Arc::new(String::new());
let mut t_660: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_661: Arc<String> = Arc::new(String::new());
let mut t_662: Arc<String> = Arc::new(String::new());
let mut t_663: Arc<String> = Arc::new(String::new());
let mut t_664: Arc<String> = Arc::new(String::new());
let mut r_665: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_666: Arc<String> = Arc::new(String::new());
let mut r_667: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut x_668: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_669: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut t_670: Arc<Vec<Tstrata_types_TriggerDef>> = Arc::new(Vec::new());
let mut t_671: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_672: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_673: u64 = 0u64;
let mut t_674: u64 = 0u64;
let mut v_676: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut v_677: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_678: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_679: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_680: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_681: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_682: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_683: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_684: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_685: Tstrata_types_ScheduleId = Tstrata_types_ScheduleId::__nm_zero();
let mut v_686: Arc<String> = Arc::new(String::new());
let mut v_687: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut r_688: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_689: Tstrata_types_Result_9f986ba3 = Tstrata_types_Result_9f986ba3::__nm_zero();
let mut v_690: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_691: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>);
let mut t_692: u8 = 0u8;
let mut t_693: u8 = 0u8;
let mut t_694: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut v_695: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut x_696: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut t_697: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>);
let mut t_698: Tstd_Option_39bada3f = Tstd_Option_39bada3f::__nm_zero();
let mut v_699: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_700: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>);
let mut t_701: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut r_702: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut r_703: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_704: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_705: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_706: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_707: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_708: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_709: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut r_710: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_711: Arc<String> = Arc::new(String::new());
let mut t_712: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_713: Arc<String> = Arc::new(String::new());
let mut t_714: Arc<String> = Arc::new(String::new());
let mut t_715: Arc<String> = Arc::new(String::new());
let mut t_716: Arc<String> = Arc::new(String::new());
let mut r_717: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_718: Arc<String> = Arc::new(String::new());
let mut r_719: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut r_720: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut x_721: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_722: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_723: Arc<Vec<Tstrata_types_AutomationDef>> = Arc::new(Vec::new());
let mut t_724: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut t_725: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_726: u64 = 0u64;
let mut t_727: u64 = 0u64;
let mut v_729: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_730: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_731: Tstrata_types_Result_9f986ba3 = Tstrata_types_Result_9f986ba3::__nm_zero();
let mut v_732: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_733: Arc<Vec<Tstd_Tuple2_f4f1e80d>> = Arc::new(Vec::new());
let mut t_734: Tstrata_types_Result_db3949fc = Tstrata_types_Result_db3949fc::__nm_zero();
let mut t_735: Tstrata_types_Result_db3949fc = Tstrata_types_Result_db3949fc::__nm_zero();
let mut t_736: Tstd_Tuple2_f4f1e80d = Tstd_Tuple2_f4f1e80d::__nm_zero();
let mut t_737: u64 = 0u64;
let mut t_738: u64 = 0u64;
let mut v_740: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut t_741: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_742: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_743: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_744: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_745: Tstrata_types_Result_335fe3b6 = Tstrata_types_Result_335fe3b6::__nm_zero();
let mut v_746: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_747: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_748: Arc<String> = Arc::new(String::new());
let mut r_749: Tstrata_types_Result_11cfdfbe = Tstrata_types_Result_11cfdfbe::__nm_zero();
let mut v_750: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_751: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_752: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_753: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_754: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_755: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_756: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_757: Tstrata_types_Result_335fe3b6 = Tstrata_types_Result_335fe3b6::__nm_zero();
let mut v_758: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_759: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_760: Arc<String> = Arc::new(String::new());
let mut r_761: Tstrata_types_Result_11cfdfbe = Tstrata_types_Result_11cfdfbe::__nm_zero();
let mut v_762: Arc<String> = Arc::new(String::new());
let mut r_763: Tstrata_types_Result_11cfdfbe = Tstrata_types_Result_11cfdfbe::__nm_zero();
let mut v_764: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_765: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_766: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_767: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_768: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_769: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_770: Arc<String> = Arc::new(String::new());
let mut r_771: Tstrata_types_Result_11cfdfbe = Tstrata_types_Result_11cfdfbe::__nm_zero();
let mut v_772: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_773: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_774: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_775: Arc<String> = Arc::new(String::new());
let mut t_776: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_777: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_778: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_779: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_780: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_781: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_782: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_783: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_784: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_785: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_786: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_787: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_788: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_789: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_790: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_791: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_792: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_793: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_794: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_795: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_796: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_797: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut t_798: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_799: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut t_800: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_801: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_802: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_803: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_804: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_805: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_806: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_807: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_808: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_809: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_810: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_811: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_812: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_813: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_814: Tstrata_types_Result_9f986ba3 = Tstrata_types_Result_9f986ba3::__nm_zero();
let mut v_815: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_816: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_817: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_818: Arc<String> = Arc::new(String::new());
let mut r_819: Tstrata_types_Result_11cfdfbe = Tstrata_types_Result_11cfdfbe::__nm_zero();
let mut v_820: Arc<String> = Arc::new(String::new());
let mut r_821: Tstrata_types_Result_11cfdfbe = Tstrata_types_Result_11cfdfbe::__nm_zero();
let mut r_822: Tstrata_types_Result_11cfdfbe = Tstrata_types_Result_11cfdfbe::__nm_zero();
let mut v_823: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_824: u32 = 0u32;
let mut v_825: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_826: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_827: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_828: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_829: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_830: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_831: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut t_832: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_833: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_834: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut t_835: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut r_836: Tstrata_types_Result_11cfdfbe = Tstrata_types_Result_11cfdfbe::__nm_zero();
let mut v_837: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut t_838: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>);
let mut t_839: Tstd_Option_aee9d329 = Tstd_Option_aee9d329::__nm_zero();
let mut t_840: Tstd_Option_8bec8ae4 = Tstd_Option_8bec8ae4::__nm_zero();
let mut t_841: Tstd_Option_a74aeb0f = Tstd_Option_a74aeb0f::__nm_zero();
let mut t_842: Tstd_Option_aee9d329 = Tstd_Option_aee9d329::__nm_zero();
let mut t_843: Tstrata_types_AutomationStepDef = Tstrata_types_AutomationStepDef::__nm_zero();
let mut t_844: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut v_845: Arc<String> = Arc::new(String::new());
let mut r_846: Tstrata_types_Result_db3949fc = Tstrata_types_Result_db3949fc::__nm_zero();
let mut v_847: Arc<String> = Arc::new(String::new());
let mut r_848: Tstrata_types_Result_db3949fc = Tstrata_types_Result_db3949fc::__nm_zero();
let mut v_849: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut x_850: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_851: u8 = 0u8;
let mut t_852: u8 = 0u8;
let mut t_853: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut v_854: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_855: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_856: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut r_857: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_858: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_859: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_860: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_861: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_862: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_863: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut r_864: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_865: Arc<String> = Arc::new(String::new());
let mut t_866: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_867: Arc<String> = Arc::new(String::new());
let mut t_868: Arc<String> = Arc::new(String::new());
let mut t_869: Arc<String> = Arc::new(String::new());
let mut t_870: Arc<String> = Arc::new(String::new());
let mut r_871: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_872: Arc<String> = Arc::new(String::new());
let mut t_873: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_874: Arc<String> = Arc::new(String::new());
let mut t_875: Arc<String> = Arc::new(String::new());
let mut t_876: Arc<String> = Arc::new(String::new());
let mut t_877: Arc<String> = Arc::new(String::new());
let mut r_878: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_879: Arc<String> = Arc::new(String::new());
let mut r_880: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut r_881: Tstrata_types_Result_bbbc54a1 = Tstrata_types_Result_bbbc54a1::__nm_zero();
let mut v_882: Tstd_Tuple2_4e5103a2 = Tstd_Tuple2_4e5103a2::__nm_zero();
let mut t_883: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_884: Tstrata_types_Result_af8d8444 = Tstrata_types_Result_af8d8444::__nm_zero();
let mut v_885: Arc<String> = Arc::new(String::new());
let mut t_886: Tstrata_types_Result_af8d8444 = Tstrata_types_Result_af8d8444::__nm_zero();
let mut r_887: Tstd_Tuple2_5af82ece = Tstd_Tuple2_5af82ece::__nm_zero();
let mut v_888: Arc<String> = Arc::new(String::new());
let mut t_889: Tstrata_types_Result_af8d8444 = Tstrata_types_Result_af8d8444::__nm_zero();
let mut r_890: Tstd_Tuple2_5af82ece = Tstd_Tuple2_5af82ece::__nm_zero();
let mut r_891: Tstd_Tuple2_5af82ece = Tstd_Tuple2_5af82ece::__nm_zero();
t_0 = k_strata_kernel_rewrite_is_rewriting_185c9bca(a0.clone());
t_1 = ((t_0) ^ (1u8));
if (t_1) != 0 {
t_2 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_kd8c37ee5();
r_891 = Tstd_Tuple2_5af82ece { f_0: t_2, f_1: a1 };
} else {
t_3 = k_strata_kernel_rewrite_check_2872f9ec_u(a0.clone(), a1.clone());
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_4 = __f0;
x_5 = Tstrata_kernel_rewrite_Sub { f_0: a0, f_1: a1.clone() };
t_6 = k_std_map_values_24f5f66b(a1.f_9.clone());
t_7 = k_std_map_values_2725ca6a(a1.f_8.clone());
t_8 = k_std_map_values_c92b1204(a1.f_7.clone());
t_9 = k_std_map_values_8f64977d(a1.f_6.clone());
t_10 = k_std_map_values_0e7cc881(a1.f_1.clone());
t_11 = k_std_set_empty_d71be67b();
t_12 = Tstd_Tuple2_4e5103a2 { f_0: a1.clone(), f_1: t_11 };
t_13 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_12)) };
t_14 = t_13;
t_16 = 0u64;
t_17 = (t_10.len() as u64);
'l_L_18: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_16) >= (t_17)) as u8)) != 0 {
break 'l_L_18;
} else {
}
t_15 = t_10[__nm_ix(t_16)].clone();
t_19 = k_std_map_values_8ee93d36(t_15.f_3);
t_20 = k_std_map_values_e3472a93(t_15.f_2.clone());
t_21 = k_std_map_values_e3472a93(t_15.f_2);
t_22 = t_14;
t_24 = 0u64;
t_25 = (t_21.len() as u64);
'l_L_26: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_24) >= (t_25)) as u8)) != 0 {
break 'l_L_26;
} else {
}
t_23 = t_21[__nm_ix(t_24)].clone();
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_27 = __f0;
{ let __nm_s = t_23.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_63 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(v_27)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_28 = __f0;
t_29 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_15.f_0.clone())) };
t_30 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(x_5.clone(), t_29, v_28.clone());
{ let __nm_s = t_30;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_31 = __f0;
t_32 = k_strata_types_Expr_eq_d8adcf0d_u(v_31.clone(), v_28);
t_33 = ((t_32) ^ (1u8));
if (t_33) != 0 {
x_34 = v_27.f_0.f_1.clone();
t_35 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_36 = k_std_map_get_72d7be2b_u(t_35, x_34.clone(), t_15.f_0.clone());
{ let __nm_s = t_36;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_48 = x_34;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_37 = __f0;
t_38 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_39 = v_37.f_2;
t_40 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_41 = k_std_map_get_57f6cd71_u(t_40, x_39.clone(), t_23.f_0.clone());
{ let __nm_s = t_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_46 = x_39;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_42 = __f0;
t_43 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_44 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(v_31)) };
t_45 = Tstrata_types_FieldDef { f_0: v_42.f_0, f_1: v_42.f_1, f_2: v_42.f_2, f_3: v_42.f_3, f_4: v_42.f_4, f_5: v_42.f_5, f_6: t_44, f_7: v_42.f_7, f_8: v_42.f_8, f_9: v_42.f_9 };
r_46 = k_std_map_insert_26864234_u(t_43, x_39, t_23.f_0.clone(), t_45);
}
_ => {
__nm_trap();
}
}
}
t_47 = Tstrata_types_ObjectTypeDef { f_0: v_37.f_0, f_1: v_37.f_1, f_2: r_46, f_3: v_37.f_3, f_4: v_37.f_4, f_5: v_37.f_5, f_6: v_37.f_6, f_7: v_37.f_7, f_8: v_37.f_8, f_9: v_37.f_9, f_10: v_37.f_10 };
r_48 = k_std_map_insert_45005843_u(t_38, x_34, t_15.f_0.clone(), t_47);
}
_ => {
__nm_trap();
}
}
}
t_49 = Tstrata_types_TenantSchema { f_1: r_48, ..v_27.f_0 };
t_50 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_51 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C8(t_15.f_0.clone(), t_23.f_0)) };
t_52 = k_std_set_insert_a9d5ad60_u(t_50, v_27.f_1, t_51);
t_53 = Tstd_Tuple2_4e5103a2 { f_0: t_49, f_1: t_52 };
r_55 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_53)) };
} else {
t_54 = Tstd_Tuple2_4e5103a2 { f_0: v_27.f_0, f_1: v_27.f_1 };
r_55 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_54)) };
}
r_62 = r_55;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_56 = __f0;
t_57 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C8(t_15.f_0.clone(), t_23.f_0)) };
t_58 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_57);
t_59 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k4d43d329();
t_60 = __nm_cat(t_58, &*{t_59});
t_61 = __nm_cat(t_60, &*{v_56});
r_62 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_61)) };
}
_ => {
__nm_trap();
}
}
}
r_63 = r_62;
}
_ => {
__nm_trap();
}
}
}
r_65 = r_63;
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_64 = __f0;
r_65 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(v_64)) };
}
_ => {
__nm_trap();
}
}
}
t_22 = r_65;
t_24 = (t_24).wrapping_add(1u64);
}
t_66 = t_22;
t_68 = 0u64;
t_69 = (t_20.len() as u64);
'l_L_70: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_68) >= (t_69)) as u8)) != 0 {
break 'l_L_70;
} else {
}
t_67 = t_20[__nm_ix(t_68)].clone();
{ let __nm_s = t_66;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_71 = __f0;
{ let __nm_s = t_67.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_107 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(v_71)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_72 = __f0;
t_73 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_15.f_0.clone())) };
t_74 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(x_5.clone(), t_73, v_72.clone());
{ let __nm_s = t_74;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_75 = __f0;
t_76 = k_strata_types_Expr_eq_d8adcf0d_u(v_75.clone(), v_72);
t_77 = ((t_76) ^ (1u8));
if (t_77) != 0 {
x_78 = v_71.f_0.f_1.clone();
t_79 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_80 = k_std_map_get_72d7be2b_u(t_79, x_78.clone(), t_15.f_0.clone());
{ let __nm_s = t_80;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_92 = x_78;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_81 = __f0;
t_82 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_83 = v_81.f_2;
t_84 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_85 = k_std_map_get_57f6cd71_u(t_84, x_83.clone(), t_67.f_0.clone());
{ let __nm_s = t_85;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_90 = x_83;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_86 = __f0;
t_87 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_88 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(v_75)) };
t_89 = Tstrata_types_FieldDef { f_0: v_86.f_0, f_1: v_86.f_1, f_2: v_86.f_2, f_3: v_86.f_3, f_4: v_86.f_4, f_5: v_86.f_5, f_6: v_86.f_6, f_7: v_86.f_7, f_8: v_86.f_8, f_9: t_88 };
r_90 = k_std_map_insert_26864234_u(t_87, x_83, t_67.f_0.clone(), t_89);
}
_ => {
__nm_trap();
}
}
}
t_91 = Tstrata_types_ObjectTypeDef { f_0: v_81.f_0, f_1: v_81.f_1, f_2: r_90, f_3: v_81.f_3, f_4: v_81.f_4, f_5: v_81.f_5, f_6: v_81.f_6, f_7: v_81.f_7, f_8: v_81.f_8, f_9: v_81.f_9, f_10: v_81.f_10 };
r_92 = k_std_map_insert_45005843_u(t_82, x_78, t_15.f_0.clone(), t_91);
}
_ => {
__nm_trap();
}
}
}
t_93 = Tstrata_types_TenantSchema { f_1: r_92, ..v_71.f_0 };
t_94 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_95 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C9(t_15.f_0.clone(), t_67.f_0)) };
t_96 = k_std_set_insert_a9d5ad60_u(t_94, v_71.f_1, t_95);
t_97 = Tstd_Tuple2_4e5103a2 { f_0: t_93, f_1: t_96 };
r_99 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_97)) };
} else {
t_98 = Tstd_Tuple2_4e5103a2 { f_0: v_71.f_0, f_1: v_71.f_1 };
r_99 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_98)) };
}
r_106 = r_99;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_100 = __f0;
t_101 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C9(t_15.f_0.clone(), t_67.f_0)) };
t_102 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_101);
t_103 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k4d43d329();
t_104 = __nm_cat(t_102, &*{t_103});
t_105 = __nm_cat(t_104, &*{v_100});
r_106 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_105)) };
}
_ => {
__nm_trap();
}
}
}
r_107 = r_106;
}
_ => {
__nm_trap();
}
}
}
r_109 = r_107;
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_108 = __f0;
r_109 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(v_108)) };
}
_ => {
__nm_trap();
}
}
}
t_66 = r_109;
t_68 = (t_68).wrapping_add(1u64);
}
t_110 = t_66;
t_112 = 0u64;
t_113 = (t_19.len() as u64);
'l_L_114: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_112) >= (t_113)) as u8)) != 0 {
break 'l_L_114;
} else {
}
t_111 = t_19[__nm_ix(t_112)].clone();
{ let __nm_s = t_110;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_115 = __f0;
t_116 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_15.f_0.clone())) };
t_117 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(x_5.clone(), t_116, t_111.f_1.clone());
{ let __nm_s = t_117;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_118 = __f0;
t_119 = k_strata_types_Expr_eq_d8adcf0d_u(v_118.clone(), t_111.f_1);
t_120 = ((t_119) ^ (1u8));
if (t_120) != 0 {
x_121 = v_115.f_0.f_1.clone();
t_122 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_123 = k_std_map_get_72d7be2b_u(t_122, x_121.clone(), t_15.f_0.clone());
{ let __nm_s = t_123;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_134 = x_121;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_124 = __f0;
t_125 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_126 = v_124.f_3;
t_127 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_128 = k_std_map_get_6fda1a24_u(t_127, x_126.clone(), t_111.f_0.clone());
{ let __nm_s = t_128;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_67697896::C0 => {
r_132 = x_126;
}
__nm_Tstd_Option_67697896::C1(__f0) => {
v_129 = __f0;
t_130 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_131 = Tstrata_types_ConstraintDef { f_0: v_129.f_0, f_1: v_118, f_2: v_129.f_2 };
r_132 = k_std_map_insert_80dcbb37_u(t_130, x_126, t_111.f_0.clone(), t_131);
}
_ => {
__nm_trap();
}
}
}
t_133 = Tstrata_types_ObjectTypeDef { f_0: v_124.f_0, f_1: v_124.f_1, f_2: v_124.f_2, f_3: r_132, f_4: v_124.f_4, f_5: v_124.f_5, f_6: v_124.f_6, f_7: v_124.f_7, f_8: v_124.f_8, f_9: v_124.f_9, f_10: v_124.f_10 };
r_134 = k_std_map_insert_45005843_u(t_125, x_121, t_15.f_0.clone(), t_133);
}
_ => {
__nm_trap();
}
}
}
t_135 = Tstrata_types_TenantSchema { f_1: r_134, ..v_115.f_0 };
t_136 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_137 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C6(t_15.f_0.clone(), t_111.f_0)) };
t_138 = k_std_set_insert_a9d5ad60_u(t_136, v_115.f_1, t_137);
t_139 = Tstd_Tuple2_4e5103a2 { f_0: t_135, f_1: t_138 };
r_141 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_139)) };
} else {
t_140 = Tstd_Tuple2_4e5103a2 { f_0: v_115.f_0, f_1: v_115.f_1 };
r_141 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_140)) };
}
r_148 = r_141;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_142 = __f0;
t_143 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C6(t_15.f_0.clone(), t_111.f_0)) };
t_144 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_143);
t_145 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k4d43d329();
t_146 = __nm_cat(t_144, &*{t_145});
t_147 = __nm_cat(t_146, &*{v_142});
r_148 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_147)) };
}
_ => {
__nm_trap();
}
}
}
r_150 = r_148;
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_149 = __f0;
r_150 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(v_149)) };
}
_ => {
__nm_trap();
}
}
}
t_110 = r_150;
t_112 = (t_112).wrapping_add(1u64);
}
x_151 = t_110;
{ let __nm_s = t_15.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c9be13ba::C0 => {
r_197 = x_151;
}
__nm_Tstd_Option_c9be13ba::C1(__f0) => {
v_152 = __f0;
t_153 = k_std_map_values_1c697a39(v_152);
t_154 = x_151;
t_156 = 0u64;
t_157 = (t_153.len() as u64);
'l_L_158: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_156) >= (t_157)) as u8)) != 0 {
break 'l_L_158;
} else {
}
t_155 = t_153[__nm_ix(t_156)].clone();
{ let __nm_s = t_154;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_159 = __f0;
t_160 = k_strata_kernel_rewrite_Sub_names_354c63c7_u(x_5.clone(), t_15.f_0.clone(), t_155.f_1.clone());
{ let __nm_s = t_160;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
v_161 = __f0;
t_162 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_163 = k_std_eq_array_2a1b7027_u(t_162, v_161.clone(), t_155.f_1);
t_164 = ((t_163) ^ (1u8));
if (t_164) != 0 {
x_165 = v_159.f_0.f_1.clone();
t_166 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_167 = k_std_map_get_72d7be2b_u(t_166, x_165.clone(), t_15.f_0.clone());
{ let __nm_s = t_167;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_180 = x_165;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_168 = __f0;
t_169 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
{ let __nm_s = v_168.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c9be13ba::C0 => {
r_178 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_kdfd7703e();
}
__nm_Tstd_Option_c9be13ba::C1(__f0) => {
v_170 = __f0;
x_171 = v_170;
t_172 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_173 = k_std_map_get_ef65bc55_u(t_172, x_171.clone(), t_155.f_0.clone());
{ let __nm_s = t_173;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6ec737ea::C0 => {
r_177 = x_171;
}
__nm_Tstd_Option_6ec737ea::C1(__f0) => {
v_174 = __f0;
t_175 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_176 = Tstrata_types_UniqueDef { f_0: v_174.f_0, f_1: v_161, f_2: v_174.f_2 };
r_177 = k_std_map_insert_15326956_u(t_175, x_171, t_155.f_0.clone(), t_176);
}
_ => {
__nm_trap();
}
}
}
r_178 = Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C1(r_177)) };
}
_ => {
__nm_trap();
}
}
}
t_179 = Tstrata_types_ObjectTypeDef { f_0: v_168.f_0, f_1: v_168.f_1, f_2: v_168.f_2, f_3: v_168.f_3, f_4: v_168.f_4, f_5: v_168.f_5, f_6: v_168.f_6, f_7: v_168.f_7, f_8: r_178, f_9: v_168.f_9, f_10: v_168.f_10 };
r_180 = k_std_map_insert_45005843_u(t_169, x_165, t_15.f_0.clone(), t_179);
}
_ => {
__nm_trap();
}
}
}
t_181 = Tstrata_types_TenantSchema { f_1: r_180, ..v_159.f_0 };
t_182 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_183 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C7(t_15.f_0.clone(), t_155.f_0)) };
t_184 = k_std_set_insert_a9d5ad60_u(t_182, v_159.f_1, t_183);
t_185 = Tstd_Tuple2_4e5103a2 { f_0: t_181, f_1: t_184 };
r_187 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_185)) };
} else {
t_186 = Tstd_Tuple2_4e5103a2 { f_0: v_159.f_0, f_1: v_159.f_1 };
r_187 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_186)) };
}
r_194 = r_187;
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
v_188 = __f0;
t_189 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C7(t_15.f_0.clone(), t_155.f_0)) };
t_190 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_189);
t_191 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k4d43d329();
t_192 = __nm_cat(t_190, &*{t_191});
t_193 = __nm_cat(t_192, &*{v_188});
r_194 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_193)) };
}
_ => {
__nm_trap();
}
}
}
r_196 = r_194;
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_195 = __f0;
r_196 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(v_195)) };
}
_ => {
__nm_trap();
}
}
}
t_154 = r_196;
t_156 = (t_156).wrapping_add(1u64);
}
r_197 = t_154;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_197;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_198 = __f0;
{ let __nm_s = t_15.f_6.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_205 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k3dae9fa4();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_199 = __f0.clone();
t_200 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_5.clone(), t_15.f_0.clone(), v_199);
{ let __nm_s = t_200;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_201 = __f0;
t_202 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_201)) };
r_204 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_202)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_203 = __f0;
r_204 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C1(v_203)) };
}
_ => {
__nm_trap();
}
}
}
r_205 = r_204;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_205;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
v_206 = __f0;
{ let __nm_s = t_15.f_7.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_213 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k3dae9fa4();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_207 = __f0.clone();
t_208 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_5.clone(), t_15.f_0.clone(), v_207);
{ let __nm_s = t_208;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_209 = __f0;
t_210 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_209)) };
r_212 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_210)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_211 = __f0;
r_212 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C1(v_211)) };
}
_ => {
__nm_trap();
}
}
}
r_213 = r_212;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_213;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
v_214 = __f0;
{ let __nm_s = t_15.f_9.clone();
match &*__nm_s.v {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_221 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k30609140();
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_215 = __f0.clone();
t_216 = k_strata_kernel_rewrite_Sub_names_354c63c7_u(x_5.clone(), t_15.f_0.clone(), v_215);
{ let __nm_s = t_216;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
v_217 = __f0;
t_218 = Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C1(v_217)) };
r_220 = Tstrata_types_Result_b0cdcc13 { v: Arc::new(__nm_Tstrata_types_Result_b0cdcc13::C0(t_218)) };
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
v_219 = __f0;
r_220 = Tstrata_types_Result_b0cdcc13 { v: Arc::new(__nm_Tstrata_types_Result_b0cdcc13::C1(v_219)) };
}
_ => {
__nm_trap();
}
}
}
r_221 = r_220;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_221;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b0cdcc13::C0(__f0) => {
v_222 = __f0;
{ let __nm_s = t_15.f_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e79a6ca2::C0 => {
r_250 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k2f71c355();
}
__nm_Tstd_Option_e79a6ca2::C1(__f0) => {
v_223 = __f0.clone();
t_224 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_5.clone(), t_15.f_0.clone(), v_223.f_0);
{ let __nm_s = t_224;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_225 = __f0;
{ let __nm_s = v_223.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_232 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k3dae9fa4();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_226 = __f0;
t_227 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_5.clone(), t_15.f_0.clone(), v_226);
{ let __nm_s = t_227;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_228 = __f0;
t_229 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_228)) };
r_231 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_229)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_230 = __f0;
r_231 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C1(v_230)) };
}
_ => {
__nm_trap();
}
}
}
r_232 = r_231;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_232;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
v_233 = __f0;
{ let __nm_s = v_223.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_240 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k3dae9fa4();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_234 = __f0;
t_235 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_5.clone(), t_15.f_0.clone(), v_234);
{ let __nm_s = t_235;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_236 = __f0;
t_237 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_236)) };
r_239 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_237)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_238 = __f0;
r_239 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C1(v_238)) };
}
_ => {
__nm_trap();
}
}
}
r_240 = r_239;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_240;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
v_241 = __f0;
t_242 = Tstrata_types_PublicationDef { f_0: v_225, f_1: v_223.f_1, f_2: v_223.f_2, f_3: v_223.f_3, f_4: v_223.f_4, f_5: v_223.f_5, f_6: v_233, f_7: v_223.f_7, f_8: v_241 };
t_243 = Tstd_Option_e79a6ca2 { v: Arc::new(__nm_Tstd_Option_e79a6ca2::C1(t_242)) };
r_245 = Tstrata_types_Result_af4f4cf7 { v: Arc::new(__nm_Tstrata_types_Result_af4f4cf7::C0(t_243)) };
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
v_244 = __f0;
r_245 = Tstrata_types_Result_af4f4cf7 { v: Arc::new(__nm_Tstrata_types_Result_af4f4cf7::C1(v_244)) };
}
_ => {
__nm_trap();
}
}
}
r_247 = r_245;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
v_246 = __f0;
r_247 = Tstrata_types_Result_af4f4cf7 { v: Arc::new(__nm_Tstrata_types_Result_af4f4cf7::C1(v_246)) };
}
_ => {
__nm_trap();
}
}
}
r_249 = r_247;
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_248 = __f0;
r_249 = Tstrata_types_Result_af4f4cf7 { v: Arc::new(__nm_Tstrata_types_Result_af4f4cf7::C1(v_248)) };
}
_ => {
__nm_trap();
}
}
}
r_250 = r_249;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_250;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af4f4cf7::C0(__f0) => {
v_251 = __f0;
{ let __nm_s = t_15.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_477ee66a::C0 => {
r_264 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_kf3f09928();
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_252 = __f0.clone();
{ let __nm_s = v_252.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_RetentionStart::C0 => {
t_253 = Tstd_Option_477ee66a { v: Arc::new(__nm_Tstd_Option_477ee66a::C1(v_252)) };
r_263 = Tstrata_types_Result_a483b3ec { v: Arc::new(__nm_Tstrata_types_Result_a483b3ec::C0(t_253)) };
}
__nm_Tstrata_types_RetentionStart::C1 => {
t_254 = Tstd_Option_477ee66a { v: Arc::new(__nm_Tstd_Option_477ee66a::C1(v_252)) };
r_263 = Tstrata_types_Result_a483b3ec { v: Arc::new(__nm_Tstrata_types_Result_a483b3ec::C0(t_254)) };
}
__nm_Tstrata_types_RetentionStart::C2(__f0) => {
v_255 = __f0.clone();
t_256 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_5.clone(), t_15.f_0.clone(), v_255);
{ let __nm_s = t_256;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_257 = __f0;
t_258 = Tstrata_types_RetentionStart { v: Arc::new(__nm_Tstrata_types_RetentionStart::C2(v_257)) };
t_259 = Tstrata_types_RetentionRule { f_0: v_252.f_0, f_1: t_258 };
t_260 = Tstd_Option_477ee66a { v: Arc::new(__nm_Tstd_Option_477ee66a::C1(t_259)) };
r_262 = Tstrata_types_Result_a483b3ec { v: Arc::new(__nm_Tstrata_types_Result_a483b3ec::C0(t_260)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_261 = __f0;
r_262 = Tstrata_types_Result_a483b3ec { v: Arc::new(__nm_Tstrata_types_Result_a483b3ec::C1(v_261)) };
}
_ => {
__nm_trap();
}
}
}
r_263 = r_262;
}
_ => {
__nm_trap();
}
}
}
r_264 = r_263;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_264;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a483b3ec::C0(__f0) => {
v_265 = __f0;
t_266 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_267 = k_std_Option_eq_b3ca4b85_u(t_266, v_206.clone(), t_15.f_6);
t_268 = ((t_267) ^ (1u8));
t_269 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_270 = k_std_Option_eq_b3ca4b85_u(t_269, v_214.clone(), t_15.f_7);
t_271 = ((t_270) ^ (1u8));
t_272 = ((t_268) | (t_271));
t_273 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_274 = k_std_eq_array_2a1b7027(t_273);
t_275 = k_std_Option_eq_58e64cba_u(t_274, v_222.clone(), t_15.f_9);
t_276 = ((t_275) ^ (1u8));
t_277 = ((t_272) | (t_276));
t_278 = { (Arc::new(move |_a0: Tstrata_types_PublicationDef| -> Arc<dyn Fn(Tstrata_types_PublicationDef) -> u8> { k_strata_types_PublicationDef_eq_026cc2e1(_a0) }) as Arc<dyn Fn(Tstrata_types_PublicationDef) -> Arc<dyn Fn(Tstrata_types_PublicationDef) -> u8>>) };
t_279 = k_std_Option_eq_ee7e3575_u(t_278, v_251.clone(), t_15.f_5);
t_280 = ((t_279) ^ (1u8));
t_281 = ((t_277) | (t_280));
t_282 = { (Arc::new(move |_a0: Tstrata_types_RetentionRule| -> Arc<dyn Fn(Tstrata_types_RetentionRule) -> u8> { k_strata_types_RetentionRule_eq_1598f730(_a0) }) as Arc<dyn Fn(Tstrata_types_RetentionRule) -> Arc<dyn Fn(Tstrata_types_RetentionRule) -> u8>>) };
t_283 = k_std_Option_eq_fdf739c5_u(t_282, v_265.clone(), t_15.f_4);
t_284 = ((t_283) ^ (1u8));
t_285 = ((t_281) | (t_284));
if (t_285) != 0 {
x_286 = v_198.f_0.f_1.clone();
t_287 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_288 = k_std_map_get_72d7be2b_u(t_287, x_286.clone(), t_15.f_0.clone());
{ let __nm_s = t_288;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_292 = x_286;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_289 = __f0;
t_290 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_291 = Tstrata_types_ObjectTypeDef { f_0: v_289.f_0, f_1: v_289.f_1, f_2: v_289.f_2, f_3: v_289.f_3, f_4: v_265, f_5: v_251, f_6: v_206, f_7: v_214, f_8: v_289.f_8, f_9: v_222, f_10: v_289.f_10 };
r_292 = k_std_map_insert_45005843_u(t_290, x_286, t_15.f_0.clone(), t_291);
}
_ => {
__nm_trap();
}
}
}
t_293 = Tstrata_types_TenantSchema { f_1: r_292, ..v_198.f_0 };
t_294 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_295 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C11(t_15.f_0)) };
t_296 = k_std_set_insert_a9d5ad60_u(t_294, v_198.f_1, t_295);
t_297 = Tstd_Tuple2_4e5103a2 { f_0: t_293, f_1: t_296 };
r_299 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_297)) };
} else {
t_298 = Tstd_Tuple2_4e5103a2 { f_0: v_198.f_0, f_1: v_198.f_1 };
r_299 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_298)) };
}
r_306 = r_299;
}
__nm_Tstrata_types_Result_a483b3ec::C1(__f0) => {
v_300 = __f0;
t_301 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C11(t_15.f_0)) };
t_302 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_301);
t_303 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k4d43d329();
t_304 = __nm_cat(t_302, &*{t_303});
t_305 = __nm_cat(t_304, &*{v_300});
r_306 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_305)) };
}
_ => {
__nm_trap();
}
}
}
r_313 = r_306;
}
__nm_Tstrata_types_Result_af4f4cf7::C1(__f0) => {
v_307 = __f0;
t_308 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C11(t_15.f_0)) };
t_309 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_308);
t_310 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k4d43d329();
t_311 = __nm_cat(t_309, &*{t_310});
t_312 = __nm_cat(t_311, &*{v_307});
r_313 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_312)) };
}
_ => {
__nm_trap();
}
}
}
r_320 = r_313;
}
__nm_Tstrata_types_Result_b0cdcc13::C1(__f0) => {
v_314 = __f0;
t_315 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C11(t_15.f_0)) };
t_316 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_315);
t_317 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k4d43d329();
t_318 = __nm_cat(t_316, &*{t_317});
t_319 = __nm_cat(t_318, &*{v_314});
r_320 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_319)) };
}
_ => {
__nm_trap();
}
}
}
r_327 = r_320;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
v_321 = __f0;
t_322 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C11(t_15.f_0)) };
t_323 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_322);
t_324 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k4d43d329();
t_325 = __nm_cat(t_323, &*{t_324});
t_326 = __nm_cat(t_325, &*{v_321});
r_327 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_326)) };
}
_ => {
__nm_trap();
}
}
}
r_334 = r_327;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
v_328 = __f0;
t_329 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C11(t_15.f_0)) };
t_330 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_329);
t_331 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k4d43d329();
t_332 = __nm_cat(t_330, &*{t_331});
t_333 = __nm_cat(t_332, &*{v_328});
r_334 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_333)) };
}
_ => {
__nm_trap();
}
}
}
r_336 = r_334;
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_335 = __f0;
r_336 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(v_335)) };
}
_ => {
__nm_trap();
}
}
}
t_14 = r_336;
t_16 = (t_16).wrapping_add(1u64);
}
t_337 = t_14;
t_339 = 0u64;
t_340 = (t_9.len() as u64);
'l_L_341: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_339) >= (t_340)) as u8)) != 0 {
break 'l_L_341;
} else {
}
t_338 = t_9[__nm_ix(t_339)].clone();
{ let __nm_s = t_337;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_342 = __f0;
{ let __nm_s = t_338.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_343 = __f0;
t_344 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_343)) };
t_345 = k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u(x_5.clone(), t_344, t_338.f_4.clone());
{ let __nm_s = t_345;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
v_346 = __f0;
t_347 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
t_348 = k_std_Option_eq_bcc6a724_u(t_347, v_346.clone(), t_338.f_4);
t_349 = ((t_348) ^ (1u8));
if (t_349) != 0 {
x_350 = v_342.f_0.f_6.clone();
t_351 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { k_strata_types_PolicyId_cmp_5090e73e(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>) };
t_352 = k_std_map_get_6d22c7d4_u(t_351, x_350.clone(), t_338.f_0.clone());
{ let __nm_s = t_352;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_827ff9e5::C0 => {
r_356 = x_350;
}
__nm_Tstd_Option_827ff9e5::C1(__f0) => {
v_353 = __f0;
t_354 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { k_strata_types_PolicyId_cmp_5090e73e(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>) };
t_355 = Tstrata_types_PolicyDef { f_0: v_353.f_0, f_1: v_353.f_1, f_2: v_353.f_2, f_3: v_353.f_3, f_4: v_346 };
r_356 = k_std_map_insert_aa836071_u(t_354, x_350, t_338.f_0.clone(), t_355);
}
_ => {
__nm_trap();
}
}
}
t_357 = Tstrata_types_TenantSchema { f_6: r_356, ..v_342.f_0 };
t_358 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_359 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C1(t_338.f_0)) };
t_360 = k_std_set_insert_a9d5ad60_u(t_358, v_342.f_1, t_359);
t_361 = Tstd_Tuple2_4e5103a2 { f_0: t_357, f_1: t_360 };
r_363 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_361)) };
} else {
t_362 = Tstd_Tuple2_4e5103a2 { f_0: v_342.f_0, f_1: v_342.f_1 };
r_363 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_362)) };
}
r_370 = r_363;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
v_364 = __f0;
t_365 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C1(t_338.f_0)) };
t_366 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_365);
t_367 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k4d43d329();
t_368 = __nm_cat(t_366, &*{t_367});
t_369 = __nm_cat(t_368, &*{v_364});
r_370 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_369)) };
}
_ => {
__nm_trap();
}
}
}
r_372 = r_370;
}
__nm_Tstrata_types_Resource::C1 => {
r_372 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(v_342)) };
}
__nm_Tstrata_types_Resource::C2 => {
r_372 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(v_342)) };
}
__nm_Tstrata_types_Resource::C3 => {
r_372 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(v_342)) };
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_371 = __f0;
r_372 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(v_342)) };
}
_ => {
__nm_trap();
}
}
}
r_374 = r_372;
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_373 = __f0;
r_374 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(v_373)) };
}
_ => {
__nm_trap();
}
}
}
t_337 = r_374;
t_339 = (t_339).wrapping_add(1u64);
}
t_375 = t_337;
t_377 = 0u64;
t_378 = (t_8.len() as u64);
'l_L_379: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_377) >= (t_378)) as u8)) != 0 {
break 'l_L_379;
} else {
}
t_376 = t_8[__nm_ix(t_377)].clone();
{ let __nm_s = t_375;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_380 = __f0;
t_381 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_5.clone(), t_376.f_1.clone(), t_376.f_2.clone());
{ let __nm_s = t_381;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_382 = __f0;
t_383 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k6138f8f7();
t_384 = t_383;
t_386 = 0u64;
t_387 = (t_376.f_4.len() as u64);
'l_L_388: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_386) >= (t_387)) as u8)) != 0 {
break 'l_L_388;
} else {
}
t_385 = t_376.f_4[__nm_ix(t_386)].clone();
{ let __nm_s = t_384;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_68a988c6::C0(__f0) => {
v_389 = __f0;
t_390 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_376.f_1.clone())) };
t_391 = k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u(x_5.clone(), t_390, t_385.f_3);
{ let __nm_s = t_391;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
v_392 = __f0;
t_393 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_376.f_1.clone())) };
t_394 = k_strata_kernel_rewrite_Sub_keys_e509b134_u(x_5.clone(), t_376.f_1.clone(), t_393, t_385.f_4);
{ let __nm_s = t_394;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_335fe3b6::C0(__f0) => {
v_395 = __f0;
t_396 = Tstrata_types_WorkflowTransition { f_0: t_385.f_0, f_1: t_385.f_1, f_2: t_385.f_2, f_3: v_392, f_4: v_395 };
t_397 = { let mut __t = v_389; let __v = t_396; __nm_push("strata.kernel.rewrite.rewrite_schema", &mut __t, __v); __t };
r_399 = Tstrata_types_Result_68a988c6 { v: Arc::new(__nm_Tstrata_types_Result_68a988c6::C0(t_397)) };
}
__nm_Tstrata_types_Result_335fe3b6::C1(__f0) => {
v_398 = __f0;
r_399 = Tstrata_types_Result_68a988c6 { v: Arc::new(__nm_Tstrata_types_Result_68a988c6::C1(v_398)) };
}
_ => {
__nm_trap();
}
}
}
r_401 = r_399;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
v_400 = __f0;
r_401 = Tstrata_types_Result_68a988c6 { v: Arc::new(__nm_Tstrata_types_Result_68a988c6::C1(v_400)) };
}
_ => {
__nm_trap();
}
}
}
r_403 = r_401;
}
__nm_Tstrata_types_Result_68a988c6::C1(__f0) => {
v_402 = __f0;
r_403 = Tstrata_types_Result_68a988c6 { v: Arc::new(__nm_Tstrata_types_Result_68a988c6::C1(v_402)) };
}
_ => {
__nm_trap();
}
}
}
t_384 = r_403;
t_386 = (t_386).wrapping_add(1u64);
}
{ let __nm_s = t_384;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_68a988c6::C0(__f0) => {
v_404 = __f0;
x_405 = Tstrata_types_WorkflowDef { f_0: t_376.f_0.clone(), f_1: t_376.f_1.clone(), f_2: v_382, f_3: t_376.f_3.clone(), f_4: v_404 };
t_406 = k_strata_types_WorkflowDef_eq_55e65b68_u(x_405.clone(), t_376.clone());
t_407 = ((t_406) ^ (1u8));
if (t_407) != 0 {
t_408 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_409 = v_380.f_0.f_7.clone();
t_410 = k_std_map_insert_55485417_u(t_408, t_409, t_376.f_0.clone(), x_405);
t_411 = Tstrata_types_TenantSchema { f_7: t_410, ..v_380.f_0 };
t_412 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_413 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C2(t_376.f_0)) };
t_414 = k_std_set_insert_a9d5ad60_u(t_412, v_380.f_1, t_413);
t_415 = Tstd_Tuple2_4e5103a2 { f_0: t_411, f_1: t_414 };
r_417 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_415)) };
} else {
t_416 = Tstd_Tuple2_4e5103a2 { f_0: v_380.f_0, f_1: v_380.f_1 };
r_417 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_416)) };
}
r_424 = r_417;
}
__nm_Tstrata_types_Result_68a988c6::C1(__f0) => {
v_418 = __f0;
t_419 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C2(t_376.f_0)) };
t_420 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_419);
t_421 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k4d43d329();
t_422 = __nm_cat(t_420, &*{t_421});
t_423 = __nm_cat(t_422, &*{v_418});
r_424 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_423)) };
}
_ => {
__nm_trap();
}
}
}
r_431 = r_424;
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_425 = __f0;
t_426 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C2(t_376.f_0)) };
t_427 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_426);
t_428 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k4d43d329();
t_429 = __nm_cat(t_427, &*{t_428});
t_430 = __nm_cat(t_429, &*{v_425});
r_431 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_430)) };
}
_ => {
__nm_trap();
}
}
}
r_433 = r_431;
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_432 = __f0;
r_433 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(v_432)) };
}
_ => {
__nm_trap();
}
}
}
t_375 = r_433;
t_377 = (t_377).wrapping_add(1u64);
}
t_434 = t_375;
t_436 = 0u64;
t_437 = (t_7.len() as u64);
'l_L_438: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_436) >= (t_437)) as u8)) != 0 {
break 'l_L_438;
} else {
}
t_435 = t_7[__nm_ix(t_436)].clone();
{ let __nm_s = t_434;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_439 = __f0;
t_440 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_435.f_1.clone())) };
t_441 = k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u(x_5.clone(), t_440, t_435.f_2.clone());
{ let __nm_s = t_441;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
v_442 = __f0;
t_443 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k3657b8c9();
t_444 = t_443;
t_446 = 0u64;
t_447 = (t_435.f_4.len() as u64);
'l_L_448: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_446) >= (t_447)) as u8)) != 0 {
break 'l_L_448;
} else {
}
t_445 = t_435.f_4[__nm_ix(t_446)].clone();
{ let __nm_s = t_444;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0debdeea::C0(__f0) => {
v_449 = __f0;
t_450 = k_strata_kernel_rewrite_Sub_text_a353f413_u(x_5.clone(), t_435.f_1.clone(), t_445.f_0);
{ let __nm_s = t_450;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_451 = __f0;
t_452 = Tstrata_types_OrderKey { f_0: v_451, f_1: t_445.f_1 };
t_453 = { let mut __t = v_449; let __v = t_452; __nm_push("strata.kernel.rewrite.rewrite_schema", &mut __t, __v); __t };
r_455 = Tstrata_types_Result_0debdeea { v: Arc::new(__nm_Tstrata_types_Result_0debdeea::C0(t_453)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_454 = __f0;
r_455 = Tstrata_types_Result_0debdeea { v: Arc::new(__nm_Tstrata_types_Result_0debdeea::C1(v_454)) };
}
_ => {
__nm_trap();
}
}
}
r_457 = r_455;
}
__nm_Tstrata_types_Result_0debdeea::C1(__f0) => {
v_456 = __f0;
r_457 = Tstrata_types_Result_0debdeea { v: Arc::new(__nm_Tstrata_types_Result_0debdeea::C1(v_456)) };
}
_ => {
__nm_trap();
}
}
}
t_444 = r_457;
t_446 = (t_446).wrapping_add(1u64);
}
{ let __nm_s = t_444;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0debdeea::C0(__f0) => {
v_458 = __f0;
{ let __nm_s = t_435.f_6.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b7a94a80::C0 => {
r_505 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k78fc6665();
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
v_459 = __f0.clone();
t_460 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_ka5cafa26();
t_461 = t_460;
t_463 = 0u64;
t_464 = (v_459.len() as u64);
'l_L_465: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_463) >= (t_464)) as u8)) != 0 {
break 'l_L_465;
} else {
}
t_462 = v_459[__nm_ix(t_463)].clone();
{ let __nm_s = t_461;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5a91c367::C0(__f0) => {
v_466 = __f0;
{ let __nm_s = t_462.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_473 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k3dae9fa4();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_467 = __f0;
t_468 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_5.clone(), t_435.f_1.clone(), v_467);
{ let __nm_s = t_468;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_469 = __f0;
t_470 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_469)) };
r_472 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_470)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_471 = __f0;
r_472 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C1(v_471)) };
}
_ => {
__nm_trap();
}
}
}
r_473 = r_472;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_473;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
v_474 = __f0;
{ let __nm_s = t_462.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_481 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k3dae9fa4();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_475 = __f0;
t_476 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_5.clone(), t_435.f_1.clone(), v_475);
{ let __nm_s = t_476;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_477 = __f0;
t_478 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_477)) };
r_480 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_478)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_479 = __f0;
r_480 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C1(v_479)) };
}
_ => {
__nm_trap();
}
}
}
r_481 = r_480;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_481;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
v_482 = __f0;
{ let __nm_s = t_462.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_489 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k3dae9fa4();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_483 = __f0;
t_484 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_5.clone(), t_435.f_1.clone(), v_483);
{ let __nm_s = t_484;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
v_485 = __f0;
t_486 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_485)) };
r_488 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_486)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
v_487 = __f0;
r_488 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C1(v_487)) };
}
_ => {
__nm_trap();
}
}
}
r_489 = r_488;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_489;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
v_490 = __f0;
t_491 = Tstrata_types_AggregateDef { f_0: t_462.f_0, f_1: t_462.f_1, f_2: v_474, f_3: v_482, f_4: v_490, f_5: t_462.f_5, f_6: t_462.f_6, f_7: t_462.f_7, f_8: t_462.f_8, f_9: t_462.f_9 };
t_492 = { let mut __t = v_466; let __v = t_491; __nm_push("strata.kernel.rewrite.rewrite_schema", &mut __t, __v); __t };
r_494 = Tstrata_types_Result_5a91c367 { v: Arc::new(__nm_Tstrata_types_Result_5a91c367::C0(t_492)) };
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
v_493 = __f0;
r_494 = Tstrata_types_Result_5a91c367 { v: Arc::new(__nm_Tstrata_types_Result_5a91c367::C1(v_493)) };
}
_ => {
__nm_trap();
}
}
}
r_496 = r_494;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
v_495 = __f0;
r_496 = Tstrata_types_Result_5a91c367 { v: Arc::new(__nm_Tstrata_types_Result_5a91c367::C1(v_495)) };
}
_ => {
__nm_trap();
}
}
}
r_498 = r_496;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
v_497 = __f0;
r_498 = Tstrata_types_Result_5a91c367 { v: Arc::new(__nm_Tstrata_types_Result_5a91c367::C1(v_497)) };
}
_ => {
__nm_trap();
}
}
}
r_500 = r_498;
}
__nm_Tstrata_types_Result_5a91c367::C1(__f0) => {
v_499 = __f0;
r_500 = Tstrata_types_Result_5a91c367 { v: Arc::new(__nm_Tstrata_types_Result_5a91c367::C1(v_499)) };
}
_ => {
__nm_trap();
}
}
}
t_461 = r_500;
t_463 = (t_463).wrapping_add(1u64);
}
{ let __nm_s = t_461;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5a91c367::C0(__f0) => {
v_501 = __f0;
t_502 = Tstd_Option_b7a94a80 { v: Arc::new(__nm_Tstd_Option_b7a94a80::C1(v_501)) };
r_504 = Tstrata_types_Result_358e0e88 { v: Arc::new(__nm_Tstrata_types_Result_358e0e88::C0(t_502)) };
}
__nm_Tstrata_types_Result_5a91c367::C1(__f0) => {
v_503 = __f0;
r_504 = Tstrata_types_Result_358e0e88 { v: Arc::new(__nm_Tstrata_types_Result_358e0e88::C1(v_503)) };
}
_ => {
__nm_trap();
}
}
}
r_505 = r_504;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_505;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_358e0e88::C0(__f0) => {
v_506 = __f0;
{ let __nm_s = t_435.f_7.clone();
match &*__nm_s.v {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_513 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k30609140();
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_507 = __f0.clone();
t_508 = k_strata_kernel_rewrite_Sub_names_354c63c7_u(x_5.clone(), t_435.f_1.clone(), v_507);
{ let __nm_s = t_508;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
v_509 = __f0;
t_510 = Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C1(v_509)) };
r_512 = Tstrata_types_Result_b0cdcc13 { v: Arc::new(__nm_Tstrata_types_Result_b0cdcc13::C0(t_510)) };
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
v_511 = __f0;
r_512 = Tstrata_types_Result_b0cdcc13 { v: Arc::new(__nm_Tstrata_types_Result_b0cdcc13::C1(v_511)) };
}
_ => {
__nm_trap();
}
}
}
r_513 = r_512;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_513;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b0cdcc13::C0(__f0) => {
v_514 = __f0;
x_515 = Tstrata_types_QueryDef { f_0: t_435.f_0.clone(), f_1: t_435.f_1.clone(), f_2: v_442, f_3: t_435.f_3.clone(), f_4: v_458, f_5: t_435.f_5.clone(), f_6: v_506, f_7: v_514, f_8: t_435.f_8.clone() };
t_516 = k_strata_types_QueryDef_eq_7e1e37d1_u(x_515.clone(), t_435.clone());
t_517 = ((t_516) ^ (1u8));
if (t_517) != 0 {
t_518 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_519 = v_439.f_0.f_8.clone();
t_520 = k_std_map_insert_484331b6_u(t_518, t_519, t_435.f_0.clone(), x_515);
t_521 = Tstrata_types_TenantSchema { f_8: t_520, ..v_439.f_0 };
t_522 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_523 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(t_435.f_0)) };
t_524 = k_std_set_insert_a9d5ad60_u(t_522, v_439.f_1, t_523);
t_525 = Tstd_Tuple2_4e5103a2 { f_0: t_521, f_1: t_524 };
r_527 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_525)) };
} else {
t_526 = Tstd_Tuple2_4e5103a2 { f_0: v_439.f_0, f_1: v_439.f_1 };
r_527 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_526)) };
}
r_534 = r_527;
}
__nm_Tstrata_types_Result_b0cdcc13::C1(__f0) => {
v_528 = __f0;
t_529 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(t_435.f_0)) };
t_530 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_529);
t_531 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k4d43d329();
t_532 = __nm_cat(t_530, &*{t_531});
t_533 = __nm_cat(t_532, &*{v_528});
r_534 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_533)) };
}
_ => {
__nm_trap();
}
}
}
r_541 = r_534;
}
__nm_Tstrata_types_Result_358e0e88::C1(__f0) => {
v_535 = __f0;
t_536 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(t_435.f_0)) };
t_537 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_536);
t_538 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k4d43d329();
t_539 = __nm_cat(t_537, &*{t_538});
t_540 = __nm_cat(t_539, &*{v_535});
r_541 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_540)) };
}
_ => {
__nm_trap();
}
}
}
r_548 = r_541;
}
__nm_Tstrata_types_Result_0debdeea::C1(__f0) => {
v_542 = __f0;
t_543 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(t_435.f_0)) };
t_544 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_543);
t_545 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k4d43d329();
t_546 = __nm_cat(t_544, &*{t_545});
t_547 = __nm_cat(t_546, &*{v_542});
r_548 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_547)) };
}
_ => {
__nm_trap();
}
}
}
r_555 = r_548;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
v_549 = __f0;
t_550 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(t_435.f_0)) };
t_551 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_550);
t_552 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k4d43d329();
t_553 = __nm_cat(t_551, &*{t_552});
t_554 = __nm_cat(t_553, &*{v_549});
r_555 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_554)) };
}
_ => {
__nm_trap();
}
}
}
r_557 = r_555;
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_556 = __f0;
r_557 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(v_556)) };
}
_ => {
__nm_trap();
}
}
}
t_434 = r_557;
t_436 = (t_436).wrapping_add(1u64);
}
t_558 = t_434;
t_560 = 0u64;
t_561 = (t_6.len() as u64);
'l_L_562: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_560) >= (t_561)) as u8)) != 0 {
break 'l_L_562;
} else {
}
t_559 = t_6[__nm_ix(t_560)].clone();
{ let __nm_s = t_558;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_563 = __f0;
t_564 = k_std_map_entries_c42aab45(t_559.f_3.clone());
t_565 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k81937e58();
t_566 = t_565;
t_568 = 0u64;
t_569 = (t_564.len() as u64);
'l_L_570: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_568) >= (t_569)) as u8)) != 0 {
break 'l_L_570;
} else {
}
t_567 = t_564[__nm_ix(t_568)].clone();
{ let __nm_s = t_566;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9fde56c7::C0(__f0) => {
v_571 = __f0;
t_572 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_573 = t_567.f_1.f_0.clone();
t_574 = k_std_map_get_44a7418e_u(t_572, a1.f_8.clone(), t_573);
{ let __nm_s = t_574;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_593 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C0(t_567.f_1)) };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_575 = __f0;
t_576 = t_567.f_1.f_2.clone();
t_577 = k_strata_kernel_rewrite_Sub_names_354c63c7_u(x_5.clone(), v_575.f_1.clone(), t_576);
{ let __nm_s = t_577;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
v_578 = __f0;
t_579 = t_567.f_1.f_3.clone();
t_580 = k_strata_kernel_rewrite_Sub_names_354c63c7_u(x_5.clone(), v_575.f_1, t_579);
{ let __nm_s = t_580;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
v_581 = __f0;
t_582 = t_567.f_1.f_0.clone();
t_583 = t_567.f_1.f_1.clone();
t_584 = t_567.f_1.f_4.clone();
t_585 = t_567.f_1.f_5.clone();
t_586 = t_567.f_1.f_6.clone();
t_587 = t_567.f_1.f_7;
t_588 = Tstrata_types_ViewSection { f_0: t_582, f_1: t_583, f_2: v_578, f_3: v_581, f_4: t_584, f_5: t_585, f_6: t_586, f_7: t_587 };
r_590 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C0(t_588)) };
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
v_589 = __f0;
r_590 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_589)) };
}
_ => {
__nm_trap();
}
}
}
r_592 = r_590;
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
v_591 = __f0;
r_592 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_591)) };
}
_ => {
__nm_trap();
}
}
}
r_593 = r_592;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_593;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ef75d7ff::C0(__f0) => {
v_594 = __f0;
t_595 = k_std_map_entries_1d1ceaac(v_594.f_1.clone());
t_596 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C0(v_594.f_1)) };
t_597 = t_596;
t_599 = 0u64;
t_600 = (t_595.len() as u64);
'l_L_601: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_599) >= (t_600)) as u8)) != 0 {
break 'l_L_601;
} else {
}
t_598 = t_595[__nm_ix(t_599)].clone();
{ let __nm_s = t_597;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ac914ddd::C0(__f0) => {
v_602 = __f0;
{ let __nm_s = t_598.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_603 = __f0;
r_626 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C0(v_602)) };
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_604 = __f0;
r_626 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C0(v_602)) };
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_605 = __f0;
r_626 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C0(v_602)) };
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_606 = __f0;
v_607 = __f1;
t_608 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_609 = k_std_map_get_ab55f9eb_u(t_608, t_559.f_3.clone(), v_606.clone());
{ let __nm_s = t_609;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_52fe7aae::C0 => {
r_615 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k82a14ab3();
}
__nm_Tstd_Option_52fe7aae::C1(__f0) => {
v_610 = __f0;
t_611 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_612 = k_std_map_get_44a7418e_u(t_611, a1.f_8.clone(), v_610.f_0);
{ let __nm_s = t_612;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_614 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k82a14ab3();
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_613 = __f0;
r_614 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_613.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_615 = r_614;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_615;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_624 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C0(v_602)) };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_616 = __f0;
t_617 = k_strata_kernel_rewrite_Sub_text_a353f413_u(x_5.clone(), v_616, v_607);
{ let __nm_s = t_617;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_618 = __f0;
t_619 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_620 = Tstrata_types_ArgSource { v: Arc::new(__nm_Tstrata_types_ArgSource::C3(v_606, v_618)) };
t_621 = k_std_map_insert_7d730fc7_u(t_619, v_602, t_598.f_0, t_620);
r_623 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C0(t_621)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_622 = __f0;
r_623 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C1(v_622)) };
}
_ => {
__nm_trap();
}
}
}
r_624 = r_623;
}
_ => {
__nm_trap();
}
}
}
r_626 = r_624;
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_625 = __f0;
r_626 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C0(v_602)) };
}
__nm_Tstrata_types_ArgSource::C5 => {
r_626 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C0(v_602)) };
}
_ => {
__nm_trap();
}
}
}
r_628 = r_626;
}
__nm_Tstrata_types_Result_ac914ddd::C1(__f0) => {
v_627 = __f0;
r_628 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C1(v_627)) };
}
_ => {
__nm_trap();
}
}
}
t_597 = r_628;
t_599 = (t_599).wrapping_add(1u64);
}
{ let __nm_s = t_597;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ac914ddd::C0(__f0) => {
v_629 = __f0;
t_630 = Tstrata_types_ViewSection { f_0: v_594.f_0, f_1: v_629, f_2: v_594.f_2, f_3: v_594.f_3, f_4: v_594.f_4, f_5: v_594.f_5, f_6: v_594.f_6, f_7: v_594.f_7 };
r_632 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C0(t_630)) };
}
__nm_Tstrata_types_Result_ac914ddd::C1(__f0) => {
v_631 = __f0;
r_632 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_631)) };
}
_ => {
__nm_trap();
}
}
}
r_634 = r_632;
}
__nm_Tstrata_types_Result_ef75d7ff::C1(__f0) => {
v_633 = __f0;
r_634 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_633)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_634;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ef75d7ff::C0(__f0) => {
v_635 = __f0;
t_636 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_637 = k_std_map_insert_0e6b8331_u(t_636, v_571, t_567.f_0, v_635);
r_639 = Tstrata_types_Result_9fde56c7 { v: Arc::new(__nm_Tstrata_types_Result_9fde56c7::C0(t_637)) };
}
__nm_Tstrata_types_Result_ef75d7ff::C1(__f0) => {
v_638 = __f0;
r_639 = Tstrata_types_Result_9fde56c7 { v: Arc::new(__nm_Tstrata_types_Result_9fde56c7::C1(v_638)) };
}
_ => {
__nm_trap();
}
}
}
r_641 = r_639;
}
__nm_Tstrata_types_Result_9fde56c7::C1(__f0) => {
v_640 = __f0;
r_641 = Tstrata_types_Result_9fde56c7 { v: Arc::new(__nm_Tstrata_types_Result_9fde56c7::C1(v_640)) };
}
_ => {
__nm_trap();
}
}
}
t_566 = r_641;
t_568 = (t_568).wrapping_add(1u64);
}
{ let __nm_s = t_566;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9fde56c7::C0(__f0) => {
v_642 = __f0;
t_643 = Tstrata_types_ViewDef { f_0: t_559.f_0.clone(), f_1: t_559.f_1.clone(), f_2: t_559.f_2.clone(), f_3: v_642 };
r_645 = Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C0(t_643)) };
}
__nm_Tstrata_types_Result_9fde56c7::C1(__f0) => {
v_644 = __f0;
r_645 = Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C1(v_644)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_645;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cc5ebdc6::C0(__f0) => {
v_646 = __f0;
t_647 = k_strata_types_ViewDef_eq_a25380da_u(v_646.clone(), t_559.clone());
t_648 = ((t_647) ^ (1u8));
if (t_648) != 0 {
t_649 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_650 = v_563.f_0.f_9.clone();
t_651 = k_std_map_insert_7a2e7165_u(t_649, t_650, t_559.f_0.clone(), v_646);
t_652 = Tstrata_types_TenantSchema { f_9: t_651, ..v_563.f_0 };
t_653 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_654 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C5(t_559.f_0)) };
t_655 = k_std_set_insert_a9d5ad60_u(t_653, v_563.f_1, t_654);
t_656 = Tstd_Tuple2_4e5103a2 { f_0: t_652, f_1: t_655 };
r_658 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_656)) };
} else {
t_657 = Tstd_Tuple2_4e5103a2 { f_0: v_563.f_0, f_1: v_563.f_1 };
r_658 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_657)) };
}
r_665 = r_658;
}
__nm_Tstrata_types_Result_cc5ebdc6::C1(__f0) => {
v_659 = __f0;
t_660 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C5(t_559.f_0)) };
t_661 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_660);
t_662 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k4d43d329();
t_663 = __nm_cat(t_661, &*{t_662});
t_664 = __nm_cat(t_663, &*{v_659});
r_665 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_664)) };
}
_ => {
__nm_trap();
}
}
}
r_667 = r_665;
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_666 = __f0;
r_667 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(v_666)) };
}
_ => {
__nm_trap();
}
}
}
t_558 = r_667;
t_560 = (t_560).wrapping_add(1u64);
}
x_668 = t_558;
{ let __nm_s = a1.f_10.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_720 = x_668;
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
v_669 = __f0.clone();
t_670 = k_std_map_values_bef05adb(v_669);
t_671 = x_668;
t_673 = 0u64;
t_674 = (t_670.len() as u64);
'l_L_675: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_673) >= (t_674)) as u8)) != 0 {
break 'l_L_675;
} else {
}
t_672 = t_670[__nm_ix(t_673)].clone();
{ let __nm_s = t_671;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_676 = __f0;
{ let __nm_s = t_672.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TriggerEvent::C0(__f0) => {
v_677 = __f0;
r_688 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_677)) };
}
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
v_678 = __f0;
v_679 = __f1;
r_688 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_678)) };
}
__nm_Tstrata_types_TriggerEvent::C2(__f0) => {
v_680 = __f0;
r_688 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_680)) };
}
__nm_Tstrata_types_TriggerEvent::C3(__f0) => {
v_681 = __f0;
r_688 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k82a14ab3();
}
__nm_Tstrata_types_TriggerEvent::C4(__f0) => {
v_682 = __f0;
r_688 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k82a14ab3();
}
__nm_Tstrata_types_TriggerEvent::C5(__f0) => {
v_683 = __f0;
r_688 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k82a14ab3();
}
__nm_Tstrata_types_TriggerEvent::C6(__f0) => {
v_684 = __f0;
r_688 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k82a14ab3();
}
__nm_Tstrata_types_TriggerEvent::C7(__f0) => {
v_685 = __f0;
r_688 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k82a14ab3();
}
__nm_Tstrata_types_TriggerEvent::C8(__f0) => {
v_686 = __f0;
r_688 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k82a14ab3();
}
__nm_Tstrata_types_TriggerEvent::C9(__f0) => {
v_687 = __f0;
r_688 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k82a14ab3();
}
_ => {
__nm_trap();
}
}
}
t_689 = k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u(x_5.clone(), r_688, t_672.f_2.clone());
{ let __nm_s = t_689;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
v_690 = __f0;
t_691 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
t_692 = k_std_Option_eq_bcc6a724_u(t_691, v_690.clone(), t_672.f_2);
t_693 = ((t_692) ^ (1u8));
if (t_693) != 0 {
t_694 = v_676.f_0.f_10.clone();
{ let __nm_s = t_694;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_703 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_kaa813bdf();
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
v_695 = __f0;
x_696 = v_695;
t_697 = { (Arc::new(move |_a0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { k_strata_types_TriggerId_cmp_3c6b0246(_a0) }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>) };
t_698 = k_std_map_get_09e8d271_u(t_697, x_696.clone(), t_672.f_0.clone());
{ let __nm_s = t_698;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_39bada3f::C0 => {
r_702 = x_696;
}
__nm_Tstd_Option_39bada3f::C1(__f0) => {
v_699 = __f0;
t_700 = { (Arc::new(move |_a0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { k_strata_types_TriggerId_cmp_3c6b0246(_a0) }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>) };
t_701 = Tstrata_types_TriggerDef { f_0: v_699.f_0, f_1: v_699.f_1, f_2: v_690, f_3: v_699.f_3, f_4: v_699.f_4, f_5: v_699.f_5, f_6: v_699.f_6 };
r_702 = k_std_map_insert_c0c5a642_u(t_700, x_696, t_672.f_0.clone(), t_701);
}
_ => {
__nm_trap();
}
}
}
r_703 = Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C1(r_702)) };
}
_ => {
__nm_trap();
}
}
}
t_704 = Tstrata_types_TenantSchema { f_10: r_703, ..v_676.f_0 };
t_705 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_706 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C3(t_672.f_0)) };
t_707 = k_std_set_insert_a9d5ad60_u(t_705, v_676.f_1, t_706);
t_708 = Tstd_Tuple2_4e5103a2 { f_0: t_704, f_1: t_707 };
r_710 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_708)) };
} else {
t_709 = Tstd_Tuple2_4e5103a2 { f_0: v_676.f_0, f_1: v_676.f_1 };
r_710 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_709)) };
}
r_717 = r_710;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
v_711 = __f0;
t_712 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C3(t_672.f_0)) };
t_713 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_712);
t_714 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k4d43d329();
t_715 = __nm_cat(t_713, &*{t_714});
t_716 = __nm_cat(t_715, &*{v_711});
r_717 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_716)) };
}
_ => {
__nm_trap();
}
}
}
r_719 = r_717;
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_718 = __f0;
r_719 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(v_718)) };
}
_ => {
__nm_trap();
}
}
}
t_671 = r_719;
t_673 = (t_673).wrapping_add(1u64);
}
r_720 = t_671;
}
_ => {
__nm_trap();
}
}
}
x_721 = r_720;
{ let __nm_s = a1.f_11.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_881 = x_721;
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_722 = __f0.clone();
t_723 = k_std_map_values_e7ba4442(v_722);
t_724 = x_721;
t_726 = 0u64;
t_727 = (t_723.len() as u64);
'l_L_728: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_726) >= (t_727)) as u8)) != 0 {
break 'l_L_728;
} else {
}
t_725 = t_723[__nm_ix(t_726)].clone();
{ let __nm_s = t_724;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_729 = __f0;
t_730 = k_strata_kernel_rewrite_automation_base_1bd62740_u(a1.clone(), t_725.f_0.clone());
t_731 = k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u(x_5.clone(), t_730, t_725.f_3.clone());
{ let __nm_s = t_731;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
v_732 = __f0;
t_733 = k_std_map_entries_34121954(t_725.f_5.clone());
t_734 = Tstrata_types_Result_db3949fc { v: Arc::new(__nm_Tstrata_types_Result_db3949fc::C0(t_725.f_5.clone())) };
t_735 = t_734;
t_737 = 0u64;
t_738 = (t_733.len() as u64);
'l_L_739: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
if ((((t_737) >= (t_738)) as u8)) != 0 {
break 'l_L_739;
} else {
}
t_736 = t_733[__nm_ix(t_737)].clone();
{ let __nm_s = t_735;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_db3949fc::C0(__f0) => {
v_740 = __f0;
t_741 = t_736.f_1.f_0.clone();
{ let __nm_s = t_741;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_742 = __f0;
v_743 = __f1;
t_744 = k_strata_kernel_rewrite_automation_base_1bd62740_u(a1.clone(), t_725.f_0.clone());
t_745 = k_strata_kernel_rewrite_Sub_keys_e509b134_u(x_5.clone(), v_742.clone(), t_744, v_743);
{ let __nm_s = t_745;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_335fe3b6::C0(__f0) => {
v_746 = __f0;
t_747 = Tstrata_types_AutomationStep { v: Arc::new(__nm_Tstrata_types_AutomationStep::C0(v_742, v_746)) };
r_749 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_747)) };
}
__nm_Tstrata_types_Result_335fe3b6::C1(__f0) => {
v_748 = __f0;
r_749 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C1(v_748)) };
}
_ => {
__nm_trap();
}
}
}
r_836 = r_749;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_750 = __f0;
v_751 = __f1;
v_752 = __f2;
t_753 = k_strata_kernel_rewrite_automation_base_1bd62740_u(a1.clone(), t_725.f_0.clone());
t_754 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(x_5.clone(), t_753, v_751);
{ let __nm_s = t_754;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_755 = __f0;
t_756 = k_strata_kernel_rewrite_automation_base_1bd62740_u(a1.clone(), t_725.f_0.clone());
t_757 = k_strata_kernel_rewrite_Sub_keys_e509b134_u(x_5.clone(), v_750.clone(), t_756, v_752);
{ let __nm_s = t_757;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_335fe3b6::C0(__f0) => {
v_758 = __f0;
t_759 = Tstrata_types_AutomationStep { v: Arc::new(__nm_Tstrata_types_AutomationStep::C1(v_750, v_755, v_758)) };
r_761 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_759)) };
}
__nm_Tstrata_types_Result_335fe3b6::C1(__f0) => {
v_760 = __f0;
r_761 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C1(v_760)) };
}
_ => {
__nm_trap();
}
}
}
r_763 = r_761;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_762 = __f0;
r_763 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C1(v_762)) };
}
_ => {
__nm_trap();
}
}
}
r_836 = r_763;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_764 = __f0;
v_765 = __f1;
t_766 = k_strata_kernel_rewrite_automation_base_1bd62740_u(a1.clone(), t_725.f_0.clone());
t_767 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(x_5.clone(), t_766, v_765);
{ let __nm_s = t_767;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_768 = __f0;
t_769 = Tstrata_types_AutomationStep { v: Arc::new(__nm_Tstrata_types_AutomationStep::C2(v_764, v_768)) };
r_771 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_769)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_770 = __f0;
r_771 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C1(v_770)) };
}
_ => {
__nm_trap();
}
}
}
r_836 = r_771;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_772 = __f0;
v_773 = __f1;
v_774 = __f2;
v_775 = __f3;
t_776 = t_736.f_1.f_0.clone();
r_836 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_776)) };
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_777 = __f0;
v_778 = __f1;
v_779 = __f2;
v_780 = __f3;
v_781 = __f4;
t_782 = t_736.f_1.f_0.clone();
r_836 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_782)) };
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_783 = __f0;
v_784 = __f1;
v_785 = __f2;
v_786 = __f3;
t_787 = t_736.f_1.f_0.clone();
r_836 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_787)) };
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_788 = __f0;
v_789 = __f1;
v_790 = __f2;
v_791 = __f3;
v_792 = __f4;
v_793 = __f5;
v_794 = __f6;
t_795 = t_736.f_1.f_0.clone();
r_836 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_795)) };
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_796 = __f0;
v_797 = __f1;
t_798 = t_736.f_1.f_0.clone();
r_836 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_798)) };
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_799 = __f0;
t_800 = t_736.f_1.f_0.clone();
r_836 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_800)) };
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_801 = __f0;
t_802 = t_736.f_1.f_0.clone();
r_836 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_802)) };
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_803 = __f0;
v_804 = __f1;
v_805 = __f2;
v_806 = __f3;
v_807 = __f4;
{ let __nm_s = v_804;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
t_808 = t_736.f_1.f_0.clone();
r_822 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_808)) };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_809 = __f0;
t_810 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_809.clone())) };
t_811 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(x_5.clone(), t_810, v_803);
{ let __nm_s = t_811;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_812 = __f0;
t_813 = k_strata_kernel_rewrite_automation_base_1bd62740_u(a1.clone(), t_725.f_0.clone());
t_814 = k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u(x_5.clone(), t_813, v_805);
{ let __nm_s = t_814;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
v_815 = __f0;
t_816 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_809)) };
t_817 = Tstrata_types_AutomationStep { v: Arc::new(__nm_Tstrata_types_AutomationStep::C10(v_812, t_816, v_815, v_806, v_807)) };
r_819 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_817)) };
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
v_818 = __f0;
r_819 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C1(v_818)) };
}
_ => {
__nm_trap();
}
}
}
r_821 = r_819;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_820 = __f0;
r_821 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C1(v_820)) };
}
_ => {
__nm_trap();
}
}
}
r_822 = r_821;
}
_ => {
__nm_trap();
}
}
}
r_836 = r_822;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_823 = __f0;
v_824 = __f1;
v_825 = __f2;
t_826 = t_736.f_1.f_0.clone();
r_836 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_826)) };
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_827 = __f0;
v_828 = __f1;
v_829 = __f2;
v_830 = __f3;
t_831 = t_736.f_1.f_0.clone();
r_836 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_831)) };
}
__nm_Tstrata_types_AutomationStep::C13 => {
t_832 = t_736.f_1.f_0.clone();
r_836 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_832)) };
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_833 = __f0;
v_834 = __f1;
t_835 = t_736.f_1.f_0.clone();
r_836 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_835)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_836;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_11cfdfbe::C0(__f0) => {
v_837 = __f0;
t_838 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
t_839 = t_736.f_1.f_1.clone();
t_840 = t_736.f_1.f_2.clone();
t_841 = t_736.f_1.f_3.clone();
t_842 = t_736.f_1.f_4;
t_843 = Tstrata_types_AutomationStepDef { f_0: v_837, f_1: t_839, f_2: t_840, f_3: t_841, f_4: t_842 };
t_844 = k_std_map_insert_98859d7c_u(t_838, v_740, t_736.f_0, t_843);
r_846 = Tstrata_types_Result_db3949fc { v: Arc::new(__nm_Tstrata_types_Result_db3949fc::C0(t_844)) };
}
__nm_Tstrata_types_Result_11cfdfbe::C1(__f0) => {
v_845 = __f0;
r_846 = Tstrata_types_Result_db3949fc { v: Arc::new(__nm_Tstrata_types_Result_db3949fc::C1(v_845)) };
}
_ => {
__nm_trap();
}
}
}
r_848 = r_846;
}
__nm_Tstrata_types_Result_db3949fc::C1(__f0) => {
v_847 = __f0;
r_848 = Tstrata_types_Result_db3949fc { v: Arc::new(__nm_Tstrata_types_Result_db3949fc::C1(v_847)) };
}
_ => {
__nm_trap();
}
}
}
t_735 = r_848;
t_737 = (t_737).wrapping_add(1u64);
}
{ let __nm_s = t_735;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_db3949fc::C0(__f0) => {
v_849 = __f0;
x_850 = Tstrata_types_AutomationDef { f_0: t_725.f_0.clone(), f_1: t_725.f_1.clone(), f_2: t_725.f_2.clone(), f_3: v_732, f_4: t_725.f_4.clone(), f_5: v_849, f_6: t_725.f_6.clone(), f_7: t_725.f_7.clone(), f_8: t_725.f_8.clone(), f_9: t_725.f_9.clone() };
t_851 = k_strata_types_AutomationDef_eq_f187706c_u(x_850.clone(), t_725.clone());
t_852 = ((t_851) ^ (1u8));
if (t_852) != 0 {
t_853 = v_729.f_0.f_11.clone();
{ let __nm_s = t_853;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd1e9084::C0 => {
r_857 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k47410ab7();
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_854 = __f0;
t_855 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_856 = k_std_map_insert_7e1520b1_u(t_855, v_854, t_725.f_0.clone(), x_850);
r_857 = Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C1(t_856)) };
}
_ => {
__nm_trap();
}
}
}
t_858 = Tstrata_types_TenantSchema { f_11: r_857, ..v_729.f_0 };
t_859 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_860 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C4(t_725.f_0)) };
t_861 = k_std_set_insert_a9d5ad60_u(t_859, v_729.f_1, t_860);
t_862 = Tstd_Tuple2_4e5103a2 { f_0: t_858, f_1: t_861 };
r_864 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_862)) };
} else {
t_863 = Tstd_Tuple2_4e5103a2 { f_0: v_729.f_0, f_1: v_729.f_1 };
r_864 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_863)) };
}
r_871 = r_864;
}
__nm_Tstrata_types_Result_db3949fc::C1(__f0) => {
v_865 = __f0;
t_866 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C4(t_725.f_0)) };
t_867 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_866);
t_868 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k4d43d329();
t_869 = __nm_cat(t_867, &*{t_868});
t_870 = __nm_cat(t_869, &*{v_865});
r_871 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_870)) };
}
_ => {
__nm_trap();
}
}
}
r_878 = r_871;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
v_872 = __f0;
t_873 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C4(t_725.f_0)) };
t_874 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_873);
t_875 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k4d43d329();
t_876 = __nm_cat(t_874, &*{t_875});
t_877 = __nm_cat(t_876, &*{v_872});
r_878 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(t_877)) };
}
_ => {
__nm_trap();
}
}
}
r_880 = r_878;
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_879 = __f0;
r_880 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C1(v_879)) };
}
_ => {
__nm_trap();
}
}
}
t_724 = r_880;
t_726 = (t_726).wrapping_add(1u64);
}
r_881 = t_724;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_881;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
v_882 = __f0;
t_883 = k_strata_kernel_rewrite_in_dependency_orde_d28657f9_u(a1, v_882.f_1);
t_884 = Tstrata_types_Result_af8d8444 { v: Arc::new(__nm_Tstrata_types_Result_af8d8444::C0(t_883)) };
r_887 = Tstd_Tuple2_5af82ece { f_0: t_884, f_1: v_882.f_0 };
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
v_885 = __f0;
t_886 = Tstrata_types_Result_af8d8444 { v: Arc::new(__nm_Tstrata_types_Result_af8d8444::C1(v_885)) };
r_887 = Tstd_Tuple2_5af82ece { f_0: t_886, f_1: a1 };
}
_ => {
__nm_trap();
}
}
}
r_890 = r_887;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_888 = __f0;
t_889 = Tstrata_types_Result_af8d8444 { v: Arc::new(__nm_Tstrata_types_Result_af8d8444::C1(v_888)) };
r_890 = Tstd_Tuple2_5af82ece { f_0: t_889, f_1: a1 };
}
_ => {
__nm_trap();
}
}
}
r_891 = r_890;
}
return r_891;
}

pub fn k_strata_kernel_rules_Lookup_all_of_217610a1_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeId) -> Tstrata_types_Result_ead41353 {
let mut x_0: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut x_4: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_5: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_6: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_7: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_8: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
x_0 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(a1.clone())) };
t_1 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a0.f_1, x_0.clone());
if (t_1) != 0 {
t_2 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_3 = a0.f_0.f_7;
x_4 = k_std_map_get_c0f25c9a_u(t_2, t_3, a1);
{ let __nm_s = x_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_91f6afcc::C0 => {
r_6 = k_strata_kernel_rules_Lookup_all_of_217610a1_u_k4c4af66c();
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_5 = __f0;
r_6 = k_std_map_values_f3310c06(v_5);
}
_ => {
__nm_trap();
}
}
}
r_8 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(r_6)) };
} else {
t_7 = k_strata_kernel_rules_insufficient_f1fa08ec(x_0);
r_8 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_7)) };
}
return r_8;
}

fn k_strata_kernel_rules_Lookup_all_of_217610a1_u_k4c4af66c__nm_init() -> Arc<Vec<Tstrata_types_Record>> {
return Arc::new(Vec::<Tstrata_types_Record>::new());
}

pub fn k_strata_kernel_rules_Lookup_all_of_217610a1_u_k4c4af66c() -> Arc<Vec<Tstrata_types_Record>> { __nm_konst(1999632856026168784u64, "k_strata_kernel_rules_Lookup_all_of_217610a1_u_k4c4af66c", k_strata_kernel_rules_Lookup_all_of_217610a1_u_k4c4af66c__nm_init) }

pub fn k_strata_kernel_transition_apply_change_fec3a354_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SchemaChange) -> Tstd_Tuple2_19b4253f {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_4: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_5: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_6: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_7: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_8: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_9: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_10: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_11: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_12: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut r_14: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_15: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_16: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut x_17: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_21: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_22: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_23: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_24: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_25: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_26: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut x_27: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_28: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut x_29: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_30: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_31: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut v_37: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut r_43: Arc<String> = Arc::new(String::new());
let mut t_44: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_45: Arc<String> = Arc::new(String::new());
let mut t_46: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_47: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_48: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_49: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_50: Arc<String> = Arc::new(String::new());
let mut v_51: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_52: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_53: u8 = 0u8;
let mut t_54: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_55: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_56: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_57: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_58: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_59: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_60: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_61: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut x_62: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_63: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut x_64: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_65: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_66: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_76: Arc<String> = Arc::new(String::new());
let mut t_77: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_78: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_79: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_80: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_81: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_82: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_83: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_84: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_91: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_92: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut x_93: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_94: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_95: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_102: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_103: Arc<String> = Arc::new(String::new());
let mut t_104: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_105: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_106: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_107: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_108: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_109: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_110: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut x_111: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut x_112: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_113: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_121: Arc<String> = Arc::new(String::new());
let mut t_122: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_123: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_124: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_125: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_126: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_127: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_128: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_129: u8 = 0u8;
let mut t_130: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut x_131: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut x_132: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_133: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_134: Arc<String> = Arc::new(String::new());
let mut t_135: Arc<String> = Arc::new(String::new());
let mut t_136: Arc<String> = Arc::new(String::new());
let mut t_137: Arc<String> = Arc::new(String::new());
let mut t_138: Arc<String> = Arc::new(String::new());
let mut t_139: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_140: Arc<String> = Arc::new(String::new());
let mut t_141: Arc<String> = Arc::new(String::new());
let mut t_142: Arc<String> = Arc::new(String::new());
let mut t_143: Arc<String> = Arc::new(String::new());
let mut t_144: Arc<String> = Arc::new(String::new());
let mut t_145: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_146: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_147: Arc<String> = Arc::new(String::new());
let mut t_148: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_149: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_150: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_151: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_152: u8 = 0u8;
let mut t_153: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_154: u8 = 0u8;
let mut t_155: u8 = 0u8;
let mut t_156: Arc<String> = Arc::new(String::new());
let mut t_157: Arc<String> = Arc::new(String::new());
let mut t_158: Arc<String> = Arc::new(String::new());
let mut t_159: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_160: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut x_161: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_162: Arc<String> = Arc::new(String::new());
let mut t_163: Arc<String> = Arc::new(String::new());
let mut t_164: Arc<String> = Arc::new(String::new());
let mut t_165: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_166: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_167: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_168: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_169: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_170: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_171: u8 = 0u8;
let mut t_172: Arc<String> = Arc::new(String::new());
let mut t_173: Arc<String> = Arc::new(String::new());
let mut t_174: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_175: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_176: Arc<String> = Arc::new(String::new());
let mut t_177: Arc<String> = Arc::new(String::new());
let mut t_178: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_179: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_180: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_181: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>);
let mut x_182: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_183: Arc<String> = Arc::new(String::new());
let mut t_184: Arc<String> = Arc::new(String::new());
let mut t_185: Arc<String> = Arc::new(String::new());
let mut t_186: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_187: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_188: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_189: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>);
let mut t_190: u8 = 0u8;
let mut t_191: Arc<String> = Arc::new(String::new());
let mut t_192: Arc<String> = Arc::new(String::new());
let mut t_193: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_194: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>);
let mut t_195: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_196: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_197: Arc<String> = Arc::new(String::new());
let mut t_198: Arc<String> = Arc::new(String::new());
let mut t_199: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_200: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_201: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_202: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut x_203: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_204: Arc<String> = Arc::new(String::new());
let mut t_205: Arc<String> = Arc::new(String::new());
let mut t_206: Arc<String> = Arc::new(String::new());
let mut t_207: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_208: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_209: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_210: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_211: u8 = 0u8;
let mut t_212: Arc<String> = Arc::new(String::new());
let mut t_213: Arc<String> = Arc::new(String::new());
let mut t_214: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_215: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_216: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_217: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_218: Arc<String> = Arc::new(String::new());
let mut t_219: Arc<String> = Arc::new(String::new());
let mut t_220: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_221: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_222: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_223: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut x_224: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_225: Arc<String> = Arc::new(String::new());
let mut t_226: Arc<String> = Arc::new(String::new());
let mut t_227: Arc<String> = Arc::new(String::new());
let mut t_228: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_229: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_230: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_231: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_232: u8 = 0u8;
let mut t_233: Arc<String> = Arc::new(String::new());
let mut t_234: Arc<String> = Arc::new(String::new());
let mut t_235: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_236: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_237: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_238: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_239: Arc<String> = Arc::new(String::new());
let mut t_240: Arc<String> = Arc::new(String::new());
let mut t_241: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_242: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_243: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_244: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>);
let mut x_245: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_246: Arc<String> = Arc::new(String::new());
let mut t_247: Arc<String> = Arc::new(String::new());
let mut t_248: Arc<String> = Arc::new(String::new());
let mut t_249: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_250: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_251: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_252: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>);
let mut t_253: u8 = 0u8;
let mut t_254: Arc<String> = Arc::new(String::new());
let mut t_255: Arc<String> = Arc::new(String::new());
let mut t_256: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_257: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>);
let mut t_258: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_259: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_260: Arc<String> = Arc::new(String::new());
let mut t_261: Arc<String> = Arc::new(String::new());
let mut t_262: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_263: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_264: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_265: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>);
let mut t_266: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut t_267: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut v_268: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut t_269: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>);
let mut t_270: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut r_271: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut x_272: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_273: Arc<String> = Arc::new(String::new());
let mut t_274: Arc<String> = Arc::new(String::new());
let mut t_275: Arc<String> = Arc::new(String::new());
let mut t_276: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_277: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_278: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_279: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut t_280: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>);
let mut r_281: Tstd_Option_39bada3f = Tstd_Option_39bada3f::__nm_zero();
let mut x_282: Tstd_Option_39bada3f = Tstd_Option_39bada3f::__nm_zero();
let mut v_283: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut t_284: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>);
let mut x_285: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut t_286: Big = Big::default();
let mut t_287: Big = Big::default();
let mut t_288: u8 = 0u8;
let mut r_289: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut r_290: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut x_291: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_292: Arc<String> = Arc::new(String::new());
let mut t_293: Arc<String> = Arc::new(String::new());
let mut t_294: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_295: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_296: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_297: Arc<String> = Arc::new(String::new());
let mut t_298: Arc<String> = Arc::new(String::new());
let mut t_299: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_300: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_301: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_302: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_303: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_304: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_305: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut v_306: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_307: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_308: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut r_309: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut x_310: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_311: Arc<String> = Arc::new(String::new());
let mut t_312: Arc<String> = Arc::new(String::new());
let mut t_313: Arc<String> = Arc::new(String::new());
let mut t_314: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_315: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_316: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_317: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_318: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut r_319: u8 = 0u8;
let mut v_320: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut r_321: Arc<Vec<Tstrata_types_TriggerDef>> = Arc::new(Vec::new());
let mut t_322: Tstd_Option_39bada3f = Tstd_Option_39bada3f::__nm_zero();
let mut t_323: Tstd_Option_39bada3f = Tstd_Option_39bada3f::__nm_zero();
let mut t_324: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_325: u64 = 0u64;
let mut t_326: u64 = 0u64;
let mut t_328: u8 = 0u8;
let mut r_329: Tstd_Option_39bada3f = Tstd_Option_39bada3f::__nm_zero();
let mut v_330: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut r_331: Tstd_Option_39bada3f = Tstd_Option_39bada3f::__nm_zero();
let mut x_332: Tstd_Option_39bada3f = Tstd_Option_39bada3f::__nm_zero();
let mut v_333: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_334: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut r_335: Tstd_Option_83b42bd5 = Tstd_Option_83b42bd5::__nm_zero();
let mut x_336: Tstd_Option_83b42bd5 = Tstd_Option_83b42bd5::__nm_zero();
let mut v_337: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_338: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut x_339: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_340: Big = Big::default();
let mut t_341: Big = Big::default();
let mut t_342: u8 = 0u8;
let mut r_343: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut r_344: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut x_345: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_346: Arc<String> = Arc::new(String::new());
let mut t_347: Arc<String> = Arc::new(String::new());
let mut t_348: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_349: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_350: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_351: Arc<String> = Arc::new(String::new());
let mut t_352: Arc<String> = Arc::new(String::new());
let mut t_353: Arc<String> = Arc::new(String::new());
let mut t_354: Arc<String> = Arc::new(String::new());
let mut t_355: Arc<String> = Arc::new(String::new());
let mut t_356: Arc<String> = Arc::new(String::new());
let mut t_357: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_358: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_359: Arc<String> = Arc::new(String::new());
let mut t_360: Arc<String> = Arc::new(String::new());
let mut t_361: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_362: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_363: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_364: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut t_365: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_366: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut v_367: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_368: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut t_369: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut r_370: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut x_371: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_372: Arc<String> = Arc::new(String::new());
let mut t_373: Arc<String> = Arc::new(String::new());
let mut t_374: Arc<String> = Arc::new(String::new());
let mut t_375: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_376: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_377: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_378: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_379: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut r_380: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut x_381: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut v_382: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_383: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut x_384: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_385: Big = Big::default();
let mut t_386: Big = Big::default();
let mut t_387: u8 = 0u8;
let mut r_388: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut r_389: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut x_390: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_391: Arc<String> = Arc::new(String::new());
let mut t_392: Arc<String> = Arc::new(String::new());
let mut t_393: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_394: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_395: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_396: Arc<String> = Arc::new(String::new());
let mut t_397: Arc<String> = Arc::new(String::new());
let mut t_398: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_399: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_400: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_401: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_402: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_403: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_404: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_405: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_406: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut t_407: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut v_408: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut t_409: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_410: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut r_411: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut x_412: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut x_413: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_414: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_415: Arc<String> = Arc::new(String::new());
let mut t_416: Arc<String> = Arc::new(String::new());
let mut t_417: Arc<String> = Arc::new(String::new());
let mut t_418: Arc<String> = Arc::new(String::new());
let mut t_419: Arc<String> = Arc::new(String::new());
let mut t_420: Arc<String> = Arc::new(String::new());
let mut t_421: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_422: Arc<String> = Arc::new(String::new());
let mut t_423: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_424: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_425: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_426: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_427: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_428: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut v_429: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut t_430: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut r_431: Tstd_Option_6ec737ea = Tstd_Option_6ec737ea::__nm_zero();
let mut x_432: Tstd_Option_6ec737ea = Tstd_Option_6ec737ea::__nm_zero();
let mut v_433: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut t_434: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut x_435: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut t_436: Big = Big::default();
let mut t_437: Big = Big::default();
let mut t_438: u8 = 0u8;
let mut r_439: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut r_440: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut x_441: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut x_442: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_443: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_444: Arc<String> = Arc::new(String::new());
let mut t_445: Arc<String> = Arc::new(String::new());
let mut t_446: Arc<String> = Arc::new(String::new());
let mut t_447: Arc<String> = Arc::new(String::new());
let mut t_448: Arc<String> = Arc::new(String::new());
let mut t_449: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_450: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_451: Arc<String> = Arc::new(String::new());
let mut t_452: Arc<String> = Arc::new(String::new());
let mut t_453: Arc<String> = Arc::new(String::new());
let mut t_454: Arc<String> = Arc::new(String::new());
let mut t_455: Arc<String> = Arc::new(String::new());
let mut t_456: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_457: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_458: Arc<String> = Arc::new(String::new());
let mut t_459: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_460: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_461: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_462: Tstd_Tuple2_9bbf397c = Tstd_Tuple2_9bbf397c::__nm_zero();
let mut t_463: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_464: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_465: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_466: Arc<String> = Arc::new(String::new());
let mut t_467: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_468: Arc<String> = Arc::new(String::new());
let mut t_469: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_470: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_471: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_472: Tstd_Tuple2_9bbf397c = Tstd_Tuple2_9bbf397c::__nm_zero();
let mut t_473: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_474: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_475: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_476: Arc<String> = Arc::new(String::new());
let mut t_477: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_478: Arc<String> = Arc::new(String::new());
let mut t_479: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_480: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_481: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_482: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_483: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_484: Arc<String> = Arc::new(String::new());
let mut t_485: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_486: Arc<String> = Arc::new(String::new());
let mut t_487: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_488: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_489: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_490: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_491: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_492: Arc<String> = Arc::new(String::new());
let mut t_493: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_494: Arc<String> = Arc::new(String::new());
let mut t_495: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_496: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_497: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_498: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_499: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_500: Arc<String> = Arc::new(String::new());
let mut t_501: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_502: Arc<String> = Arc::new(String::new());
let mut t_503: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_504: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_505: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_506: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_507: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_508: Arc<String> = Arc::new(String::new());
let mut t_509: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_510: Arc<String> = Arc::new(String::new());
let mut t_511: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_512: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_513: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_514: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_515: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_516: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_517: Arc<String> = Arc::new(String::new());
let mut t_518: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_519: Arc<String> = Arc::new(String::new());
let mut t_520: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_521: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_522: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_523: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_524: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_525: Arc<String> = Arc::new(String::new());
let mut t_526: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_527: Arc<String> = Arc::new(String::new());
let mut t_528: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_529: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_530: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_531: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_532: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_533: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_534: Arc<String> = Arc::new(String::new());
let mut t_535: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_536: Arc<String> = Arc::new(String::new());
let mut t_537: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_538: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_539: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_540: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_541: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_542: Arc<String> = Arc::new(String::new());
let mut t_543: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_544: Arc<String> = Arc::new(String::new());
let mut t_545: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_546: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_547: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_548: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_549: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_550: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_551: Arc<String> = Arc::new(String::new());
let mut t_552: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_553: Arc<String> = Arc::new(String::new());
let mut t_554: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_555: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_556: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_557: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_558: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_559: Arc<String> = Arc::new(String::new());
let mut t_560: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_561: Arc<String> = Arc::new(String::new());
let mut t_562: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_563: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_564: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_565: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_566: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_567: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_568: Arc<String> = Arc::new(String::new());
let mut t_569: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_570: Arc<String> = Arc::new(String::new());
let mut t_571: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_572: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_573: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_574: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_575: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_576: Arc<String> = Arc::new(String::new());
let mut t_577: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_578: Arc<String> = Arc::new(String::new());
let mut t_579: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_580: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_581: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_582: u8 = 0u8;
let mut t_583: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_584: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_585: Arc<String> = Arc::new(String::new());
let mut t_586: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_587: Arc<String> = Arc::new(String::new());
let mut t_588: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_589: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_590: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_591: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_592: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_593: Arc<String> = Arc::new(String::new());
let mut t_594: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_595: Arc<String> = Arc::new(String::new());
let mut t_596: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_597: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_598: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_599: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_600: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_601: Arc<String> = Arc::new(String::new());
let mut t_602: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_603: Arc<String> = Arc::new(String::new());
let mut t_604: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_605: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_606: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_607: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_608: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_609: Arc<String> = Arc::new(String::new());
let mut t_610: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_611: Arc<String> = Arc::new(String::new());
let mut t_612: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_613: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_614: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_615: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_616: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_617: Arc<String> = Arc::new(String::new());
let mut t_618: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_619: Arc<String> = Arc::new(String::new());
let mut t_620: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_621: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_622: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_623: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_624: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_625: Arc<String> = Arc::new(String::new());
let mut t_626: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_627: Arc<String> = Arc::new(String::new());
let mut t_628: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_629: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_630: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_631: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_632: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_633: Arc<String> = Arc::new(String::new());
let mut t_634: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_635: Arc<String> = Arc::new(String::new());
let mut t_636: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_637: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_638: Arc<String> = Arc::new(String::new());
let mut t_639: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_640: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_641: Arc<String> = Arc::new(String::new());
let mut t_642: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_643: Arc<String> = Arc::new(String::new());
let mut t_644: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_645: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_646: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_647: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_648: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_649: Arc<String> = Arc::new(String::new());
let mut t_650: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_651: Arc<String> = Arc::new(String::new());
let mut t_652: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_653: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_654: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_655: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_656: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_657: Arc<String> = Arc::new(String::new());
let mut t_658: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_659: Arc<String> = Arc::new(String::new());
let mut t_660: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_661: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_662: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_663: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_664: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_665: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_666: Arc<String> = Arc::new(String::new());
let mut t_667: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_668: Arc<String> = Arc::new(String::new());
let mut t_669: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_670: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_671: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_672: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_673: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_674: Arc<String> = Arc::new(String::new());
let mut t_675: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_676: Arc<String> = Arc::new(String::new());
let mut t_677: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_678: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_679: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_680: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_681: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_682: Arc<String> = Arc::new(String::new());
let mut t_683: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_684: Arc<String> = Arc::new(String::new());
let mut t_685: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_686: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_687: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_688: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_689: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_690: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_691: Tstd_Tuple2_5af82ece = Tstd_Tuple2_5af82ece::__nm_zero();
let mut v_692: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_693: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_694: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_695: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_696: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_697: Arc<String> = Arc::new(String::new());
let mut t_698: Arc<String> = Arc::new(String::new());
let mut t_699: Arc<String> = Arc::new(String::new());
let mut t_700: Arc<String> = Arc::new(String::new());
let mut t_701: Arc<String> = Arc::new(String::new());
let mut t_702: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_703: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_704: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut x_705: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_706: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_707: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut x_708: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_709: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_710: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_711: Arc<String> = Arc::new(String::new());
let mut t_712: Arc<String> = Arc::new(String::new());
let mut t_713: Arc<String> = Arc::new(String::new());
let mut t_714: Arc<String> = Arc::new(String::new());
let mut t_715: Arc<String> = Arc::new(String::new());
let mut t_716: Arc<String> = Arc::new(String::new());
let mut t_717: Arc<String> = Arc::new(String::new());
let mut t_718: Arc<String> = Arc::new(String::new());
let mut t_719: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_720: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_721: Arc<String> = Arc::new(String::new());
let mut t_722: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_723: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_724: Arc<String> = Arc::new(String::new());
let mut t_725: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_726: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_727: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_728: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_729: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_730: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_731: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_732: Tstd_Tuple2_5af82ece = Tstd_Tuple2_5af82ece::__nm_zero();
let mut v_733: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_734: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_735: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_736: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_737: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_738: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_739: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_740: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_741: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_742: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut r_743: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_744: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_745: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_746: Arc<String> = Arc::new(String::new());
let mut t_747: Arc<String> = Arc::new(String::new());
let mut t_748: Arc<String> = Arc::new(String::new());
let mut t_749: Arc<String> = Arc::new(String::new());
let mut t_750: Arc<String> = Arc::new(String::new());
let mut t_751: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_752: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_753: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_754: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_755: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_756: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_757: Arc<String> = Arc::new(String::new());
let mut t_758: Arc<String> = Arc::new(String::new());
let mut t_759: Arc<String> = Arc::new(String::new());
let mut t_760: Arc<String> = Arc::new(String::new());
let mut t_761: Arc<String> = Arc::new(String::new());
let mut t_762: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_763: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_764: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut x_765: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_766: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_767: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_768: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_769: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_770: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_771: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut x_772: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_773: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_774: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_775: Arc<String> = Arc::new(String::new());
let mut t_776: Arc<String> = Arc::new(String::new());
let mut t_777: Arc<String> = Arc::new(String::new());
let mut t_778: Arc<String> = Arc::new(String::new());
let mut t_779: Arc<String> = Arc::new(String::new());
let mut t_780: Arc<String> = Arc::new(String::new());
let mut t_781: Arc<String> = Arc::new(String::new());
let mut t_782: Arc<String> = Arc::new(String::new());
let mut t_783: Arc<String> = Arc::new(String::new());
let mut t_784: Arc<String> = Arc::new(String::new());
let mut t_785: Arc<String> = Arc::new(String::new());
let mut t_786: Arc<String> = Arc::new(String::new());
let mut t_787: Arc<String> = Arc::new(String::new());
let mut t_788: Arc<String> = Arc::new(String::new());
let mut t_789: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_790: Arc<String> = Arc::new(String::new());
let mut t_791: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_792: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut r_793: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_794: Arc<String> = Arc::new(String::new());
let mut t_795: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_796: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut r_797: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_798: Arc<String> = Arc::new(String::new());
let mut t_799: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_800: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_801: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_802: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_803: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_804: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_805: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_806: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_807: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_808: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_809: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_810: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_811: Arc<String> = Arc::new(String::new());
let mut t_812: Arc<String> = Arc::new(String::new());
let mut t_813: Arc<String> = Arc::new(String::new());
let mut t_814: Arc<String> = Arc::new(String::new());
let mut t_815: Arc<String> = Arc::new(String::new());
let mut t_816: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_817: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut x_818: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_819: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut x_820: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_821: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_822: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_823: Arc<String> = Arc::new(String::new());
let mut t_824: Arc<String> = Arc::new(String::new());
let mut t_825: Arc<String> = Arc::new(String::new());
let mut t_826: Arc<String> = Arc::new(String::new());
let mut t_827: Arc<String> = Arc::new(String::new());
let mut t_828: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_829: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_830: Arc<String> = Arc::new(String::new());
let mut t_831: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_832: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_833: Arc<String> = Arc::new(String::new());
let mut v_834: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_835: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_836: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_837: Arc<String> = Arc::new(String::new());
let mut t_838: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_839: Arc<String> = Arc::new(String::new());
let mut t_840: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_841: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_842: Arc<String> = Arc::new(String::new());
let mut t_843: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_844: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_845: Arc<String> = Arc::new(String::new());
let mut t_846: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_847: Arc<String> = Arc::new(String::new());
let mut t_848: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_849: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_850: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_851: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_852: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_853: Arc<String> = Arc::new(String::new());
let mut t_854: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_855: Arc<String> = Arc::new(String::new());
let mut t_856: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_857: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_858: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_859: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_860: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_861: Arc<String> = Arc::new(String::new());
let mut t_862: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_863: Arc<String> = Arc::new(String::new());
let mut t_864: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_865: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_866: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_867: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_868: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_869: Arc<String> = Arc::new(String::new());
let mut t_870: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_871: Arc<String> = Arc::new(String::new());
let mut t_872: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_873: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_874: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_875: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_876: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_877: Arc<String> = Arc::new(String::new());
let mut t_878: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_879: Arc<String> = Arc::new(String::new());
let mut t_880: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_881: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut r_882: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
t_2 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_3 = k_std_map_get_72d7be2b_u(t_2, a0.f_1.clone(), v_0.clone());
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_4 = k_std_map_empty_709d5aea();
t_5 = k_std_map_empty_6209f230();
t_6 = k_strata_kernel_transition_apply_change_fec3a354_u_ka3850c42();
t_7 = k_strata_kernel_transition_apply_change_fec3a354_u_k828022fc();
t_8 = k_strata_kernel_transition_apply_change_fec3a354_u_kf5cf04d5();
t_9 = k_strata_kernel_transition_apply_change_fec3a354_u_kf5cf04d5();
t_10 = k_strata_kernel_transition_apply_change_fec3a354_u_k8c41b6b5();
t_11 = k_strata_kernel_transition_apply_change_fec3a354_u_k97420665();
t_12 = k_strata_kernel_transition_apply_change_fec3a354_u_k1998519f();
r_14 = Tstrata_types_ObjectTypeDef { f_0: v_0.clone(), f_1: v_1, f_2: t_4, f_3: t_5, f_4: t_6, f_5: t_7, f_6: t_8, f_7: t_9, f_8: t_10, f_9: t_11, f_10: t_12 };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_13 = __f0;
r_14 = Tstrata_types_ObjectTypeDef { f_0: v_13.f_0, f_1: v_1, f_2: v_13.f_2, f_3: v_13.f_3, f_4: v_13.f_4, f_5: v_13.f_5, f_6: v_13.f_6, f_7: v_13.f_7, f_8: v_13.f_8, f_9: v_13.f_9, f_10: v_13.f_10 };
}
_ => {
__nm_trap();
}
}
}
x_15 = r_14;
t_16 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_17 = k_std_map_insert_45005843_u(t_16, a0.f_1, v_0.clone(), x_15);
t_18 = k_strata_kernel_transition_apply_change_fec3a354_u_k99d71f3e();
t_19 = __nm_cat(t_18, &*{v_0.f_0});
t_20 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_19)) };
t_21 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: x_17, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_882 = Tstd_Tuple2_19b4253f { f_0: t_20, f_1: t_21 };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_22 = __f0;
v_23 = __f1;
t_24 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_22.clone());
{ let __nm_s = t_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_25 = __f0;
t_26 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_27 = k_std_map_get_57f6cd71_u(t_26, v_25.f_2.clone(), v_23.f_0.clone());
t_28 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_29 = k_std_map_insert_26864234_u(t_28, v_25.f_2, v_23.f_0.clone(), v_23.clone());
x_30 = Tstrata_types_ObjectTypeDef { f_0: v_25.f_0, f_1: v_25.f_1, f_2: x_29, f_3: v_25.f_3, f_4: v_25.f_4, f_5: v_25.f_5, f_6: v_25.f_6, f_7: v_25.f_7, f_8: v_25.f_8, f_9: v_25.f_9, f_10: v_25.f_10 };
x_31 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_22.clone(), x_30);
{ let __nm_s = x_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_32 = k_strata_kernel_transition_apply_change_fec3a354_u_k6305a851();
t_33 = __nm_cat(t_32, &*{v_22.f_0});
t_34 = k_strata_kernel_transition_apply_change_fec3a354_u_kbad1f2ba();
t_35 = __nm_cat(t_33, &*{t_34});
t_36 = v_23.f_0.f_0;
r_43 = __nm_cat(t_35, &*{t_36});
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_37 = __f0;
t_38 = k_strata_kernel_transition_apply_change_fec3a354_u_k663697c2();
t_39 = __nm_cat(t_38, &*{v_22.f_0});
t_40 = k_strata_kernel_transition_apply_change_fec3a354_u_kbad1f2ba();
t_41 = __nm_cat(t_39, &*{t_40});
t_42 = v_23.f_0.f_0;
r_43 = __nm_cat(t_41, &*{t_42});
}
_ => {
__nm_trap();
}
}
}
t_44 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(r_43)) };
r_47 = Tstd_Tuple2_19b4253f { f_0: t_44, f_1: x_31 };
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_45 = __f0;
t_46 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_45)) };
r_47 = Tstd_Tuple2_19b4253f { f_0: t_46, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_47;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_48 = __f0;
v_49 = __f1;
v_50 = __f2;
v_51 = __f3;
v_52 = __f4;
v_53 = __f5;
t_54 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_48.clone());
{ let __nm_s = t_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_55 = __f0;
t_56 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C4(v_51.clone(), v_52)) };
t_57 = k_strata_kernel_transition_apply_change_fec3a354_u_k4b916586();
t_58 = k_strata_kernel_transition_apply_change_fec3a354_u_k4b916586();
t_59 = k_strata_kernel_transition_apply_change_fec3a354_u_kbfaccbda();
t_60 = k_strata_kernel_transition_apply_change_fec3a354_u_k46316b2b();
t_61 = k_strata_kernel_transition_apply_change_fec3a354_u_k4b916586();
x_62 = Tstrata_types_FieldDef { f_0: v_49.clone(), f_1: v_50, f_2: t_56, f_3: v_53, f_4: 0u8, f_5: t_57, f_6: t_58, f_7: t_59, f_8: t_60, f_9: t_61 };
t_63 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_64 = k_std_map_insert_26864234_u(t_63, v_55.f_2, v_49.clone(), x_62);
x_65 = Tstrata_types_ObjectTypeDef { f_0: v_55.f_0, f_1: v_55.f_1, f_2: x_64, f_3: v_55.f_3, f_4: v_55.f_4, f_5: v_55.f_5, f_6: v_55.f_6, f_7: v_55.f_7, f_8: v_55.f_8, f_9: v_55.f_9, f_10: v_55.f_10 };
x_66 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_48.clone(), x_65);
t_67 = k_strata_kernel_transition_apply_change_fec3a354_u_k6f17132d();
t_68 = __nm_cat(t_67, &*{v_48.f_0});
t_69 = k_strata_kernel_transition_apply_change_fec3a354_u_kbad1f2ba();
t_70 = __nm_cat(t_68, &*{t_69});
t_71 = __nm_cat(t_70, &*{v_49.f_0});
t_72 = k_strata_kernel_transition_apply_change_fec3a354_u_k9941fdc0();
t_73 = __nm_cat(t_71, &*{t_72});
t_74 = __nm_cat(t_73, &*{v_51.f_0});
t_75 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_74)) };
r_78 = Tstd_Tuple2_19b4253f { f_0: t_75, f_1: x_66 };
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_76 = __f0;
t_77 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_76)) };
r_78 = Tstd_Tuple2_19b4253f { f_0: t_77, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_78;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_79 = __f0;
v_80 = __f1;
t_81 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_79.clone());
{ let __nm_s = t_81;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_82 = __f0;
t_83 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_84 = k_std_map_get_57f6cd71_u(t_83, v_82.f_2.clone(), v_80.clone());
{ let __nm_s = t_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_85 = k_strata_kernel_transition_apply_change_fec3a354_u_k64c7498d();
t_86 = __nm_cat(t_85, &*{v_79.f_0});
t_87 = k_strata_kernel_transition_apply_change_fec3a354_u_kbad1f2ba();
t_88 = __nm_cat(t_86, &*{t_87});
t_89 = __nm_cat(t_88, &*{v_80.f_0});
t_90 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_89)) };
r_102 = Tstd_Tuple2_19b4253f { f_0: t_90, f_1: a0 };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_91 = __f0;
t_92 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_93 = k_std_map_remove_d05eee02_u(t_92, v_82.f_2, v_80.clone());
x_94 = Tstrata_types_ObjectTypeDef { f_0: v_82.f_0, f_1: v_82.f_1, f_2: x_93, f_3: v_82.f_3, f_4: v_82.f_4, f_5: v_82.f_5, f_6: v_82.f_6, f_7: v_82.f_7, f_8: v_82.f_8, f_9: v_82.f_9, f_10: v_82.f_10 };
x_95 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_79.clone(), x_94);
t_96 = k_strata_kernel_transition_apply_change_fec3a354_u_k763cd6ba();
t_97 = __nm_cat(t_96, &*{v_79.f_0});
t_98 = k_strata_kernel_transition_apply_change_fec3a354_u_kbad1f2ba();
t_99 = __nm_cat(t_97, &*{t_98});
t_100 = __nm_cat(t_99, &*{v_80.f_0});
t_101 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_100)) };
r_102 = Tstd_Tuple2_19b4253f { f_0: t_101, f_1: x_95 };
}
_ => {
__nm_trap();
}
}
}
r_105 = r_102;
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_103 = __f0;
t_104 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_103)) };
r_105 = Tstd_Tuple2_19b4253f { f_0: t_104, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_105;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_106 = __f0;
v_107 = __f1;
t_108 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_106.clone());
{ let __nm_s = t_108;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_109 = __f0;
t_110 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
x_111 = k_std_map_insert_80dcbb37_u(t_110, v_109.f_3, v_107.f_0.clone(), v_107.clone());
x_112 = Tstrata_types_ObjectTypeDef { f_0: v_109.f_0, f_1: v_109.f_1, f_2: v_109.f_2, f_3: x_111, f_4: v_109.f_4, f_5: v_109.f_5, f_6: v_109.f_6, f_7: v_109.f_7, f_8: v_109.f_8, f_9: v_109.f_9, f_10: v_109.f_10 };
x_113 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_106.clone(), x_112);
t_114 = k_strata_kernel_transition_apply_change_fec3a354_u_kc170b970();
t_115 = __nm_cat(t_114, &*{v_106.f_0});
t_116 = k_strata_kernel_transition_apply_change_fec3a354_u_kbad1f2ba();
t_117 = __nm_cat(t_115, &*{t_116});
t_118 = v_107.f_0.f_0;
t_119 = __nm_cat(t_117, &*{t_118});
t_120 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_119)) };
r_123 = Tstd_Tuple2_19b4253f { f_0: t_120, f_1: x_113 };
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_121 = __f0;
t_122 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_121)) };
r_123 = Tstd_Tuple2_19b4253f { f_0: t_122, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_123;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_124 = __f0;
v_125 = __f1;
t_126 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_124.clone());
{ let __nm_s = t_126;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_127 = __f0;
t_128 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_129 = k_std_map_has_30de03b5_u(t_128, v_127.f_3.clone(), v_125.clone());
if (t_129) != 0 {
t_130 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
x_131 = k_std_map_remove_86c1510a_u(t_130, v_127.f_3, v_125.clone());
x_132 = Tstrata_types_ObjectTypeDef { f_0: v_127.f_0, f_1: v_127.f_1, f_2: v_127.f_2, f_3: x_131, f_4: v_127.f_4, f_5: v_127.f_5, f_6: v_127.f_6, f_7: v_127.f_7, f_8: v_127.f_8, f_9: v_127.f_9, f_10: v_127.f_10 };
x_133 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_124.clone(), x_132);
t_134 = k_strata_kernel_transition_apply_change_fec3a354_u_k74c61092();
t_135 = __nm_cat(t_134, &*{v_124.f_0});
t_136 = k_strata_kernel_transition_apply_change_fec3a354_u_kbad1f2ba();
t_137 = __nm_cat(t_135, &*{t_136});
t_138 = __nm_cat(t_137, &*{v_125.f_0});
t_139 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_138)) };
r_146 = Tstd_Tuple2_19b4253f { f_0: t_139, f_1: x_133 };
} else {
t_140 = k_strata_kernel_transition_apply_change_fec3a354_u_k3fafd70c();
t_141 = __nm_cat(t_140, &*{v_124.f_0});
t_142 = k_strata_kernel_transition_apply_change_fec3a354_u_kbad1f2ba();
t_143 = __nm_cat(t_141, &*{t_142});
t_144 = __nm_cat(t_143, &*{v_125.f_0});
t_145 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_144)) };
r_146 = Tstd_Tuple2_19b4253f { f_0: t_145, f_1: a0 };
}
r_149 = r_146;
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_147 = __f0;
t_148 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_147)) };
r_149 = Tstd_Tuple2_19b4253f { f_0: t_148, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_149;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_150 = __f0;
t_151 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_152 = k_strata_types_RoleId_eq_72a603d0_u(v_150.f_0.clone(), t_151);
t_153 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_154 = k_strata_types_RoleId_eq_72a603d0_u(v_150.f_0.clone(), t_153);
t_155 = ((t_152) | (t_154));
if (t_155) != 0 {
t_156 = v_150.f_0.f_0;
t_157 = k_strata_kernel_transition_apply_change_fec3a354_u_kd7913e90();
t_158 = __nm_cat(t_156, &*{t_157});
t_159 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_158)) };
r_167 = Tstd_Tuple2_19b4253f { f_0: t_159, f_1: a0 };
} else {
t_160 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
x_161 = k_std_map_insert_db10e161_u(t_160, a0.f_2, v_150.f_0.clone(), v_150.clone());
t_162 = k_strata_kernel_transition_apply_change_fec3a354_u_k21e123a7();
t_163 = v_150.f_0.f_0;
t_164 = __nm_cat(t_162, &*{t_163});
t_165 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_164)) };
t_166 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: x_161, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_167 = Tstd_Tuple2_19b4253f { f_0: t_165, f_1: t_166 };
}
r_882 = r_167;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_168 = __f0;
v_169 = __f1;
t_170 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_171 = k_std_map_has_17017063_u(t_170, a0.f_2.clone(), v_168.clone());
if (t_171) != 0 {
t_172 = k_strata_kernel_transition_apply_change_fec3a354_u_kcafd1819();
t_173 = __nm_cat(t_172, &*{v_168.f_0.clone()});
t_174 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_173)) };
t_175 = k_strata_kernel_schema_TenantSchema_set_ro_2ac51eba_u(a0, v_168, v_169);
r_179 = Tstd_Tuple2_19b4253f { f_0: t_174, f_1: t_175 };
} else {
t_176 = k_strata_kernel_transition_apply_change_fec3a354_u_ke8c80253();
t_177 = __nm_cat(t_176, &*{v_168.f_0});
t_178 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_177)) };
r_179 = Tstd_Tuple2_19b4253f { f_0: t_178, f_1: a0 };
}
r_882 = r_179;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_180 = __f0;
t_181 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { k_strata_types_PolicyId_cmp_5090e73e(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>) };
x_182 = k_std_map_insert_aa836071_u(t_181, a0.f_6, v_180.f_0.clone(), v_180.clone());
t_183 = k_strata_kernel_transition_apply_change_fec3a354_u_kd93cb4e1();
t_184 = v_180.f_0.f_0;
t_185 = __nm_cat(t_183, &*{t_184});
t_186 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_185)) };
t_187 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: x_182, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_882 = Tstd_Tuple2_19b4253f { f_0: t_186, f_1: t_187 };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_188 = __f0;
t_189 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { k_strata_types_PolicyId_cmp_5090e73e(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>) };
t_190 = k_std_map_has_de378564_u(t_189, a0.f_6.clone(), v_188.clone());
if (t_190) != 0 {
t_191 = k_strata_kernel_transition_apply_change_fec3a354_u_k71d78321();
t_192 = __nm_cat(t_191, &*{v_188.f_0.clone()});
t_193 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_192)) };
t_194 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { k_strata_types_PolicyId_cmp_5090e73e(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>) };
t_195 = k_std_map_remove_fc451507_u(t_194, a0.f_6, v_188);
t_196 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: t_195, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_200 = Tstd_Tuple2_19b4253f { f_0: t_193, f_1: t_196 };
} else {
t_197 = k_strata_kernel_transition_apply_change_fec3a354_u_k23f48499();
t_198 = __nm_cat(t_197, &*{v_188.f_0});
t_199 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_198)) };
r_200 = Tstd_Tuple2_19b4253f { f_0: t_199, f_1: a0 };
}
r_882 = r_200;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_201 = __f0;
t_202 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
x_203 = k_std_map_insert_55485417_u(t_202, a0.f_7, v_201.f_0.clone(), v_201.clone());
t_204 = k_strata_kernel_transition_apply_change_fec3a354_u_k1a0fddae();
t_205 = v_201.f_0.f_0;
t_206 = __nm_cat(t_204, &*{t_205});
t_207 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_206)) };
t_208 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: x_203, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_882 = Tstd_Tuple2_19b4253f { f_0: t_207, f_1: t_208 };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_209 = __f0;
t_210 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_211 = k_std_map_has_7cb01060_u(t_210, a0.f_7.clone(), v_209.clone());
if (t_211) != 0 {
t_212 = k_strata_kernel_transition_apply_change_fec3a354_u_k58d6aa9e();
t_213 = __nm_cat(t_212, &*{v_209.f_0.clone()});
t_214 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_213)) };
t_215 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_216 = k_std_map_remove_42f33e69_u(t_215, a0.f_7, v_209);
t_217 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: t_216, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_221 = Tstd_Tuple2_19b4253f { f_0: t_214, f_1: t_217 };
} else {
t_218 = k_strata_kernel_transition_apply_change_fec3a354_u_k27271835();
t_219 = __nm_cat(t_218, &*{v_209.f_0});
t_220 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_219)) };
r_221 = Tstd_Tuple2_19b4253f { f_0: t_220, f_1: a0 };
}
r_882 = r_221;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_222 = __f0;
t_223 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
x_224 = k_std_map_insert_484331b6_u(t_223, a0.f_8, v_222.f_0.clone(), v_222.clone());
t_225 = k_strata_kernel_transition_apply_change_fec3a354_u_k936fecce();
t_226 = v_222.f_0.f_0;
t_227 = __nm_cat(t_225, &*{t_226});
t_228 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_227)) };
t_229 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: x_224, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_882 = Tstd_Tuple2_19b4253f { f_0: t_228, f_1: t_229 };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_230 = __f0;
t_231 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_232 = k_std_map_has_68c960c3_u(t_231, a0.f_8.clone(), v_230.clone());
if (t_232) != 0 {
t_233 = k_strata_kernel_transition_apply_change_fec3a354_u_k0a651fc5();
t_234 = __nm_cat(t_233, &*{v_230.f_0.clone()});
t_235 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_234)) };
t_236 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_237 = k_std_map_remove_efe48f0d_u(t_236, a0.f_8, v_230);
t_238 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: t_237, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_242 = Tstd_Tuple2_19b4253f { f_0: t_235, f_1: t_238 };
} else {
t_239 = k_strata_kernel_transition_apply_change_fec3a354_u_k555bae5a();
t_240 = __nm_cat(t_239, &*{v_230.f_0});
t_241 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_240)) };
r_242 = Tstd_Tuple2_19b4253f { f_0: t_241, f_1: a0 };
}
r_882 = r_242;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_243 = __f0;
t_244 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
x_245 = k_std_map_insert_7a2e7165_u(t_244, a0.f_9, v_243.f_0.clone(), v_243.clone());
t_246 = k_strata_kernel_transition_apply_change_fec3a354_u_kc7bf9d14();
t_247 = v_243.f_0.f_0;
t_248 = __nm_cat(t_246, &*{t_247});
t_249 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_248)) };
t_250 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: x_245, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_882 = Tstd_Tuple2_19b4253f { f_0: t_249, f_1: t_250 };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_251 = __f0;
t_252 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_253 = k_std_map_has_eacd6021_u(t_252, a0.f_9.clone(), v_251.clone());
if (t_253) != 0 {
t_254 = k_strata_kernel_transition_apply_change_fec3a354_u_k7fe1137f();
t_255 = __nm_cat(t_254, &*{v_251.f_0.clone()});
t_256 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_255)) };
t_257 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_258 = k_std_map_remove_bd8bf77f_u(t_257, a0.f_9, v_251);
t_259 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: t_258, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_263 = Tstd_Tuple2_19b4253f { f_0: t_256, f_1: t_259 };
} else {
t_260 = k_strata_kernel_transition_apply_change_fec3a354_u_k4d211043();
t_261 = __nm_cat(t_260, &*{v_251.f_0});
t_262 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_261)) };
r_263 = Tstd_Tuple2_19b4253f { f_0: t_262, f_1: a0 };
}
r_882 = r_263;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_264 = __f0;
{ let __nm_s = a0.f_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ebc7eed1::C0 => {
t_265 = { (Arc::new(move |_a0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { k_strata_types_TriggerId_cmp_3c6b0246(_a0) }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>) };
t_266 = k_std_map_empty_2954f082();
t_267 = k_std_map_insert_c0c5a642_u(t_265, t_266, v_264.f_0.clone(), v_264.clone());
r_271 = Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C1(t_267)) };
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
v_268 = __f0;
t_269 = { (Arc::new(move |_a0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { k_strata_types_TriggerId_cmp_3c6b0246(_a0) }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>) };
t_270 = k_std_map_insert_c0c5a642_u(t_269, v_268, v_264.f_0.clone(), v_264.clone());
r_271 = Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C1(t_270)) };
}
_ => {
__nm_trap();
}
}
}
x_272 = r_271;
t_273 = k_strata_kernel_transition_apply_change_fec3a354_u_ka8d29f39();
t_274 = v_264.f_0.f_0;
t_275 = __nm_cat(t_273, &*{t_274});
t_276 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_275)) };
t_277 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: x_272, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_882 = Tstd_Tuple2_19b4253f { f_0: t_276, f_1: t_277 };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_278 = __f0;
{ let __nm_s = a0.f_10.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_281 = k_strata_kernel_transition_apply_change_fec3a354_u_k9b212e16();
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
v_279 = __f0.clone();
t_280 = { (Arc::new(move |_a0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { k_strata_types_TriggerId_cmp_3c6b0246(_a0) }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>) };
r_281 = k_std_map_get_09e8d271_u(t_280, v_279, v_278.clone());
}
_ => {
__nm_trap();
}
}
}
x_282 = r_281;
{ let __nm_s = a0.f_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_290 = k_strata_kernel_transition_apply_change_fec3a354_u_k19c9f4e3();
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
v_283 = __f0;
t_284 = { (Arc::new(move |_a0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { k_strata_types_TriggerId_cmp_3c6b0246(_a0) }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>) };
x_285 = k_std_map_remove_9b64e575_u(t_284, v_283, v_278.clone());
t_286 = k_std_map_size_8d6fbd6d(x_285.clone());
t_287 = Big::S(0i64);
t_288 = __nm_beq(t_286, t_287);
if (t_288) != 0 {
r_289 = k_strata_kernel_transition_apply_change_fec3a354_u_k19c9f4e3();
} else {
r_289 = Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C1(x_285)) };
}
r_290 = r_289;
}
_ => {
__nm_trap();
}
}
}
x_291 = r_290;
{ let __nm_s = x_282;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_39bada3f::C0 => {
t_292 = k_strata_kernel_transition_apply_change_fec3a354_u_k1960cb11();
t_293 = __nm_cat(t_292, &*{v_278.f_0});
t_294 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_293)) };
t_295 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: x_291, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_301 = Tstd_Tuple2_19b4253f { f_0: t_294, f_1: t_295 };
}
__nm_Tstd_Option_39bada3f::C1(__f0) => {
v_296 = __f0;
t_297 = k_strata_kernel_transition_apply_change_fec3a354_u_k7e0511fe();
t_298 = __nm_cat(t_297, &*{v_278.f_0});
t_299 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_298)) };
t_300 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: x_291, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_301 = Tstd_Tuple2_19b4253f { f_0: t_299, f_1: t_300 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_301;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_302 = __f0;
{ let __nm_s = a0.f_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd1e9084::C0 => {
t_303 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_304 = k_std_map_empty_6e5998d2();
t_305 = k_std_map_insert_7e1520b1_u(t_303, t_304, v_302.f_0.clone(), v_302.clone());
r_309 = Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C1(t_305)) };
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_306 = __f0;
t_307 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_308 = k_std_map_insert_7e1520b1_u(t_307, v_306, v_302.f_0.clone(), v_302.clone());
r_309 = Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C1(t_308)) };
}
_ => {
__nm_trap();
}
}
}
x_310 = r_309;
t_311 = k_strata_kernel_transition_apply_change_fec3a354_u_ked350e6e();
t_312 = v_302.f_0.f_0;
t_313 = __nm_cat(t_311, &*{t_312});
t_314 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_313)) };
t_315 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: x_310, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_882 = Tstd_Tuple2_19b4253f { f_0: t_314, f_1: t_315 };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_316 = __f0;
{ let __nm_s = a0.f_11.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_319 = 0u8;
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_317 = __f0.clone();
t_318 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
r_319 = k_std_map_has_c4ce051a_u(t_318, v_317, v_316.clone());
}
_ => {
__nm_trap();
}
}
}
if (r_319) != 0 {
{ let __nm_s = a0.f_10.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_321 = k_strata_kernel_transition_apply_change_fec3a354_u_k4e4fe4a5();
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
v_320 = __f0.clone();
r_321 = k_std_map_values_bef05adb(v_320);
}
_ => {
__nm_trap();
}
}
}
t_322 = k_strata_kernel_transition_apply_change_fec3a354_u_k9b212e16();
t_323 = t_322;
t_325 = 0u64;
t_326 = (r_321.len() as u64);
'l_L_327: loop {
__nm_tick("strata.kernel.transition.apply_change");
if ((((t_325) >= (t_326)) as u8)) != 0 {
break 'l_L_327;
} else {
}
t_324 = r_321[__nm_ix(t_325)].clone();
{ let __nm_s = t_323.clone();
match &*__nm_s.v {
__nm_Tstd_Option_39bada3f::C0 => {
t_328 = k_strata_types_WorkflowId_eq_48098d37_u(t_324.f_3.clone(), v_316.clone());
if (t_328) != 0 {
r_329 = Tstd_Option_39bada3f { v: Arc::new(__nm_Tstd_Option_39bada3f::C1(t_324)) };
} else {
r_329 = k_strata_kernel_transition_apply_change_fec3a354_u_k9b212e16();
}
r_331 = r_329;
}
__nm_Tstd_Option_39bada3f::C1(__f0) => {
v_330 = __f0.clone();
r_331 = t_323;
}
_ => {
__nm_trap();
}
}
}
t_323 = r_331;
t_325 = (t_325).wrapping_add(1u64);
}
x_332 = t_323;
{ let __nm_s = x_332;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_39bada3f::C0 => {
{ let __nm_s = a0.f_11.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_335 = k_strata_kernel_transition_apply_change_fec3a354_u_k09285e52();
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_333 = __f0.clone();
t_334 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
r_335 = k_std_map_get_6bbdd595_u(t_334, v_333, v_316.clone());
}
_ => {
__nm_trap();
}
}
}
x_336 = r_335;
{ let __nm_s = a0.f_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd1e9084::C0 => {
r_344 = k_strata_kernel_transition_apply_change_fec3a354_u_ka65b92a7();
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_337 = __f0;
t_338 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
x_339 = k_std_map_remove_5366be11_u(t_338, v_337, v_316.clone());
t_340 = k_std_map_size_af0dfc35(x_339.clone());
t_341 = Big::S(0i64);
t_342 = __nm_beq(t_340, t_341);
if (t_342) != 0 {
r_343 = k_strata_kernel_transition_apply_change_fec3a354_u_ka65b92a7();
} else {
r_343 = Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C1(x_339)) };
}
r_344 = r_343;
}
_ => {
__nm_trap();
}
}
}
x_345 = r_344;
t_346 = k_strata_kernel_transition_apply_change_fec3a354_u_kaeac173b();
t_347 = __nm_cat(t_346, &*{v_316.f_0});
t_348 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_347)) };
t_349 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: x_345, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_358 = Tstd_Tuple2_19b4253f { f_0: t_348, f_1: t_349 };
}
__nm_Tstd_Option_39bada3f::C1(__f0) => {
v_350 = __f0;
t_351 = k_strata_kernel_transition_apply_change_fec3a354_u_k751cca09();
t_352 = __nm_cat(t_351, &*{v_316.f_0});
t_353 = k_strata_kernel_transition_apply_change_fec3a354_u_k97e29877();
t_354 = __nm_cat(t_352, &*{t_353});
t_355 = v_350.f_0.f_0;
t_356 = __nm_cat(t_354, &*{t_355});
t_357 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_356)) };
r_358 = Tstd_Tuple2_19b4253f { f_0: t_357, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_362 = r_358;
} else {
t_359 = k_strata_kernel_transition_apply_change_fec3a354_u_k31dbc251();
t_360 = __nm_cat(t_359, &*{v_316.f_0});
t_361 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_360)) };
r_362 = Tstd_Tuple2_19b4253f { f_0: t_361, f_1: a0 };
}
r_882 = r_362;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_363 = __f0;
{ let __nm_s = a0.f_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
t_364 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
t_365 = k_std_map_empty_40674507();
t_366 = k_std_map_insert_80c0a0e4_u(t_364, t_365, v_363.f_0.clone(), v_363.clone());
r_370 = Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C1(t_366)) };
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_367 = __f0;
t_368 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
t_369 = k_std_map_insert_80c0a0e4_u(t_368, v_367, v_363.f_0.clone(), v_363.clone());
r_370 = Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C1(t_369)) };
}
_ => {
__nm_trap();
}
}
}
x_371 = r_370;
t_372 = k_strata_kernel_transition_apply_change_fec3a354_u_ke19707ea();
t_373 = v_363.f_0.f_0;
t_374 = __nm_cat(t_372, &*{t_373});
t_375 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_374)) };
t_376 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: x_371, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_882 = Tstd_Tuple2_19b4253f { f_0: t_375, f_1: t_376 };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_377 = __f0;
{ let __nm_s = a0.f_12.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3723395b::C0 => {
r_380 = k_strata_kernel_transition_apply_change_fec3a354_u_k5a9f77b2();
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_378 = __f0.clone();
t_379 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
r_380 = k_std_map_get_086d788b_u(t_379, v_378, v_377.clone());
}
_ => {
__nm_trap();
}
}
}
x_381 = r_380;
{ let __nm_s = a0.f_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_389 = k_strata_kernel_transition_apply_change_fec3a354_u_kfb4cd3b8();
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_382 = __f0;
t_383 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
x_384 = k_std_map_remove_d0bd5da1_u(t_383, v_382, v_377.clone());
t_385 = k_std_map_size_cb0e5958(x_384.clone());
t_386 = Big::S(0i64);
t_387 = __nm_beq(t_385, t_386);
if (t_387) != 0 {
r_388 = k_strata_kernel_transition_apply_change_fec3a354_u_kfb4cd3b8();
} else {
r_388 = Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C1(x_384)) };
}
r_389 = r_388;
}
_ => {
__nm_trap();
}
}
}
x_390 = r_389;
{ let __nm_s = x_381;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_113152d7::C0 => {
t_391 = k_strata_kernel_transition_apply_change_fec3a354_u_k5a8b0308();
t_392 = __nm_cat(t_391, &*{v_377.f_0});
t_393 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_392)) };
t_394 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: x_390, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_400 = Tstd_Tuple2_19b4253f { f_0: t_393, f_1: t_394 };
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
v_395 = __f0;
t_396 = k_strata_kernel_transition_apply_change_fec3a354_u_k910969a8();
t_397 = __nm_cat(t_396, &*{v_377.f_0});
t_398 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_397)) };
t_399 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: x_390, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_400 = Tstd_Tuple2_19b4253f { f_0: t_398, f_1: t_399 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_400;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_401 = __f0;
v_402 = __f1;
t_403 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_401.clone());
{ let __nm_s = t_403;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_404 = __f0;
{ let __nm_s = v_404.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c9be13ba::C0 => {
t_405 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_406 = k_std_map_empty_74140bed();
t_407 = k_std_map_insert_15326956_u(t_405, t_406, v_402.f_0.clone(), v_402.clone());
r_411 = Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C1(t_407)) };
}
__nm_Tstd_Option_c9be13ba::C1(__f0) => {
v_408 = __f0;
t_409 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_410 = k_std_map_insert_15326956_u(t_409, v_408, v_402.f_0.clone(), v_402.clone());
r_411 = Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C1(t_410)) };
}
_ => {
__nm_trap();
}
}
}
x_412 = r_411;
x_413 = Tstrata_types_ObjectTypeDef { f_0: v_404.f_0, f_1: v_404.f_1, f_2: v_404.f_2, f_3: v_404.f_3, f_4: v_404.f_4, f_5: v_404.f_5, f_6: v_404.f_6, f_7: v_404.f_7, f_8: x_412, f_9: v_404.f_9, f_10: v_404.f_10 };
x_414 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_401.clone(), x_413);
t_415 = k_strata_kernel_transition_apply_change_fec3a354_u_ka86825df();
t_416 = __nm_cat(t_415, &*{v_401.f_0});
t_417 = k_strata_kernel_transition_apply_change_fec3a354_u_kbad1f2ba();
t_418 = __nm_cat(t_416, &*{t_417});
t_419 = v_402.f_0.f_0;
t_420 = __nm_cat(t_418, &*{t_419});
t_421 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_420)) };
r_424 = Tstd_Tuple2_19b4253f { f_0: t_421, f_1: x_414 };
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_422 = __f0;
t_423 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_422)) };
r_424 = Tstd_Tuple2_19b4253f { f_0: t_423, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_424;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_425 = __f0;
v_426 = __f1;
t_427 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_425.clone());
{ let __nm_s = t_427;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_428 = __f0;
{ let __nm_s = v_428.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c9be13ba::C0 => {
r_431 = k_strata_kernel_transition_apply_change_fec3a354_u_k5d570ab3();
}
__nm_Tstd_Option_c9be13ba::C1(__f0) => {
v_429 = __f0.clone();
t_430 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
r_431 = k_std_map_get_ef65bc55_u(t_430, v_429, v_426.clone());
}
_ => {
__nm_trap();
}
}
}
x_432 = r_431;
{ let __nm_s = v_428.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c9be13ba::C0 => {
r_440 = k_strata_kernel_transition_apply_change_fec3a354_u_k8c41b6b5();
}
__nm_Tstd_Option_c9be13ba::C1(__f0) => {
v_433 = __f0;
t_434 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
x_435 = k_std_map_remove_2919062d_u(t_434, v_433, v_426.clone());
t_436 = k_std_map_size_bda0d391(x_435.clone());
t_437 = Big::S(0i64);
t_438 = __nm_beq(t_436, t_437);
if (t_438) != 0 {
r_439 = k_strata_kernel_transition_apply_change_fec3a354_u_k8c41b6b5();
} else {
r_439 = Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C1(x_435)) };
}
r_440 = r_439;
}
_ => {
__nm_trap();
}
}
}
x_441 = r_440;
x_442 = Tstrata_types_ObjectTypeDef { f_0: v_428.f_0, f_1: v_428.f_1, f_2: v_428.f_2, f_3: v_428.f_3, f_4: v_428.f_4, f_5: v_428.f_5, f_6: v_428.f_6, f_7: v_428.f_7, f_8: x_441, f_9: v_428.f_9, f_10: v_428.f_10 };
x_443 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_425.clone(), x_442);
{ let __nm_s = x_432;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6ec737ea::C0 => {
t_444 = k_strata_kernel_transition_apply_change_fec3a354_u_k7b1d74d2();
t_445 = __nm_cat(t_444, &*{v_425.f_0});
t_446 = k_strata_kernel_transition_apply_change_fec3a354_u_kbad1f2ba();
t_447 = __nm_cat(t_445, &*{t_446});
t_448 = __nm_cat(t_447, &*{v_426.f_0});
t_449 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_448)) };
r_457 = Tstd_Tuple2_19b4253f { f_0: t_449, f_1: x_443 };
}
__nm_Tstd_Option_6ec737ea::C1(__f0) => {
v_450 = __f0;
t_451 = k_strata_kernel_transition_apply_change_fec3a354_u_kbb6ee87f();
t_452 = __nm_cat(t_451, &*{v_425.f_0});
t_453 = k_strata_kernel_transition_apply_change_fec3a354_u_kbad1f2ba();
t_454 = __nm_cat(t_452, &*{t_453});
t_455 = __nm_cat(t_454, &*{v_426.f_0});
t_456 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_455)) };
r_457 = Tstd_Tuple2_19b4253f { f_0: t_456, f_1: x_443 };
}
_ => {
__nm_trap();
}
}
}
r_460 = r_457;
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_458 = __f0;
t_459 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_458)) };
r_460 = Tstd_Tuple2_19b4253f { f_0: t_459, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_460;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_461 = __f0;
t_462 = k_strata_kernel_settings_apply_define_dee309ea_u(a0, v_461);
t_463 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_462.f_0)) };
r_882 = Tstd_Tuple2_19b4253f { f_0: t_463, f_1: t_462.f_1 };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_464 = __f0;
t_465 = k_strata_kernel_settings_apply_remove_481ecef8_u(a0, v_464);
{ let __nm_s = t_465.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_466 = __f0;
t_467 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_466)) };
r_470 = Tstd_Tuple2_19b4253f { f_0: t_467, f_1: t_465.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_468 = __f0;
t_469 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_468)) };
r_470 = Tstd_Tuple2_19b4253f { f_0: t_469, f_1: t_465.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_470;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_471 = __f0;
t_472 = k_strata_kernel_capabilities_apply_define_3e7651a4_u(a0, v_471);
t_473 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_472.f_0)) };
r_882 = Tstd_Tuple2_19b4253f { f_0: t_473, f_1: t_472.f_1 };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_474 = __f0;
t_475 = k_strata_kernel_capabilities_apply_remove_3d6bf36a_u(a0, v_474);
{ let __nm_s = t_475.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_476 = __f0;
t_477 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_476)) };
r_480 = Tstd_Tuple2_19b4253f { f_0: t_477, f_1: t_475.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_478 = __f0;
t_479 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_478)) };
r_480 = Tstd_Tuple2_19b4253f { f_0: t_479, f_1: t_475.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_480;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_481 = __f0;
t_482 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C28(v_481)) };
t_483 = k_strata_kernel_ledger_apply_change_83412a87_u(a0, t_482);
{ let __nm_s = t_483.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_484 = __f0;
t_485 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_484)) };
r_488 = Tstd_Tuple2_19b4253f { f_0: t_485, f_1: t_483.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_486 = __f0;
t_487 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_486)) };
r_488 = Tstd_Tuple2_19b4253f { f_0: t_487, f_1: t_483.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_488;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_489 = __f0;
t_490 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C29(v_489)) };
t_491 = k_strata_kernel_ledger_apply_change_83412a87_u(a0, t_490);
{ let __nm_s = t_491.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_492 = __f0;
t_493 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_492)) };
r_496 = Tstd_Tuple2_19b4253f { f_0: t_493, f_1: t_491.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_494 = __f0;
t_495 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_494)) };
r_496 = Tstd_Tuple2_19b4253f { f_0: t_495, f_1: t_491.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_496;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_497 = __f0;
t_498 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C30(v_497)) };
t_499 = k_strata_kernel_ledger_apply_change_83412a87_u(a0, t_498);
{ let __nm_s = t_499.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_500 = __f0;
t_501 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_500)) };
r_504 = Tstd_Tuple2_19b4253f { f_0: t_501, f_1: t_499.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_502 = __f0;
t_503 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_502)) };
r_504 = Tstd_Tuple2_19b4253f { f_0: t_503, f_1: t_499.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_504;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_505 = __f0;
t_506 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C31(v_505)) };
t_507 = k_strata_kernel_ledger_apply_change_83412a87_u(a0, t_506);
{ let __nm_s = t_507.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_508 = __f0;
t_509 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_508)) };
r_512 = Tstd_Tuple2_19b4253f { f_0: t_509, f_1: t_507.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_510 = __f0;
t_511 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_510)) };
r_512 = Tstd_Tuple2_19b4253f { f_0: t_511, f_1: t_507.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_512;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_513 = __f0;
v_514 = __f1;
t_515 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C32(v_513, v_514)) };
t_516 = k_strata_kernel_object_meta_apply_d9188353_u(a0, t_515);
{ let __nm_s = t_516.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_517 = __f0;
t_518 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_517)) };
r_521 = Tstd_Tuple2_19b4253f { f_0: t_518, f_1: t_516.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_519 = __f0;
t_520 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_519)) };
r_521 = Tstd_Tuple2_19b4253f { f_0: t_520, f_1: t_516.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_521;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_522 = __f0;
t_523 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C33(v_522)) };
t_524 = k_strata_kernel_object_meta_apply_d9188353_u(a0, t_523);
{ let __nm_s = t_524.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_525 = __f0;
t_526 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_525)) };
r_529 = Tstd_Tuple2_19b4253f { f_0: t_526, f_1: t_524.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_527 = __f0;
t_528 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_527)) };
r_529 = Tstd_Tuple2_19b4253f { f_0: t_528, f_1: t_524.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_529;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_530 = __f0;
v_531 = __f1;
t_532 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C34(v_530, v_531)) };
t_533 = k_strata_kernel_object_meta_apply_d9188353_u(a0, t_532);
{ let __nm_s = t_533.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_534 = __f0;
t_535 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_534)) };
r_538 = Tstd_Tuple2_19b4253f { f_0: t_535, f_1: t_533.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_536 = __f0;
t_537 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_536)) };
r_538 = Tstd_Tuple2_19b4253f { f_0: t_537, f_1: t_533.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_538;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_539 = __f0;
t_540 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C35(v_539)) };
t_541 = k_strata_kernel_object_meta_apply_d9188353_u(a0, t_540);
{ let __nm_s = t_541.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_542 = __f0;
t_543 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_542)) };
r_546 = Tstd_Tuple2_19b4253f { f_0: t_543, f_1: t_541.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_544 = __f0;
t_545 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_544)) };
r_546 = Tstd_Tuple2_19b4253f { f_0: t_545, f_1: t_541.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_546;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_547 = __f0;
v_548 = __f1;
t_549 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C36(v_547, v_548)) };
t_550 = k_strata_kernel_object_meta_apply_d9188353_u(a0, t_549);
{ let __nm_s = t_550.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_551 = __f0;
t_552 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_551)) };
r_555 = Tstd_Tuple2_19b4253f { f_0: t_552, f_1: t_550.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_553 = __f0;
t_554 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_553)) };
r_555 = Tstd_Tuple2_19b4253f { f_0: t_554, f_1: t_550.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_555;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_556 = __f0;
t_557 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C37(v_556)) };
t_558 = k_strata_kernel_object_meta_apply_d9188353_u(a0, t_557);
{ let __nm_s = t_558.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_559 = __f0;
t_560 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_559)) };
r_563 = Tstd_Tuple2_19b4253f { f_0: t_560, f_1: t_558.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_561 = __f0;
t_562 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_561)) };
r_563 = Tstd_Tuple2_19b4253f { f_0: t_562, f_1: t_558.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_563;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_564 = __f0;
v_565 = __f1;
t_566 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C38(v_564, v_565)) };
t_567 = k_strata_kernel_object_meta_apply_d9188353_u(a0, t_566);
{ let __nm_s = t_567.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_568 = __f0;
t_569 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_568)) };
r_572 = Tstd_Tuple2_19b4253f { f_0: t_569, f_1: t_567.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_570 = __f0;
t_571 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_570)) };
r_572 = Tstd_Tuple2_19b4253f { f_0: t_571, f_1: t_567.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_572;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_573 = __f0;
t_574 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C39(v_573)) };
t_575 = k_strata_kernel_object_meta_apply_d9188353_u(a0, t_574);
{ let __nm_s = t_575.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_576 = __f0;
t_577 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_576)) };
r_580 = Tstd_Tuple2_19b4253f { f_0: t_577, f_1: t_575.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_578 = __f0;
t_579 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_578)) };
r_580 = Tstd_Tuple2_19b4253f { f_0: t_579, f_1: t_575.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_580;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_581 = __f0;
v_582 = __f1;
t_583 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C40(v_581, v_582)) };
t_584 = k_strata_kernel_object_meta_apply_d9188353_u(a0, t_583);
{ let __nm_s = t_584.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_585 = __f0;
t_586 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_585)) };
r_589 = Tstd_Tuple2_19b4253f { f_0: t_586, f_1: t_584.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_587 = __f0;
t_588 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_587)) };
r_589 = Tstd_Tuple2_19b4253f { f_0: t_588, f_1: t_584.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_589;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_590 = __f0;
t_591 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C41(v_590)) };
t_592 = k_strata_kernel_object_meta_apply_d9188353_u(a0, t_591);
{ let __nm_s = t_592.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_593 = __f0;
t_594 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_593)) };
r_597 = Tstd_Tuple2_19b4253f { f_0: t_594, f_1: t_592.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_595 = __f0;
t_596 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_595)) };
r_597 = Tstd_Tuple2_19b4253f { f_0: t_596, f_1: t_592.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_597;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_598 = __f0;
t_599 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C42(v_598)) };
t_600 = k_strata_kernel_templates_apply_4ca7377d_u(a0, t_599);
{ let __nm_s = t_600.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_601 = __f0;
t_602 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_601)) };
r_605 = Tstd_Tuple2_19b4253f { f_0: t_602, f_1: t_600.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_603 = __f0;
t_604 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_603)) };
r_605 = Tstd_Tuple2_19b4253f { f_0: t_604, f_1: t_600.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_605;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_606 = __f0;
t_607 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C43(v_606)) };
t_608 = k_strata_kernel_templates_apply_4ca7377d_u(a0, t_607);
{ let __nm_s = t_608.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_609 = __f0;
t_610 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_609)) };
r_613 = Tstd_Tuple2_19b4253f { f_0: t_610, f_1: t_608.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_611 = __f0;
t_612 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_611)) };
r_613 = Tstd_Tuple2_19b4253f { f_0: t_612, f_1: t_608.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_613;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_614 = __f0;
t_615 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C44(v_614)) };
t_616 = k_strata_kernel_templates_apply_4ca7377d_u(a0, t_615);
{ let __nm_s = t_616.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_617 = __f0;
t_618 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_617)) };
r_621 = Tstd_Tuple2_19b4253f { f_0: t_618, f_1: t_616.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_619 = __f0;
t_620 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_619)) };
r_621 = Tstd_Tuple2_19b4253f { f_0: t_620, f_1: t_616.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_621;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_622 = __f0;
t_623 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C45(v_622)) };
t_624 = k_strata_kernel_templates_apply_4ca7377d_u(a0, t_623);
{ let __nm_s = t_624.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_625 = __f0;
t_626 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_625)) };
r_629 = Tstd_Tuple2_19b4253f { f_0: t_626, f_1: t_624.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_627 = __f0;
t_628 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_627)) };
r_629 = Tstd_Tuple2_19b4253f { f_0: t_628, f_1: t_624.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_629;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_630 = __f0;
t_631 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C46(v_630)) };
t_632 = k_strata_kernel_templates_apply_4ca7377d_u(a0, t_631);
{ let __nm_s = t_632.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_633 = __f0;
t_634 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_633)) };
r_637 = Tstd_Tuple2_19b4253f { f_0: t_634, f_1: t_632.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_635 = __f0;
t_636 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_635)) };
r_637 = Tstd_Tuple2_19b4253f { f_0: t_636, f_1: t_632.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_637;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_638 = __f0;
t_639 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C47(v_638)) };
t_640 = k_strata_kernel_templates_apply_4ca7377d_u(a0, t_639);
{ let __nm_s = t_640.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_641 = __f0;
t_642 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_641)) };
r_645 = Tstd_Tuple2_19b4253f { f_0: t_642, f_1: t_640.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_643 = __f0;
t_644 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_643)) };
r_645 = Tstd_Tuple2_19b4253f { f_0: t_644, f_1: t_640.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_645;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_646 = __f0;
t_647 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C48(v_646)) };
t_648 = k_strata_kernel_products_apply_ae07703d_u(a0, t_647);
{ let __nm_s = t_648.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_649 = __f0;
t_650 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_649)) };
r_653 = Tstd_Tuple2_19b4253f { f_0: t_650, f_1: t_648.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_651 = __f0;
t_652 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_651)) };
r_653 = Tstd_Tuple2_19b4253f { f_0: t_652, f_1: t_648.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_653;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_654 = __f0;
t_655 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C49(v_654)) };
t_656 = k_strata_kernel_products_apply_ae07703d_u(a0, t_655);
{ let __nm_s = t_656.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_657 = __f0;
t_658 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_657)) };
r_661 = Tstd_Tuple2_19b4253f { f_0: t_658, f_1: t_656.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_659 = __f0;
t_660 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_659)) };
r_661 = Tstd_Tuple2_19b4253f { f_0: t_660, f_1: t_656.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_661;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_662 = __f0;
v_663 = __f1;
t_664 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C50(v_662, v_663)) };
t_665 = k_strata_kernel_search_apply_95751212_u(a0, t_664);
{ let __nm_s = t_665.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_666 = __f0;
t_667 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_666)) };
r_670 = Tstd_Tuple2_19b4253f { f_0: t_667, f_1: t_665.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_668 = __f0;
t_669 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_668)) };
r_670 = Tstd_Tuple2_19b4253f { f_0: t_669, f_1: t_665.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_670;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_671 = __f0;
t_672 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C51(v_671)) };
t_673 = k_strata_kernel_search_apply_95751212_u(a0, t_672);
{ let __nm_s = t_673.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_674 = __f0;
t_675 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_674)) };
r_678 = Tstd_Tuple2_19b4253f { f_0: t_675, f_1: t_673.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_676 = __f0;
t_677 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_676)) };
r_678 = Tstd_Tuple2_19b4253f { f_0: t_677, f_1: t_673.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_678;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_679 = __f0;
t_680 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C52(v_679)) };
t_681 = k_strata_kernel_object_meta_apply_d9188353_u(a0, t_680);
{ let __nm_s = t_681.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_682 = __f0;
t_683 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_682)) };
r_686 = Tstd_Tuple2_19b4253f { f_0: t_683, f_1: t_681.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_684 = __f0;
t_685 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_684)) };
r_686 = Tstd_Tuple2_19b4253f { f_0: t_685, f_1: t_681.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_686;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_687 = __f0;
v_688 = __f1;
v_689 = __f2;
t_690 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C53(v_687.clone(), v_688.clone(), v_689.clone())) };
t_691 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u(t_690, a0);
{ let __nm_s = t_691.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af8d8444::C0(__f0) => {
v_692 = __f0;
t_693 = k_strata_kernel_object_meta_object_e137fa90_u(t_691.f_1.clone(), v_687.clone());
{ let __nm_s = t_693;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_694 = __f0;
t_695 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_696 = k_std_map_get_57f6cd71_u(t_695, v_694.f_2.clone(), v_688.clone());
{ let __nm_s = t_696;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_697 = k_strata_kernel_transition_apply_change_fec3a354_u_k64c7498d();
t_698 = __nm_cat(t_697, &*{v_687.f_0});
t_699 = k_strata_kernel_transition_apply_change_fec3a354_u_kbad1f2ba();
t_700 = __nm_cat(t_698, &*{t_699});
t_701 = __nm_cat(t_700, &*{v_688.f_0});
t_702 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_701)) };
r_720 = Tstd_Tuple2_19b4253f { f_0: t_702, f_1: t_691.f_1 };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_703 = __f0;
t_704 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_705 = k_std_map_remove_d05eee02_u(t_704, v_694.f_2, v_688.clone());
x_706 = Tstrata_types_FieldDef { f_0: v_689.clone(), f_1: v_703.f_1, f_2: v_703.f_2, f_3: v_703.f_3, f_4: v_703.f_4, f_5: v_703.f_5, f_6: v_703.f_6, f_7: v_703.f_7, f_8: v_703.f_8, f_9: v_703.f_9 };
t_707 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_708 = k_std_map_insert_26864234_u(t_707, x_705, v_689.clone(), x_706);
x_709 = Tstrata_types_ObjectTypeDef { f_0: v_694.f_0, f_1: v_694.f_1, f_2: x_708, f_3: v_694.f_3, f_4: v_694.f_4, f_5: v_694.f_5, f_6: v_694.f_6, f_7: v_694.f_7, f_8: v_694.f_8, f_9: v_694.f_9, f_10: v_694.f_10 };
x_710 = k_strata_kernel_object_meta_object_put_948b4a5b_u(t_691.f_1, v_687.clone(), x_709);
t_711 = k_strata_kernel_transition_apply_change_fec3a354_u_kcbc3ea33();
t_712 = __nm_cat(t_711, &*{v_687.f_0});
t_713 = k_strata_kernel_transition_apply_change_fec3a354_u_kbad1f2ba();
t_714 = __nm_cat(t_712, &*{t_713});
t_715 = __nm_cat(t_714, &*{v_688.f_0});
t_716 = k_strata_kernel_transition_apply_change_fec3a354_u_k172f885a();
t_717 = __nm_cat(t_715, &*{t_716});
t_718 = __nm_cat(t_717, &*{v_689.f_0});
t_719 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_718)) };
r_720 = Tstd_Tuple2_19b4253f { f_0: t_719, f_1: x_710 };
}
_ => {
__nm_trap();
}
}
}
r_723 = r_720;
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_721 = __f0;
t_722 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_721)) };
r_723 = Tstd_Tuple2_19b4253f { f_0: t_722, f_1: t_691.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_726 = r_723;
}
__nm_Tstrata_types_Result_af8d8444::C1(__f0) => {
v_724 = __f0;
t_725 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_724)) };
r_726 = Tstd_Tuple2_19b4253f { f_0: t_725, f_1: t_691.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_726;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_727 = __f0;
v_728 = __f1;
v_729 = __f2;
v_730 = __f3;
t_731 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C54(v_727.clone(), v_728.clone(), v_729.clone(), v_730.clone())) };
t_732 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u(t_731, a0);
{ let __nm_s = t_732.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af8d8444::C0(__f0) => {
v_733 = __f0;
t_734 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_735 = t_732.f_1.f_1.clone();
t_736 = k_std_map_get_72d7be2b_u(t_734, t_735, v_727.clone());
{ let __nm_s = t_736;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_745 = k_strata_kernel_transition_apply_change_fec3a354_u_k8fe50b5f();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_737 = __f0;
t_738 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_739 = k_std_map_get_57f6cd71_u(t_738, v_737.f_2, v_729.clone());
{ let __nm_s = t_739;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_744 = k_strata_kernel_transition_apply_change_fec3a354_u_k8fe50b5f();
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_740 = __f0;
t_741 = k_strata_kernel_types_FieldType_ref_target_01044950(v_740.f_2);
{ let __nm_s = t_741;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_743 = k_strata_kernel_transition_apply_change_fec3a354_u_k8fe50b5f();
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_742 = __f0;
r_743 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_742.f_0)) };
}
_ => {
__nm_trap();
}
}
}
r_744 = r_743;
}
_ => {
__nm_trap();
}
}
}
r_745 = r_744;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_745;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
t_746 = k_strata_kernel_transition_apply_change_fec3a354_u_kbad1f2ba();
t_747 = __nm_cat(v_727.f_0, &*{t_746});
t_748 = __nm_cat(t_747, &*{v_729.f_0});
t_749 = k_strata_kernel_transition_apply_change_fec3a354_u_ke3343e98();
t_750 = __nm_cat(t_748, &*{t_749});
t_751 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_750)) };
r_797 = Tstd_Tuple2_19b4253f { f_0: t_751, f_1: t_732.f_1 };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_752 = __f0;
t_753 = k_strata_kernel_object_meta_object_e137fa90_u(t_732.f_1.clone(), v_727.clone());
{ let __nm_s = t_753;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_754 = __f0;
t_755 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_756 = k_std_map_get_57f6cd71_u(t_755, v_754.f_2.clone(), v_728.clone());
{ let __nm_s = t_756;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_757 = k_strata_kernel_transition_apply_change_fec3a354_u_k64c7498d();
t_758 = __nm_cat(t_757, &*{v_727.f_0});
t_759 = k_strata_kernel_transition_apply_change_fec3a354_u_kbad1f2ba();
t_760 = __nm_cat(t_758, &*{t_759});
t_761 = __nm_cat(t_760, &*{v_728.f_0});
t_762 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_761)) };
r_793 = Tstd_Tuple2_19b4253f { f_0: t_762, f_1: t_732.f_1 };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_763 = __f0;
t_764 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_765 = k_std_map_remove_d05eee02_u(t_764, v_754.f_2, v_728.clone());
x_766 = Tstrata_types_ObjectTypeDef { f_0: v_754.f_0, f_1: v_754.f_1, f_2: x_765, f_3: v_754.f_3, f_4: v_754.f_4, f_5: v_754.f_5, f_6: v_754.f_6, f_7: v_754.f_7, f_8: v_754.f_8, f_9: v_754.f_9, f_10: v_754.f_10 };
x_767 = k_strata_kernel_object_meta_object_put_948b4a5b_u(t_732.f_1, v_727.clone(), x_766);
t_768 = k_strata_kernel_object_meta_object_e137fa90_u(x_767.clone(), v_752.clone());
{ let __nm_s = t_768;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_769 = __f0;
t_770 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_771 = k_strata_kernel_rewrite_moved_def_4230bcf2_u(v_763, v_730.clone());
x_772 = k_std_map_insert_26864234_u(t_770, v_769.f_2, v_730.clone(), t_771);
x_773 = Tstrata_types_ObjectTypeDef { f_0: v_769.f_0, f_1: v_769.f_1, f_2: x_772, f_3: v_769.f_3, f_4: v_769.f_4, f_5: v_769.f_5, f_6: v_769.f_6, f_7: v_769.f_7, f_8: v_769.f_8, f_9: v_769.f_9, f_10: v_769.f_10 };
x_774 = k_strata_kernel_object_meta_object_put_948b4a5b_u(x_767, v_752.clone(), x_773);
t_775 = k_strata_kernel_transition_apply_change_fec3a354_u_k838cd2c7();
t_776 = __nm_cat(t_775, &*{v_727.f_0});
t_777 = k_strata_kernel_transition_apply_change_fec3a354_u_kbad1f2ba();
t_778 = __nm_cat(t_776, &*{t_777});
t_779 = __nm_cat(t_778, &*{v_728.f_0});
t_780 = k_strata_kernel_transition_apply_change_fec3a354_u_k172f885a();
t_781 = __nm_cat(t_779, &*{t_780});
t_782 = __nm_cat(t_781, &*{v_752.f_0});
t_783 = k_strata_kernel_transition_apply_change_fec3a354_u_kbad1f2ba();
t_784 = __nm_cat(t_782, &*{t_783});
t_785 = __nm_cat(t_784, &*{v_730.f_0});
t_786 = k_strata_kernel_transition_apply_change_fec3a354_u_k19689f41();
t_787 = __nm_cat(t_785, &*{t_786});
t_788 = __nm_cat(t_787, &*{v_729.f_0});
t_789 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_788)) };
r_792 = Tstd_Tuple2_19b4253f { f_0: t_789, f_1: x_774 };
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_790 = __f0;
t_791 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_790)) };
r_792 = Tstd_Tuple2_19b4253f { f_0: t_791, f_1: x_767 };
}
_ => {
__nm_trap();
}
}
}
r_793 = r_792;
}
_ => {
__nm_trap();
}
}
}
r_796 = r_793;
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_794 = __f0;
t_795 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_794)) };
r_796 = Tstd_Tuple2_19b4253f { f_0: t_795, f_1: t_732.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_797 = r_796;
}
_ => {
__nm_trap();
}
}
}
r_800 = r_797;
}
__nm_Tstrata_types_Result_af8d8444::C1(__f0) => {
v_798 = __f0;
t_799 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_798)) };
r_800 = Tstd_Tuple2_19b4253f { f_0: t_799, f_1: t_732.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_800;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_801 = __f0;
v_802 = __f1;
v_803 = __f2;
v_804 = __f3;
v_805 = __f4;
v_806 = __f5;
t_807 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_801.clone());
{ let __nm_s = t_807;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_808 = __f0;
t_809 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_810 = k_std_map_get_57f6cd71_u(t_809, v_808.f_2.clone(), v_802.clone());
{ let __nm_s = t_810;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_811 = k_strata_kernel_transition_apply_change_fec3a354_u_k64c7498d();
t_812 = __nm_cat(t_811, &*{v_801.f_0});
t_813 = k_strata_kernel_transition_apply_change_fec3a354_u_kbad1f2ba();
t_814 = __nm_cat(t_812, &*{t_813});
t_815 = __nm_cat(t_814, &*{v_802.f_0});
t_816 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_815)) };
r_829 = Tstd_Tuple2_19b4253f { f_0: t_816, f_1: a0 };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_817 = __f0;
x_818 = Tstrata_types_FieldDef { f_0: v_817.f_0, f_1: v_817.f_1, f_2: v_803, f_3: v_817.f_3, f_4: v_817.f_4, f_5: v_817.f_5, f_6: v_817.f_6, f_7: v_817.f_7, f_8: v_817.f_8, f_9: v_817.f_9 };
t_819 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_820 = k_std_map_insert_26864234_u(t_819, v_808.f_2, v_802.clone(), x_818);
x_821 = Tstrata_types_ObjectTypeDef { f_0: v_808.f_0, f_1: v_808.f_1, f_2: x_820, f_3: v_808.f_3, f_4: v_808.f_4, f_5: v_808.f_5, f_6: v_808.f_6, f_7: v_808.f_7, f_8: v_808.f_8, f_9: v_808.f_9, f_10: v_808.f_10 };
x_822 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_801.clone(), x_821);
t_823 = k_strata_kernel_transition_apply_change_fec3a354_u_k079bc81b();
t_824 = __nm_cat(t_823, &*{v_801.f_0});
t_825 = k_strata_kernel_transition_apply_change_fec3a354_u_kbad1f2ba();
t_826 = __nm_cat(t_824, &*{t_825});
t_827 = __nm_cat(t_826, &*{v_802.f_0});
t_828 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_827)) };
r_829 = Tstd_Tuple2_19b4253f { f_0: t_828, f_1: x_822 };
}
_ => {
__nm_trap();
}
}
}
r_832 = r_829;
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_830 = __f0;
t_831 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_830)) };
r_832 = Tstd_Tuple2_19b4253f { f_0: t_831, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_832;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_833 = __f0;
v_834 = __f1;
t_835 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C56(v_833, v_834)) };
t_836 = k_strata_kernel_ui_apply_a2dce99c_u(a0, t_835);
{ let __nm_s = t_836.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_837 = __f0;
t_838 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_837)) };
r_841 = Tstd_Tuple2_19b4253f { f_0: t_838, f_1: t_836.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_839 = __f0;
t_840 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_839)) };
r_841 = Tstd_Tuple2_19b4253f { f_0: t_840, f_1: t_836.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_841;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_842 = __f0;
t_843 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C57(v_842)) };
t_844 = k_strata_kernel_ui_apply_a2dce99c_u(a0, t_843);
{ let __nm_s = t_844.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_845 = __f0;
t_846 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_845)) };
r_849 = Tstd_Tuple2_19b4253f { f_0: t_846, f_1: t_844.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_847 = __f0;
t_848 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_847)) };
r_849 = Tstd_Tuple2_19b4253f { f_0: t_848, f_1: t_844.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_849;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_850 = __f0;
t_851 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C58(v_850)) };
t_852 = k_strata_kernel_holds_apply_6e433a96_u(a0, t_851);
{ let __nm_s = t_852.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_853 = __f0;
t_854 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_853)) };
r_857 = Tstd_Tuple2_19b4253f { f_0: t_854, f_1: t_852.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_855 = __f0;
t_856 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_855)) };
r_857 = Tstd_Tuple2_19b4253f { f_0: t_856, f_1: t_852.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_857;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_858 = __f0;
t_859 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C59(v_858)) };
t_860 = k_strata_kernel_holds_apply_6e433a96_u(a0, t_859);
{ let __nm_s = t_860.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_861 = __f0;
t_862 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_861)) };
r_865 = Tstd_Tuple2_19b4253f { f_0: t_862, f_1: t_860.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_863 = __f0;
t_864 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_863)) };
r_865 = Tstd_Tuple2_19b4253f { f_0: t_864, f_1: t_860.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_865;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_866 = __f0;
t_867 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C60(v_866)) };
t_868 = k_strata_kernel_duties_apply_7a459ef0_u(a0, t_867);
{ let __nm_s = t_868.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_869 = __f0;
t_870 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_869)) };
r_873 = Tstd_Tuple2_19b4253f { f_0: t_870, f_1: t_868.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_871 = __f0;
t_872 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_871)) };
r_873 = Tstd_Tuple2_19b4253f { f_0: t_872, f_1: t_868.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_873;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_874 = __f0;
t_875 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C61(v_874)) };
t_876 = k_strata_kernel_duties_apply_7a459ef0_u(a0, t_875);
{ let __nm_s = t_876.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_877 = __f0;
t_878 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_877)) };
r_881 = Tstd_Tuple2_19b4253f { f_0: t_878, f_1: t_876.f_1 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_879 = __f0;
t_880 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_879)) };
r_881 = Tstd_Tuple2_19b4253f { f_0: t_880, f_1: t_876.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_882 = r_881;
}
_ => {
__nm_trap();
}
}
}
return r_882;
}

pub fn k_strata_kernel_transition_duplicate_pair_0bd8848e_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_UniqueDef) -> Tstrata_types_Result_6575a2b8 {
let mut t_0: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_1: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_2: Tstd_Tuple2_aeaa66a0 = Tstd_Tuple2_aeaa66a0::__nm_zero();
let mut t_3: Tstd_Tuple2_aeaa66a0 = Tstd_Tuple2_aeaa66a0::__nm_zero();
let mut t_4: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut v_8: Tstd_Tuple2_9d87aac3 = Tstd_Tuple2_9d87aac3::__nm_zero();
let mut r_9: u8 = 0u8;
let mut t_10: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_11: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut t_16: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_17: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_19: Arc<dyn Fn(Tstrata_types_Value) -> u8> = (Arc::new(|_p0: Tstrata_types_Value| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>);
let mut t_20: u8 = 0u8;
let mut t_21: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_22: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Value>>| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>);
let mut t_23: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_24: Tstd_Option_0bd44c96 = Tstd_Option_0bd44c96::__nm_zero();
let mut t_25: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_26: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Value>>| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>);
let mut t_27: Tstd_Map_dcadc397 = Tstd_Map_dcadc397::__nm_zero();
let mut v_28: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_29: Tstd_Tuple2_9d87aac3 = Tstd_Tuple2_9d87aac3::__nm_zero();
let mut t_30: Tstd_Option_0bd44c96 = Tstd_Option_0bd44c96::__nm_zero();
let mut r_31: Tstd_Tuple2_aeaa66a0 = Tstd_Tuple2_aeaa66a0::__nm_zero();
let mut r_32: Tstd_Tuple2_aeaa66a0 = Tstd_Tuple2_aeaa66a0::__nm_zero();
let mut r_33: Tstd_Tuple2_aeaa66a0 = Tstd_Tuple2_aeaa66a0::__nm_zero();
let mut v_34: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_35: Tstrata_types_Result_6575a2b8 = Tstrata_types_Result_6575a2b8::__nm_zero();
t_0 = k_strata_kernel_rules_Lookup_all_of_217610a1_u(a0, a1);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_1 = __f0;
t_2 = k_strata_kernel_transition_duplicate_pair_0bd8848e_u_kf19dc3f9();
t_3 = t_2;
t_5 = 0u64;
t_6 = (v_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.transition.duplicate_pair");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = v_1[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0bd44c96::C0 => {
r_9 = 0u8;
}
__nm_Tstd_Option_0bd44c96::C1(__f0) => {
v_8 = __f0.clone();
r_9 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_9) != 0 {
r_33 = t_3;
} else {
t_10 = k_strata_kernel_transition_duplicate_pair_0bd8848e_u_k42e1a05b();
t_11 = t_10;
t_13 = 0u64;
t_14 = (a2.f_1.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.transition.duplicate_pair");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = a2.f_1[__nm_ix(t_13)].clone();
t_16 = k_strata_kernel_state_Record_get_4ef205d7_u(t_4.clone(), t_12);
{ let __v = t_16; __nm_push("strata.kernel.transition.duplicate_pair", &mut t_11, __v); }
t_13 = (t_13).wrapping_add(1u64);
}
x_17 = t_11;
t_19 = { (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_transition_duplicate_pair_0bd8848e_u_l_18(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
t_20 = k_std_array_any_8ead2542_u(t_19, x_17.clone());
if (t_20) != 0 {
r_32 = t_3;
} else {
t_21 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_22 = k_std_cmp_array_d35884dd(t_21);
t_23 = k_std_map_get_15a76b45_u(t_22, t_3.f_1.clone(), x_17.clone());
{ let __nm_s = t_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9c2dd50d::C0 => {
t_24 = k_strata_kernel_transition_duplicate_pair_0bd8848e_u_k5c6c9c51();
t_25 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_26 = k_std_cmp_array_d35884dd(t_25);
t_27 = k_std_map_insert_6c5bc50d_u(t_26, t_3.f_1, x_17, t_4.f_0);
r_31 = Tstd_Tuple2_aeaa66a0 { f_0: t_24, f_1: t_27 };
}
__nm_Tstd_Option_9c2dd50d::C1(__f0) => {
v_28 = __f0;
t_29 = Tstd_Tuple2_9d87aac3 { f_0: v_28, f_1: t_4.f_0 };
t_30 = Tstd_Option_0bd44c96 { v: Arc::new(__nm_Tstd_Option_0bd44c96::C1(t_29)) };
r_31 = Tstd_Tuple2_aeaa66a0 { f_0: t_30, f_1: t_3.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_32 = r_31;
}
r_33 = r_32;
}
t_3 = r_33;
t_5 = (t_5).wrapping_add(1u64);
}
r_35 = Tstrata_types_Result_6575a2b8 { v: Arc::new(__nm_Tstrata_types_Result_6575a2b8::C0(t_3.f_0)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_34 = __f0;
r_35 = Tstrata_types_Result_6575a2b8 { v: Arc::new(__nm_Tstrata_types_Result_6575a2b8::C1(v_34)) };
}
_ => {
__nm_trap();
}
}
}
return r_35;
}

fn k_strata_kernel_transition_duplicate_pair_0bd8848e_u_k42e1a05b__nm_init() -> Arc<Vec<Tstrata_types_Value>> {
return Arc::new(Vec::<Tstrata_types_Value>::new());
}

pub fn k_strata_kernel_transition_duplicate_pair_0bd8848e_u_k42e1a05b() -> Arc<Vec<Tstrata_types_Value>> { __nm_konst(10716832649372751838u64, "k_strata_kernel_transition_duplicate_pair_0bd8848e_u_k42e1a05b", k_strata_kernel_transition_duplicate_pair_0bd8848e_u_k42e1a05b__nm_init) }

fn k_strata_kernel_transition_duplicate_pair_0bd8848e_u_k5c6c9c51__nm_init() -> Tstd_Option_0bd44c96 {
return Tstd_Option_0bd44c96 { v: Arc::new(__nm_Tstd_Option_0bd44c96::C0) };
}

pub fn k_strata_kernel_transition_duplicate_pair_0bd8848e_u_k5c6c9c51() -> Tstd_Option_0bd44c96 { __nm_konst(18219638280882965643u64, "k_strata_kernel_transition_duplicate_pair_0bd8848e_u_k5c6c9c51", k_strata_kernel_transition_duplicate_pair_0bd8848e_u_k5c6c9c51__nm_init) }

fn k_strata_kernel_transition_duplicate_pair_0bd8848e_u_kf19dc3f9__nm_init() -> Tstd_Tuple2_aeaa66a0 {
let mut t_0: Tstd_Option_0bd44c96 = Tstd_Option_0bd44c96::__nm_zero();
let mut t_1: Tstd_Map_dcadc397 = Tstd_Map_dcadc397::__nm_zero();
t_0 = Tstd_Option_0bd44c96 { v: Arc::new(__nm_Tstd_Option_0bd44c96::C0) };
t_1 = k_std_map_empty_caf3bf6a();
return Tstd_Tuple2_aeaa66a0 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_transition_duplicate_pair_0bd8848e_u_kf19dc3f9() -> Tstd_Tuple2_aeaa66a0 { __nm_konst(17345189623325517193u64, "k_strata_kernel_transition_duplicate_pair_0bd8848e_u_kf19dc3f9", k_strata_kernel_transition_duplicate_pair_0bd8848e_u_kf19dc3f9__nm_init) }

pub fn k_strata_kernel_transition_duplicate_pair_0bd8848e_u_l_18(mut a0: Tstrata_types_Value) -> u8 {
return k_strata_kernel_types_Value_is_null_1f043704(a0);
}

fn k_strata_kernel_transition_plan_migration_8c767184_u_k5bbc3958__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_transition_plan_migration_8c767184_u_k5bbc3958() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(14778813949744052294u64, "k_strata_kernel_transition_plan_migration_8c767184_u_k5bbc3958", k_strata_kernel_transition_plan_migration_8c767184_u_k5bbc3958__nm_init) }

fn k_strata_kernel_transition_plan_migration_8c767184_u_k5e584b4e__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C18) };
}

pub fn k_strata_kernel_transition_plan_migration_8c767184_u_k5e584b4e() -> Tstrata_types_ErrorKind { __nm_konst(14536281646389784302u64, "k_strata_kernel_transition_plan_migration_8c767184_u_k5e584b4e", k_strata_kernel_transition_plan_migration_8c767184_u_k5e584b4e__nm_init) }

fn k_strata_kernel_transition_plan_migration_8c767184_u_k70a3d6e7__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_transition_plan_migration_8c767184_u_k70a3d6e7() -> Arc<Vec<Arc<String>>> { __nm_konst(13469386344965613014u64, "k_strata_kernel_transition_plan_migration_8c767184_u_k70a3d6e7", k_strata_kernel_transition_plan_migration_8c767184_u_k70a3d6e7__nm_init) }

fn k_strata_kernel_transition_plan_migration_8c767184_u_k73482e5a__nm_init() -> Arc<String> {
return Arc::new(String::from("schema:consistency"));
}

pub fn k_strata_kernel_transition_plan_migration_8c767184_u_k73482e5a() -> Arc<String> { __nm_konst(1909134829584247034u64, "k_strata_kernel_transition_plan_migration_8c767184_u_k73482e5a", k_strata_kernel_transition_plan_migration_8c767184_u_k73482e5a__nm_init) }

fn k_strata_kernel_transition_plan_migration_8c767184_u_ke7021bf7__nm_init() -> Tstd_Tuple3_9e400f66 {
let mut t_0: Big = Big::default();
let mut t_1: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_kernel_transition_Violation>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = Arc::new(Vec::<Tstd_Tuple2_2095af4f>::new());
t_2 = Arc::new(Vec::<Tstrata_kernel_transition_Violation>::new());
return Tstd_Tuple3_9e400f66 { f_0: t_0, f_1: t_1, f_2: t_2 };
}

pub fn k_strata_kernel_transition_plan_migration_8c767184_u_ke7021bf7() -> Tstd_Tuple3_9e400f66 { __nm_konst(4383824093735867078u64, "k_strata_kernel_transition_plan_migration_8c767184_u_ke7021bf7", k_strata_kernel_transition_plan_migration_8c767184_u_ke7021bf7__nm_init) }

pub fn k_strata_kernel_transition_plan_migration_8c767184_u_l_24(mut cp_25: Arc<Vec<Tstrata_types_ObjectTypeId>>, mut cp_32: Tstrata_types_TenantSchema, mut cp_39: Tstrata_types_TenantSchema, mut cp_41: Tstrata_kernel_rules_Lookup, mut cp_44: Tstd_Map_df6a16c2, mut cp_45: Tstrata_types_Timestamp, mut cp_46: Arc<Vec<Tstrata_types_SchemaChange>>, mut a0: Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a {
let mut t_26: Big = Big::default();
let mut t_27: u8 = 0u8;
let mut t_28: Tstd_Tuple2_8f05bd60 = Tstd_Tuple2_8f05bd60::__nm_zero();
let mut t_29: Big = Big::default();
let mut x_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_31: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_33: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: Tstd_Tuple3_9e400f66 = Tstd_Tuple3_9e400f66::__nm_zero();
let mut v_37: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_38: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_40: u8 = 0u8;
let mut t_42: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_43: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_47: Big = Big::default();
let mut t_48: Tstd_Tuple3_9e400f66 = Tstd_Tuple3_9e400f66::__nm_zero();
let mut v_49: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_50: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
let mut t_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: Tstd_Tuple3_9e400f66 = Tstd_Tuple3_9e400f66::__nm_zero();
let mut r_54: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
let mut r_55: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
let mut r_56: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
let mut slf: Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a> = (Arc::new(|_p0: Tstd_Tuple3_9e400f66| -> Tstrata_types_Result_54386b6a { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a>);
slf = { let __c0 = cp_25.clone(); let __c1 = cp_32.clone(); let __c2 = cp_39.clone(); let __c3 = cp_41.clone(); let __c4 = cp_44.clone(); let __c5 = cp_45.clone(); let __c6 = cp_46.clone(); (Arc::new(move |_a0: Tstd_Tuple3_9e400f66| -> Tstrata_types_Result_54386b6a { k_strata_kernel_transition_plan_migration_8c767184_u_l_24(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), __c6.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a>) };
t_26 = __nm_bofu((((cp_25.len() as u64)) as u128));
t_27 = __nm_ble(t_26, a0.f_0.clone());
if (t_27) != 0 {
t_28 = Tstd_Tuple2_8f05bd60 { f_0: a0.f_1, f_1: a0.f_2 };
r_56 = Tstrata_types_Result_54386b6a { v: Arc::new(__nm_Tstrata_types_Result_54386b6a::C0(t_28)) };
} else {
t_29 = __nm_bofu((((cp_25.len() as u64)) as u128));
if (((__nm_blt(a0.f_0.clone(), Big::S(0i64))) | (__nm_ble(t_29, a0.f_0.clone())))) != 0 {
__nm_fail("strata.kernel.transition.plan_migration", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_30 = {cp_25}[__nm_ix(((__nm_btos(a0.f_0.clone())) as u64))].clone();
t_31 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_33 = k_std_map_get_72d7be2b_u(t_31, cp_32.f_1.clone(), x_30.clone());
{ let __nm_s = t_33;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_34 = Big::S(1i64);
t_35 = __nm_badd(a0.f_0, t_34);
t_36 = Tstd_Tuple3_9e400f66 { f_0: t_35, f_1: a0.f_1, f_2: a0.f_2 };
r_55 = (&*(slf))(t_36);
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_37 = __f0;
t_38 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_40 = k_std_map_has_603daa88_u(t_38, cp_39.f_1, x_30.clone());
if (t_40) != 0 {
t_42 = k_strata_kernel_rules_Lookup_all_of_217610a1_u(cp_41.clone(), x_30.clone());
{ let __nm_s = t_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_43 = __f0;
t_47 = Big::S(0i64);
t_48 = Tstd_Tuple3_9e400f66 { f_0: t_47, f_1: a0.f_1, f_2: a0.f_2 };
r_50 = k_strata_kernel_transition_plan_migration__17594677_u(v_43, v_37, x_30, a0.f_0, slf, cp_44, cp_32, cp_45, cp_46, cp_41, t_48);
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_49 = __f0;
r_50 = Tstrata_types_Result_54386b6a { v: Arc::new(__nm_Tstrata_types_Result_54386b6a::C1(v_49)) };
}
_ => {
__nm_trap();
}
}
}
r_54 = r_50;
} else {
t_51 = Big::S(1i64);
t_52 = __nm_badd(a0.f_0, t_51);
t_53 = Tstd_Tuple3_9e400f66 { f_0: t_52, f_1: a0.f_1, f_2: a0.f_2 };
r_54 = (&*(slf))(t_53);
}
r_55 = r_54;
}
_ => {
__nm_trap();
}
}
}
r_56 = r_55;
}
return r_56;
}

pub fn k_strata_kernel_transition_plan_migration_8c767184_u_l_73(mut a0: Arc<String>) -> Tstrata_types_Check {
let mut t_74: Arc<String> = Arc::new(String::new());
t_74 = k_strata_kernel_transition_plan_migration_8c767184_u_k73482e5a();
return k_strata_kernel_intent_Check_fail_a37ca752_u(t_74, a0);
}

pub fn k_strata_kernel_transition_plan_migration__17594677_u(mut a0: Arc<Vec<Tstrata_types_Record>>, mut a1: Tstrata_types_ObjectTypeDef, mut a2: Tstrata_types_ObjectTypeId, mut a3: Big, mut a4: Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a>, mut a5: Tstd_Map_df6a16c2, mut a6: Tstrata_types_TenantSchema, mut a7: Tstrata_types_Timestamp, mut a8: Arc<Vec<Tstrata_types_SchemaChange>>, mut a9: Tstrata_kernel_rules_Lookup, mut a10: Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Tstd_Tuple3_9e400f66 = Tstd_Tuple3_9e400f66::__nm_zero();
let mut t_5: Big = Big::default();
let mut x_6: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_7: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_8: u64 = 0u64;
let mut x_9: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_10: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut v_11: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_12: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_13: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_14: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_15: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_16: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_17: Tstd_Option_d7450b5e = Tstd_Option_d7450b5e::__nm_zero();
let mut v_18: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_19: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_20: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_21: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_22: u64 = 0u64;
let mut t_23: u64 = 0u64;
let mut t_25: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut r_26: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_27: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_28: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_29: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_30: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_31: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_32: u64 = 0u64;
let mut t_33: u64 = 0u64;
let mut t_35: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_36: u8 = 0u8;
let mut t_37: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut r_38: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_39: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_40: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_41: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_42: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>);
let mut t_43: u8 = 0u8;
let mut x_44: u8 = 0u8;
let mut t_45: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_46: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>);
let mut t_47: u8 = 0u8;
let mut t_48: u64 = 0u64;
let mut r_49: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_50: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_51: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_52: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>);
let mut t_53: u8 = 0u8;
let mut t_54: Tstd_Tuple2_2095af4f = Tstd_Tuple2_2095af4f::__nm_zero();
let mut r_55: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut x_56: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut t_57: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_58: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_59: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut v_60: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_64: Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_dbd99d95| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>);
let mut t_65: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut x_66: u8 = 0u8;
let mut t_67: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_68: u64 = 0u64;
let mut r_69: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_70: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_71: Big = Big::default();
let mut t_72: Big = Big::default();
let mut t_73: Big = Big::default();
let mut t_74: Tstd_Tuple2_2095af4f = Tstd_Tuple2_2095af4f::__nm_zero();
let mut t_75: Big = Big::default();
let mut t_76: Tstd_Tuple2_2095af4f = Tstd_Tuple2_2095af4f::__nm_zero();
let mut r_77: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut r_78: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut x_79: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut t_80: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_81: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_82: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_83: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_84: Arc<Vec<Tstrata_kernel_transition_Violation>> = Arc::new(Vec::new());
let mut t_85: Tstrata_kernel_rules_Failure = Tstrata_kernel_rules_Failure::__nm_zero();
let mut t_86: u64 = 0u64;
let mut t_87: u64 = 0u64;
let mut t_89: Tstrata_kernel_transition_Violation = Tstrata_kernel_transition_Violation::__nm_zero();
let mut x_90: Arc<Vec<Tstrata_kernel_transition_Violation>> = Arc::new(Vec::new());
let mut t_91: Big = Big::default();
let mut t_92: Big = Big::default();
let mut t_93: Tstd_Tuple3_9e400f66 = Tstd_Tuple3_9e400f66::__nm_zero();
let mut v_94: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_95: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
let mut v_96: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_97: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
let mut v_98: Arc<String> = Arc::new(String::new());
let mut t_99: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_100: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_101: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
let mut r_102: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
let mut tcp_a0: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut tcp_a1: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut tcp_a2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut tcp_a3: Big = Big::default();
let mut tcp_a4: Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a> = (Arc::new(|_p0: Tstd_Tuple3_9e400f66| -> Tstrata_types_Result_54386b6a { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a>);
let mut tcp_a5: Tstd_Map_df6a16c2 = Tstd_Map_df6a16c2::__nm_zero();
let mut tcp_a6: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut tcp_a7: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut tcp_a8: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut tcp_a9: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut tcp_a10: Tstd_Tuple3_9e400f66 = Tstd_Tuple3_9e400f66::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.transition.plan_migration/loop2");
t_0 = __nm_bofu((((a0.len() as u64)) as u128));
t_1 = __nm_ble(t_0, a10.f_0.clone());
if (t_1) != 0 {
t_2 = Big::S(1i64);
t_3 = __nm_badd(a3, t_2);
t_4 = Tstd_Tuple3_9e400f66 { f_0: t_3, f_1: a10.f_1, f_2: a10.f_2 };
r_102 = (&*(a4))(t_4);
} else {
t_5 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a10.f_0.clone(), Big::S(0i64))) | (__nm_ble(t_5, a10.f_0.clone())))) != 0 {
__nm_fail("strata.kernel.transition.plan_migration/loop2", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_6 = a0[__nm_ix(((__nm_btos(a10.f_0.clone())) as u64))].clone();
x_7 = x_6.f_0.clone();
x_8 = x_6.f_2.clone();
x_9 = x_6.f_6.clone();
t_10 = k_strata_kernel_rewrite_carry_fields_53719a60_u(a8.clone(), a2.clone(), x_9.clone(), a7.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8ff63fca::C0(__f0) => {
v_11 = __f0;
t_12 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_13 = k_std_Tuple2_cmp_5f72b2af(t_12);
t_14 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_15 = (&*(t_13))(t_14);
t_16 = Tstd_Tuple2_da862ef4 { f_0: a2.clone(), f_1: x_7.clone() };
t_17 = k_std_map_get_d6db1857_u(t_15, a5.clone(), t_16);
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7450b5e::C0 => {
r_26 = v_11;
}
__nm_Tstd_Option_d7450b5e::C1(__f0) => {
v_18 = __f0;
t_19 = k_std_map_entries_53c3aff2(v_18);
t_20 = v_11;
t_22 = 0u64;
t_23 = (t_19.len() as u64);
'l_L_24: loop {
__nm_tick("strata.kernel.transition.plan_migration/loop2");
if ((((t_22) >= (t_23)) as u8)) != 0 {
break 'l_L_24;
} else {
}
t_21 = t_19[__nm_ix(t_22)].clone();
t_25 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_20 = k_std_map_insert_a112722b_u(t_25, t_20, t_21.f_0, t_21.f_1);
t_22 = (t_22).wrapping_add(1u64);
}
r_26 = t_20;
}
_ => {
__nm_trap();
}
}
}
x_27 = r_26;
t_28 = k_std_map_entries_53c3aff2(x_27);
t_29 = k_std_map_empty_4af37d18();
t_30 = t_29;
t_32 = 0u64;
t_33 = (t_28.len() as u64);
'l_L_34: loop {
__nm_tick("strata.kernel.transition.plan_migration/loop2");
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
t_31 = t_28[__nm_ix(t_32)].clone();
t_35 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_36 = k_std_map_has_e02d1ba1_u(t_35, a1.f_2.clone(), t_31.f_0.clone());
if (t_36) != 0 {
t_37 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_38 = k_std_map_insert_a112722b_u(t_37, t_30, t_31.f_0, t_31.f_1);
} else {
r_38 = t_30;
}
t_30 = r_38;
t_32 = (t_32).wrapping_add(1u64);
}
x_39 = t_30;
x_40 = k_strata_kernel_normalise_normalise_fields_03311fbe_u(a1.clone(), x_39);
t_41 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_42 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> u8> { k_strata_types_Value_eq_f48447d0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>) };
t_43 = k_std_Map_eq_827d1900_u(t_41, t_42, x_40.clone(), x_9.clone());
x_44 = ((t_43) ^ (1u8));
t_45 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_46 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> u8> { k_strata_types_Value_eq_f48447d0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>) };
t_47 = k_std_Map_eq_827d1900_u(t_45, t_46, x_40.clone(), x_9.clone());
if (t_47) != 0 {
r_49 = x_6.clone();
} else {
t_48 = (x_8).wrapping_add(1u64);
r_49 = Tstrata_types_Record { f_0: x_6.f_0.clone(), f_1: x_6.f_1.clone(), f_2: t_48, f_3: x_6.f_3.clone(), f_4: x_6.f_4.clone(), f_5: a7.clone(), f_6: x_40.clone() };
}
x_50 = r_49;
t_51 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_52 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> u8> { k_strata_types_Value_eq_f48447d0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>) };
t_53 = k_std_Map_eq_827d1900_u(t_51, t_52, x_40, x_9);
if (t_53) != 0 {
r_55 = a10.f_1;
} else {
t_54 = Tstd_Tuple2_2095af4f { f_0: x_6.clone(), f_1: x_50.clone() };
r_55 = { let mut __t = a10.f_1; let __v = t_54; __nm_push("strata.kernel.transition.plan_migration/loop2", &mut __t, __v); __t };
}
x_56 = r_55;
t_57 = k_strata_kernel_transition_plan_migration__17594677_u_k07d5b596();
t_58 = k_std_set_empty_1c7e9b02();
t_59 = k_strata_kernel_computed_values_d7eb0ede_u(a9.clone(), a1.clone(), x_50.clone(), t_57, t_58, a7.clone());
{ let __nm_s = t_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9baf6166::C0(__f0) => {
v_60 = __f0;
t_64 = { let __c0 = x_50.clone(); (Arc::new(move |_a0: Tstd_Tuple2_dbd99d95| -> u8 { k_strata_kernel_transition_plan_migration__17594677_u_l_61(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>) };
t_65 = k_std_map_entries_53c3aff2(v_60.clone());
x_66 = k_std_array_all_ed145705_u(t_64, t_65);
if (x_66) != 0 {
r_69 = x_50;
} else {
t_67 = k_strata_kernel_computed_store_9b29c6db_u(x_50, v_60);
t_68 = (x_8).wrapping_add(1u64);
r_69 = Tstrata_types_Record { f_0: t_67.f_0, f_1: t_67.f_1, f_2: t_68, f_3: t_67.f_3, f_4: t_67.f_4, f_5: a7.clone(), f_6: t_67.f_6 };
}
x_70 = r_69;
if (x_66) != 0 {
r_78 = x_56;
} else {
if (x_44) != 0 {
t_71 = __nm_bofu((((x_56.len() as u64)) as u128));
t_72 = Big::S(1i64);
t_73 = __nm_bsub(t_71, t_72);
t_74 = Tstd_Tuple2_2095af4f { f_0: x_6, f_1: x_70.clone() };
t_75 = __nm_bofu((((x_56.len() as u64)) as u128));
if (((__nm_blt(t_73.clone(), Big::S(0i64))) | (__nm_ble(t_75, t_73.clone())))) != 0 {
__nm_fail("strata.kernel.transition.plan_migration/loop2", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_77 = { let mut __t = x_56; let __i = __nm_ix(((__nm_btos(t_73)) as u64)); let __v = t_74; __nm_set("strata.kernel.transition.plan_migration/loop2", &mut __t, __i, __v); __t };
} else {
t_76 = Tstd_Tuple2_2095af4f { f_0: x_6, f_1: x_70.clone() };
r_77 = { let mut __t = x_56; let __v = t_76; __nm_push("strata.kernel.transition.plan_migration/loop2", &mut __t, __v); __t };
}
r_78 = r_77;
}
x_79 = r_78;
t_80 = k_strata_kernel_transition_plan_migration__17594677_u_k3646ca86();
t_81 = k_strata_kernel_transition_plan_migration__17594677_u_k07d5b596();
t_82 = k_strata_kernel_rules_validate_record_0aafab07_u(a9.clone(), a6.clone(), a1.clone(), x_70, t_80, t_81, a7.clone());
{ let __nm_s = t_82;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_83 = __f0;
t_84 = a10.f_2;
t_86 = 0u64;
t_87 = (v_83.f_1.len() as u64);
'l_L_88: loop {
__nm_tick("strata.kernel.transition.plan_migration/loop2");
if ((((t_86) >= (t_87)) as u8)) != 0 {
break 'l_L_88;
} else {
}
t_85 = v_83.f_1[__nm_ix(t_86)].clone();
t_89 = Tstrata_kernel_transition_Violation { f_0: a2.clone(), f_1: x_7.clone(), f_2: t_85.f_0, f_3: t_85.f_1 };
{ let __v = t_89; __nm_push("strata.kernel.transition.plan_migration/loop2", &mut t_84, __v); }
t_86 = (t_86).wrapping_add(1u64);
}
x_90 = t_84;
t_91 = Big::S(1i64);
t_92 = __nm_badd(a10.f_0, t_91);
t_93 = Tstd_Tuple3_9e400f66 { f_0: t_92, f_1: x_79, f_2: x_90 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = a5;
tcp_a6 = a6;
tcp_a7 = a7;
tcp_a8 = a8;
tcp_a9 = a9;
tcp_a10 = t_93;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
a6 = tcp_a6;
a7 = tcp_a7;
a8 = tcp_a8;
a9 = tcp_a9;
a10 = tcp_a10;
continue 'l_tail;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_94 = __f0;
r_95 = Tstrata_types_Result_54386b6a { v: Arc::new(__nm_Tstrata_types_Result_54386b6a::C1(v_94)) };
}
_ => {
__nm_trap();
}
}
}
r_97 = r_95;
}
__nm_Tstrata_types_Result_9baf6166::C1(__f0) => {
v_96 = __f0;
r_97 = Tstrata_types_Result_54386b6a { v: Arc::new(__nm_Tstrata_types_Result_54386b6a::C1(v_96)) };
}
_ => {
__nm_trap();
}
}
}
r_101 = r_97;
}
__nm_Tstrata_types_Result_8ff63fca::C1(__f0) => {
v_98 = __f0;
t_99 = k_strata_kernel_transition_plan_migration__17594677_u_kdc24fee7();
t_100 = k_strata_kernel_intent_DomainError_new_996df661_u(t_99, v_98);
r_101 = Tstrata_types_Result_54386b6a { v: Arc::new(__nm_Tstrata_types_Result_54386b6a::C1(t_100)) };
}
_ => {
__nm_trap();
}
}
}
r_102 = r_101;
}
return r_102;
}
}

fn k_strata_kernel_transition_plan_migration__17594677_u_k07d5b596__nm_init() -> Tstrata_types_Principal {
return Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) };
}

pub fn k_strata_kernel_transition_plan_migration__17594677_u_k07d5b596() -> Tstrata_types_Principal { __nm_konst(16862088643251579176u64, "k_strata_kernel_transition_plan_migration__17594677_u_k07d5b596", k_strata_kernel_transition_plan_migration__17594677_u_k07d5b596__nm_init) }

fn k_strata_kernel_transition_plan_migration__17594677_u_k3646ca86__nm_init() -> Tstd_Option_f8e46209 {
return Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}

pub fn k_strata_kernel_transition_plan_migration__17594677_u_k3646ca86() -> Tstd_Option_f8e46209 { __nm_konst(12571399941539504369u64, "k_strata_kernel_transition_plan_migration__17594677_u_k3646ca86", k_strata_kernel_transition_plan_migration__17594677_u_k3646ca86__nm_init) }

fn k_strata_kernel_transition_plan_migration__17594677_u_kdc24fee7__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C19) };
}

pub fn k_strata_kernel_transition_plan_migration__17594677_u_kdc24fee7() -> Tstrata_types_ErrorKind { __nm_konst(8329224638720933330u64, "k_strata_kernel_transition_plan_migration__17594677_u_kdc24fee7", k_strata_kernel_transition_plan_migration__17594677_u_kdc24fee7__nm_init) }

pub fn k_strata_kernel_transition_plan_migration__17594677_u_l_61(mut cp_62: Tstrata_types_Record, mut a0: Tstd_Tuple2_dbd99d95) -> u8 {
let mut t_63: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_63 = k_strata_kernel_state_Record_get_4ef205d7_u(cp_62, a0.f_0);
return k_strata_types_Value_eq_f48447d0_u(t_63, a0.f_1);
}

pub fn k_strata_kernel_transition_plan_migration__1be6636f_u(mut a0: Arc<Vec<Tstrata_types_SchemaChange>>, mut a1: Tstd_Tuple4_28195099) -> Tstrata_types_Result_0a4d4b50 {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Tstd_Tuple3_d6c8d38b = Tstd_Tuple3_d6c8d38b::__nm_zero();
let mut t_3: Big = Big::default();
let mut x_4: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut x_5: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_6: Arc<String> = Arc::new(String::new());
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_11: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_13: Tstd_Tuple4_28195099 = Tstd_Tuple4_28195099::__nm_zero();
let mut v_14: Arc<String> = Arc::new(String::new());
let mut t_15: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_16: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_19: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_20: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_21: Tstrata_types_Result_0a4d4b50 = Tstrata_types_Result_0a4d4b50::__nm_zero();
let mut r_22: Tstrata_types_Result_0a4d4b50 = Tstrata_types_Result_0a4d4b50::__nm_zero();
let mut tcp_a0: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut tcp_a1: Tstd_Tuple4_28195099 = Tstd_Tuple4_28195099::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.transition.plan_migration/loop0");
t_0 = __nm_bofu((((a0.len() as u64)) as u128));
t_1 = __nm_ble(t_0, a1.f_0.clone());
if (t_1) != 0 {
t_2 = Tstd_Tuple3_d6c8d38b { f_0: a1.f_1, f_1: a1.f_2, f_2: a1.f_3 };
r_22 = Tstrata_types_Result_0a4d4b50 { v: Arc::new(__nm_Tstrata_types_Result_0a4d4b50::C0(t_2)) };
} else {
t_3 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.f_0.clone(), Big::S(0i64))) | (__nm_ble(t_3, a1.f_0.clone())))) != 0 {
__nm_fail("strata.kernel.transition.plan_migration/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_4 = a0[__nm_ix(((__nm_btos(a1.f_0.clone())) as u64))].clone();
x_5 = k_strata_kernel_transition_apply_change_fec3a354_u(a1.f_1, x_4);
{ let __nm_s = x_5.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_6 = __f0;
t_7 = Big::S(1i64);
t_8 = __nm_badd(a1.f_0, t_7);
t_9 = k_strata_kernel_transition_plan_migration__1be6636f_u_kafe77fd0();
t_10 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_9, v_6.clone());
t_11 = { let mut __t = a1.f_2; let __v = t_10; __nm_push("strata.kernel.transition.plan_migration/loop0", &mut __t, __v); __t };
t_12 = { let mut __t = a1.f_3; let __v = v_6; __nm_push("strata.kernel.transition.plan_migration/loop0", &mut __t, __v); __t };
t_13 = Tstd_Tuple4_28195099 { f_0: t_8, f_1: x_5.f_1, f_2: t_11, f_3: t_12 };
tcp_a0 = a0;
tcp_a1 = t_13;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_14 = __f0;
t_15 = k_strata_kernel_transition_plan_migration__1be6636f_u_kd5e6dd14();
t_16 = k_strata_kernel_intent_DomainError_new_996df661_u(t_15, v_14.clone());
t_17 = k_strata_kernel_transition_plan_migration__1be6636f_u_kafe77fd0();
t_18 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_17, v_14);
t_19 = { let mut __t = a1.f_2; let __v = t_18; __nm_push("strata.kernel.transition.plan_migration/loop0", &mut __t, __v); __t };
t_20 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_16, t_19);
r_21 = Tstrata_types_Result_0a4d4b50 { v: Arc::new(__nm_Tstrata_types_Result_0a4d4b50::C1(t_20)) };
}
_ => {
__nm_trap();
}
}
}
r_22 = r_21;
}
return r_22;
}
}

fn k_strata_kernel_transition_plan_migration__1be6636f_u_kafe77fd0__nm_init() -> Arc<String> {
return Arc::new(String::from("schema:change"));
}

pub fn k_strata_kernel_transition_plan_migration__1be6636f_u_kafe77fd0() -> Arc<String> { __nm_konst(8994999947124675336u64, "k_strata_kernel_transition_plan_migration__1be6636f_u_kafe77fd0", k_strata_kernel_transition_plan_migration__1be6636f_u_kafe77fd0__nm_init) }

fn k_strata_kernel_transition_plan_migration__1be6636f_u_kd5e6dd14__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C18) };
}

pub fn k_strata_kernel_transition_plan_migration__1be6636f_u_kd5e6dd14() -> Tstrata_types_ErrorKind { __nm_konst(2082731387992111562u64, "k_strata_kernel_transition_plan_migration__1be6636f_u_kd5e6dd14", k_strata_kernel_transition_plan_migration__1be6636f_u_kd5e6dd14__nm_init) }

pub fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Tstrata_types_Check>>, mut a2: Tstrata_types_TenantSchema, mut a3: Arc<Vec<Tstrata_types_SchemaChange>>, mut a4: Tstrata_kernel_rules_Lookup, mut a5: Tstd_Tuple2_4275d891) -> Tstrata_types_Result_bf6b37d9 {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut x_3: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Arc<String> = Arc::new(String::new());
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_16: Arc<String> = Arc::new(String::new());
let mut v_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_18: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_19: u8 = 0u8;
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_23: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_24: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_33: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_34: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_35: Big = Big::default();
let mut t_36: Big = Big::default();
let mut t_37: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_38: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_42: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_43: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_44: Big = Big::default();
let mut t_45: Big = Big::default();
let mut t_46: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_47: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_48: Big = Big::default();
let mut t_49: Big = Big::default();
let mut t_50: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_51: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_52: Big = Big::default();
let mut t_53: Big = Big::default();
let mut t_54: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_55: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_56: Big = Big::default();
let mut t_57: Big = Big::default();
let mut t_58: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_59: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_60: Big = Big::default();
let mut t_61: Big = Big::default();
let mut t_62: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_63: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_64: Big = Big::default();
let mut t_65: Big = Big::default();
let mut t_66: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_67: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_68: Big = Big::default();
let mut t_69: Big = Big::default();
let mut t_70: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_71: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_72: Big = Big::default();
let mut t_73: Big = Big::default();
let mut t_74: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_75: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_76: Big = Big::default();
let mut t_77: Big = Big::default();
let mut t_78: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_79: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_80: Big = Big::default();
let mut t_81: Big = Big::default();
let mut t_82: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_83: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_84: Big = Big::default();
let mut t_85: Big = Big::default();
let mut t_86: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_87: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_88: Big = Big::default();
let mut t_89: Big = Big::default();
let mut t_90: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_91: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_92: Big = Big::default();
let mut t_93: Big = Big::default();
let mut t_94: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_95: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_96: Big = Big::default();
let mut t_97: Big = Big::default();
let mut t_98: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_99: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_100: Big = Big::default();
let mut t_101: Big = Big::default();
let mut t_102: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_103: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_104: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_105: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_106: u8 = 0u8;
let mut t_107: u8 = 0u8;
let mut t_108: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_109: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>>>);
let mut t_110: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_111: Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8e4bc183| -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>>);
let mut t_112: Tstd_Tuple2_8e4bc183 = Tstd_Tuple2_8e4bc183::__nm_zero();
let mut t_113: u8 = 0u8;
let mut t_114: u8 = 0u8;
let mut t_115: Big = Big::default();
let mut t_116: Big = Big::default();
let mut t_117: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut t_118: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_119: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>>>);
let mut t_120: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_121: Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8e4bc183| -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>>);
let mut t_122: Tstd_Tuple2_8e4bc183 = Tstd_Tuple2_8e4bc183::__nm_zero();
let mut x_123: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_124: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_125: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_126: Big = Big::default();
let mut t_127: Big = Big::default();
let mut t_128: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_129: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_130: Big = Big::default();
let mut t_131: Big = Big::default();
let mut t_132: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_133: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut t_134: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_135: Tstd_Option_6ec737ea = Tstd_Option_6ec737ea::__nm_zero();
let mut t_136: Big = Big::default();
let mut t_137: Big = Big::default();
let mut t_138: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_139: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_140: Tstrata_types_Result_6575a2b8 = Tstrata_types_Result_6575a2b8::__nm_zero();
let mut v_141: Tstd_Option_0bd44c96 = Tstd_Option_0bd44c96::__nm_zero();
let mut t_142: Big = Big::default();
let mut t_143: Big = Big::default();
let mut t_144: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_145: Tstd_Tuple2_9d87aac3 = Tstd_Tuple2_9d87aac3::__nm_zero();
let mut t_146: Arc<String> = Arc::new(String::new());
let mut t_147: Arc<String> = Arc::new(String::new());
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Arc<String> = Arc::new(String::new());
let mut t_150: Arc<String> = Arc::new(String::new());
let mut x_151: Arc<String> = Arc::new(String::new());
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: u64 = 0u64;
let mut t_154: Big = Big::default();
let mut t_155: Arc<String> = Arc::new(String::new());
let mut t_156: Arc<String> = Arc::new(String::new());
let mut t_157: Arc<String> = Arc::new(String::new());
let mut t_158: Arc<String> = Arc::new(String::new());
let mut t_159: u64 = 0u64;
let mut t_160: Big = Big::default();
let mut t_161: Arc<String> = Arc::new(String::new());
let mut t_162: Arc<String> = Arc::new(String::new());
let mut t_163: Arc<String> = Arc::new(String::new());
let mut t_164: Arc<String> = Arc::new(String::new());
let mut t_165: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_166: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_167: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_168: u64 = 0u64;
let mut t_169: u64 = 0u64;
let mut v_171: Arc<String> = Arc::new(String::new());
let mut t_172: Arc<String> = Arc::new(String::new());
let mut t_173: Arc<String> = Arc::new(String::new());
let mut t_174: Arc<String> = Arc::new(String::new());
let mut r_175: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_176: Arc<String> = Arc::new(String::new());
let mut r_177: Arc<String> = Arc::new(String::new());
let mut x_178: Arc<String> = Arc::new(String::new());
let mut t_179: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_180: Arc<String> = Arc::new(String::new());
let mut t_181: Arc<String> = Arc::new(String::new());
let mut t_182: Arc<String> = Arc::new(String::new());
let mut t_183: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_184: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_185: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_186: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_187: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_188: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_189: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_190: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_191: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_192: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_193: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_194: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_195: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_196: Big = Big::default();
let mut t_197: Big = Big::default();
let mut t_198: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_199: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_200: Big = Big::default();
let mut t_201: Big = Big::default();
let mut t_202: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_203: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_204: Big = Big::default();
let mut t_205: Big = Big::default();
let mut t_206: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_207: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_208: Big = Big::default();
let mut t_209: Big = Big::default();
let mut t_210: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_211: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_212: Big = Big::default();
let mut t_213: Big = Big::default();
let mut t_214: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_215: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_216: Big = Big::default();
let mut t_217: Big = Big::default();
let mut t_218: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_219: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_220: Big = Big::default();
let mut t_221: Big = Big::default();
let mut t_222: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_223: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_224: Big = Big::default();
let mut t_225: Big = Big::default();
let mut t_226: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_227: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_228: Big = Big::default();
let mut t_229: Big = Big::default();
let mut t_230: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_231: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_232: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_233: Big = Big::default();
let mut t_234: Big = Big::default();
let mut t_235: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_236: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_237: Big = Big::default();
let mut t_238: Big = Big::default();
let mut t_239: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_240: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_241: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_242: Big = Big::default();
let mut t_243: Big = Big::default();
let mut t_244: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_245: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_246: Big = Big::default();
let mut t_247: Big = Big::default();
let mut t_248: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_249: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_250: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_251: Big = Big::default();
let mut t_252: Big = Big::default();
let mut t_253: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_254: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_255: Big = Big::default();
let mut t_256: Big = Big::default();
let mut t_257: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_258: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_259: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_260: Big = Big::default();
let mut t_261: Big = Big::default();
let mut t_262: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_263: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_264: Big = Big::default();
let mut t_265: Big = Big::default();
let mut t_266: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_267: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_268: u8 = 0u8;
let mut t_269: Big = Big::default();
let mut t_270: Big = Big::default();
let mut t_271: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_272: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_273: Big = Big::default();
let mut t_274: Big = Big::default();
let mut t_275: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_276: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_277: Big = Big::default();
let mut t_278: Big = Big::default();
let mut t_279: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_280: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_281: Big = Big::default();
let mut t_282: Big = Big::default();
let mut t_283: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_284: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_285: Big = Big::default();
let mut t_286: Big = Big::default();
let mut t_287: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_288: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_289: Big = Big::default();
let mut t_290: Big = Big::default();
let mut t_291: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_292: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_293: Big = Big::default();
let mut t_294: Big = Big::default();
let mut t_295: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_296: Arc<String> = Arc::new(String::new());
let mut t_297: Big = Big::default();
let mut t_298: Big = Big::default();
let mut t_299: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_300: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_301: Big = Big::default();
let mut t_302: Big = Big::default();
let mut t_303: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_304: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_305: Big = Big::default();
let mut t_306: Big = Big::default();
let mut t_307: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_308: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_309: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_310: Big = Big::default();
let mut t_311: Big = Big::default();
let mut t_312: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_313: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_314: Big = Big::default();
let mut t_315: Big = Big::default();
let mut t_316: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_317: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_318: Big = Big::default();
let mut t_319: Big = Big::default();
let mut t_320: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_321: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_322: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_323: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_324: Big = Big::default();
let mut t_325: Big = Big::default();
let mut t_326: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_327: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_328: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_329: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_330: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_331: Big = Big::default();
let mut t_332: Big = Big::default();
let mut t_333: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_334: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_335: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_336: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_337: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_338: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_339: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_340: Big = Big::default();
let mut t_341: Big = Big::default();
let mut t_342: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_343: Arc<String> = Arc::new(String::new());
let mut v_344: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_345: Big = Big::default();
let mut t_346: Big = Big::default();
let mut t_347: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_348: Arc<String> = Arc::new(String::new());
let mut t_349: Big = Big::default();
let mut t_350: Big = Big::default();
let mut t_351: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_352: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_353: Big = Big::default();
let mut t_354: Big = Big::default();
let mut t_355: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_356: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_357: Big = Big::default();
let mut t_358: Big = Big::default();
let mut t_359: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_360: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_361: Big = Big::default();
let mut t_362: Big = Big::default();
let mut t_363: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_364: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_365: Big = Big::default();
let mut t_366: Big = Big::default();
let mut t_367: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut r_368: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_369: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut tcp_a0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut tcp_a1: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut tcp_a2: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut tcp_a3: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut tcp_a4: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut tcp_a5: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.transition.plan_migration/loop1");
t_0 = __nm_bofu((((a3.len() as u64)) as u128));
t_1 = __nm_ble(t_0, a5.f_0.clone());
if (t_1) != 0 {
r_369 = k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kbdb037f9();
} else {
t_2 = __nm_bofu((((a3.len() as u64)) as u128));
if (((__nm_blt(a5.f_0.clone(), Big::S(0i64))) | (__nm_ble(t_2, a5.f_0.clone())))) != 0 {
__nm_fail("strata.kernel.transition.plan_migration/loop1", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_3 = a3[__nm_ix(((__nm_btos(a5.f_0.clone())) as u64))].clone();
{ let __nm_s = x_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_4 = __f0;
v_5 = __f1;
t_6 = Big::S(1i64);
t_7 = __nm_badd(a5.f_0, t_6);
t_8 = Tstd_Tuple2_4275d891 { f_0: t_7, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_8;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_9 = __f0;
v_10 = __f1;
t_11 = Big::S(1i64);
t_12 = __nm_badd(a5.f_0, t_11);
t_13 = Tstd_Tuple2_4275d891 { f_0: t_12, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_13;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_14 = __f0;
v_15 = __f1;
v_16 = __f2;
v_17 = __f3;
v_18 = __f4;
v_19 = __f5;
t_20 = Big::S(1i64);
t_21 = __nm_badd(a5.f_0, t_20);
t_22 = Tstd_Tuple2_4275d891 { f_0: t_21, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_22;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_23 = __f0;
v_24 = __f1;
t_25 = Big::S(1i64);
t_26 = __nm_badd(a5.f_0, t_25);
t_27 = Tstd_Tuple2_4275d891 { f_0: t_26, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_27;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_28 = __f0;
v_29 = __f1;
t_30 = Big::S(1i64);
t_31 = __nm_badd(a5.f_0, t_30);
t_32 = Tstd_Tuple2_4275d891 { f_0: t_31, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_32;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_33 = __f0;
v_34 = __f1;
t_35 = Big::S(1i64);
t_36 = __nm_badd(a5.f_0, t_35);
t_37 = Tstd_Tuple2_4275d891 { f_0: t_36, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_37;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_38 = __f0;
t_39 = Big::S(1i64);
t_40 = __nm_badd(a5.f_0, t_39);
t_41 = Tstd_Tuple2_4275d891 { f_0: t_40, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_41;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_42 = __f0;
v_43 = __f1;
t_44 = Big::S(1i64);
t_45 = __nm_badd(a5.f_0, t_44);
t_46 = Tstd_Tuple2_4275d891 { f_0: t_45, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_46;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_47 = __f0;
t_48 = Big::S(1i64);
t_49 = __nm_badd(a5.f_0, t_48);
t_50 = Tstd_Tuple2_4275d891 { f_0: t_49, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_50;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_51 = __f0;
t_52 = Big::S(1i64);
t_53 = __nm_badd(a5.f_0, t_52);
t_54 = Tstd_Tuple2_4275d891 { f_0: t_53, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_54;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_55 = __f0;
t_56 = Big::S(1i64);
t_57 = __nm_badd(a5.f_0, t_56);
t_58 = Tstd_Tuple2_4275d891 { f_0: t_57, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_58;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_59 = __f0;
t_60 = Big::S(1i64);
t_61 = __nm_badd(a5.f_0, t_60);
t_62 = Tstd_Tuple2_4275d891 { f_0: t_61, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_62;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_63 = __f0;
t_64 = Big::S(1i64);
t_65 = __nm_badd(a5.f_0, t_64);
t_66 = Tstd_Tuple2_4275d891 { f_0: t_65, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_66;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_67 = __f0;
t_68 = Big::S(1i64);
t_69 = __nm_badd(a5.f_0, t_68);
t_70 = Tstd_Tuple2_4275d891 { f_0: t_69, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_70;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_71 = __f0;
t_72 = Big::S(1i64);
t_73 = __nm_badd(a5.f_0, t_72);
t_74 = Tstd_Tuple2_4275d891 { f_0: t_73, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_74;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_75 = __f0;
t_76 = Big::S(1i64);
t_77 = __nm_badd(a5.f_0, t_76);
t_78 = Tstd_Tuple2_4275d891 { f_0: t_77, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_78;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_79 = __f0;
t_80 = Big::S(1i64);
t_81 = __nm_badd(a5.f_0, t_80);
t_82 = Tstd_Tuple2_4275d891 { f_0: t_81, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_82;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_83 = __f0;
t_84 = Big::S(1i64);
t_85 = __nm_badd(a5.f_0, t_84);
t_86 = Tstd_Tuple2_4275d891 { f_0: t_85, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_86;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_87 = __f0;
t_88 = Big::S(1i64);
t_89 = __nm_badd(a5.f_0, t_88);
t_90 = Tstd_Tuple2_4275d891 { f_0: t_89, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_90;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_91 = __f0;
t_92 = Big::S(1i64);
t_93 = __nm_badd(a5.f_0, t_92);
t_94 = Tstd_Tuple2_4275d891 { f_0: t_93, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_94;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_95 = __f0;
t_96 = Big::S(1i64);
t_97 = __nm_badd(a5.f_0, t_96);
t_98 = Tstd_Tuple2_4275d891 { f_0: t_97, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_98;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_99 = __f0;
t_100 = Big::S(1i64);
t_101 = __nm_badd(a5.f_0, t_100);
t_102 = Tstd_Tuple2_4275d891 { f_0: t_101, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_102;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_103 = __f0;
v_104 = __f1;
t_105 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_106 = k_std_map_has_603daa88_u(t_105, a2.f_1.clone(), v_103.clone());
t_107 = ((t_106) ^ (1u8));
t_108 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_109 = k_std_Tuple2_cmp_f1d7ef96(t_108);
t_110 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_111 = (&*(t_109))(t_110);
t_112 = Tstd_Tuple2_8e4bc183 { f_0: v_103.clone(), f_1: v_104.f_0.clone() };
t_113 = k_std_set_has_4a22a819_u(t_111, a5.f_1.clone(), t_112);
t_114 = ((t_107) | (t_113));
if (t_114) != 0 {
t_115 = Big::S(1i64);
t_116 = __nm_badd(a5.f_0, t_115);
t_117 = Tstd_Tuple2_4275d891 { f_0: t_116, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_117;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
} else {
t_118 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_119 = k_std_Tuple2_cmp_f1d7ef96(t_118);
t_120 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_121 = (&*(t_119))(t_120);
t_122 = Tstd_Tuple2_8e4bc183 { f_0: v_103.clone(), f_1: v_104.f_0.clone() };
x_123 = k_std_set_insert_9f66e4b5_u(t_121, a5.f_1, t_122);
t_124 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_125 = k_std_map_get_72d7be2b_u(t_124, a0.f_1.clone(), v_103.clone());
{ let __nm_s = t_125;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_126 = Big::S(1i64);
t_127 = __nm_badd(a5.f_0, t_126);
t_128 = Tstd_Tuple2_4275d891 { f_0: t_127, f_1: x_123 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_128;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_129 = __f0;
{ let __nm_s = v_129.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c9be13ba::C0 => {
t_130 = Big::S(1i64);
t_131 = __nm_badd(a5.f_0, t_130);
t_132 = Tstd_Tuple2_4275d891 { f_0: t_131, f_1: x_123 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_132;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Option_c9be13ba::C1(__f0) => {
v_133 = __f0;
t_134 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_135 = k_std_map_get_ef65bc55_u(t_134, v_133, v_104.f_0);
{ let __nm_s = t_135;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6ec737ea::C0 => {
t_136 = Big::S(1i64);
t_137 = __nm_badd(a5.f_0, t_136);
t_138 = Tstd_Tuple2_4275d891 { f_0: t_137, f_1: x_123 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_138;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Option_6ec737ea::C1(__f0) => {
v_139 = __f0;
t_140 = k_strata_kernel_transition_duplicate_pair_0bd8848e_u(a4.clone(), v_103.clone(), v_139.clone());
{ let __nm_s = t_140;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6575a2b8::C0(__f0) => {
v_141 = __f0;
{ let __nm_s = v_141;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0bd44c96::C0 => {
t_142 = Big::S(1i64);
t_143 = __nm_badd(a5.f_0, t_142);
t_144 = Tstd_Tuple2_4275d891 { f_0: t_143, f_1: x_123 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_144;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Option_0bd44c96::C1(__f0) => {
v_145 = __f0;
t_146 = k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kcdebe92b();
t_147 = __nm_cat(t_146, &*{v_103.f_0});
t_148 = k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k85d4bb0b();
t_149 = __nm_cat(t_147, &*{t_148});
t_150 = v_139.f_0.f_0;
x_151 = __nm_cat(t_149, &*{t_150});
t_152 = k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k0d3be017();
t_153 = v_145.f_0.f_0;
t_154 = __nm_bofu(((t_153) as u128));
t_155 = __nm_bdec(t_154);
t_156 = __nm_cat(t_152, &*{t_155});
t_157 = k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k7c6c4c0e();
t_158 = __nm_cat(t_156, &*{t_157});
t_159 = v_145.f_1.f_0;
t_160 = __nm_bofu(((t_159) as u128));
t_161 = __nm_bdec(t_160);
t_162 = __nm_cat(t_158, &*{t_161});
t_163 = k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kce7e9ae5();
t_164 = __nm_cat(t_162, &*{t_163});
t_165 = k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kd71a37b4();
t_166 = t_165;
t_168 = 0u64;
t_169 = (v_139.f_1.len() as u64);
'l_L_170: loop {
__nm_tick("strata.kernel.transition.plan_migration/loop1");
if ((((t_168) >= (t_169)) as u8)) != 0 {
break 'l_L_170;
} else {
}
t_167 = v_139.f_1[__nm_ix(t_168)].clone();
{ let __nm_s = t_166;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_175 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_167.f_0)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_171 = __f0;
t_172 = k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k1217c2b5();
t_173 = __nm_cat(t_172, &*{t_167.f_0});
t_174 = __nm_cat(v_171, &*{t_173});
r_175 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_174)) };
}
_ => {
__nm_trap();
}
}
}
t_166 = r_175;
t_168 = (t_168).wrapping_add(1u64);
}
{ let __nm_s = t_166;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_177 = k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kc4916041();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_176 = __f0;
r_177 = v_176;
}
_ => {
__nm_trap();
}
}
}
x_178 = __nm_cat(t_164, &*{r_177});
t_179 = k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kbb9210ae();
t_180 = k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k35eff0c9();
t_181 = __nm_cat(x_151.clone(), &*{t_180});
t_182 = __nm_cat(t_181, &*{x_178.clone()});
t_183 = k_strata_kernel_intent_DomainError_new_996df661_u(t_179, t_182);
t_184 = k_strata_kernel_intent_Check_fail_a37ca752_u(x_151, x_178);
t_185 = { let mut __t = a1; let __v = t_184; __nm_push("strata.kernel.transition.plan_migration/loop1", &mut __t, __v); __t };
t_186 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_183, t_185);
r_187 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_186)) };
}
_ => {
__nm_trap();
}
}
}
r_189 = r_187;
}
__nm_Tstrata_types_Result_6575a2b8::C1(__f0) => {
v_188 = __f0;
r_189 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_188)) };
}
_ => {
__nm_trap();
}
}
}
r_190 = r_189;
}
_ => {
__nm_trap();
}
}
}
r_191 = r_190;
}
_ => {
__nm_trap();
}
}
}
r_192 = r_191;
}
_ => {
__nm_trap();
}
}
}
r_193 = r_192;
}
r_368 = r_193;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_194 = __f0;
v_195 = __f1;
t_196 = Big::S(1i64);
t_197 = __nm_badd(a5.f_0, t_196);
t_198 = Tstd_Tuple2_4275d891 { f_0: t_197, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_198;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_199 = __f0;
t_200 = Big::S(1i64);
t_201 = __nm_badd(a5.f_0, t_200);
t_202 = Tstd_Tuple2_4275d891 { f_0: t_201, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_202;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_203 = __f0;
t_204 = Big::S(1i64);
t_205 = __nm_badd(a5.f_0, t_204);
t_206 = Tstd_Tuple2_4275d891 { f_0: t_205, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_206;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_207 = __f0;
t_208 = Big::S(1i64);
t_209 = __nm_badd(a5.f_0, t_208);
t_210 = Tstd_Tuple2_4275d891 { f_0: t_209, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_210;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_211 = __f0;
t_212 = Big::S(1i64);
t_213 = __nm_badd(a5.f_0, t_212);
t_214 = Tstd_Tuple2_4275d891 { f_0: t_213, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_214;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_215 = __f0;
t_216 = Big::S(1i64);
t_217 = __nm_badd(a5.f_0, t_216);
t_218 = Tstd_Tuple2_4275d891 { f_0: t_217, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_218;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_219 = __f0;
t_220 = Big::S(1i64);
t_221 = __nm_badd(a5.f_0, t_220);
t_222 = Tstd_Tuple2_4275d891 { f_0: t_221, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_222;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_223 = __f0;
t_224 = Big::S(1i64);
t_225 = __nm_badd(a5.f_0, t_224);
t_226 = Tstd_Tuple2_4275d891 { f_0: t_225, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_226;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_227 = __f0;
t_228 = Big::S(1i64);
t_229 = __nm_badd(a5.f_0, t_228);
t_230 = Tstd_Tuple2_4275d891 { f_0: t_229, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_230;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_231 = __f0;
v_232 = __f1;
t_233 = Big::S(1i64);
t_234 = __nm_badd(a5.f_0, t_233);
t_235 = Tstd_Tuple2_4275d891 { f_0: t_234, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_235;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_236 = __f0;
t_237 = Big::S(1i64);
t_238 = __nm_badd(a5.f_0, t_237);
t_239 = Tstd_Tuple2_4275d891 { f_0: t_238, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_239;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_240 = __f0;
v_241 = __f1;
t_242 = Big::S(1i64);
t_243 = __nm_badd(a5.f_0, t_242);
t_244 = Tstd_Tuple2_4275d891 { f_0: t_243, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_244;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_245 = __f0;
t_246 = Big::S(1i64);
t_247 = __nm_badd(a5.f_0, t_246);
t_248 = Tstd_Tuple2_4275d891 { f_0: t_247, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_248;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_249 = __f0;
v_250 = __f1;
t_251 = Big::S(1i64);
t_252 = __nm_badd(a5.f_0, t_251);
t_253 = Tstd_Tuple2_4275d891 { f_0: t_252, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_253;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_254 = __f0;
t_255 = Big::S(1i64);
t_256 = __nm_badd(a5.f_0, t_255);
t_257 = Tstd_Tuple2_4275d891 { f_0: t_256, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_257;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_258 = __f0;
v_259 = __f1;
t_260 = Big::S(1i64);
t_261 = __nm_badd(a5.f_0, t_260);
t_262 = Tstd_Tuple2_4275d891 { f_0: t_261, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_262;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_263 = __f0;
t_264 = Big::S(1i64);
t_265 = __nm_badd(a5.f_0, t_264);
t_266 = Tstd_Tuple2_4275d891 { f_0: t_265, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_266;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_267 = __f0;
v_268 = __f1;
t_269 = Big::S(1i64);
t_270 = __nm_badd(a5.f_0, t_269);
t_271 = Tstd_Tuple2_4275d891 { f_0: t_270, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_271;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_272 = __f0;
t_273 = Big::S(1i64);
t_274 = __nm_badd(a5.f_0, t_273);
t_275 = Tstd_Tuple2_4275d891 { f_0: t_274, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_275;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_276 = __f0;
t_277 = Big::S(1i64);
t_278 = __nm_badd(a5.f_0, t_277);
t_279 = Tstd_Tuple2_4275d891 { f_0: t_278, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_279;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_280 = __f0;
t_281 = Big::S(1i64);
t_282 = __nm_badd(a5.f_0, t_281);
t_283 = Tstd_Tuple2_4275d891 { f_0: t_282, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_283;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_284 = __f0;
t_285 = Big::S(1i64);
t_286 = __nm_badd(a5.f_0, t_285);
t_287 = Tstd_Tuple2_4275d891 { f_0: t_286, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_287;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_288 = __f0;
t_289 = Big::S(1i64);
t_290 = __nm_badd(a5.f_0, t_289);
t_291 = Tstd_Tuple2_4275d891 { f_0: t_290, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_291;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_292 = __f0;
t_293 = Big::S(1i64);
t_294 = __nm_badd(a5.f_0, t_293);
t_295 = Tstd_Tuple2_4275d891 { f_0: t_294, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_295;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_296 = __f0;
t_297 = Big::S(1i64);
t_298 = __nm_badd(a5.f_0, t_297);
t_299 = Tstd_Tuple2_4275d891 { f_0: t_298, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_299;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_300 = __f0;
t_301 = Big::S(1i64);
t_302 = __nm_badd(a5.f_0, t_301);
t_303 = Tstd_Tuple2_4275d891 { f_0: t_302, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_303;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_304 = __f0;
t_305 = Big::S(1i64);
t_306 = __nm_badd(a5.f_0, t_305);
t_307 = Tstd_Tuple2_4275d891 { f_0: t_306, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_307;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_308 = __f0;
v_309 = __f1;
t_310 = Big::S(1i64);
t_311 = __nm_badd(a5.f_0, t_310);
t_312 = Tstd_Tuple2_4275d891 { f_0: t_311, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_312;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_313 = __f0;
t_314 = Big::S(1i64);
t_315 = __nm_badd(a5.f_0, t_314);
t_316 = Tstd_Tuple2_4275d891 { f_0: t_315, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_316;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_317 = __f0;
t_318 = Big::S(1i64);
t_319 = __nm_badd(a5.f_0, t_318);
t_320 = Tstd_Tuple2_4275d891 { f_0: t_319, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_320;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_321 = __f0;
v_322 = __f1;
v_323 = __f2;
t_324 = Big::S(1i64);
t_325 = __nm_badd(a5.f_0, t_324);
t_326 = Tstd_Tuple2_4275d891 { f_0: t_325, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_326;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_327 = __f0;
v_328 = __f1;
v_329 = __f2;
v_330 = __f3;
t_331 = Big::S(1i64);
t_332 = __nm_badd(a5.f_0, t_331);
t_333 = Tstd_Tuple2_4275d891 { f_0: t_332, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_333;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_334 = __f0;
v_335 = __f1;
v_336 = __f2;
v_337 = __f3;
v_338 = __f4;
v_339 = __f5;
t_340 = Big::S(1i64);
t_341 = __nm_badd(a5.f_0, t_340);
t_342 = Tstd_Tuple2_4275d891 { f_0: t_341, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_342;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_343 = __f0;
v_344 = __f1;
t_345 = Big::S(1i64);
t_346 = __nm_badd(a5.f_0, t_345);
t_347 = Tstd_Tuple2_4275d891 { f_0: t_346, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_347;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_348 = __f0;
t_349 = Big::S(1i64);
t_350 = __nm_badd(a5.f_0, t_349);
t_351 = Tstd_Tuple2_4275d891 { f_0: t_350, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_351;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_352 = __f0;
t_353 = Big::S(1i64);
t_354 = __nm_badd(a5.f_0, t_353);
t_355 = Tstd_Tuple2_4275d891 { f_0: t_354, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_355;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_356 = __f0;
t_357 = Big::S(1i64);
t_358 = __nm_badd(a5.f_0, t_357);
t_359 = Tstd_Tuple2_4275d891 { f_0: t_358, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_359;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_360 = __f0;
t_361 = Big::S(1i64);
t_362 = __nm_badd(a5.f_0, t_361);
t_363 = Tstd_Tuple2_4275d891 { f_0: t_362, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_363;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_364 = __f0;
t_365 = Big::S(1i64);
t_366 = __nm_badd(a5.f_0, t_365);
t_367 = Tstd_Tuple2_4275d891 { f_0: t_366, f_1: a5.f_1 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_367;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_369 = r_368;
}
return r_369;
}
}

fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k0d3be017__nm_init() -> Arc<String> {
return Arc::new(String::from("records "));
}

pub fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k0d3be017() -> Arc<String> { __nm_konst(9863576948496301287u64, "k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k0d3be017", k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k0d3be017__nm_init) }

fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k1217c2b5__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k1217c2b5() -> Arc<String> { __nm_konst(12289063183319599553u64, "k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k1217c2b5", k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k1217c2b5__nm_init) }

fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k35eff0c9__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k35eff0c9() -> Arc<String> { __nm_konst(8723120500698530112u64, "k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k35eff0c9", k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k35eff0c9__nm_init) }

fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k7c6c4c0e__nm_init() -> Arc<String> {
return Arc::new(String::from(" and "));
}

pub fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k7c6c4c0e() -> Arc<String> { __nm_konst(12428728656148445618u64, "k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k7c6c4c0e", k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k7c6c4c0e__nm_init) }

fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k85d4bb0b__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k85d4bb0b() -> Arc<String> { __nm_konst(13366483050865376179u64, "k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k85d4bb0b", k_strata_kernel_transition_plan_migration__2a1bf7aa_u_k85d4bb0b__nm_init) }

fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kbb9210ae__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C12) };
}

pub fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kbb9210ae() -> Tstrata_types_ErrorKind { __nm_konst(8101610480169711651u64, "k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kbb9210ae", k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kbb9210ae__nm_init) }

fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kbdb037f9__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kbdb037f9() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(5954309977439604245u64, "k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kbdb037f9", k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kbdb037f9__nm_init) }

fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kc4916041__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kc4916041() -> Arc<String> { __nm_konst(5924243215875574076u64, "k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kc4916041", k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kc4916041__nm_init) }

fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kcdebe92b__nm_init() -> Arc<String> {
return Arc::new(String::from("unique:"));
}

pub fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kcdebe92b() -> Arc<String> { __nm_konst(8548714916833247262u64, "k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kcdebe92b", k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kcdebe92b__nm_init) }

fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kce7e9ae5__nm_init() -> Arc<String> {
return Arc::new(String::from(" have the same values in "));
}

pub fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kce7e9ae5() -> Arc<String> { __nm_konst(15876283502971158168u64, "k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kce7e9ae5", k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kce7e9ae5__nm_init) }

fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kd71a37b4__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kd71a37b4() -> Tstd_Option_ac72a09a { __nm_konst(18111955254913283410u64, "k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kd71a37b4", k_strata_kernel_transition_plan_migration__2a1bf7aa_u_kd71a37b4__nm_init) }

pub fn k_strata_kernel_transition_touched_objects_1e17e29f_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstd_Set_ea0251ef {
let mut t_0: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_1: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_2: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Arc<String> = Arc::new(String::new());
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_10: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut x_11: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_12: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_13: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_14: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut r_15: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_18: Arc<String> = Arc::new(String::new());
let mut v_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_20: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_21: u8 = 0u8;
let mut t_22: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_23: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_24: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_26: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_27: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_30: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut v_31: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_32: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_33: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut v_34: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_35: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_36: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_37: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_38: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_39: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_40: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut v_41: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_42: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_43: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_44: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_45: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_46: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_47: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_48: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_49: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_50: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_51: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_52: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_53: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_54: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut v_55: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_56: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_57: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut v_58: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_59: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_60: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_61: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_62: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_63: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_64: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_65: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_66: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_67: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_68: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_69: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_70: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_71: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_72: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_73: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_74: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_75: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_76: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_79: u8 = 0u8;
let mut v_80: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_81: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_82: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_83: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_84: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_85: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_86: Arc<String> = Arc::new(String::new());
let mut v_87: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_88: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_89: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_90: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_91: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_92: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_93: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_94: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_95: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_96: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut v_97: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_98: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_99: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_100: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_101: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut x_102: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_103: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut x_104: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_105: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_106: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut x_107: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_108: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_109: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut r_110: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut x_111: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_112: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_113: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut r_114: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_115: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_116: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_117: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_118: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_119: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_120: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_121: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut v_122: Arc<String> = Arc::new(String::new());
let mut v_123: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_124: Arc<String> = Arc::new(String::new());
let mut v_125: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_126: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_127: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_128: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_129: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
t_0 = k_std_set_empty_a40026b3();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.transition.touched_objects");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_6 = __f0;
v_7 = __f1;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_8 = __f0;
v_9 = __f1;
t_10 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_11 = k_std_set_insert_05310601_u(t_10, t_1, v_8);
t_12 = k_strata_kernel_types_FieldType_ref_target_01044950(v_9.f_2);
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_15 = x_11;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_13 = __f0;
t_14 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_15 = k_std_set_insert_05310601_u(t_14, x_11, v_13.f_0);
}
_ => {
__nm_trap();
}
}
}
r_129 = r_15;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_16 = __f0;
v_17 = __f1;
v_18 = __f2;
v_19 = __f3;
v_20 = __f4;
v_21 = __f5;
t_22 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_23 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_24 = k_std_set_insert_05310601_u(t_23, t_1, v_16);
r_129 = k_std_set_insert_05310601_u(t_22, t_24, v_19);
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_25 = __f0;
v_26 = __f1;
t_27 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_129 = k_std_set_insert_05310601_u(t_27, t_1, v_25);
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_28 = __f0;
v_29 = __f1;
t_30 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_129 = k_std_set_insert_05310601_u(t_30, t_1, v_28);
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_31 = __f0;
v_32 = __f1;
t_33 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_129 = k_std_set_insert_05310601_u(t_33, t_1, v_31);
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_34 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_35 = __f0;
v_36 = __f1;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_37 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_38 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_39 = __f0;
t_40 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_129 = k_std_set_insert_05310601_u(t_40, t_1, v_39.f_1);
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_41 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_42 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_43 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_44 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_45 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_46 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_47 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_48 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_49 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_50 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_51 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_52 = __f0;
v_53 = __f1;
t_54 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_129 = k_std_set_insert_05310601_u(t_54, t_1, v_52);
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_55 = __f0;
v_56 = __f1;
t_57 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_129 = k_std_set_insert_05310601_u(t_57, t_1, v_55);
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_58 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_59 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_60 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_61 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_62 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_63 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_64 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_65 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_66 = __f0;
v_67 = __f1;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_68 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_69 = __f0;
v_70 = __f1;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_71 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_72 = __f0;
v_73 = __f1;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_74 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_75 = __f0;
v_76 = __f1;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_77 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_78 = __f0;
v_79 = __f1;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_80 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_81 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_82 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_83 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_84 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_85 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_86 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_87 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_88 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_89 = __f0;
v_90 = __f1;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_91 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_92 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_93 = __f0;
v_94 = __f1;
v_95 = __f2;
t_96 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_129 = k_std_set_insert_05310601_u(t_96, t_1, v_93);
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_97 = __f0;
v_98 = __f1;
v_99 = __f2;
v_100 = __f3;
t_101 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_102 = k_std_set_insert_05310601_u(t_101, t_1, v_97.clone());
t_103 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_104 = k_std_map_get_72d7be2b_u(t_103, a0.f_1.clone(), v_97);
{ let __nm_s = x_104;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_110 = k_strata_kernel_transition_touched_objects_1e17e29f_u_k262975b0();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_105 = __f0;
t_106 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_107 = k_std_map_get_57f6cd71_u(t_106, v_105.f_2, v_99);
{ let __nm_s = x_107;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_109 = k_strata_kernel_transition_touched_objects_1e17e29f_u_k262975b0();
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_108 = __f0;
r_109 = k_strata_kernel_types_FieldType_ref_target_01044950(v_108.f_2);
}
_ => {
__nm_trap();
}
}
}
r_110 = r_109;
}
_ => {
__nm_trap();
}
}
}
x_111 = r_110;
{ let __nm_s = x_111;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_114 = x_102;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_112 = __f0;
t_113 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_114 = k_std_set_insert_05310601_u(t_113, x_102, v_112.f_0);
}
_ => {
__nm_trap();
}
}
}
r_129 = r_114;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_115 = __f0;
v_116 = __f1;
v_117 = __f2;
v_118 = __f3;
v_119 = __f4;
v_120 = __f5;
t_121 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_129 = k_std_set_insert_05310601_u(t_121, t_1, v_115);
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_122 = __f0;
v_123 = __f1;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_124 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_125 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_126 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_127 = __f0;
r_129 = t_1;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_128 = __f0;
r_129 = t_1;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_129;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_kernel_transition_touched_objects_1e17e29f_u_k262975b0__nm_init() -> Tstd_Option_7c596d00 {
return Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C0) };
}

pub fn k_strata_kernel_transition_touched_objects_1e17e29f_u_k262975b0() -> Tstd_Option_7c596d00 { __nm_konst(14360763566700352611u64, "k_strata_kernel_transition_touched_objects_1e17e29f_u_k262975b0", k_strata_kernel_transition_touched_objects_1e17e29f_u_k262975b0__nm_init) }

