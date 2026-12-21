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
use nmk_std_int::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_kernel_agents_cyc_1::*;
use nmk_strata_kernel_agents_cyc_2::*;
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_debug_cyc_2::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_json::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_products::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_types::*;
use nmk_strata_kernel_ui::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

#[derive(Clone)]
pub enum __nm_Tstd_Option_2c93d708 {
C0,
C1(Tstrata_kernel_dependencies_DependentId),
}
#[derive(Clone)]
pub struct Tstd_Option_2c93d708 { pub v: Arc<__nm_Tstd_Option_2c93d708> }

impl Tstd_Option_2c93d708 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_4d2b4fbd {
C0,
C1(Tstrata_kernel_query_plan_QueryPlan),
}
#[derive(Clone)]
pub struct Tstd_Option_4d2b4fbd { pub v: Arc<__nm_Tstd_Option_4d2b4fbd> }

impl Tstd_Option_4d2b4fbd {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_598fb299 {
C0,
C1(Tstrata_kernel_evolution_Projection),
}
#[derive(Clone)]
pub struct Tstd_Option_598fb299 { pub v: Arc<__nm_Tstd_Option_598fb299> }

impl Tstd_Option_598fb299 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_598fb299 { v: Arc::new(__nm_Tstd_Option_598fb299::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_cd91190e {
C0,
C1(Tstrata_kernel_query_plan_IndexPlan),
}
#[derive(Clone)]
pub struct Tstd_Option_cd91190e { pub v: Arc<__nm_Tstd_Option_cd91190e> }

impl Tstd_Option_cd91190e {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_cd91190e { v: Arc::new(__nm_Tstd_Option_cd91190e::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_d8ae6517 {
C0,
C1(Tstrata_kernel_query_plan_Probe),
}
#[derive(Clone)]
pub struct Tstd_Option_d8ae6517 { pub v: Arc<__nm_Tstd_Option_d8ae6517> }

impl Tstd_Option_d8ae6517 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_d8ae6517 { v: Arc::new(__nm_Tstd_Option_d8ae6517::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_feeb1bd6 {
C0,
C1(Tstd_Set_af8caed9),
}
#[derive(Clone)]
pub struct Tstd_Option_feeb1bd6 { pub v: Arc<__nm_Tstd_Option_feeb1bd6> }

impl Tstd_Option_feeb1bd6 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_feeb1bd6 { v: Arc::new(__nm_Tstd_Option_feeb1bd6::C0) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_1aab4c24 {
pub f_0: Tstd_Option_4d2b4fbd,
pub f_1: Tstd_Option_ac72a09a,
}

impl Tstd_Tuple2_1aab4c24 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_1aab4c24 { f_0: Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C0) }, f_1: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_3701589a {
pub f_0: Tstrata_types_Result_bf6b37d9,
pub f_1: Tstrata_kernel_transition_Draft,
}

impl Tstd_Tuple2_3701589a {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_3701589a { f_0: Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) }, f_1: Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_676a67dc {
pub f_0: Tstrata_kernel_transition_Draft,
pub f_1: Arc<Vec<Arc<String>>>,
}

impl Tstd_Tuple2_676a67dc {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_676a67dc { f_0: Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 }, f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_742034e3 {
pub f_0: Tstrata_kernel_dependencies_DependentId,
pub f_1: Big,
}

impl Tstd_Tuple2_742034e3 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_742034e3 { f_0: Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(Tstrata_types_QueryId { f_0: Arc::new(String::new()) })) }, f_1: Big::default() } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_866c813d {
pub f_0: Tstrata_kernel_dependencies_DependentId,
pub f_1: Tstd_Tuple2_8f02d251,
}

impl Tstd_Tuple2_866c813d {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_866c813d { f_0: Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(Tstrata_types_QueryId { f_0: Arc::new(String::new()) })) }, f_1: Tstd_Tuple2_8f02d251 { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_FieldId { f_0: Arc::new(String::new()) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_e4792496 {
pub f_0: Tstd_Option_cd91190e,
pub f_1: Tstd_Option_ac72a09a,
}

impl Tstd_Tuple2_e4792496 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_e4792496 { f_0: Tstd_Option_cd91190e { v: Arc::new(__nm_Tstd_Option_cd91190e::C0) }, f_1: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple3_4d7ab815 {
pub f_0: u8,
pub f_1: Tstrata_types_TenantSchema,
pub f_2: Tstrata_kernel_transition_Draft,
}

impl Tstd_Tuple3_4d7ab815 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple3_4d7ab815 { f_0: 0u8, f_1: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_2: Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple3_a2a81e51 {
pub f_0: Big,
pub f_1: Tstrata_types_TenantSchema,
pub f_2: Arc<Vec<Tstd_Tuple5_c2e1e322>>,
}

impl Tstd_Tuple3_a2a81e51 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple3_a2a81e51 { f_0: Big::default(), f_1: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_2: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple4_6e012bfc {
pub f_0: Tstrata_kernel_dependencies_DependentId,
pub f_1: Arc<Vec<Tstd_Tuple2_8f02d251>>,
pub f_2: Arc<Vec<Tstrata_types_ObjectTypeId>>,
pub f_3: Arc<Vec<Tstd_Tuple2_742034e3>>,
}

impl Tstd_Tuple4_6e012bfc {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple4_6e012bfc { f_0: Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(Tstrata_types_QueryId { f_0: Arc::new(String::new()) })) }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple4_957159a2 {
pub f_0: Tstrata_kernel_dependencies_DependentId,
pub f_1: Arc<Vec<Tstd_Tuple2_8f02d251>>,
pub f_2: Arc<Vec<Tstrata_types_ObjectTypeId>>,
pub f_3: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>,
}

impl Tstd_Tuple4_957159a2 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple4_957159a2 { f_0: Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(Tstrata_types_QueryId { f_0: Arc::new(String::new()) })) }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple5_c2e1e322 {
pub f_0: Arc<String>,
pub f_1: Tstrata_kernel_dependencies_ChangeClass,
pub f_2: Tstrata_kernel_dependencies_Footprint,
pub f_3: Tstd_Option_feeb1bd6,
pub f_4: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>,
}

impl Tstd_Tuple5_c2e1e322 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple5_c2e1e322 { f_0: Arc::new(String::new()), f_1: Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) }, f_2: Tstrata_kernel_dependencies_Footprint { f_0: Tstd_Set_bdc8c710 { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Set_ea0251ef { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Set_af8caed9 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Set_bdc8c710 { f_0: Arc::new(Vec::new()) } }, f_3: Tstd_Option_feeb1bd6 { v: Arc::new(__nm_Tstd_Option_feeb1bd6::C0) }, f_4: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_dependencies_Assessment {
pub f_0: Tstrata_kernel_dependencies_Footprint,
pub f_1: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>,
pub f_2: Arc<String>,
pub f_3: Tstrata_kernel_dependencies_ChangeClass,
pub f_4: Tstd_Set_af8caed9,
}

impl Tstrata_kernel_dependencies_Assessment {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_dependencies_Assessment { f_0: Tstrata_kernel_dependencies_Footprint { f_0: Tstd_Set_bdc8c710 { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Set_ea0251ef { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Set_af8caed9 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Set_bdc8c710 { f_0: Arc::new(Vec::new()) } }, f_1: Arc::new(Vec::new()), f_2: Arc::new(String::new()), f_3: Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) }, f_4: Tstd_Set_af8caed9 { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_dependencies_ChangeClass {
C0,
C1,
C2,
}
#[derive(Clone)]
pub struct Tstrata_kernel_dependencies_ChangeClass { pub v: Arc<__nm_Tstrata_kernel_dependencies_ChangeClass> }

impl Tstrata_kernel_dependencies_ChangeClass {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_dependencies_Footprint {
pub f_0: Tstd_Set_bdc8c710,
pub f_1: Tstd_Set_ea0251ef,
pub f_2: Tstd_Set_af8caed9,
pub f_3: Tstd_Set_bdc8c710,
}

impl Tstrata_kernel_dependencies_Footprint {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_dependencies_Footprint { f_0: Tstd_Set_bdc8c710 { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Set_ea0251ef { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Set_af8caed9 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Set_bdc8c710 { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_evolution_Verdict {
C0,
C1(Arc<String>),
}
#[derive(Clone)]
pub struct Tstrata_kernel_evolution_Verdict { pub v: Arc<__nm_Tstrata_kernel_evolution_Verdict> }

impl Tstrata_kernel_evolution_Verdict {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_evolution_Verdict { v: Arc::new(__nm_Tstrata_kernel_evolution_Verdict::C0) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_expr_TypeEnv {
pub f_0: Tstd_Map_32c06dab,
pub f_1: Tstd_Set_284063f7,
pub f_2: Tstd_Set_a4e5261e,
pub f_3: Tstd_Map_8000f1a8,
}

impl Tstrata_kernel_expr_TypeEnv {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_expr_TypeEnv { f_0: Tstd_Map_32c06dab { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_query_plan_IndexPlan {
pub f_0: Tstrata_types_FieldId,
pub f_1: Tstrata_kernel_query_plan_Probe,
pub f_2: Tstrata_kernel_query_plan_PlanOrder,
}

impl Tstrata_kernel_query_plan_IndexPlan {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_query_plan_IndexPlan { f_0: Tstrata_types_FieldId { f_0: Arc::new(String::new()) }, f_1: Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) })) }, f_2: Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C0) } } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_query_plan_PlanOrder {
C0,
C1(u8),
C2(Arc<String>, u8),
}
#[derive(Clone)]
pub struct Tstrata_kernel_query_plan_PlanOrder { pub v: Arc<__nm_Tstrata_kernel_query_plan_PlanOrder> }

impl Tstrata_kernel_query_plan_PlanOrder {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_query_plan_QueryPlan {
C0,
C1(Tstrata_kernel_query_plan_IndexPlan),
C2(Arc<String>),
}
#[derive(Clone)]
pub struct Tstrata_kernel_query_plan_QueryPlan { pub v: Arc<__nm_Tstrata_kernel_query_plan_QueryPlan> }

impl Tstrata_kernel_query_plan_QueryPlan {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C0) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_settings_SchemaEffects {
pub f_0: Arc<Vec<Tstrata_types_DeltaOp>>,
pub f_1: Arc<Vec<Tstrata_types_EventBody>>,
}

impl Tstrata_kernel_settings_SchemaEffects {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_settings_SchemaEffects { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_transition_Migration {
pub f_0: Tstrata_types_TenantSchema,
pub f_1: Arc<Vec<Arc<String>>>,
pub f_2: Arc<Vec<Tstd_Tuple2_2095af4f>>,
pub f_3: Arc<Vec<Tstrata_kernel_transition_Violation>>,
}

impl Tstrata_kernel_transition_Migration {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_transition_Migration { f_0: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_transition_Violation {
pub f_0: Tstrata_types_ObjectTypeId,
pub f_1: Tstrata_types_RecordId,
pub f_2: Tstrata_types_Check,
pub f_3: Tstrata_types_ErrorKind,
}

impl Tstrata_kernel_transition_Violation {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_transition_Violation { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_RecordId { f_0: 0u64 }, f_2: Tstrata_types_Check { f_0: Arc::new(String::new()), f_1: 0u8, f_2: Arc::new(String::new()) }, f_3: Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) } } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_5b590681 {
C0(Tstd_Tuple3_4d7ab815),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_5b590681 { pub v: Arc<__nm_Tstrata_types_Result_5b590681> }

impl Tstrata_types_Result_5b590681 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_5b590681 { v: Arc::new(__nm_Tstrata_types_Result_5b590681::C0(Tstd_Tuple3_4d7ab815 { f_0: 0u8, f_1: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_2: Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 } })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_7bb33e90 {
C0(Tstrata_kernel_transition_Migration),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_7bb33e90 { pub v: Arc<__nm_Tstrata_types_Result_7bb33e90> }

impl Tstrata_types_Result_7bb33e90 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_7bb33e90 { v: Arc::new(__nm_Tstrata_types_Result_7bb33e90::C0(Tstrata_kernel_transition_Migration { f_0: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_7e8a13cb {
C0(Tstrata_kernel_settings_SchemaEffects),
C1(Arc<String>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_7e8a13cb { pub v: Arc<__nm_Tstrata_types_Result_7e8a13cb> }

impl Tstrata_types_Result_7e8a13cb {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_7e8a13cb { v: Arc::new(__nm_Tstrata_types_Result_7e8a13cb::C0(Tstrata_kernel_settings_SchemaEffects { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_d1342142 {
C0(Tstrata_kernel_transition_Draft),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_d1342142 { pub v: Arc<__nm_Tstrata_types_Result_d1342142> }

impl Tstrata_types_Result_d1342142 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_e38d6b4c {
C0(Tstrata_kernel_query_plan_QueryPlan),
C1(Arc<String>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_e38d6b4c { pub v: Arc<__nm_Tstrata_types_Result_e38d6b4c> }

impl Tstrata_types_Result_e38d6b4c {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C0(Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C0) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_e4ffcd7d {
C0(Tstrata_kernel_query_plan_IndexPlan),
C1(Arc<String>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_e4ffcd7d { pub v: Arc<__nm_Tstrata_types_Result_e4ffcd7d> }

impl Tstrata_types_Result_e4ffcd7d {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_e4ffcd7d { v: Arc::new(__nm_Tstrata_types_Result_e4ffcd7d::C0(Tstrata_kernel_query_plan_IndexPlan { f_0: Tstrata_types_FieldId { f_0: Arc::new(String::new()) }, f_1: Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) })) }, f_2: Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C0) } })) } }
}

pub fn k_std_array_any_0b86cf78_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_742034e3) -> u8>, mut a1: Arc<Vec<Tstd_Tuple2_742034e3>>) -> u8 {
let mut t_0: u8;
let mut t_2: u64;
let mut t_3: u64;
t_0 = 0u8;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.any");
let mut t_1: Tstd_Tuple2_742034e3;
let mut r_5: u8;
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
if (t_0) != 0 {
r_5 = 1u8;
} else {
r_5 = (&*(a0.clone()))(t_1);
}
t_0 = r_5;
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_bsearch_67bb3e07_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple4_6e012bfc) -> Tstrata_kernel_dependencies_DependentId>, mut a2: Arc<Vec<Tstd_Tuple4_6e012bfc>>, mut a3: Tstrata_kernel_dependencies_DependentId) -> Big {
let mut t_0: Big;
let mut t_1: Big;
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_c1f29742_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_a56c755a_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_7892ccf0) -> Tstd_Tuple2_8c5ecf16>, mut a2: Arc<Vec<Tstd_Tuple2_7892ccf0>>, mut a3: Tstd_Tuple2_8c5ecf16) -> Big {
let mut t_0: Big;
let mut t_1: Big;
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_f4f9f1e0_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_c132e0b8_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId>, mut a2: Arc<Vec<Tstd_Tuple2_295394a8>>, mut a3: Tstrata_kernel_dependencies_DependentId) -> Big {
let mut t_0: Big;
let mut t_1: Big;
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_6bb949e5_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_f0e87425_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple4_957159a2) -> Tstrata_kernel_dependencies_DependentId>, mut a2: Arc<Vec<Tstd_Tuple4_957159a2>>, mut a3: Tstrata_kernel_dependencies_DependentId) -> Big {
let mut t_0: Big;
let mut t_1: Big;
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_c0c985b3_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_go_6bb949e5_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId>, mut a2: Arc<Vec<Tstd_Tuple2_295394a8>>, mut a3: Tstrata_kernel_dependencies_DependentId, mut a4: Big, mut a5: Big) -> Big {
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
let mut t_0: u8;
let mut r_14: Big;
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
let mut t_1: Big;
let mut t_2: Big;
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
let mut t_3: Big;
let mut t_4: Big;
let mut x_5: Big;
let mut t_6: Big;
let mut t_7: Tstd_Tuple2_295394a8;
let mut t_8: Tstrata_kernel_dependencies_DependentId;
let mut t_9: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>;
let mut t_10: Tstd_Ordering;
let mut r_13: Big;
let mut tcp_a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId>;
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_295394a8>>;
let mut tcp_a3: Tstrata_kernel_dependencies_DependentId;
let mut tcp_a4: Big;
let mut tcp_a5: Big;
t_3 = __nm_badd(a4.clone(), a5.clone());
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
let mut t_11: Big;
let mut t_12: Big;
t_11 = Big::S(1i64);
t_12 = __nm_badd(x_5, t_11);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_12;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Ordering::C1 => {
r_13 = x_5;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_5;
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
r_14 = r_13;
}
return r_14;
}
}

pub fn k_std_array_bsearch_go_c0c985b3_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple4_957159a2) -> Tstrata_kernel_dependencies_DependentId>, mut a2: Arc<Vec<Tstd_Tuple4_957159a2>>, mut a3: Tstrata_kernel_dependencies_DependentId, mut a4: Big, mut a5: Big) -> Big {
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
let mut t_0: u8;
let mut r_14: Big;
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
let mut t_1: Big;
let mut t_2: Big;
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
let mut t_3: Big;
let mut t_4: Big;
let mut x_5: Big;
let mut t_6: Big;
let mut t_7: Tstd_Tuple4_957159a2;
let mut t_8: Tstrata_kernel_dependencies_DependentId;
let mut t_9: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>;
let mut t_10: Tstd_Ordering;
let mut r_13: Big;
let mut tcp_a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple4_957159a2) -> Tstrata_kernel_dependencies_DependentId>;
let mut tcp_a2: Arc<Vec<Tstd_Tuple4_957159a2>>;
let mut tcp_a3: Tstrata_kernel_dependencies_DependentId;
let mut tcp_a4: Big;
let mut tcp_a5: Big;
t_3 = __nm_badd(a4.clone(), a5.clone());
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
let mut t_11: Big;
let mut t_12: Big;
t_11 = Big::S(1i64);
t_12 = __nm_badd(x_5, t_11);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_12;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Ordering::C1 => {
r_13 = x_5;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_5;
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
r_14 = r_13;
}
return r_14;
}
}

pub fn k_std_array_bsearch_go_c1f29742_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple4_6e012bfc) -> Tstrata_kernel_dependencies_DependentId>, mut a2: Arc<Vec<Tstd_Tuple4_6e012bfc>>, mut a3: Tstrata_kernel_dependencies_DependentId, mut a4: Big, mut a5: Big) -> Big {
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
let mut t_0: u8;
let mut r_14: Big;
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
let mut t_1: Big;
let mut t_2: Big;
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
let mut t_3: Big;
let mut t_4: Big;
let mut x_5: Big;
let mut t_6: Big;
let mut t_7: Tstd_Tuple4_6e012bfc;
let mut t_8: Tstrata_kernel_dependencies_DependentId;
let mut t_9: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>;
let mut t_10: Tstd_Ordering;
let mut r_13: Big;
let mut tcp_a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple4_6e012bfc) -> Tstrata_kernel_dependencies_DependentId>;
let mut tcp_a2: Arc<Vec<Tstd_Tuple4_6e012bfc>>;
let mut tcp_a3: Tstrata_kernel_dependencies_DependentId;
let mut tcp_a4: Big;
let mut tcp_a5: Big;
t_3 = __nm_badd(a4.clone(), a5.clone());
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
let mut t_11: Big;
let mut t_12: Big;
t_11 = Big::S(1i64);
t_12 = __nm_badd(x_5, t_11);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_12;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Ordering::C1 => {
r_13 = x_5;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_5;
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
r_14 = r_13;
}
return r_14;
}
}

pub fn k_std_array_bsearch_go_f4f9f1e0_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_7892ccf0) -> Tstd_Tuple2_8c5ecf16>, mut a2: Arc<Vec<Tstd_Tuple2_7892ccf0>>, mut a3: Tstd_Tuple2_8c5ecf16, mut a4: Big, mut a5: Big) -> Big {
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
let mut t_0: u8;
let mut r_14: Big;
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
let mut t_1: Big;
let mut t_2: Big;
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
let mut t_3: Big;
let mut t_4: Big;
let mut x_5: Big;
let mut t_6: Big;
let mut t_7: Tstd_Tuple2_7892ccf0;
let mut t_8: Tstd_Tuple2_8c5ecf16;
let mut t_9: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>;
let mut t_10: Tstd_Ordering;
let mut r_13: Big;
let mut tcp_a0: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>;
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_7892ccf0) -> Tstd_Tuple2_8c5ecf16>;
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_7892ccf0>>;
let mut tcp_a3: Tstd_Tuple2_8c5ecf16;
let mut tcp_a4: Big;
let mut tcp_a5: Big;
t_3 = __nm_badd(a4.clone(), a5.clone());
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
let mut t_11: Big;
let mut t_12: Big;
t_11 = Big::S(1i64);
t_12 = __nm_badd(x_5, t_11);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_12;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Ordering::C1 => {
r_13 = x_5;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_5;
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
r_14 = r_13;
}
return r_14;
}
}

pub fn k_std_array_concat_023d3b52_u(mut a0: Arc<Vec<Tstd_Tuple2_295394a8>>, mut a1: Arc<Vec<Tstd_Tuple2_295394a8>>) -> Arc<Vec<Tstd_Tuple2_295394a8>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_295394a8>>;
let mut t_2: u64;
let mut t_3: u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
let mut t_1: Tstd_Tuple2_295394a8;
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_c79b5851_u(mut a0: Arc<Vec<Tstd_Tuple2_7892ccf0>>, mut a1: Arc<Vec<Tstd_Tuple2_7892ccf0>>) -> Arc<Vec<Tstd_Tuple2_7892ccf0>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_7892ccf0>>;
let mut t_2: u64;
let mut t_3: u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
let mut t_1: Tstd_Tuple2_7892ccf0;
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_insert_at_a6eea98f_u(mut a0: Arc<Vec<Tstd_Tuple2_7892ccf0>>, mut a1: Big, mut a2: Tstd_Tuple2_7892ccf0) -> Arc<Vec<Tstd_Tuple2_7892ccf0>> {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Arc<Vec<Tstd_Tuple2_7892ccf0>>;
let mut t_3: Arc<Vec<Tstd_Tuple2_7892ccf0>>;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Arc<Vec<Tstd_Tuple2_7892ccf0>>;
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_c79b5851_u(t_3, t_7);
}

pub fn k_std_array_remove_at_915c62e7_u(mut a0: Arc<Vec<Tstd_Tuple2_295394a8>>, mut a1: Big) -> Arc<Vec<Tstd_Tuple2_295394a8>> {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Arc<Vec<Tstd_Tuple2_295394a8>>;
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: Arc<Vec<Tstd_Tuple2_295394a8>>;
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
return k_std_array_concat_023d3b52_u(t_2, t_10);
}

pub fn k_std_fst_29541ab1(mut a0: Tstd_Tuple2_7892ccf0) -> Tstd_Tuple2_8c5ecf16 {
return a0.f_0;
}

pub fn k_std_fst_c149a84f(mut a0: Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId {
return a0.f_0;
}

pub fn k_std_map_entries_3287d3e9(mut a0: Tstd_Map_f6f6da5f) -> Arc<Vec<Tstd_Tuple2_7892ccf0>> {
return a0.f_0;
}

pub fn k_std_map_entries_ea108baa(mut a0: Tstd_Map_3fb0a56e) -> Arc<Vec<Tstd_Tuple2_295394a8>> {
return a0.f_0;
}

pub fn k_std_map_get_c5c3c554_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>, mut a1: Tstd_Map_f6f6da5f, mut a2: Tstd_Tuple2_8c5ecf16) -> Tstd_Option_598fb299 {
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_6: Tstd_Option_598fb299;
x_0 = k_std_map_search_07a28919_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
let mut t_3: Arc<Vec<Tstd_Tuple2_7892ccf0>>;
let mut t_4: Big;
let mut t_5: Tstd_Tuple2_7892ccf0;
t_3 = k_std_map_entries_3287d3e9(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_598fb299 { v: Arc::new(__nm_Tstd_Option_598fb299::C1(t_5.f_1)) };
} else {
r_6 = k_std_map_get_c5c3c554_u_k35b74474();
}
return r_6;
}

fn k_std_map_get_c5c3c554_u_k35b74474__nm_init() -> Tstd_Option_598fb299 {
return Tstd_Option_598fb299 { v: Arc::new(__nm_Tstd_Option_598fb299::C0) };
}

pub fn k_std_map_get_c5c3c554_u_k35b74474() -> Tstd_Option_598fb299 { __nm_konst(1933313276334137339u64, "k_std_map_get_c5c3c554_u_k35b74474", k_std_map_get_c5c3c554_u_k35b74474__nm_init) }

pub fn k_std_map_get_d32902ca_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_3fb0a56e, mut a2: Tstrata_kernel_dependencies_DependentId) -> Tstd_Option_cc8b1a0a {
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_6: Tstd_Option_cc8b1a0a;
x_0 = k_std_map_search_da43d36e_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
let mut t_3: Arc<Vec<Tstd_Tuple2_295394a8>>;
let mut t_4: Big;
let mut t_5: Tstd_Tuple2_295394a8;
t_3 = k_std_map_entries_ea108baa(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_cc8b1a0a { v: Arc::new(__nm_Tstd_Option_cc8b1a0a::C1(t_5.f_1)) };
} else {
r_6 = k_std_map_get_d32902ca_u_ke05758c6();
}
return r_6;
}

pub fn k_std_map_has_0415908f_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_3fb0a56e, mut a2: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_0: Big;
let mut t_1: Big;
t_0 = Big::S(0i64);
t_1 = k_std_map_search_da43d36e_u(a0, a1, a2);
return __nm_ble(t_0, t_1);
}

pub fn k_std_map_insert_6436cdb0_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>, mut a1: Tstd_Map_f6f6da5f, mut a2: Tstd_Tuple2_8c5ecf16, mut a3: Tstrata_kernel_evolution_Projection) -> Tstd_Map_f6f6da5f {
let mut x_0: Arc<Vec<Tstd_Tuple2_7892ccf0>>;
let mut x_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_10: Arc<Vec<Tstd_Tuple2_7892ccf0>>;
x_0 = k_std_map_entries_3287d3e9(a1.clone());
x_1 = k_std_map_search_07a28919_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
let mut t_4: Tstd_Tuple2_7892ccf0;
let mut t_5: Big;
t_4 = Tstd_Tuple2_7892ccf0 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Tstd_Tuple2_7892ccf0;
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_7892ccf0 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_a6eea98f_u(x_0, t_8, t_9);
}
return Tstd_Map_f6f6da5f { f_0: r_10 };
}

pub fn k_std_map_keys_6a130b9c(mut a0: Tstd_Map_3fb0a56e) -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_295394a8>>;
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId>;
let mut t_2: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_std_map_entries_ea108baa(a0);
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_295394a8| -> Tstrata_kernel_dependencies_DependentId { k_std_fst_c149a84f(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId>) };
t_2 = Arc::new(Vec::<Tstrata_kernel_dependencies_DependentId>::new());
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("std.map.keys");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
{ let __v = (&*(t_1.clone()))(t_0[__nm_ix(t_3)].clone()); __nm_push("std.map.keys", &mut t_2, __v); }
t_3 = (t_3).wrapping_add(1u64);
}
return t_2;
}

pub fn k_std_map_remove_0b98dd3d_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_3fb0a56e, mut a2: Tstrata_kernel_dependencies_DependentId) -> Tstd_Map_3fb0a56e {
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_5: Tstd_Map_3fb0a56e;
x_0 = k_std_map_search_da43d36e_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
let mut t_3: Arc<Vec<Tstd_Tuple2_295394a8>>;
let mut t_4: Arc<Vec<Tstd_Tuple2_295394a8>>;
t_3 = k_std_map_entries_ea108baa(a1);
t_4 = k_std_array_remove_at_915c62e7_u(t_3, x_0);
r_5 = Tstd_Map_3fb0a56e { f_0: t_4 };
} else {
r_5 = a1;
}
return r_5;
}

pub fn k_std_map_search_07a28919_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>, mut a1: Tstd_Map_f6f6da5f, mut a2: Tstd_Tuple2_8c5ecf16) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_7892ccf0) -> Tstd_Tuple2_8c5ecf16>;
let mut t_1: Arc<Vec<Tstd_Tuple2_7892ccf0>>;
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_7892ccf0| -> Tstd_Tuple2_8c5ecf16 { k_std_fst_29541ab1(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_7892ccf0) -> Tstd_Tuple2_8c5ecf16>) };
t_1 = k_std_map_entries_3287d3e9(a1);
return k_std_array_bsearch_a56c755a_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_da43d36e_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_3fb0a56e, mut a2: Tstrata_kernel_dependencies_DependentId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId>;
let mut t_1: Arc<Vec<Tstd_Tuple2_295394a8>>;
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_295394a8| -> Tstrata_kernel_dependencies_DependentId { k_std_fst_c149a84f(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId>) };
t_1 = k_std_map_entries_ea108baa(a1);
return k_std_array_bsearch_c132e0b8_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_size_4fa37540(mut a0: Tstd_Map_3fb0a56e) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_295394a8>>;
t_0 = k_std_map_entries_ea108baa(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_std_set_inter_0cc153b5_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Set_af8caed9, mut a2: Tstd_Set_af8caed9) -> Tstd_Set_af8caed9 {
let mut t_3: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>;
let mut t_4: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_5: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
t_3 = { let __c0 = a0; let __c1 = a2; (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> u8 { k_std_set_inter_0cc153b5_u_l_0(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>) };
t_4 = k_std_set_elements_1e0e2f82(a1);
t_5 = k_std_array_filter_c2822460_u(t_3, t_4);
return Tstd_Set_af8caed9 { f_0: t_5 };
}

pub fn k_std_set_inter_0cc153b5_u_l_0(mut cp_1: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut cp_2: Tstd_Set_af8caed9, mut a0: Tstrata_kernel_dependencies_DependentId) -> u8 {
return k_std_set_has_e18df56a_u(cp_1, cp_2, a0);
}

pub fn k_strata_kernel_agents_agents_of_f294e576_u(mut a0: Tstd_Map_b4c7e4e8, mut a1: Tstrata_types_TenantSchema) -> Tstd_Set_129b97bf {
let mut t_0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_1: Arc<Vec<Tstrata_types_TeamDef>>;
let mut t_2: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_3: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_5: u64;
let mut t_6: u64;
let mut r_16: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_17: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_18: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_19: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_21: u64;
let mut t_22: u64;
t_0 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_schema_TenantSchema_all_te_331d645c(a1.clone());
t_2 = k_std_map_keys_3a6562bb(a0);
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.agents.agents_of");
let mut t_4: Tstrata_types_TeamDef;
let mut t_8: Arc<Vec<Tstrata_types_PrincipalId>>;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = k_std_set_elements_46e3272e(t_4.f_2);
t_3 = k_std_array_concat_14a561e9_u(t_3, t_8);
t_5 = (t_5).wrapping_add(1u64);
}
{ let __nm_s = a1.f_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_5ecd551b::C0 => {
r_16 = k_strata_kernel_agents_agents_of_f294e576_u_kc4c25cc7();
}
__nm_Tstd_Option_5ecd551b::C1(__f0) => {
let mut v_9: Arc<Vec<Tstrata_types_ScopedRole>>;
let mut t_11: Arc<dyn Fn(Tstrata_types_ScopedRole) -> Tstrata_types_PrincipalId>;
let mut t_12: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_13: u64;
let mut t_14: u64;
v_9 = __f0;
t_11 = { (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> Tstrata_types_PrincipalId { k_strata_kernel_agents_agents_of_f294e576_u_l_10(_a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> Tstrata_types_PrincipalId>) };
t_12 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_13 = 0u64;
t_14 = (v_9.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.agents.agents_of");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
{ let __v = (&*(t_11.clone()))(v_9[__nm_ix(t_13)].clone()); __nm_push("strata.kernel.agents.agents_of", &mut t_12, __v); }
t_13 = (t_13).wrapping_add(1u64);
}
r_16 = t_12;
}
_ => {
__nm_trap();
}
}
}
t_17 = k_std_array_concat_14a561e9_u(t_3, r_16);
t_18 = k_strata_kernel_agents_agents_of_f294e576_u_kc4c25cc7();
t_19 = t_18;
t_21 = 0u64;
t_22 = (t_17.len() as u64);
'l_L_23: loop {
__nm_tick("strata.kernel.agents.agents_of");
let mut t_20: Tstrata_types_PrincipalId;
let mut t_24: Tstd_Option_ac72a09a;
let mut r_26: Arc<Vec<Tstrata_types_PrincipalId>>;
if ((((t_21) >= (t_22)) as u8)) != 0 {
break 'l_L_23;
} else {
}
t_20 = t_17[__nm_ix(t_21)].clone();
t_24 = k_strata_kernel_agents_agent_named_60dd6bb0(t_20.clone());
{ let __nm_s = t_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_26 = t_19;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_26 = { let mut __t = t_19; let __v = t_20; __nm_push("strata.kernel.agents.agents_of", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_19 = r_26;
t_21 = (t_21).wrapping_add(1u64);
}
return k_std_set_of_array_c128c3e2_u(t_0, t_19);
}

fn k_strata_kernel_agents_agents_of_f294e576_u_kc4c25cc7__nm_init() -> Arc<Vec<Tstrata_types_PrincipalId>> {
return Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
}

pub fn k_strata_kernel_agents_agents_of_f294e576_u_kc4c25cc7() -> Arc<Vec<Tstrata_types_PrincipalId>> { __nm_konst(15905547365708964833u64, "k_strata_kernel_agents_agents_of_f294e576_u_kc4c25cc7", k_strata_kernel_agents_agents_of_f294e576_u_kc4c25cc7__nm_init) }

pub fn k_strata_kernel_agents_agents_of_f294e576_u_l_10(mut a0: Tstrata_types_ScopedRole) -> Tstrata_types_PrincipalId {
return a0.f_0;
}

pub fn k_strata_kernel_agents_approver_of_d0501944_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_HeldChange) -> Tstrata_types_CapabilityName {
let mut t_0: Tstd_Option_e1c79640;
let mut r_3: Tstrata_types_CapabilityName;
t_0 = k_strata_kernel_holds_rule_holding_1b376d7c_u(a0, a1, a2);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e1c79640::C0 => {
let mut t_1: Arc<String>;
t_1 = k_strata_kernel_agents_AGENT_APPROVE_16b40a8b(0u8);
r_3 = Tstrata_types_CapabilityName { f_0: t_1 };
}
__nm_Tstd_Option_e1c79640::C1(__f0) => {
let mut v_2: Tstrata_types_HoldRule;
v_2 = __f0;
r_3 = v_2.f_4;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_agents_gate_3956e953_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_AgentCall, mut a3: Tstrata_types_Intent) -> Tstrata_types_Result_43d5a869 {
let mut r_105: Tstrata_types_Result_43d5a869;
{ let __nm_s = a1.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_10: Tstrata_types_PrincipalId;
v_10 = __f0.clone();
r_105 = k_strata_kernel_agents_gate_3956e953_u_o0(a2, v_10, a0, a3, a1);
}
_ => {
let mut t_0: Arc<Vec<Tstrata_types_Check>>;
let mut t_1: Tstrata_types_ErrorKind;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Tstrata_types_DomainError;
t_0 = k_strata_kernel_agents_gate_3956e953_u_k44b1cee6();
t_1 = k_strata_kernel_agents_gate_3956e953_u_k9c0bd87d();
t_2 = k_strata_kernel_agents_gate_3956e953_u_kc409b8be();
t_3 = k_strata_kernel_agents_gate_3956e953_u_k5de0ebe2();
t_4 = k_strata_kernel_agents_refuse_765ed80c_u(t_0, t_1, t_2, t_3);
r_105 = Tstrata_types_Result_43d5a869 { v: Arc::new(__nm_Tstrata_types_Result_43d5a869::C1(t_4)) };
}
}
}
return r_105;
}

pub fn k_strata_kernel_agents_gate_3956e953_u_o0(mut a2: Tstrata_types_AgentCall, mut v_10: Tstrata_types_PrincipalId, mut a0: Tstrata_types_TenantState, mut a3: Tstrata_types_Intent, mut a1: Tstrata_types_Context) -> Tstrata_types_Result_43d5a869 {
let mut x_11: Tstrata_types_PrincipalId;
let mut x_12: Arc<Vec<Arc<String>>>;
let mut t_13: Tstd_Option_ac72a09a;
let mut r_104: Tstrata_types_Result_43d5a869;
let mut r_105: Tstrata_types_Result_43d5a869;
x_11 = a2.f_0;
x_12 = a2.f_1;
t_13 = k_strata_kernel_agents_agent_named_60dd6bb0(x_11.clone());
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_14: Arc<Vec<Tstrata_types_Check>>;
let mut t_15: Tstrata_types_ErrorKind;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Tstrata_types_DomainError;
t_14 = k_strata_kernel_agents_gate_3956e953_u_k44b1cee6();
t_15 = k_strata_kernel_agents_gate_3956e953_u_k9c0bd87d();
t_16 = k_strata_kernel_agents_gate_3956e953_u_k45e251c6();
t_17 = k_strata_kernel_agents_gate_3956e953_u_k8ad09786();
t_18 = __nm_cat(x_11.f_0, &*{t_17});
t_19 = k_strata_kernel_agents_refuse_765ed80c_u(t_14, t_15, t_16, t_18);
r_104 = Tstrata_types_Result_43d5a869 { v: Arc::new(__nm_Tstrata_types_Result_43d5a869::C1(t_19)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut t_21: Arc<Vec<Tstrata_types_Check>>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Tstrata_types_Check;
let mut x_27: Arc<Vec<Tstrata_types_Check>>;
let mut t_28: Tstd_Option_ac72a09a;
let mut r_103: Tstrata_types_Result_43d5a869;
t_21 = k_strata_kernel_agents_gate_3956e953_u_k44b1cee6();
t_22 = k_strata_kernel_agents_gate_3956e953_u_k97120c42();
t_23 = k_strata_kernel_agents_gate_3956e953_u_k3de2cccd();
t_24 = __nm_cat(x_11.f_0.clone(), &*{t_23});
t_25 = __nm_cat(t_24, &*{v_10.f_0});
t_26 = Tstrata_types_Check { f_0: t_22, f_1: 1u8, f_2: t_25 };
x_27 = { let mut __t = t_21; let __v = t_26; __nm_push("strata.kernel.agents.gate", &mut __t, __v); __t };
t_28 = k_strata_kernel_agents_admin_scope_fc12d2aa(x_12.clone());
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut x_29: Tstd_Set_284063f7;
let mut t_30: Arc<Vec<Arc<String>>>;
let mut t_31: Tstd_Option_ac72a09a;
let mut t_32: Tstd_Option_ac72a09a;
let mut t_34: u64;
let mut t_35: u64;
let mut r_91: Tstrata_types_Result_43d5a869;
x_29 = k_strata_kernel_agents_admin_powers_9aa32daf_u(a0.f_6.clone(), a0.f_5.clone(), x_11.clone());
t_30 = k_std_set_elements_d9bfcab4(x_29);
t_31 = k_strata_kernel_agents_gate_3956e953_u_k8a43ee64();
t_32 = t_31;
t_34 = 0u64;
t_35 = (t_30.len() as u64);
'l_L_36: loop {
__nm_tick("strata.kernel.agents.gate");
let mut t_33: Arc<String>;
let mut r_38: Tstd_Option_ac72a09a;
if ((((t_34) >= (t_35)) as u8)) != 0 {
break 'l_L_36;
} else {
}
t_33 = t_30[__nm_ix(t_34)].clone();
{ let __nm_s = t_32.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_38 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_33)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_38 = t_32;
}
_ => {
__nm_trap();
}
}
}
t_32 = r_38;
t_34 = (t_34).wrapping_add(1u64);
}
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_39: Arc<String>;
let mut t_40: Tstrata_types_Check;
let mut x_41: Arc<Vec<Tstrata_types_Check>>;
let mut x_42: Tstrata_types_AgentPolicy;
let mut t_43: Tstrata_types_AgentPolicy;
let mut t_44: u8;
let mut r_81: Tstrata_types_Result_43d5a869;
t_39 = k_strata_kernel_agents_gate_3956e953_u_kb05a9b58();
t_40 = Tstrata_types_Check { f_0: t_39, f_1: 1u8, f_2: x_11.f_0.clone() };
x_41 = { let mut __t = x_27; let __v = t_40; __nm_push("strata.kernel.agents.gate", &mut __t, __v); __t };
x_42 = k_strata_kernel_agents_policy_of_ae46c8a6_u(a0.clone(), a3.clone());
t_43 = k_strata_kernel_agents_gate_3956e953_u_k829ae7e3();
t_44 = k_strata_types_AgentPolicy_eq_8cc71127_u(x_42.clone(), t_43);
if (t_44) != 0 {
let mut t_45: Tstrata_types_ErrorKind;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Tstrata_types_DomainError;
t_45 = k_strata_kernel_agents_gate_3956e953_u_k3b9506a6();
t_46 = k_strata_kernel_agents_gate_3956e953_u_kbd23e159();
t_47 = k_strata_kernel_agents_gate_3956e953_u_k2e4fe34a();
t_48 = k_strata_kernel_intent_Intent_name_5451fcbd(a3);
t_49 = __nm_cat(t_47, &*{t_48});
t_50 = k_strata_kernel_agents_gate_3956e953_u_k66fb4ce0();
t_51 = __nm_cat(t_49, &*{t_50});
t_52 = k_strata_kernel_agents_refuse_765ed80c_u(x_41, t_45, t_46, t_51);
r_81 = Tstrata_types_Result_43d5a869 { v: Arc::new(__nm_Tstrata_types_Result_43d5a869::C1(t_52)) };
} else {
let mut t_53: Arc<String>;
let mut t_54: Arc<String>;
let mut t_55: Tstrata_types_Check;
let mut x_56: Arc<Vec<Tstrata_types_Check>>;
let mut t_57: Tstd_Option_ac72a09a;
let mut r_80: Tstrata_types_Result_43d5a869;
t_53 = k_strata_kernel_agents_gate_3956e953_u_kbd23e159();
t_54 = k_strata_kernel_debug_types_AgentPolicy_52f85771(x_42.clone());
t_55 = Tstrata_types_Check { f_0: t_53, f_1: 1u8, f_2: t_54 };
x_56 = { let mut __t = x_41; let __v = t_55; __nm_push("strata.kernel.agents.gate", &mut __t, __v); __t };
t_57 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u(a0.clone(), x_11, a3.clone());
{ let __nm_s = t_57;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_58: Tstd_Option_ac72a09a;
let mut r_75: Tstrata_types_Result_43d5a869;
t_58 = k_strata_kernel_agents_scope_problem_e5050292_u(a0.clone(), x_12, a3.clone());
{ let __nm_s = t_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_59: Tstrata_types_AgentPolicy;
let mut t_60: u8;
let mut r_70: Tstrata_types_Result_43d5a869;
t_59 = k_strata_kernel_agents_gate_3956e953_u_k5e38db63();
t_60 = k_strata_types_AgentPolicy_eq_8cc71127_u(x_42, t_59);
if (t_60) != 0 {
let mut t_61: Tstd_Option_78041ebc;
let mut r_69: Tstrata_types_Result_43d5a869;
t_61 = k_strata_kernel_holds_change_of_433a459d(a3);
{ let __nm_s = t_61;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_78041ebc::C0 => {
let mut t_62: Tstrata_types_ErrorKind;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Tstrata_types_DomainError;
t_62 = k_strata_kernel_agents_gate_3956e953_u_k3b9506a6();
t_63 = k_strata_kernel_agents_gate_3956e953_u_kbd23e159();
t_64 = k_strata_kernel_agents_gate_3956e953_u_k76aca835();
t_65 = k_strata_kernel_agents_refuse_765ed80c_u(x_56, t_62, t_63, t_64);
r_69 = Tstrata_types_Result_43d5a869 { v: Arc::new(__nm_Tstrata_types_Result_43d5a869::C1(t_65)) };
}
__nm_Tstd_Option_78041ebc::C1(__f0) => {
let mut v_66: Tstrata_types_HeldChange;
let mut t_67: Tstrata_types_CapabilityName;
let mut t_68: Tstrata_kernel_agents_Gate;
v_66 = __f0;
t_67 = k_strata_kernel_agents_approver_of_d0501944_u(a0, a1, v_66);
t_68 = Tstrata_kernel_agents_Gate { v: Arc::new(__nm_Tstrata_kernel_agents_Gate::C1(t_67)) };
r_69 = Tstrata_types_Result_43d5a869 { v: Arc::new(__nm_Tstrata_types_Result_43d5a869::C0(t_68)) };
}
_ => {
__nm_trap();
}
}
}
r_70 = r_69;
} else {
r_70 = k_strata_kernel_agents_gate_3956e953_u_k38e22084();
}
r_75 = r_70;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_71: Arc<String>;
let mut t_72: Tstrata_types_ErrorKind;
let mut t_73: Arc<String>;
let mut t_74: Tstrata_types_DomainError;
v_71 = __f0;
t_72 = k_strata_kernel_agents_gate_3956e953_u_k9c0bd87d();
t_73 = k_strata_kernel_agents_gate_3956e953_u_k13e27497();
t_74 = k_strata_kernel_agents_refuse_765ed80c_u(x_56, t_72, t_73, v_71);
r_75 = Tstrata_types_Result_43d5a869 { v: Arc::new(__nm_Tstrata_types_Result_43d5a869::C1(t_74)) };
}
_ => {
__nm_trap();
}
}
}
r_80 = r_75;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_76: Arc<String>;
let mut t_77: Tstrata_types_ErrorKind;
let mut t_78: Arc<String>;
let mut t_79: Tstrata_types_DomainError;
v_76 = __f0;
t_77 = k_strata_kernel_agents_gate_3956e953_u_k9c0bd87d();
t_78 = k_strata_kernel_agents_gate_3956e953_u_kd0bdd7e5();
t_79 = k_strata_kernel_agents_refuse_765ed80c_u(x_56, t_77, t_78, v_76);
r_80 = Tstrata_types_Result_43d5a869 { v: Arc::new(__nm_Tstrata_types_Result_43d5a869::C1(t_79)) };
}
_ => {
__nm_trap();
}
}
}
r_81 = r_80;
}
r_91 = r_81;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_82: Arc<String>;
let mut t_83: Tstrata_types_ErrorKind;
let mut t_84: Arc<String>;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Tstrata_types_DomainError;
v_82 = __f0;
t_83 = k_strata_kernel_agents_gate_3956e953_u_k279f165a();
t_84 = k_strata_kernel_agents_gate_3956e953_u_kb05a9b58();
t_85 = k_strata_kernel_agents_gate_3956e953_u_ka369a1c5();
t_86 = __nm_cat(t_85, &*{x_11.f_0});
t_87 = k_strata_kernel_agents_gate_3956e953_u_kfdefd156();
t_88 = __nm_cat(t_86, &*{t_87});
t_89 = __nm_cat(t_88, &*{v_82});
t_90 = k_strata_kernel_agents_refuse_765ed80c_u(x_27, t_83, t_84, t_89);
r_91 = Tstrata_types_Result_43d5a869 { v: Arc::new(__nm_Tstrata_types_Result_43d5a869::C1(t_90)) };
}
_ => {
__nm_trap();
}
}
}
r_103 = r_91;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_92: Arc<String>;
let mut t_93: Tstrata_types_ErrorKind;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Arc<String>;
let mut t_98: Arc<String>;
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Tstrata_types_DomainError;
v_92 = __f0;
t_93 = k_strata_kernel_agents_gate_3956e953_u_k279f165a();
t_94 = k_strata_kernel_agents_gate_3956e953_u_kd013c399();
t_95 = k_strata_kernel_agents_gate_3956e953_u_kbd5b5d1f();
t_96 = __nm_cat(t_95, &*{x_11.f_0});
t_97 = k_strata_kernel_agents_gate_3956e953_u_k02d51f42();
t_98 = __nm_cat(t_96, &*{t_97});
t_99 = __nm_cat(t_98, &*{v_92});
t_100 = k_strata_kernel_agents_gate_3956e953_u_k824872cf();
t_101 = __nm_cat(t_99, &*{t_100});
t_102 = k_strata_kernel_agents_refuse_765ed80c_u(x_27, t_93, t_94, t_101);
r_103 = Tstrata_types_Result_43d5a869 { v: Arc::new(__nm_Tstrata_types_Result_43d5a869::C1(t_102)) };
}
_ => {
__nm_trap();
}
}
}
r_104 = r_103;
}
_ => {
__nm_trap();
}
}
}
r_105 = r_104;
return r_105;
}

pub fn k_strata_kernel_agents_made_by_b9c03b91_u(mut a0: Tstd_Tuple2_aa4f8bcf, mut a1: Tstd_Tuple2_aa4f8bcf) -> Tstd_Option_ac72a09a {
let mut t_0: Tstd_Set_129b97bf;
let mut t_1: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_3: Tstd_Option_ac72a09a;
let mut t_5: u64;
let mut t_6: u64;
t_0 = k_strata_kernel_agents_agents_of_f294e576_u(a1.f_0.clone(), a1.f_1.clone());
t_1 = k_std_set_elements_46e3272e(t_0);
t_2 = k_strata_kernel_agents_made_by_b9c03b91_u_k78b23b6e();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.agents.made_by");
let mut t_4: Tstrata_types_PrincipalId;
let mut r_29: Tstd_Option_ac72a09a;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_8: Tstd_Set_284063f7;
let mut t_9: Arc<Vec<Arc<String>>>;
let mut t_10: Tstd_Option_ac72a09a;
let mut t_11: Tstd_Option_ac72a09a;
let mut t_13: u64;
let mut t_14: u64;
t_8 = k_strata_kernel_agents_admin_powers_9aa32daf_u(a1.f_0.clone(), a1.f_1.clone(), t_4.clone());
t_9 = k_std_set_elements_d9bfcab4(t_8);
t_10 = k_strata_kernel_agents_made_by_b9c03b91_u_k78b23b6e();
t_11 = t_10;
t_13 = 0u64;
t_14 = (t_9.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.agents.made_by");
let mut t_12: Arc<String>;
let mut r_27: Tstd_Option_ac72a09a;
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = t_9[__nm_ix(t_13)].clone();
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_16: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_17: Tstd_Set_284063f7;
let mut t_18: u8;
let mut t_19: u8;
let mut r_25: Tstd_Option_ac72a09a;
t_16 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_17 = k_strata_kernel_agents_admin_powers_9aa32daf_u(a0.f_0.clone(), a0.f_1.clone(), t_4.clone());
t_18 = k_std_set_has_d3ea80de_u(t_16, t_17, t_12.clone());
t_19 = ((t_18) ^ (1u8));
if (t_19) != 0 {
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
t_20 = k_strata_kernel_agents_made_by_b9c03b91_u_k8b31b4d4();
t_21 = k_strata_kernel_agents_made_by_b9c03b91_u_k5c677d49();
t_22 = __nm_cat(t_21, &*{t_12});
t_23 = __nm_cat(t_4.f_0.clone(), &*{t_22});
t_24 = __nm_cat(t_20, &*{t_23});
r_25 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_24)) };
} else {
r_25 = k_strata_kernel_agents_made_by_b9c03b91_u_k78b23b6e();
}
r_27 = r_25;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_26: Arc<String>;
v_26 = __f0;
r_27 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_26)) };
}
_ => {
__nm_trap();
}
}
}
t_11 = r_27;
t_13 = (t_13).wrapping_add(1u64);
}
r_29 = t_11;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_28: Arc<String>;
v_28 = __f0;
r_29 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_28)) };
}
_ => {
__nm_trap();
}
}
}
t_3 = r_29;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

fn k_strata_kernel_agents_made_by_b9c03b91_u_k5c677d49__nm_init() -> Arc<String> {
return Arc::new(String::from(" would hold an administration power: "));
}

pub fn k_strata_kernel_agents_made_by_b9c03b91_u_k5c677d49() -> Arc<String> { __nm_konst(17740053271914194995u64, "k_strata_kernel_agents_made_by_b9c03b91_u_k5c677d49", k_strata_kernel_agents_made_by_b9c03b91_u_k5c677d49__nm_init) }

fn k_strata_kernel_agents_made_by_b9c03b91_u_k78b23b6e__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_agents_made_by_b9c03b91_u_k78b23b6e() -> Tstd_Option_ac72a09a { __nm_konst(8406538630644381462u64, "k_strata_kernel_agents_made_by_b9c03b91_u_k78b23b6e", k_strata_kernel_agents_made_by_b9c03b91_u_k78b23b6e__nm_init) }

fn k_strata_kernel_agents_made_by_b9c03b91_u_k8b31b4d4__nm_init() -> Arc<String> {
return Arc::new(String::from("the agent "));
}

pub fn k_strata_kernel_agents_made_by_b9c03b91_u_k8b31b4d4() -> Arc<String> { __nm_konst(9538964858278281159u64, "k_strata_kernel_agents_made_by_b9c03b91_u_k8b31b4d4", k_strata_kernel_agents_made_by_b9c03b91_u_k8b31b4d4__nm_init) }

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstd_Tuple4_4e479f68, mut a4: u8, mut a5: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut x_1: Tstd_Option_deb6976a;
let mut r_122: Arc<Vec<Arc<String>>>;
t_0 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
x_1 = k_std_map_get_44a7418e_u(t_0, a0.f_8.clone(), a3.f_0.clone());
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
t_2 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kbd9f74e9();
t_3 = __nm_cat(t_2, &*{a1});
t_4 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k09e45374();
t_5 = __nm_cat(t_3, &*{t_4});
t_6 = a3.f_0.f_0;
t_7 = __nm_cat(t_5, &*{t_6});
r_122 = { let mut __t = a5; let __v = t_7; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
let mut v_8: Tstrata_types_QueryDef;
v_8 = __f0;
r_122 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_o0(v_8, a3, a5, a1, a0, a2, a4);
}
_ => {
__nm_trap();
}
}
}
return r_122;
}

fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k09e45374__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown query "));
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k09e45374() -> Arc<String> { __nm_konst(12379166213421158559u64, "k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k09e45374", k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k09e45374__nm_init) }

fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k30016ee7__nm_init() -> Arc<String> {
return Arc::new(String::from(" has no parameter "));
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k30016ee7() -> Arc<String> { __nm_konst(16378044061370502836u64, "k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k30016ee7", k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k30016ee7__nm_init) }

fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k5181eaa6__nm_init() -> Arc<String> {
return Arc::new(String::from(" must group by a reference field to "));
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k5181eaa6() -> Arc<String> { __nm_konst(3606452055015245377u64, "k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k5181eaa6", k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k5181eaa6__nm_init) }

fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6e434e84__nm_init() -> Arc<String> {
return Arc::new(String::from(": query "));
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6e434e84() -> Arc<String> { __nm_konst(3081292390466024954u64, "k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6e434e84", k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6e434e84__nm_init) }

fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6f6fa6be__nm_init() -> Arc<String> {
return Arc::new(String::from(" reads a section, which a row lookup does not"));
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6f6fa6be() -> Arc<String> { __nm_konst(9569220841005006946u64, "k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6f6fa6be", k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6f6fa6be__nm_init) }

fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6f76d1bc__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6f76d1bc() -> Arc<String> { __nm_konst(3256353508771175873u64, "k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6f76d1bc", k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6f76d1bc__nm_init) }

fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k87ee89f9__nm_init() -> Arc<String> {
return Arc::new(String::from(" is given the rows, not an argument"));
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k87ee89f9() -> Arc<String> { __nm_konst(14525191425999992139u64, "k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k87ee89f9", k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k87ee89f9__nm_init) }

fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k89a17c0c__nm_init() -> Arc<String> {
return Arc::new(String::from(": aggregate "));
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k89a17c0c() -> Arc<String> { __nm_konst(6467798858365296143u64, "k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k89a17c0c", k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k89a17c0c__nm_init) }

fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k9367a3ff__nm_init() -> Arc<Vec<Tstd_Tuple2_ee79482c>> {
return Arc::new(Vec::<Tstd_Tuple2_ee79482c>::new());
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k9367a3ff() -> Arc<Vec<Tstd_Tuple2_ee79482c>> { __nm_konst(10404845661680939708u64, "k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k9367a3ff", k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k9367a3ff__nm_init) }

fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kb1a905d8__nm_init() -> Arc<String> {
return Arc::new(String::from(" for the rows"));
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kb1a905d8() -> Arc<String> { __nm_konst(3612695542389967436u64, "k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kb1a905d8", k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kb1a905d8__nm_init) }

fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kb86ae906__nm_init() -> Arc<String> {
return Arc::new(String::from(": a mark is a count grouped by the row reference alone"));
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kb86ae906() -> Arc<String> { __nm_konst(8123489510410218630u64, "k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kb86ae906", k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kb86ae906__nm_init) }

fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kbd9f74e9__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kbd9f74e9() -> Arc<String> { __nm_konst(1822543380217598481u64, "k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kbd9f74e9", k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kbd9f74e9__nm_init) }

fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kc7712498__nm_init() -> Tstd_Option_414b82b7 {
return Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kc7712498() -> Tstd_Option_414b82b7 { __nm_konst(7360753068431802457u64, "k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kc7712498", k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kc7712498__nm_init) }

fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kdd810812__nm_init() -> Arc<String> {
return Arc::new(String::from(" declares no aggregate "));
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kdd810812() -> Arc<String> { __nm_konst(603658479657721128u64, "k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kdd810812", k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kdd810812__nm_init) }

fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_ke14bc2a7__nm_init() -> Arc<String> {
return Arc::new(String::from(" has no list parameter "));
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_ke14bc2a7() -> Arc<String> { __nm_konst(8649818912150895310u64, "k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_ke14bc2a7", k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_ke14bc2a7__nm_init) }

fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_ke3073e9c__nm_init() -> Arc<String> {
return Arc::new(String::from(": a join groups by the row reference and a second field"));
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_ke3073e9c() -> Arc<String> { __nm_konst(10093977007571270676u64, "k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_ke3073e9c", k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_ke3073e9c__nm_init) }

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_o0(mut v_8: Tstrata_types_QueryDef, mut a3: Tstd_Tuple4_4e479f68, mut a5: Arc<Vec<Arc<String>>>, mut a1: Arc<String>, mut a0: Tstrata_types_TenantSchema, mut a2: Tstrata_types_ObjectTypeId, mut a4: u8) -> Arc<Vec<Arc<String>>> {
let mut x_9: Tstd_Set_284063f7;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: u8;
let mut r_21: Arc<Vec<Arc<String>>>;
let mut x_22: Arc<Vec<Arc<String>>>;
let mut r_24: Arc<Vec<Tstd_Tuple2_ee79482c>>;
let mut x_25: Arc<Vec<Tstd_Tuple2_ee79482c>>;
let mut t_26: Arc<Vec<Arc<String>>>;
let mut t_28: u64;
let mut t_29: u64;
let mut x_62: Arc<Vec<Arc<String>>>;
let mut t_63: Arc<Vec<Tstrata_types_AggregateDef>>;
let mut t_64: Tstd_Option_414b82b7;
let mut t_65: Tstd_Option_414b82b7;
let mut t_67: u64;
let mut t_68: u64;
let mut x_74: Tstd_Option_414b82b7;
let mut r_121: Arc<Vec<Arc<String>>>;
let mut r_122: Arc<Vec<Arc<String>>>;
x_9 = v_8.f_3.clone();
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_set_has_d3ea80de_u(t_10, x_9.clone(), a3.f_2.clone());
if (t_11) != 0 {
r_21 = a5;
} else {
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
t_12 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6e434e84();
t_13 = __nm_cat(a1.clone(), &*{t_12});
t_14 = a3.f_0.f_0.clone();
t_15 = __nm_cat(t_13, &*{t_14});
t_16 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_ke14bc2a7();
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = __nm_cat(t_17, &*{a3.f_2.clone()});
t_19 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kb1a905d8();
t_20 = __nm_cat(t_18, &*{t_19});
r_21 = { let mut __t = a5; let __v = t_20; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
}
x_22 = r_21;
{ let __nm_s = a3.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_4754939d::C0 => {
r_24 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k9367a3ff();
}
__nm_Tstd_Option_4754939d::C1(__f0) => {
let mut v_23: Tstd_Map_be31dcb4;
v_23 = __f0.clone();
r_24 = k_std_map_entries_1d1ceaac(v_23);
}
_ => {
__nm_trap();
}
}
}
x_25 = r_24;
t_26 = x_22;
t_28 = 0u64;
t_29 = (x_25.len() as u64);
'l_L_30: loop {
__nm_tick("strata.kernel.aggregates.row_lookup_problems");
let mut t_27: Tstd_Tuple2_ee79482c;
let mut t_31: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_32: u8;
let mut r_40: Arc<Vec<Arc<String>>>;
let mut x_41: Arc<Vec<Arc<String>>>;
let mut t_42: u8;
let mut r_48: Arc<Vec<Arc<String>>>;
let mut x_49: Arc<Vec<Arc<String>>>;
let mut r_61: Arc<Vec<Arc<String>>>;
if ((((t_28) >= (t_29)) as u8)) != 0 {
break 'l_L_30;
} else {
}
t_27 = x_25[__nm_ix(t_28)].clone();
t_31 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_32 = k_std_set_has_d3ea80de_u(t_31, x_9.clone(), t_27.f_0.clone());
if (t_32) != 0 {
r_40 = t_26;
} else {
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
t_33 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6e434e84();
t_34 = __nm_cat(a1.clone(), &*{t_33});
t_35 = a3.f_0.f_0.clone();
t_36 = __nm_cat(t_34, &*{t_35});
t_37 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k30016ee7();
t_38 = __nm_cat(t_36, &*{t_37});
t_39 = __nm_cat(t_38, &*{t_27.f_0.clone()});
r_40 = { let mut __t = t_26; let __v = t_39; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
}
x_41 = r_40;
t_42 = __nm_seq(&*{t_27.f_0.clone()}, &*{a3.f_2.clone()});
if (t_42) != 0 {
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
t_43 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6f76d1bc();
t_44 = __nm_cat(a1.clone(), &*{t_43});
t_45 = __nm_cat(t_44, &*{a3.f_2.clone()});
t_46 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k87ee89f9();
t_47 = __nm_cat(t_45, &*{t_46});
r_48 = { let mut __t = x_41; let __v = t_47; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
} else {
r_48 = x_41;
}
x_49 = r_48;
{ let __nm_s = t_27.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
t_55 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6f76d1bc();
t_56 = __nm_cat(a1.clone(), &*{t_55});
t_57 = __nm_cat(t_56, &*{t_27.f_0});
t_58 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6f6fa6be();
t_59 = __nm_cat(t_57, &*{t_58});
r_61 = { let mut __t = x_49; let __v = t_59; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
}
_ => {
r_61 = x_49;
}
}
}
t_26 = r_61;
t_28 = (t_28).wrapping_add(1u64);
}
x_62 = t_26;
t_63 = k_strata_kernel_aggregates_aggregates_of_f9b6f456(v_8.clone());
t_64 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kc7712498();
t_65 = t_64;
t_67 = 0u64;
t_68 = (t_63.len() as u64);
'l_L_69: loop {
__nm_tick("strata.kernel.aggregates.row_lookup_problems");
let mut t_66: Tstrata_types_AggregateDef;
let mut r_73: Tstd_Option_414b82b7;
if ((((t_67) >= (t_68)) as u8)) != 0 {
break 'l_L_69;
} else {
}
t_66 = t_63[__nm_ix(t_67)].clone();
{ let __nm_s = t_65.clone();
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
let mut t_70: u8;
let mut r_71: Tstd_Option_414b82b7;
t_70 = k_strata_types_AggregateId_eq_ff20ac64_u(t_66.f_0.clone(), a3.f_1.clone());
if (t_70) != 0 {
r_71 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C1(t_66)) };
} else {
r_71 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kc7712498();
}
r_73 = r_71;
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
r_73 = t_65;
}
_ => {
__nm_trap();
}
}
}
t_65 = r_73;
t_67 = (t_67).wrapping_add(1u64);
}
x_74 = t_65;
{ let __nm_s = x_74;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_414b82b7::C0 => {
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
t_75 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6e434e84();
t_76 = __nm_cat(a1, &*{t_75});
t_77 = a3.f_0.f_0;
t_78 = __nm_cat(t_76, &*{t_77});
t_79 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kdd810812();
t_80 = __nm_cat(t_78, &*{t_79});
t_81 = a3.f_1.f_0;
t_82 = __nm_cat(t_80, &*{t_81});
r_121 = { let mut __t = x_62; let __v = t_82; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
let mut v_83: Tstrata_types_AggregateDef;
v_83 = __f0;
r_121 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_o1(v_83, a0, v_8, a2, x_62, a1, a3, a4);
}
_ => {
__nm_trap();
}
}
}
r_122 = r_121;
return r_122;
}

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_o1(mut v_83: Tstrata_types_AggregateDef, mut a0: Tstrata_types_TenantSchema, mut v_8: Tstrata_types_QueryDef, mut a2: Tstrata_types_ObjectTypeId, mut x_62: Arc<Vec<Arc<String>>>, mut a1: Arc<String>, mut a3: Tstd_Tuple4_4e479f68, mut a4: u8) -> Arc<Vec<Arc<String>>> {
let mut r_96: u8;
let mut r_104: Arc<Vec<Arc<String>>>;
let mut x_105: Arc<Vec<Arc<String>>>;
let mut r_119: Arc<Vec<Arc<String>>>;
let mut x_120: Arc<Vec<Arc<String>>>;
let mut r_121: Arc<Vec<Arc<String>>>;
{ let __nm_s = v_83.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_96 = 0u8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_84: Tstrata_types_FieldId;
let mut t_85: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_86: Tstd_Option_c840c1c2;
let mut r_95: u8;
v_84 = __f0;
t_85 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_86 = k_std_map_get_72d7be2b_u(t_85, a0.f_1, v_8.f_1);
{ let __nm_s = t_86;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_95 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_87: Tstrata_types_ObjectTypeDef;
let mut t_88: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_89: Tstd_Option_0e9265c3;
let mut r_94: u8;
v_87 = __f0;
t_88 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_89 = k_std_map_get_57f6cd71_u(t_88, v_87.f_2, v_84);
{ let __nm_s = t_89;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_94 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_90: Tstrata_types_FieldDef;
let mut t_91: Tstd_Option_7c596d00;
let mut r_93: u8;
v_90 = __f0;
t_91 = k_strata_kernel_types_FieldType_ref_target_01044950(v_90.f_2);
{ let __nm_s = t_91;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_93 = 0u8;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_92: Tstd_Tuple3_80823475;
v_92 = __f0;
r_93 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_92.f_0, a2.clone());
}
_ => {
__nm_trap();
}
}
}
r_94 = r_93;
}
_ => {
__nm_trap();
}
}
}
r_95 = r_94;
}
_ => {
__nm_trap();
}
}
}
r_96 = r_95;
}
_ => {
__nm_trap();
}
}
}
if (r_96) != 0 {
r_104 = x_62;
} else {
let mut t_97: Arc<String>;
let mut t_98: Arc<String>;
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
t_97 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k89a17c0c();
t_98 = __nm_cat(a1.clone(), &*{t_97});
t_99 = a3.f_1.f_0;
t_100 = __nm_cat(t_98, &*{t_99});
t_101 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k5181eaa6();
t_102 = __nm_cat(t_100, &*{t_101});
t_103 = __nm_cat(t_102, &*{a2.f_0});
r_104 = { let mut __t = x_62; let __v = t_103; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
}
x_105 = r_104;
if (a4) != 0 {
let mut r_106: u8;
let mut t_107: u8;
let mut r_109: u8;
let mut t_110: u8;
let mut r_113: Arc<Vec<Arc<String>>>;
{ let __nm_s = v_83.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AggregateKind::C0 => {
r_106 = 1u8;
}
_ => {
r_106 = 0u8;
}
}
}
t_107 = ((r_106) ^ (1u8));
{ let __nm_s = v_83.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_109 = 0u8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
r_109 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_110 = ((t_107) | (r_109));
if (t_110) != 0 {
let mut t_111: Arc<String>;
let mut t_112: Arc<String>;
t_111 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kb86ae906();
t_112 = __nm_cat(a1, &*{t_111});
r_113 = { let mut __t = x_105; let __v = t_112; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
} else {
r_113 = x_105;
}
r_119 = r_113;
} else {
let mut r_115: u8;
let mut r_118: Arc<Vec<Arc<String>>>;
{ let __nm_s = v_83.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_115 = 1u8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
r_115 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_115) != 0 {
let mut t_116: Arc<String>;
let mut t_117: Arc<String>;
t_116 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_ke3073e9c();
t_117 = __nm_cat(a1, &*{t_116});
r_118 = { let mut __t = x_105; let __v = t_117; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
} else {
r_118 = x_105;
}
r_119 = r_118;
}
x_120 = r_119;
r_121 = x_120;
return r_121;
}

pub fn k_strata_kernel_capabilities_grant_problem_33cb81c1_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_RoleId, mut a2: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_0: u8;
let mut t_1: u8;
let mut r_29: Tstd_Option_ac72a09a;
t_0 = k_strata_kernel_capabilities_is_product_fo_509ee255(a2.clone());
t_1 = ((t_0) ^ (1u8));
if (t_1) != 0 {
r_29 = k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k3472f645();
} else {
let mut t_2: u8;
let mut t_3: u8;
let mut r_28: Tstd_Option_ac72a09a;
t_2 = k_strata_kernel_capabilities_is_declared_8719de03_u(a0, a2.clone());
t_3 = ((t_2) ^ (1u8));
if (t_3) != 0 {
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
t_4 = k_strata_kernel_capabilities_grant_problem_33cb81c1_u_kfb547343();
t_5 = __nm_cat(t_4, &*{a2});
t_6 = k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k1db1289b();
t_7 = __nm_cat(t_5, &*{t_6});
r_28 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_7)) };
} else {
let mut x_8: Tstd_Option_ac72a09a;
let mut x_9: Tstd_Option_ac72a09a;
let mut r_27: Tstd_Option_ac72a09a;
x_8 = k_strata_kernel_capabilities_namespace_of_7626dbd0(a1.f_0.clone());
x_9 = k_strata_kernel_capabilities_namespace_of_7626dbd0(a2.clone());
{ let __nm_s = x_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_27 = k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k3472f645();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_10: Arc<String>;
let mut r_26: Tstd_Option_ac72a09a;
v_10 = __f0;
{ let __nm_s = x_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_26 = k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k3472f645();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_11: Arc<String>;
let mut t_12: u8;
let mut t_13: u8;
let mut r_25: Tstd_Option_ac72a09a;
v_11 = __f0;
t_12 = __nm_seq(&*{v_10.clone()}, &*{v_11.clone()});
t_13 = ((t_12) ^ (1u8));
if (t_13) != 0 {
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
t_14 = k_strata_kernel_capabilities_grant_problem_33cb81c1_u_kfb547343();
t_15 = __nm_cat(t_14, &*{a2});
t_16 = k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k03cb2acf();
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = __nm_cat(t_17, &*{v_11});
t_19 = k_strata_kernel_capabilities_grant_problem_33cb81c1_u_ke25691c1();
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = __nm_cat(t_20, &*{a1.f_0});
t_22 = k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k7d828201();
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = __nm_cat(t_23, &*{v_10});
r_25 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_24)) };
} else {
r_25 = k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k3472f645();
}
r_26 = r_25;
}
_ => {
__nm_trap();
}
}
}
r_27 = r_26;
}
_ => {
__nm_trap();
}
}
}
r_28 = r_27;
}
r_29 = r_28;
}
return r_29;
}

fn k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k03cb2acf__nm_init() -> Arc<String> {
return Arc::new(String::from(" belongs to product "));
}

pub fn k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k03cb2acf() -> Arc<String> { __nm_konst(14920940306351789917u64, "k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k03cb2acf", k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k03cb2acf__nm_init) }

fn k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k1db1289b__nm_init() -> Arc<String> {
return Arc::new(String::from(" is neither a platform capability nor declared in the tenant"));
}

pub fn k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k1db1289b() -> Arc<String> { __nm_konst(9720877247265777127u64, "k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k1db1289b", k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k1db1289b__nm_init) }

fn k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k3472f645__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k3472f645() -> Tstd_Option_ac72a09a { __nm_konst(6550575955255232297u64, "k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k3472f645", k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k3472f645__nm_init) }

fn k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k7d828201__nm_init() -> Arc<String> {
return Arc::new(String::from(" to product "));
}

pub fn k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k7d828201() -> Arc<String> { __nm_konst(1125098315011612605u64, "k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k7d828201", k_strata_kernel_capabilities_grant_problem_33cb81c1_u_k7d828201__nm_init) }

fn k_strata_kernel_capabilities_grant_problem_33cb81c1_u_ke25691c1__nm_init() -> Arc<String> {
return Arc::new(String::from(" and role "));
}

pub fn k_strata_kernel_capabilities_grant_problem_33cb81c1_u_ke25691c1() -> Arc<String> { __nm_konst(15581076725699498787u64, "k_strata_kernel_capabilities_grant_problem_33cb81c1_u_ke25691c1", k_strata_kernel_capabilities_grant_problem_33cb81c1_u_ke25691c1__nm_init) }

fn k_strata_kernel_capabilities_grant_problem_33cb81c1_u_kfb547343__nm_init() -> Arc<String> {
return Arc::new(String::from("capability "));
}

pub fn k_strata_kernel_capabilities_grant_problem_33cb81c1_u_kfb547343() -> Arc<String> { __nm_konst(8544895243106084342u64, "k_strata_kernel_capabilities_grant_problem_33cb81c1_u_kfb547343", k_strata_kernel_capabilities_grant_problem_33cb81c1_u_kfb547343__nm_init) }

pub fn k_strata_kernel_capabilities_is_declared_8719de03_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>) -> u8 {
let mut r_3: u8;
{ let __nm_s = a0.f_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_036c948e::C0 => {
r_3 = 0u8;
}
__nm_Tstd_Option_036c948e::C1(__f0) => {
let mut v_0: Tstd_Map_d4f4b733;
let mut t_1: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>;
let mut t_2: Tstrata_types_CapabilityName;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_CapabilityName| -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> { k_strata_types_CapabilityName_cmp_66e8d360(_a0) }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>) };
t_2 = Tstrata_types_CapabilityName { f_0: a1 };
r_3 = k_std_map_has_0c120a9d_u(t_1, v_0, t_2);
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_capabilities_is_product_fo_509ee255(mut a0: Arc<String>) -> u8 {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_capabilities_is_product_fo_509ee255_k4ac0d28d();
return k_std_str_contains_d3ca5232_u(a0, t_0);
}

fn k_strata_kernel_capabilities_is_product_fo_509ee255_k4ac0d28d__nm_init() -> Arc<String> {
return Arc::new(String::from("__"));
}

pub fn k_strata_kernel_capabilities_is_product_fo_509ee255_k4ac0d28d() -> Arc<String> { __nm_konst(14026105181513956659u64, "k_strata_kernel_capabilities_is_product_fo_509ee255_k4ac0d28d", k_strata_kernel_capabilities_is_product_fo_509ee255_k4ac0d28d__nm_init) }

pub fn k_strata_kernel_capabilities_namespace_of_7626dbd0(mut a0: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<String>;
let mut x_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_25: Tstd_Option_ac72a09a;
t_0 = k_strata_kernel_capabilities_namespace_of_7626dbd0_k5b07434d();
x_1 = k_std_str_find_f01bda8b_u(a0.clone(), t_0);
t_2 = Big::S(0i64);
t_3 = __nm_blt(x_1.clone(), t_2);
if (t_3) != 0 {
r_25 = k_strata_kernel_capabilities_namespace_of_7626dbd0_ka9c69ab6();
} else {
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: u64;
let mut x_7: Arc<String>;
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: Big;
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: Big;
let mut t_15: u64;
let mut x_16: Arc<String>;
let mut t_17: Big;
let mut t_18: Big;
let mut t_19: u8;
let mut t_20: Big;
let mut t_21: Big;
let mut t_22: u8;
let mut t_23: u8;
let mut r_24: Tstd_Option_ac72a09a;
t_4 = Big::S(0i64);
t_5 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(x_1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_5.clone(), t_4.clone()), x_1.clone())))))))) != 0 {
__nm_fail("strata.kernel.capabilities.namespace_of", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_6 = (((__nm_btos(t_4.clone())) as u64)).wrapping_add(((__nm_btos(x_1.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_4.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_6)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.capabilities.namespace_of", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_7 = __nm_sslice(&*{a0.clone()}, ((__nm_btos(t_4)) as u64), ((__nm_btos(x_1.clone())) as u64));
t_8 = Big::S(2i64);
t_9 = __nm_badd(x_1.clone(), t_8);
t_10 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_11 = Big::S(2i64);
t_12 = __nm_badd(x_1, t_11);
t_13 = __nm_bsub(t_10, t_12);
t_14 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_9.clone(), Big::S(0i64))) | (((__nm_blt(t_13.clone(), Big::S(0i64))) | (((__nm_blt(t_14.clone(), t_9.clone())) | (__nm_blt(__nm_bsub(t_14.clone(), t_9.clone()), t_13.clone())))))))) != 0 {
__nm_fail("strata.kernel.capabilities.namespace_of", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_15 = (((__nm_btos(t_9.clone())) as u64)).wrapping_add(((__nm_btos(t_13.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_9.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_15)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.capabilities.namespace_of", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_16 = __nm_sslice(&*{a0}, ((__nm_btos(t_9)) as u64), ((__nm_btos(t_13)) as u64));
t_17 = Big::S(0i64);
t_18 = __nm_bofu(((__nm_sblen(&*{x_7.clone()})) as u128));
t_19 = __nm_blt(t_17, t_18);
t_20 = Big::S(0i64);
t_21 = __nm_bofu(((__nm_sblen(&*{x_16})) as u128));
t_22 = __nm_blt(t_20, t_21);
t_23 = ((t_19) & (t_22));
if (t_23) != 0 {
r_24 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_7)) };
} else {
r_24 = k_strata_kernel_capabilities_namespace_of_7626dbd0_ka9c69ab6();
}
r_25 = r_24;
}
return r_25;
}

fn k_strata_kernel_capabilities_namespace_of_7626dbd0_k5b07434d__nm_init() -> Arc<String> {
return Arc::new(String::from("__"));
}

pub fn k_strata_kernel_capabilities_namespace_of_7626dbd0_k5b07434d() -> Arc<String> { __nm_konst(2327139420877089369u64, "k_strata_kernel_capabilities_namespace_of_7626dbd0_k5b07434d", k_strata_kernel_capabilities_namespace_of_7626dbd0_k5b07434d__nm_init) }

fn k_strata_kernel_capabilities_namespace_of_7626dbd0_ka9c69ab6__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_capabilities_namespace_of_7626dbd0_ka9c69ab6() -> Tstd_Option_ac72a09a { __nm_konst(18413359660912904196u64, "k_strata_kernel_capabilities_namespace_of_7626dbd0_ka9c69ab6", k_strata_kernel_capabilities_namespace_of_7626dbd0_ka9c69ab6__nm_init) }

pub fn k_strata_kernel_computed_fits_83818c92_u(mut a0: Tstrata_types_Shape, mut a1: Tstrata_types_FieldType) -> u8 {
let mut t_0: Tstrata_types_Shape;
let mut t_1: u8;
let mut r_8: Tstrata_types_Shape;
let mut t_9: u8;
t_0 = k_strata_kernel_computed_fits_83818c92_u_k3a7ae7c0();
t_1 = k_strata_types_Shape_eq_003b5d33_u(a0.clone(), t_0);
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C1 => {
r_8 = k_strata_kernel_computed_fits_83818c92_u_kaa91e5ef();
}
__nm_Tstrata_types_FieldType::C2 => {
r_8 = k_strata_kernel_computed_fits_83818c92_u_k1cb81d32();
}
__nm_Tstrata_types_FieldType::C3 => {
r_8 = k_strata_kernel_computed_fits_83818c92_u_k27c11d8b();
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
r_8 = k_strata_kernel_computed_fits_83818c92_u_kf50227c4();
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
r_8 = k_strata_kernel_computed_fits_83818c92_u_keb11008a();
}
_ => {
r_8 = k_strata_kernel_computed_fits_83818c92_u_k96489b07();
}
}
}
t_9 = k_strata_types_Shape_eq_003b5d33_u(a0, r_8);
return ((t_1) | (t_9));
}

fn k_strata_kernel_computed_fits_83818c92_u_k1cb81d32__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
}

pub fn k_strata_kernel_computed_fits_83818c92_u_k1cb81d32() -> Tstrata_types_Shape { __nm_konst(16887722658426680036u64, "k_strata_kernel_computed_fits_83818c92_u_k1cb81d32", k_strata_kernel_computed_fits_83818c92_u_k1cb81d32__nm_init) }

fn k_strata_kernel_computed_fits_83818c92_u_k27c11d8b__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
}

pub fn k_strata_kernel_computed_fits_83818c92_u_k27c11d8b() -> Tstrata_types_Shape { __nm_konst(17111307618185734990u64, "k_strata_kernel_computed_fits_83818c92_u_k27c11d8b", k_strata_kernel_computed_fits_83818c92_u_k27c11d8b__nm_init) }

fn k_strata_kernel_computed_fits_83818c92_u_k3a7ae7c0__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C6) };
}

pub fn k_strata_kernel_computed_fits_83818c92_u_k3a7ae7c0() -> Tstrata_types_Shape { __nm_konst(2649215798856076004u64, "k_strata_kernel_computed_fits_83818c92_u_k3a7ae7c0", k_strata_kernel_computed_fits_83818c92_u_k3a7ae7c0__nm_init) }

fn k_strata_kernel_computed_fits_83818c92_u_k96489b07__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
}

pub fn k_strata_kernel_computed_fits_83818c92_u_k96489b07() -> Tstrata_types_Shape { __nm_konst(3096013735608885140u64, "k_strata_kernel_computed_fits_83818c92_u_k96489b07", k_strata_kernel_computed_fits_83818c92_u_k96489b07__nm_init) }

fn k_strata_kernel_computed_fits_83818c92_u_kaa91e5ef__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
}

pub fn k_strata_kernel_computed_fits_83818c92_u_kaa91e5ef() -> Tstrata_types_Shape { __nm_konst(14213482096394047636u64, "k_strata_kernel_computed_fits_83818c92_u_kaa91e5ef", k_strata_kernel_computed_fits_83818c92_u_kaa91e5ef__nm_init) }

fn k_strata_kernel_computed_fits_83818c92_u_keb11008a__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C5) };
}

pub fn k_strata_kernel_computed_fits_83818c92_u_keb11008a() -> Tstrata_types_Shape { __nm_konst(2820404978607233720u64, "k_strata_kernel_computed_fits_83818c92_u_keb11008a", k_strata_kernel_computed_fits_83818c92_u_keb11008a__nm_init) }

fn k_strata_kernel_computed_fits_83818c92_u_kf50227c4__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C4) };
}

pub fn k_strata_kernel_computed_fits_83818c92_u_kf50227c4() -> Tstrata_types_Shape { __nm_konst(3833605394423440186u64, "k_strata_kernel_computed_fits_83818c92_u_kf50227c4", k_strata_kernel_computed_fits_83818c92_u_kf50227c4__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k02deda05__nm_init() -> Arc<String> {
return Arc::new(String::from(" (D-8307)"));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k02deda05() -> Arc<String> { __nm_konst(104651908691626505u64, "k_strata_kernel_computed_problems_7588fade_u_k02deda05", k_strata_kernel_computed_problems_7588fade_u_k02deda05__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k0e98e470__nm_init() -> Tstd_Option_0e9265c3 {
return Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k0e98e470() -> Tstd_Option_0e9265c3 { __nm_konst(12426450380268882582u64, "k_strata_kernel_computed_problems_7588fade_u_k0e98e470", k_strata_kernel_computed_problems_7588fade_u_k0e98e470__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k12d28a78__nm_init() -> Arc<String> {
return Arc::new(String::from(", which no record supplies (D-8307)"));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k12d28a78() -> Arc<String> { __nm_konst(4626445674876296105u64, "k_strata_kernel_computed_problems_7588fade_u_k12d28a78", k_strata_kernel_computed_problems_7588fade_u_k12d28a78__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2() -> Arc<String> { __nm_konst(184557767090577057u64, "k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2", k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k22fd1013__nm_init() -> Arc<String> {
return Arc::new(String::from(": computed reads the principal or a role, so one stored value would not be right for every reader (D-8307)"));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k22fd1013() -> Arc<String> { __nm_konst(12221274815038504891u64, "k_strata_kernel_computed_problems_7588fade_u_k22fd1013", k_strata_kernel_computed_problems_7588fade_u_k22fd1013__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k2588add7__nm_init() -> Arc<String> {
return Arc::new(String::from(" to computed field "));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k2588add7() -> Arc<String> { __nm_konst(12639259091055118883u64, "k_strata_kernel_computed_problems_7588fade_u_k2588add7", k_strata_kernel_computed_problems_7588fade_u_k2588add7__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k27d78a9e__nm_init() -> Arc<String> {
return Arc::new(String::from(": a computed field cannot be required (D-8307)"));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k27d78a9e() -> Arc<String> { __nm_konst(9160070743660850341u64, "k_strata_kernel_computed_problems_7588fade_u_k27d78a9e", k_strata_kernel_computed_problems_7588fade_u_k27d78a9e__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k2ac62257__nm_init() -> Arc<String> {
return Arc::new(String::from(", which the type of the field does not hold"));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k2ac62257() -> Arc<String> { __nm_konst(3606308895437452576u64, "k_strata_kernel_computed_problems_7588fade_u_k2ac62257", k_strata_kernel_computed_problems_7588fade_u_k2ac62257__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k2d902aa2__nm_init() -> Arc<String> {
return Arc::new(String::from(": a computed field cannot be unique (D-8307)"));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k2d902aa2() -> Arc<String> { __nm_konst(11138223575800276531u64, "k_strata_kernel_computed_problems_7588fade_u_k2d902aa2", k_strata_kernel_computed_problems_7588fade_u_k2d902aa2__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k3886ab76__nm_init() -> Arc<String> {
return Arc::new(String::from(": computed reads "));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k3886ab76() -> Arc<String> { __nm_konst(8434715555561827350u64, "k_strata_kernel_computed_problems_7588fade_u_k3886ab76", k_strata_kernel_computed_problems_7588fade_u_k3886ab76__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k38b5f797__nm_init() -> Arc<String> {
return Arc::new(String::from(" to the system attribute "));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k38b5f797() -> Arc<String> { __nm_konst(1911058819773882434u64, "k_strata_kernel_computed_problems_7588fade_u_k38b5f797", k_strata_kernel_computed_problems_7588fade_u_k38b5f797__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k514d7585__nm_init() -> Arc<String> {
return Arc::new(String::from(": computed reads computed field "));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k514d7585() -> Arc<String> { __nm_konst(16809189059218261305u64, "k_strata_kernel_computed_problems_7588fade_u_k514d7585", k_strata_kernel_computed_problems_7588fade_u_k514d7585__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k5adc810c__nm_init() -> Arc<String> {
return Arc::new(String::from(": computed reads the old or new record, which a recomputation does not have"));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k5adc810c() -> Arc<String> { __nm_konst(2522658280318346560u64, "k_strata_kernel_computed_problems_7588fade_u_k5adc810c", k_strata_kernel_computed_problems_7588fade_u_k5adc810c__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k813898cd__nm_init() -> Arc<String> {
return Arc::new(String::from("$updated_at"));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k813898cd() -> Arc<String> { __nm_konst(18084615254145712943u64, "k_strata_kernel_computed_problems_7588fade_u_k813898cd", k_strata_kernel_computed_problems_7588fade_u_k813898cd__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k81aed4a6__nm_init() -> Arc<String> {
return Arc::new(String::from(", which its own recomputation changes (D-8307)"));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k81aed4a6() -> Arc<String> { __nm_konst(15618154556348959412u64, "k_strata_kernel_computed_problems_7588fade_u_k81aed4a6", k_strata_kernel_computed_problems_7588fade_u_k81aed4a6__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k8544c806__nm_init() -> Arc<String> {
return Arc::new(String::from(": computed follows a reference of the old or new record, which a recomputation does not have"));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k8544c806() -> Arc<String> { __nm_konst(6632228704214280016u64, "k_strata_kernel_computed_problems_7588fade_u_k8544c806", k_strata_kernel_computed_problems_7588fade_u_k8544c806__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k88b5bdef__nm_init() -> Arc<String> {
return Arc::new(String::from(": computed: "));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k88b5bdef() -> Arc<String> { __nm_konst(18006821475570173911u64, "k_strata_kernel_computed_problems_7588fade_u_k88b5bdef", k_strata_kernel_computed_problems_7588fade_u_k88b5bdef__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k8d005db2__nm_init() -> Arc<String> {
return Arc::new(String::from(": computed reads parameter "));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k8d005db2() -> Arc<String> { __nm_konst(9330262567768055649u64, "k_strata_kernel_computed_problems_7588fade_u_k8d005db2", k_strata_kernel_computed_problems_7588fade_u_k8d005db2__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_ka84b25a5__nm_init() -> Arc<String> {
return Arc::new(String::from("$"));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_ka84b25a5() -> Arc<String> { __nm_konst(10404505568414588377u64, "k_strata_kernel_computed_problems_7588fade_u_ka84b25a5", k_strata_kernel_computed_problems_7588fade_u_ka84b25a5__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_kbc392bef__nm_init() -> Arc<String> {
return Arc::new(String::from(": computed is "));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_kbc392bef() -> Arc<String> { __nm_konst(14352363941513876302u64, "k_strata_kernel_computed_problems_7588fade_u_kbc392bef", k_strata_kernel_computed_problems_7588fade_u_kbc392bef__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_kbf20fb80__nm_init() -> Tstd_Option_c840c1c2 {
return Tstd_Option_c840c1c2 { v: Arc::new(__nm_Tstd_Option_c840c1c2::C0) };
}

pub fn k_strata_kernel_computed_problems_7588fade_u_kbf20fb80() -> Tstd_Option_c840c1c2 { __nm_konst(11157807771006972437u64, "k_strata_kernel_computed_problems_7588fade_u_kbf20fb80", k_strata_kernel_computed_problems_7588fade_u_kbf20fb80__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_kc79eb027__nm_init() -> Arc<String> {
return Arc::new(String::from(": a computed field declares no default (D-8307)"));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_kc79eb027() -> Arc<String> { __nm_konst(9909835996156617950u64, "k_strata_kernel_computed_problems_7588fade_u_kc79eb027", k_strata_kernel_computed_problems_7588fade_u_kc79eb027__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_ke6ad01d9__nm_init() -> Arc<String> {
return Arc::new(String::from("$version"));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_ke6ad01d9() -> Arc<String> { __nm_konst(6289312408270750085u64, "k_strata_kernel_computed_problems_7588fade_u_ke6ad01d9", k_strata_kernel_computed_problems_7588fade_u_ke6ad01d9__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_kf2e7d7a0__nm_init() -> Arc<String> {
return Arc::new(String::from("; a computed field reads stored fields only (D-8307)"));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_kf2e7d7a0() -> Arc<String> { __nm_konst(15667654540952059532u64, "k_strata_kernel_computed_problems_7588fade_u_kf2e7d7a0", k_strata_kernel_computed_problems_7588fade_u_kf2e7d7a0__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_kf39f9b4f__nm_init() -> Arc<String> {
return Arc::new(String::from(": computed follows "));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_kf39f9b4f() -> Arc<String> { __nm_konst(14379831612337670433u64, "k_strata_kernel_computed_problems_7588fade_u_kf39f9b4f", k_strata_kernel_computed_problems_7588fade_u_kf39f9b4f__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_kf9dc0be3__nm_init() -> Arc<String> {
return Arc::new(String::from("; it reads stored fields only (D-8307)"));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_kf9dc0be3() -> Arc<String> { __nm_konst(6387041247195218023u64, "k_strata_kernel_computed_problems_7588fade_u_kf9dc0be3", k_strata_kernel_computed_problems_7588fade_u_kf9dc0be3__nm_init) }

pub fn k_strata_kernel_computed_problems_7588fade_u_o1(mut v_40: Tstrata_types_Shape, mut t_2: Tstrata_types_FieldDef, mut x_35: Arc<Vec<Arc<String>>>, mut a1: Tstrata_types_ObjectTypeDef) -> Arc<Vec<Arc<String>>> {
let mut t_41: u8;
let mut r_53: Arc<Vec<Arc<String>>>;
let mut r_63: Arc<Vec<Arc<String>>>;
t_41 = k_strata_kernel_computed_fits_83818c92_u(v_40.clone(), t_2.f_2);
if (t_41) != 0 {
r_53 = x_35;
} else {
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
t_42 = a1.f_0.f_0;
t_43 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_44 = __nm_cat(t_42, &*{t_43});
t_45 = t_2.f_0.f_0;
t_46 = __nm_cat(t_44, &*{t_45});
t_47 = k_strata_kernel_computed_problems_7588fade_u_kbc392bef();
t_48 = __nm_cat(t_46, &*{t_47});
t_49 = k_strata_kernel_debug_types_Shape_d236c0b5(v_40);
t_50 = __nm_cat(t_48, &*{t_49});
t_51 = k_strata_kernel_computed_problems_7588fade_u_k2ac62257();
t_52 = __nm_cat(t_50, &*{t_51});
r_53 = { let mut __t = x_35; let __v = t_52; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
}
r_63 = r_53;
return r_63;
}

pub fn k_strata_kernel_computed_problems_7588fade_u_o2(mut v_72: Tstrata_types_Scope, mut a1: Tstrata_types_ObjectTypeDef, mut t_2: Tstrata_types_FieldDef, mut t_66: Arc<Vec<Arc<String>>>, mut v_73: Arc<String>) -> Arc<Vec<Arc<String>>> {
let mut r_74: u8;
let mut r_82: Arc<Vec<Arc<String>>>;
let mut x_83: Arc<Vec<Arc<String>>>;
let mut t_84: Arc<String>;
let mut t_85: u8;
let mut t_86: Arc<String>;
let mut t_87: u8;
let mut t_88: u8;
let mut r_99: Arc<Vec<Arc<String>>>;
let mut x_100: Arc<Vec<Arc<String>>>;
let mut t_101: Tstrata_types_Result_b389dc1d;
let mut r_105: Tstd_Option_0e9265c3;
let mut r_109: u8;
let mut r_120: Arc<Vec<Arc<String>>>;
let mut x_121: Arc<Vec<Arc<String>>>;
let mut r_259: Arc<Vec<Arc<String>>>;
{ let __nm_s = v_72;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Scope::C0 => {
r_74 = 0u8;
}
_ => {
r_74 = 1u8;
}
}
}
if (r_74) != 0 {
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
t_75 = a1.f_0.f_0.clone();
t_76 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_77 = __nm_cat(t_75, &*{t_76});
t_78 = t_2.f_0.f_0.clone();
t_79 = __nm_cat(t_77, &*{t_78});
t_80 = k_strata_kernel_computed_problems_7588fade_u_k5adc810c();
t_81 = __nm_cat(t_79, &*{t_80});
r_82 = { let mut __t = t_66; let __v = t_81; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
} else {
r_82 = t_66;
}
x_83 = r_82;
t_84 = k_strata_kernel_computed_problems_7588fade_u_ke6ad01d9();
t_85 = __nm_seq(&*{v_73.clone()}, &*{t_84});
t_86 = k_strata_kernel_computed_problems_7588fade_u_k813898cd();
t_87 = __nm_seq(&*{v_73.clone()}, &*{t_86});
t_88 = ((t_85) | (t_87));
if (t_88) != 0 {
let mut t_89: Arc<String>;
let mut t_90: Arc<String>;
let mut t_91: Arc<String>;
let mut t_92: Arc<String>;
let mut t_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Arc<String>;
let mut t_98: Arc<String>;
t_89 = a1.f_0.f_0.clone();
t_90 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_91 = __nm_cat(t_89, &*{t_90});
t_92 = t_2.f_0.f_0.clone();
t_93 = __nm_cat(t_91, &*{t_92});
t_94 = k_strata_kernel_computed_problems_7588fade_u_k3886ab76();
t_95 = __nm_cat(t_93, &*{t_94});
t_96 = __nm_cat(t_95, &*{v_73.clone()});
t_97 = k_strata_kernel_computed_problems_7588fade_u_k81aed4a6();
t_98 = __nm_cat(t_96, &*{t_97});
r_99 = { let mut __t = x_83; let __v = t_98; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
} else {
r_99 = x_83;
}
x_100 = r_99;
t_101 = k_strata_kernel_model_FieldId_new_e8fb91f0(v_73.clone());
{ let __nm_s = t_101;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
let mut v_102: Tstrata_types_FieldId;
let mut t_103: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
v_102 = __f0;
t_103 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_105 = k_std_map_get_57f6cd71_u(t_103, a1.f_2, v_102);
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
r_105 = k_strata_kernel_computed_problems_7588fade_u_k0e98e470();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_105;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_109 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_106: Tstrata_types_FieldDef;
let mut r_108: u8;
v_106 = __f0;
{ let __nm_s = v_106.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_108 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
r_108 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_109 = r_108;
}
_ => {
__nm_trap();
}
}
}
if (r_109) != 0 {
let mut t_110: Arc<String>;
let mut t_111: Arc<String>;
let mut t_112: Arc<String>;
let mut t_113: Arc<String>;
let mut t_114: Arc<String>;
let mut t_115: Arc<String>;
let mut t_116: Arc<String>;
let mut t_117: Arc<String>;
let mut t_118: Arc<String>;
let mut t_119: Arc<String>;
t_110 = a1.f_0.f_0;
t_111 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_112 = __nm_cat(t_110, &*{t_111});
t_113 = t_2.f_0.f_0;
t_114 = __nm_cat(t_112, &*{t_113});
t_115 = k_strata_kernel_computed_problems_7588fade_u_k514d7585();
t_116 = __nm_cat(t_114, &*{t_115});
t_117 = __nm_cat(t_116, &*{v_73});
t_118 = k_strata_kernel_computed_problems_7588fade_u_kf2e7d7a0();
t_119 = __nm_cat(t_117, &*{t_118});
r_120 = { let mut __t = x_100; let __v = t_119; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
} else {
r_120 = x_100;
}
x_121 = r_120;
r_259 = x_121;
return r_259;
}

pub fn k_strata_kernel_definitions_setting_refere_52ff3485_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SettingId) -> Tstd_Option_ac72a09a {
let mut x_0: Tstd_Option_81423e43;
let mut x_1: Arc<String>;
let mut r_3: u8;
let mut r_8: u8;
let mut x_9: u8;
let mut t_10: u8;
let mut r_13: Tstd_Option_ac72a09a;
x_0 = k_strata_kernel_settings_definition_4873b07d_u(a0, a1.clone());
x_1 = a1.f_0;
{ let __nm_s = x_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_81423e43::C0 => {
r_3 = 0u8;
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
r_3 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_3) != 0 {
r_8 = 1u8;
} else {
let mut t_6: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_7: Arc<Vec<Arc<String>>>;
t_6 = { let __c0 = x_1.clone(); (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_definitions_setting_refere_52ff3485_u_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_7 = k_strata_kernel_settings_PLATFORM_SETTINGS_4a77ca1f(0u8);
r_8 = k_std_array_any_2cbde623_u(t_6, t_7);
}
x_9 = r_8;
t_10 = ((x_9) ^ (1u8));
if (t_10) != 0 {
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
t_11 = k_strata_kernel_definitions_setting_refere_52ff3485_u_ke22ebdbe();
t_12 = __nm_cat(t_11, &*{x_1});
r_13 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_12)) };
} else {
r_13 = k_strata_kernel_definitions_setting_refere_52ff3485_u_kd66f2548();
}
return r_13;
}

fn k_strata_kernel_definitions_setting_refere_52ff3485_u_kd66f2548__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_definitions_setting_refere_52ff3485_u_kd66f2548() -> Tstd_Option_ac72a09a { __nm_konst(8258230431863683952u64, "k_strata_kernel_definitions_setting_refere_52ff3485_u_kd66f2548", k_strata_kernel_definitions_setting_refere_52ff3485_u_kd66f2548__nm_init) }

fn k_strata_kernel_definitions_setting_refere_52ff3485_u_ke22ebdbe__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown setting "));
}

pub fn k_strata_kernel_definitions_setting_refere_52ff3485_u_ke22ebdbe() -> Arc<String> { __nm_konst(9967284215009588722u64, "k_strata_kernel_definitions_setting_refere_52ff3485_u_ke22ebdbe", k_strata_kernel_definitions_setting_refere_52ff3485_u_ke22ebdbe__nm_init) }

pub fn k_strata_kernel_definitions_setting_refere_52ff3485_u_l_4(mut cp_5: Arc<String>, mut a0: Arc<String>) -> u8 {
return __nm_seq(&*{a0}, &*{cp_5});
}

pub fn k_strata_kernel_dependencies_ChangeClass_e_2838fd95_u(mut a0: Tstrata_kernel_dependencies_ChangeClass, mut a1: Tstrata_kernel_dependencies_ChangeClass) -> u8 {
let mut r_0: Big;
let mut x_1: Big;
let mut r_2: Big;
let mut x_3: Big;
let mut t_4: u8;
let mut r_6: u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_ChangeClass::C0 => {
r_0 = Big::S(0i64);
}
__nm_Tstrata_kernel_dependencies_ChangeClass::C1 => {
r_0 = Big::S(1i64);
}
__nm_Tstrata_kernel_dependencies_ChangeClass::C2 => {
r_0 = Big::S(2i64);
}
_ => {
__nm_trap();
}
}
}
x_1 = r_0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_ChangeClass::C0 => {
r_2 = Big::S(0i64);
}
__nm_Tstrata_kernel_dependencies_ChangeClass::C1 => {
r_2 = Big::S(1i64);
}
__nm_Tstrata_kernel_dependencies_ChangeClass::C2 => {
r_2 = Big::S(2i64);
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = __nm_beq(x_1, x_3);
if (t_4) != 0 {
let mut r_5: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
_ => {
r_5 = 1u8;
}
}
}
r_6 = r_5;
} else {
r_6 = 0u8;
}
return r_6;
}

pub fn k_strata_kernel_dependencies_ChangeClass_n_6e857d2e(mut a0: Tstrata_kernel_dependencies_ChangeClass) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_ChangeClass::C0 => {
r_0 = k_strata_kernel_dependencies_ChangeClass_n_6e857d2e_k7cf12226();
}
__nm_Tstrata_kernel_dependencies_ChangeClass::C1 => {
r_0 = k_strata_kernel_dependencies_ChangeClass_n_6e857d2e_k88bbca27();
}
__nm_Tstrata_kernel_dependencies_ChangeClass::C2 => {
r_0 = k_strata_kernel_dependencies_ChangeClass_n_6e857d2e_k09394e3d();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_dependencies_ChangeClass_n_6e857d2e_k09394e3d__nm_init() -> Arc<String> {
return Arc::new(String::from("breaking"));
}

pub fn k_strata_kernel_dependencies_ChangeClass_n_6e857d2e_k09394e3d() -> Arc<String> { __nm_konst(384991585331390673u64, "k_strata_kernel_dependencies_ChangeClass_n_6e857d2e_k09394e3d", k_strata_kernel_dependencies_ChangeClass_n_6e857d2e_k09394e3d__nm_init) }

fn k_strata_kernel_dependencies_ChangeClass_n_6e857d2e_k7cf12226__nm_init() -> Arc<String> {
return Arc::new(String::from("compatible"));
}

pub fn k_strata_kernel_dependencies_ChangeClass_n_6e857d2e_k7cf12226() -> Arc<String> { __nm_konst(9555237356170433410u64, "k_strata_kernel_dependencies_ChangeClass_n_6e857d2e_k7cf12226", k_strata_kernel_dependencies_ChangeClass_n_6e857d2e_k7cf12226__nm_init) }

fn k_strata_kernel_dependencies_ChangeClass_n_6e857d2e_k88bbca27__nm_init() -> Arc<String> {
return Arc::new(String::from("adaptable"));
}

pub fn k_strata_kernel_dependencies_ChangeClass_n_6e857d2e_k88bbca27() -> Arc<String> { __nm_konst(16913549943625442602u64, "k_strata_kernel_dependencies_ChangeClass_n_6e857d2e_k88bbca27", k_strata_kernel_dependencies_ChangeClass_n_6e857d2e_k88bbca27__nm_init) }

pub fn k_strata_kernel_dependencies_DependentId_c_aa439cae_u(mut a0: Tstrata_kernel_dependencies_DependentId, mut a1: Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering {
let mut r_17: Big;
let mut x_18: Big;
let mut r_36: Big;
let mut x_37: Big;
let mut t_38: u8;
let mut r_309: Tstd_Ordering;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
r_17 = Big::S(0i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
r_17 = Big::S(1i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
r_17 = Big::S(2i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
r_17 = Big::S(3i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
r_17 = Big::S(4i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
r_17 = Big::S(5i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
r_17 = Big::S(6i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
r_17 = Big::S(7i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
r_17 = Big::S(8i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
r_17 = Big::S(9i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
r_17 = Big::S(10i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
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
r_36 = Big::S(0i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
r_36 = Big::S(1i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
r_36 = Big::S(2i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
r_36 = Big::S(3i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
r_36 = Big::S(4i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
r_36 = Big::S(5i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
r_36 = Big::S(6i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
r_36 = Big::S(7i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
r_36 = Big::S(8i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
r_36 = Big::S(9i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
r_36 = Big::S(10i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
r_36 = Big::S(11i64);
}
_ => {
__nm_trap();
}
}
}
x_37 = r_36;
t_38 = __nm_blt(x_18.clone(), x_37.clone());
if (t_38) != 0 {
r_309 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_k7a53d15b();
} else {
r_309 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_o0(x_37, x_18, a0, a1);
}
return r_309;
}

fn k_strata_kernel_dependencies_DependentId_c_aa439cae_u_k7a53d15b__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_kernel_dependencies_DependentId_c_aa439cae_u_k7a53d15b() -> Tstd_Ordering { __nm_konst(381394471172649915u64, "k_strata_kernel_dependencies_DependentId_c_aa439cae_u_k7a53d15b", k_strata_kernel_dependencies_DependentId_c_aa439cae_u_k7a53d15b__nm_init) }

fn k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kd32b69a6__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kd32b69a6() -> Tstd_Ordering { __nm_konst(10412758237826687339u64, "k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kd32b69a6", k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kd32b69a6__nm_init) }

fn k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kf03efce8__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kf03efce8() -> Tstd_Ordering { __nm_konst(11705525094755438594u64, "k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kf03efce8", k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kf03efce8__nm_init) }

pub fn k_strata_kernel_dependencies_DependentId_c_aa439cae_u_o0(mut x_37: Big, mut x_18: Big, mut a0: Tstrata_kernel_dependencies_DependentId, mut a1: Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering {
let mut t_39: u8;
let mut r_308: Tstd_Ordering;
let mut r_309: Tstd_Ordering;
t_39 = __nm_blt(x_37, x_18);
if (t_39) != 0 {
r_308 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kf03efce8();
} else {
r_308 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_o1(a0, a1);
}
r_309 = r_308;
return r_309;
}

pub fn k_strata_kernel_dependencies_DependentId_c_aa439cae_u_o1(mut a0: Tstrata_kernel_dependencies_DependentId, mut a1: Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering {
let mut r_307: Tstd_Ordering;
let mut r_308: Tstd_Ordering;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
let mut v_40: Tstrata_types_QueryId;
let mut r_60: Tstd_Ordering;
v_40 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
let mut v_41: Tstrata_types_QueryId;
let mut t_42: Tstd_Ordering;
let mut r_43: Tstd_Ordering;
v_41 = __f0;
t_42 = k_strata_types_QueryId_cmp_af888ddf_u(v_40, v_41);
{ let __nm_s = t_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_43 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_k7a53d15b();
}
__nm_Tstd_Ordering::C1 => {
r_43 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kd32b69a6();
}
__nm_Tstd_Ordering::C2 => {
r_43 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kf03efce8();
}
_ => {
__nm_trap();
}
}
}
r_60 = r_43;
}
_ => {
r_60 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kd32b69a6();
}
}
}
r_307 = r_60;
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
let mut v_61: Tstrata_types_PolicyId;
let mut r_81: Tstd_Ordering;
v_61 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
let mut v_63: Tstrata_types_PolicyId;
let mut t_64: Tstd_Ordering;
let mut r_65: Tstd_Ordering;
v_63 = __f0;
t_64 = k_strata_types_PolicyId_cmp_5090e73e_u(v_61, v_63);
{ let __nm_s = t_64;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_65 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_k7a53d15b();
}
__nm_Tstd_Ordering::C1 => {
r_65 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kd32b69a6();
}
__nm_Tstd_Ordering::C2 => {
r_65 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kf03efce8();
}
_ => {
__nm_trap();
}
}
}
r_81 = r_65;
}
_ => {
r_81 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kd32b69a6();
}
}
}
r_307 = r_81;
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
let mut v_82: Tstrata_types_WorkflowId;
let mut r_102: Tstd_Ordering;
v_82 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
let mut v_85: Tstrata_types_WorkflowId;
let mut t_86: Tstd_Ordering;
let mut r_87: Tstd_Ordering;
v_85 = __f0;
t_86 = k_strata_types_WorkflowId_cmp_c259c6a7_u(v_82, v_85);
{ let __nm_s = t_86;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_87 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_k7a53d15b();
}
__nm_Tstd_Ordering::C1 => {
r_87 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kd32b69a6();
}
__nm_Tstd_Ordering::C2 => {
r_87 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kf03efce8();
}
_ => {
__nm_trap();
}
}
}
r_102 = r_87;
}
_ => {
r_102 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kd32b69a6();
}
}
}
r_307 = r_102;
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
let mut v_103: Tstrata_types_TriggerId;
let mut r_123: Tstd_Ordering;
v_103 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
let mut v_107: Tstrata_types_TriggerId;
let mut t_108: Tstd_Ordering;
let mut r_109: Tstd_Ordering;
v_107 = __f0;
t_108 = k_strata_types_TriggerId_cmp_3c6b0246_u(v_103, v_107);
{ let __nm_s = t_108;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_109 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_k7a53d15b();
}
__nm_Tstd_Ordering::C1 => {
r_109 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kd32b69a6();
}
__nm_Tstd_Ordering::C2 => {
r_109 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kf03efce8();
}
_ => {
__nm_trap();
}
}
}
r_123 = r_109;
}
_ => {
r_123 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kd32b69a6();
}
}
}
r_307 = r_123;
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
let mut v_124: Tstrata_types_WorkflowId;
let mut r_144: Tstd_Ordering;
v_124 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
let mut v_129: Tstrata_types_WorkflowId;
let mut t_130: Tstd_Ordering;
let mut r_131: Tstd_Ordering;
v_129 = __f0;
t_130 = k_strata_types_WorkflowId_cmp_c259c6a7_u(v_124, v_129);
{ let __nm_s = t_130;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_131 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_k7a53d15b();
}
__nm_Tstd_Ordering::C1 => {
r_131 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kd32b69a6();
}
__nm_Tstd_Ordering::C2 => {
r_131 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kf03efce8();
}
_ => {
__nm_trap();
}
}
}
r_144 = r_131;
}
_ => {
r_144 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kd32b69a6();
}
}
}
r_307 = r_144;
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
let mut v_145: Tstrata_types_ViewId;
let mut r_165: Tstd_Ordering;
v_145 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
let mut v_151: Tstrata_types_ViewId;
let mut t_152: Tstd_Ordering;
let mut r_153: Tstd_Ordering;
v_151 = __f0;
t_152 = k_strata_types_ViewId_cmp_1ee8baad_u(v_145, v_151);
{ let __nm_s = t_152;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_153 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_k7a53d15b();
}
__nm_Tstd_Ordering::C1 => {
r_153 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kd32b69a6();
}
__nm_Tstd_Ordering::C2 => {
r_153 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kf03efce8();
}
_ => {
__nm_trap();
}
}
}
r_165 = r_153;
}
_ => {
r_165 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kd32b69a6();
}
}
}
r_307 = r_165;
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
let mut v_166: Tstrata_types_ObjectTypeId;
let mut v_167: Tstrata_types_ConstraintId;
v_166 = __f0;
v_167 = __f1;
r_307 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_o2(a1, v_166, v_167);
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
let mut v_190: Tstrata_types_ObjectTypeId;
let mut v_191: Tstrata_types_ConstraintId;
v_190 = __f0;
v_191 = __f1;
r_307 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_o3(a1, v_190, v_191);
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
let mut v_214: Tstrata_types_ObjectTypeId;
let mut v_215: Tstrata_types_FieldId;
v_214 = __f0;
v_215 = __f1;
r_307 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_o4(a1, v_214, v_215);
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
let mut v_238: Tstrata_types_ObjectTypeId;
let mut v_239: Tstrata_types_FieldId;
v_238 = __f0;
v_239 = __f1;
r_307 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_o5(a1, v_238, v_239);
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
let mut v_262: Tstrata_types_ObjectTypeId;
let mut v_263: Tstrata_types_FieldId;
v_262 = __f0;
v_263 = __f1;
r_307 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_o6(a1, v_262, v_263);
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
let mut v_286: Tstrata_types_ObjectTypeId;
let mut r_306: Tstd_Ordering;
v_286 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
let mut v_303: Tstrata_types_ObjectTypeId;
let mut t_304: Tstd_Ordering;
let mut r_305: Tstd_Ordering;
v_303 = __f0;
t_304 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(v_286, v_303);
{ let __nm_s = t_304;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_305 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_k7a53d15b();
}
__nm_Tstd_Ordering::C1 => {
r_305 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kd32b69a6();
}
__nm_Tstd_Ordering::C2 => {
r_305 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kf03efce8();
}
_ => {
__nm_trap();
}
}
}
r_306 = r_305;
}
_ => {
r_306 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kd32b69a6();
}
}
}
r_307 = r_306;
}
_ => {
__nm_trap();
}
}
}
r_308 = r_307;
return r_308;
}

pub fn k_strata_kernel_dependencies_DependentId_c_aa439cae_u_o2(mut a1: Tstrata_kernel_dependencies_DependentId, mut v_166: Tstrata_types_ObjectTypeId, mut v_167: Tstrata_types_ConstraintId) -> Tstd_Ordering {
let mut r_189: Tstd_Ordering;
let mut r_307: Tstd_Ordering;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
let mut v_174: Tstrata_types_ObjectTypeId;
let mut v_175: Tstrata_types_ConstraintId;
let mut t_176: Tstd_Ordering;
let mut r_179: Tstd_Ordering;
v_174 = __f0;
v_175 = __f1;
t_176 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(v_166, v_174);
{ let __nm_s = t_176;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_179 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_k7a53d15b();
}
__nm_Tstd_Ordering::C1 => {
let mut t_177: Tstd_Ordering;
let mut r_178: Tstd_Ordering;
t_177 = k_strata_types_ConstraintId_cmp_19766963_u(v_167, v_175);
{ let __nm_s = t_177;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_178 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_k7a53d15b();
}
__nm_Tstd_Ordering::C1 => {
r_178 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kd32b69a6();
}
__nm_Tstd_Ordering::C2 => {
r_178 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kf03efce8();
}
_ => {
__nm_trap();
}
}
}
r_179 = r_178;
}
__nm_Tstd_Ordering::C2 => {
r_179 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kf03efce8();
}
_ => {
__nm_trap();
}
}
}
r_189 = r_179;
}
_ => {
r_189 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kd32b69a6();
}
}
}
r_307 = r_189;
return r_307;
}

pub fn k_strata_kernel_dependencies_DependentId_c_aa439cae_u_o3(mut a1: Tstrata_kernel_dependencies_DependentId, mut v_190: Tstrata_types_ObjectTypeId, mut v_191: Tstrata_types_ConstraintId) -> Tstd_Ordering {
let mut r_213: Tstd_Ordering;
let mut r_307: Tstd_Ordering;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
let mut v_200: Tstrata_types_ObjectTypeId;
let mut v_201: Tstrata_types_ConstraintId;
let mut t_202: Tstd_Ordering;
let mut r_205: Tstd_Ordering;
v_200 = __f0;
v_201 = __f1;
t_202 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(v_190, v_200);
{ let __nm_s = t_202;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_205 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_k7a53d15b();
}
__nm_Tstd_Ordering::C1 => {
let mut t_203: Tstd_Ordering;
let mut r_204: Tstd_Ordering;
t_203 = k_strata_types_ConstraintId_cmp_19766963_u(v_191, v_201);
{ let __nm_s = t_203;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_204 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_k7a53d15b();
}
__nm_Tstd_Ordering::C1 => {
r_204 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kd32b69a6();
}
__nm_Tstd_Ordering::C2 => {
r_204 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kf03efce8();
}
_ => {
__nm_trap();
}
}
}
r_205 = r_204;
}
__nm_Tstd_Ordering::C2 => {
r_205 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kf03efce8();
}
_ => {
__nm_trap();
}
}
}
r_213 = r_205;
}
_ => {
r_213 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kd32b69a6();
}
}
}
r_307 = r_213;
return r_307;
}

pub fn k_strata_kernel_dependencies_DependentId_c_aa439cae_u_o4(mut a1: Tstrata_kernel_dependencies_DependentId, mut v_214: Tstrata_types_ObjectTypeId, mut v_215: Tstrata_types_FieldId) -> Tstd_Ordering {
let mut r_237: Tstd_Ordering;
let mut r_307: Tstd_Ordering;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
let mut v_226: Tstrata_types_ObjectTypeId;
let mut v_227: Tstrata_types_FieldId;
let mut t_228: Tstd_Ordering;
let mut r_231: Tstd_Ordering;
v_226 = __f0;
v_227 = __f1;
t_228 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(v_214, v_226);
{ let __nm_s = t_228;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_231 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_k7a53d15b();
}
__nm_Tstd_Ordering::C1 => {
let mut t_229: Tstd_Ordering;
let mut r_230: Tstd_Ordering;
t_229 = k_strata_types_FieldId_cmp_4d61d8d6_u(v_215, v_227);
{ let __nm_s = t_229;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_230 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_k7a53d15b();
}
__nm_Tstd_Ordering::C1 => {
r_230 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kd32b69a6();
}
__nm_Tstd_Ordering::C2 => {
r_230 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kf03efce8();
}
_ => {
__nm_trap();
}
}
}
r_231 = r_230;
}
__nm_Tstd_Ordering::C2 => {
r_231 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kf03efce8();
}
_ => {
__nm_trap();
}
}
}
r_237 = r_231;
}
_ => {
r_237 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kd32b69a6();
}
}
}
r_307 = r_237;
return r_307;
}

pub fn k_strata_kernel_dependencies_DependentId_c_aa439cae_u_o5(mut a1: Tstrata_kernel_dependencies_DependentId, mut v_238: Tstrata_types_ObjectTypeId, mut v_239: Tstrata_types_FieldId) -> Tstd_Ordering {
let mut r_261: Tstd_Ordering;
let mut r_307: Tstd_Ordering;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
let mut v_252: Tstrata_types_ObjectTypeId;
let mut v_253: Tstrata_types_FieldId;
let mut t_254: Tstd_Ordering;
let mut r_257: Tstd_Ordering;
v_252 = __f0;
v_253 = __f1;
t_254 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(v_238, v_252);
{ let __nm_s = t_254;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_257 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_k7a53d15b();
}
__nm_Tstd_Ordering::C1 => {
let mut t_255: Tstd_Ordering;
let mut r_256: Tstd_Ordering;
t_255 = k_strata_types_FieldId_cmp_4d61d8d6_u(v_239, v_253);
{ let __nm_s = t_255;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_256 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_k7a53d15b();
}
__nm_Tstd_Ordering::C1 => {
r_256 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kd32b69a6();
}
__nm_Tstd_Ordering::C2 => {
r_256 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kf03efce8();
}
_ => {
__nm_trap();
}
}
}
r_257 = r_256;
}
__nm_Tstd_Ordering::C2 => {
r_257 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kf03efce8();
}
_ => {
__nm_trap();
}
}
}
r_261 = r_257;
}
_ => {
r_261 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kd32b69a6();
}
}
}
r_307 = r_261;
return r_307;
}

pub fn k_strata_kernel_dependencies_DependentId_c_aa439cae_u_o6(mut a1: Tstrata_kernel_dependencies_DependentId, mut v_262: Tstrata_types_ObjectTypeId, mut v_263: Tstrata_types_FieldId) -> Tstd_Ordering {
let mut r_285: Tstd_Ordering;
let mut r_307: Tstd_Ordering;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
let mut v_278: Tstrata_types_ObjectTypeId;
let mut v_279: Tstrata_types_FieldId;
let mut t_280: Tstd_Ordering;
let mut r_283: Tstd_Ordering;
v_278 = __f0;
v_279 = __f1;
t_280 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(v_262, v_278);
{ let __nm_s = t_280;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_283 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_k7a53d15b();
}
__nm_Tstd_Ordering::C1 => {
let mut t_281: Tstd_Ordering;
let mut r_282: Tstd_Ordering;
t_281 = k_strata_types_FieldId_cmp_4d61d8d6_u(v_263, v_279);
{ let __nm_s = t_281;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_282 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_k7a53d15b();
}
__nm_Tstd_Ordering::C1 => {
r_282 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kd32b69a6();
}
__nm_Tstd_Ordering::C2 => {
r_282 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kf03efce8();
}
_ => {
__nm_trap();
}
}
}
r_283 = r_282;
}
__nm_Tstd_Ordering::C2 => {
r_283 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kf03efce8();
}
_ => {
__nm_trap();
}
}
}
r_285 = r_283;
}
_ => {
r_285 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u_kd32b69a6();
}
}
}
r_307 = r_285;
return r_307;
}

pub fn k_strata_kernel_dependencies_bound_between_02c538fa_u(mut a0: Tstrata_kernel_dependencies_DependencyGraph, mut a1: Tstrata_kernel_dependencies_DependencyGraph) -> Arc<Vec<Tstd_Tuple4_6e012bfc>> {
let mut x_0: Arc<Vec<Tstd_Tuple2_b38f3760>>;
let mut x_1: Arc<Vec<Tstd_Tuple2_b38f3760>>;
let mut x_2: Big;
let mut x_3: Big;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Arc<Vec<Tstd_Tuple4_957159a2>>;
let mut x_7: Arc<Vec<Tstd_Tuple4_957159a2>>;
let mut t_26: Arc<dyn Fn(Tstd_Tuple4_957159a2) -> Tstd_Tuple4_6e012bfc>;
let mut t_27: Arc<Vec<Tstd_Tuple4_6e012bfc>>;
let mut t_28: u64;
let mut t_29: u64;
x_0 = k_std_map_entries_1e9d8282(a0.f_0);
x_1 = k_std_map_entries_1e9d8282(a1.f_0);
x_2 = __nm_bofu((((x_0.len() as u64)) as u128));
x_3 = __nm_bofu((((x_1.len() as u64)) as u128));
t_4 = Big::S(0i64);
t_5 = Big::S(0i64);
t_6 = k_strata_kernel_dependencies_bound_between_02c538fa_u_k25a71e8c();
x_7 = k_strata_kernel_dependencies_bound_between_1e7092ee_u(x_3, x_2, x_1, x_0, t_4, t_5, t_6);
t_26 = { let __c0 = x_7.clone(); (Arc::new(move |_a0: Tstd_Tuple4_957159a2| -> Tstd_Tuple4_6e012bfc { k_strata_kernel_dependencies_bound_between_02c538fa_u_l_8(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple4_957159a2) -> Tstd_Tuple4_6e012bfc>) };
t_27 = Arc::new(Vec::<Tstd_Tuple4_6e012bfc>::new());
t_28 = 0u64;
t_29 = (x_7.len() as u64);
'l_L_30: loop {
__nm_tick("strata.kernel.dependencies.bound_between");
if ((((t_28) >= (t_29)) as u8)) != 0 {
break 'l_L_30;
} else {
}
{ let __v = (&*(t_26.clone()))(x_7[__nm_ix(t_28)].clone()); __nm_push("strata.kernel.dependencies.bound_between", &mut t_27, __v); }
t_28 = (t_28).wrapping_add(1u64);
}
return t_27;
}

fn k_strata_kernel_dependencies_bound_between_02c538fa_u_k25a71e8c__nm_init() -> Arc<Vec<Tstd_Tuple4_957159a2>> {
return Arc::new(Vec::<Tstd_Tuple4_957159a2>::new());
}

pub fn k_strata_kernel_dependencies_bound_between_02c538fa_u_k25a71e8c() -> Arc<Vec<Tstd_Tuple4_957159a2>> { __nm_konst(6161947510781370423u64, "k_strata_kernel_dependencies_bound_between_02c538fa_u_k25a71e8c", k_strata_kernel_dependencies_bound_between_02c538fa_u_k25a71e8c__nm_init) }

pub fn k_strata_kernel_dependencies_bound_between_02c538fa_u_l_11(mut a0: Tstd_Tuple4_957159a2) -> Tstrata_kernel_dependencies_DependentId {
return a0.f_0;
}

pub fn k_strata_kernel_dependencies_bound_between_02c538fa_u_l_8(mut cp_20: Arc<Vec<Tstd_Tuple4_957159a2>>, mut a0: Tstd_Tuple4_957159a2) -> Tstd_Tuple4_6e012bfc {
let mut t_21: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Tuple2_742034e3>;
let mut t_22: Arc<Vec<Tstd_Tuple2_742034e3>>;
let mut t_23: u64;
let mut t_24: u64;
t_21 = { let __c0 = cp_20; (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Tstd_Tuple2_742034e3 { k_strata_kernel_dependencies_bound_between_02c538fa_u_l_9(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Tuple2_742034e3>) };
t_22 = Arc::new(Vec::<Tstd_Tuple2_742034e3>::new());
t_23 = 0u64;
t_24 = (a0.f_3.len() as u64);
'l_L_25: loop {
__nm_tick("strata.kernel.dependencies.bound_between");
if ((((t_23) >= (t_24)) as u8)) != 0 {
break 'l_L_25;
} else {
}
{ let __v = (&*(t_21.clone()))(a0.f_3[__nm_ix(t_23)].clone()); __nm_push("strata.kernel.dependencies.bound_between", &mut t_22, __v); }
t_23 = (t_23).wrapping_add(1u64);
}
return Tstd_Tuple4_6e012bfc { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: t_22 };
}

pub fn k_strata_kernel_dependencies_bound_between_02c538fa_u_l_9(mut cp_13: Arc<Vec<Tstd_Tuple4_957159a2>>, mut a0: Tstrata_kernel_dependencies_DependentId) -> Tstd_Tuple2_742034e3 {
let mut t_10: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_12: Arc<dyn Fn(Tstd_Tuple4_957159a2) -> Tstrata_kernel_dependencies_DependentId>;
let mut x_14: Big;
let mut t_15: Big;
let mut t_16: u8;
let mut r_19: Big;
t_10 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_12 = { (Arc::new(move |_a0: Tstd_Tuple4_957159a2| -> Tstrata_kernel_dependencies_DependentId { k_strata_kernel_dependencies_bound_between_02c538fa_u_l_11(_a0) }) as Arc<dyn Fn(Tstd_Tuple4_957159a2) -> Tstrata_kernel_dependencies_DependentId>) };
x_14 = k_std_array_bsearch_f0e87425_u(t_10, t_12, cp_13, a0.clone());
t_15 = Big::S(0i64);
t_16 = __nm_ble(t_15, x_14.clone());
if (t_16) != 0 {
r_19 = x_14;
} else {
let mut t_17: Big;
let mut t_18: Big;
t_17 = Big::S(0i64);
t_18 = Big::S(1i64);
r_19 = __nm_bsub(t_17, t_18);
}
return Tstd_Tuple2_742034e3 { f_0: a0, f_1: r_19 };
}

pub fn k_strata_kernel_dependencies_bound_between_1e7092ee_u(mut a0: Big, mut a1: Big, mut a2: Arc<Vec<Tstd_Tuple2_b38f3760>>, mut a3: Arc<Vec<Tstd_Tuple2_b38f3760>>, mut a4: Big, mut a5: Big, mut a6: Arc<Vec<Tstd_Tuple4_957159a2>>) -> Arc<Vec<Tstd_Tuple4_957159a2>> {
'l_tail: loop {
__nm_tick("strata.kernel.dependencies.bound_between/loop0");
let mut t_0: u8;
let mut t_1: u8;
let mut t_2: u8;
let mut r_37: Arc<Vec<Tstd_Tuple4_957159a2>>;
t_0 = __nm_ble(a1.clone(), a4.clone());
t_1 = __nm_ble(a0.clone(), a5.clone());
t_2 = ((t_0) | (t_1));
if (t_2) != 0 {
r_37 = a6;
} else {
let mut t_3: Big;
let mut t_4: Tstd_Tuple2_b38f3760;
let mut t_5: Big;
let mut t_6: Tstd_Tuple2_b38f3760;
let mut t_7: Tstd_Ordering;
let mut r_36: Arc<Vec<Tstd_Tuple4_957159a2>>;
let mut tcp_a0: Big;
let mut tcp_a1: Big;
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_b38f3760>>;
let mut tcp_a3: Arc<Vec<Tstd_Tuple2_b38f3760>>;
let mut tcp_a4: Big;
let mut tcp_a5: Big;
let mut tcp_a6: Arc<Vec<Tstd_Tuple4_957159a2>>;
t_3 = __nm_bofu((((a3.len() as u64)) as u128));
if (((__nm_blt(a4.clone(), Big::S(0i64))) | (__nm_ble(t_3, a4.clone())))) != 0 {
__nm_fail("strata.kernel.dependencies.bound_between/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_4 = a3[__nm_ix(((__nm_btos(a4.clone())) as u64))].clone();
t_5 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(a5.clone(), Big::S(0i64))) | (__nm_ble(t_5, a5.clone())))) != 0 {
__nm_fail("strata.kernel.dependencies.bound_between/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_6 = a2[__nm_ix(((__nm_btos(a5.clone())) as u64))].clone();
t_7 = k_strata_kernel_dependencies_DependentId_c_aa439cae_u(t_4.f_0.clone(), t_6.f_0);
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
let mut t_8: Big;
let mut t_9: Big;
t_8 = Big::S(1i64);
t_9 = __nm_badd(a4, t_8);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_9;
tcp_a5 = a5;
tcp_a6 = a6;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
a6 = tcp_a6;
continue 'l_tail;
}
__nm_Tstd_Ordering::C1 => {
let mut t_10: Big;
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_15: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>;
let mut t_16: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_17: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>;
let mut t_18: Tstd_Set_bdc8c710;
let mut t_19: Tstd_Set_bdc8c710;
let mut t_20: Tstd_Set_bdc8c710;
let mut t_21: Arc<Vec<Tstd_Tuple2_8f02d251>>;
let mut t_22: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_23: Tstd_Set_ea0251ef;
let mut t_24: Tstd_Set_ea0251ef;
let mut t_25: Tstd_Set_ea0251ef;
let mut t_26: Arc<Vec<Tstrata_types_ObjectTypeId>>;
let mut t_27: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_28: Tstd_Set_af8caed9;
let mut t_29: Tstd_Set_af8caed9;
let mut t_30: Tstd_Set_af8caed9;
let mut t_31: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_32: Tstd_Tuple4_957159a2;
let mut t_33: Arc<Vec<Tstd_Tuple4_957159a2>>;
t_10 = Big::S(1i64);
t_11 = __nm_badd(a4, t_10);
t_12 = Big::S(1i64);
t_13 = __nm_badd(a5, t_12);
t_14 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_15 = k_std_Tuple2_cmp_04ec56b6(t_14);
t_16 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_17 = (&*(t_15))(t_16);
t_18 = t_4.f_1.f_1.clone();
t_19 = t_6.f_1.f_1.clone();
t_20 = k_std_set_inter_84826825_u(t_17, t_18, t_19);
t_21 = k_std_set_elements_e635f88a(t_20);
t_22 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_23 = t_4.f_1.f_0.clone();
t_24 = t_6.f_1.f_0.clone();
t_25 = k_std_set_inter_dbadedf4_u(t_22, t_23, t_24);
t_26 = k_std_set_elements_f0e6db89(t_25);
t_27 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_28 = t_4.f_1.f_2;
t_29 = t_6.f_1.f_2;
t_30 = k_std_set_inter_0cc153b5_u(t_27, t_28, t_29);
t_31 = k_std_set_elements_1e0e2f82(t_30);
t_32 = Tstd_Tuple4_957159a2 { f_0: t_4.f_0, f_1: t_21, f_2: t_26, f_3: t_31 };
t_33 = { let mut __t = a6; let __v = t_32; __nm_push("strata.kernel.dependencies.bound_between/loop0", &mut __t, __v); __t };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_11;
tcp_a5 = t_13;
tcp_a6 = t_33;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
a6 = tcp_a6;
continue 'l_tail;
}
__nm_Tstd_Ordering::C2 => {
let mut t_34: Big;
let mut t_35: Big;
t_34 = Big::S(1i64);
t_35 = __nm_badd(a5, t_34);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = t_35;
tcp_a6 = a6;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
a6 = tcp_a6;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_37 = r_36;
}
return r_37;
}
}

pub fn k_strata_kernel_dependencies_classify_e5e4b57f_u(mut a0: Tstrata_types_SchemaChange, mut a1: Tstrata_types_TenantSchema) -> Tstrata_kernel_dependencies_ChangeClass {
let mut r_95: Tstrata_kernel_dependencies_ChangeClass;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
let mut v_2: Tstrata_types_ObjectTypeId;
let mut v_3: Tstrata_types_FieldDef;
let mut t_4: Tstd_Option_0e9265c3;
v_2 = __f0;
v_3 = __f1;
t_4 = k_strata_kernel_dependencies_existing_fiel_baf0d425_u(a1, v_2, v_3.f_0);
r_95 = k_strata_kernel_dependencies_field_class_4d8fae92_u(t_4, v_3.f_2);
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
let mut v_5: Tstrata_types_ObjectTypeId;
let mut v_6: Tstrata_types_FieldId;
let mut v_8: Tstrata_types_ObjectTypeId;
let mut v_9: Tstrata_types_OnDelete;
let mut t_11: Tstd_Option_0e9265c3;
let mut t_12: Tstrata_types_FieldType;
v_5 = __f0;
v_6 = __f1;
v_8 = __f3;
v_9 = __f4;
t_11 = k_strata_kernel_dependencies_existing_fiel_baf0d425_u(a1, v_5, v_6);
t_12 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C4(v_8, v_9)) };
r_95 = k_strata_kernel_dependencies_field_class_4d8fae92_u(t_11, t_12);
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k813ac01a();
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k813ac01a();
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
_ => {
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
}
}
return r_95;
}

fn k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887__nm_init() -> Tstrata_kernel_dependencies_ChangeClass {
return Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}

pub fn k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887() -> Tstrata_kernel_dependencies_ChangeClass { __nm_konst(18291982672186606848u64, "k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887", k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887__nm_init) }

fn k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7__nm_init() -> Tstrata_kernel_dependencies_ChangeClass {
return Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}

pub fn k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7() -> Tstrata_kernel_dependencies_ChangeClass { __nm_konst(4885814335675153519u64, "k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7", k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7__nm_init) }

fn k_strata_kernel_dependencies_classify_e5e4b57f_u_k813ac01a__nm_init() -> Tstrata_kernel_dependencies_ChangeClass {
return Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C1) };
}

pub fn k_strata_kernel_dependencies_classify_e5e4b57f_u_k813ac01a() -> Tstrata_kernel_dependencies_ChangeClass { __nm_konst(10010450781808740164u64, "k_strata_kernel_dependencies_classify_e5e4b57f_u_k813ac01a", k_strata_kernel_dependencies_classify_e5e4b57f_u_k813ac01a__nm_init) }

pub fn k_strata_kernel_dependencies_entity_of_3712c0fe(mut a0: Tstrata_types_SchemaChange) -> Tstd_Option_2c93d708 {
let mut r_108: Tstd_Option_2c93d708;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
let mut v_12: Tstrata_types_ObjectTypeId;
let mut v_13: Tstrata_types_ConstraintDef;
let mut t_14: Tstrata_kernel_dependencies_DependentId;
v_12 = __f0;
v_13 = __f1;
t_14 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C6(v_12, v_13.f_0)) };
r_108 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_14)) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
let mut v_15: Tstrata_types_ObjectTypeId;
let mut v_16: Tstrata_types_ConstraintId;
let mut t_17: Tstrata_kernel_dependencies_DependentId;
v_15 = __f0;
v_16 = __f1;
t_17 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C6(v_15, v_16)) };
r_108 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_17)) };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
let mut v_21: Tstrata_types_PolicyDef;
let mut t_22: Tstrata_kernel_dependencies_DependentId;
v_21 = __f0;
t_22 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C1(v_21.f_0)) };
r_108 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_22)) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
let mut v_23: Tstrata_types_PolicyId;
let mut t_24: Tstrata_kernel_dependencies_DependentId;
v_23 = __f0;
t_24 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C1(v_23)) };
r_108 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_24)) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
let mut v_25: Tstrata_types_WorkflowDef;
let mut t_26: Tstrata_kernel_dependencies_DependentId;
v_25 = __f0;
t_26 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C2(v_25.f_0)) };
r_108 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_26)) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
let mut v_27: Tstrata_types_WorkflowId;
let mut t_28: Tstrata_kernel_dependencies_DependentId;
v_27 = __f0;
t_28 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C2(v_27)) };
r_108 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_28)) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
let mut v_29: Tstrata_types_QueryDef;
let mut t_30: Tstrata_kernel_dependencies_DependentId;
v_29 = __f0;
t_30 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(v_29.f_0)) };
r_108 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_30)) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
let mut v_31: Tstrata_types_QueryId;
let mut t_32: Tstrata_kernel_dependencies_DependentId;
v_31 = __f0;
t_32 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(v_31)) };
r_108 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_32)) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
let mut v_33: Tstrata_types_ViewDef;
let mut t_34: Tstrata_kernel_dependencies_DependentId;
v_33 = __f0;
t_34 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C5(v_33.f_0)) };
r_108 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_34)) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
let mut v_35: Tstrata_types_ViewId;
let mut t_36: Tstrata_kernel_dependencies_DependentId;
v_35 = __f0;
t_36 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C5(v_35)) };
r_108 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_36)) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
let mut v_37: Tstrata_types_TriggerDef;
let mut t_38: Tstrata_kernel_dependencies_DependentId;
v_37 = __f0;
t_38 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C3(v_37.f_0)) };
r_108 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_38)) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
let mut v_39: Tstrata_types_TriggerId;
let mut t_40: Tstrata_kernel_dependencies_DependentId;
v_39 = __f0;
t_40 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C3(v_39)) };
r_108 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_40)) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
let mut v_41: Tstrata_types_AutomationDef;
let mut t_42: Tstrata_kernel_dependencies_DependentId;
v_41 = __f0;
t_42 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C4(v_41.f_0)) };
r_108 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_42)) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
let mut v_43: Tstrata_types_WorkflowId;
let mut t_44: Tstrata_kernel_dependencies_DependentId;
v_43 = __f0;
t_44 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C4(v_43)) };
r_108 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_44)) };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
let mut v_47: Tstrata_types_ObjectTypeId;
let mut v_48: Tstrata_types_UniqueDef;
let mut t_49: Tstrata_kernel_dependencies_DependentId;
v_47 = __f0;
v_48 = __f1;
t_49 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C7(v_47, v_48.f_0)) };
r_108 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_49)) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
let mut v_50: Tstrata_types_ObjectTypeId;
let mut v_51: Tstrata_types_ConstraintId;
let mut t_52: Tstrata_kernel_dependencies_DependentId;
v_50 = __f0;
v_51 = __f1;
t_52 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C7(v_50, v_51)) };
r_108 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_52)) };
}
_ => {
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
}
}
return r_108;
}

fn k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906__nm_init() -> Tstd_Option_2c93d708 {
return Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C0) };
}

pub fn k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906() -> Tstd_Option_2c93d708 { __nm_konst(10728362822858850876u64, "k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906", k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906__nm_init) }

pub fn k_strata_kernel_dependencies_existing_fiel_baf0d425_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_FieldId) -> Tstd_Option_0e9265c3 {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_1: Tstd_Option_c840c1c2;
let mut r_4: Tstd_Option_0e9265c3;
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_72d7be2b_u(t_0, a0.f_1, a1);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_4 = k_strata_kernel_dependencies_existing_fiel_baf0d425_u_k96786936();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_2: Tstrata_types_ObjectTypeDef;
let mut t_3: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
v_2 = __f0;
t_3 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_4 = k_std_map_get_57f6cd71_u(t_3, v_2.f_2, a2);
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

fn k_strata_kernel_dependencies_existing_fiel_baf0d425_u_k96786936__nm_init() -> Tstd_Option_0e9265c3 {
return Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}

pub fn k_strata_kernel_dependencies_existing_fiel_baf0d425_u_k96786936() -> Tstd_Option_0e9265c3 { __nm_konst(3926637286770677336u64, "k_strata_kernel_dependencies_existing_fiel_baf0d425_u_k96786936", k_strata_kernel_dependencies_existing_fiel_baf0d425_u_k96786936__nm_init) }

pub fn k_strata_kernel_dependencies_field_class_4d8fae92_u(mut a0: Tstd_Option_0e9265c3, mut a1: Tstrata_types_FieldType) -> Tstrata_kernel_dependencies_ChangeClass {
let mut r_3: Tstrata_kernel_dependencies_ChangeClass;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_3 = k_strata_kernel_dependencies_field_class_4d8fae92_u_kb11d2cf3();
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_0: Tstrata_types_FieldDef;
let mut t_1: u8;
let mut r_2: Tstrata_kernel_dependencies_ChangeClass;
v_0 = __f0;
t_1 = k_strata_kernel_dependencies_same_or_wider_7224cb26_u(v_0.f_2, a1);
if (t_1) != 0 {
r_2 = k_strata_kernel_dependencies_field_class_4d8fae92_u_kb11d2cf3();
} else {
r_2 = k_strata_kernel_dependencies_field_class_4d8fae92_u_k7c6e2d28();
}
r_3 = r_2;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

fn k_strata_kernel_dependencies_field_class_4d8fae92_u_k7c6e2d28__nm_init() -> Tstrata_kernel_dependencies_ChangeClass {
return Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}

pub fn k_strata_kernel_dependencies_field_class_4d8fae92_u_k7c6e2d28() -> Tstrata_kernel_dependencies_ChangeClass { __nm_konst(1670095989092035706u64, "k_strata_kernel_dependencies_field_class_4d8fae92_u_k7c6e2d28", k_strata_kernel_dependencies_field_class_4d8fae92_u_k7c6e2d28__nm_init) }

fn k_strata_kernel_dependencies_field_class_4d8fae92_u_kb11d2cf3__nm_init() -> Tstrata_kernel_dependencies_ChangeClass {
return Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C0) };
}

pub fn k_strata_kernel_dependencies_field_class_4d8fae92_u_kb11d2cf3() -> Tstrata_kernel_dependencies_ChangeClass { __nm_konst(4060685863279500775u64, "k_strata_kernel_dependencies_field_class_4d8fae92_u_kb11d2cf3", k_strata_kernel_dependencies_field_class_4d8fae92_u_kb11d2cf3__nm_init) }

pub fn k_strata_kernel_dependencies_footprint_f71459f1_u(mut a0: Tstrata_types_SchemaChange, mut a1: Tstrata_types_TenantSchema) -> Tstrata_kernel_dependencies_Footprint {
let mut r_935: Tstrata_kernel_dependencies_Footprint;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
let mut v_15: Tstrata_types_ObjectTypeId;
let mut v_16: Tstrata_types_FieldDef;
v_15 = __f0.clone();
v_16 = __f1.clone();
r_935 = k_strata_kernel_dependencies_footprint_f71459f1_u_o0(a1, v_15, v_16);
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
let mut v_41: Tstrata_types_ObjectTypeId;
let mut v_42: Tstrata_types_FieldId;
v_41 = __f0.clone();
v_42 = __f1.clone();
r_935 = k_strata_kernel_dependencies_footprint_f71459f1_u_o1(a1, v_41, v_42);
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
let mut v_65: Tstrata_types_ObjectTypeId;
let mut v_66: Tstrata_types_FieldId;
let mut t_67: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_68: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>;
let mut t_69: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_70: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>;
let mut t_71: Tstd_Set_bdc8c710;
let mut t_72: Tstd_Tuple2_8f02d251;
let mut t_73: Tstd_Set_bdc8c710;
let mut t_74: Tstd_Set_ea0251ef;
let mut t_75: Tstd_Set_af8caed9;
let mut t_76: Tstd_Set_bdc8c710;
v_65 = __f0.clone();
v_66 = __f1.clone();
t_67 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_68 = k_std_Tuple2_cmp_04ec56b6(t_67);
t_69 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_70 = (&*(t_68))(t_69);
t_71 = k_std_set_empty_3e935d9a();
t_72 = Tstd_Tuple2_8f02d251 { f_0: v_65, f_1: v_66 };
t_73 = k_std_set_insert_cf303724_u(t_70, t_71, t_72);
t_74 = k_std_set_empty_a40026b3();
t_75 = k_std_set_empty_d71be67b();
t_76 = k_std_set_empty_3e935d9a();
r_935 = Tstrata_kernel_dependencies_Footprint { f_0: t_73, f_1: t_74, f_2: t_75, f_3: t_76 };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
let mut v_590: Tstrata_types_ObjectTypeId;
v_590 = __f0.clone();
r_935 = k_strata_kernel_dependencies_footprint_f71459f1_u_o2(a1, v_590);
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
let mut v_782: Tstrata_types_ObjectTypeId;
let mut v_783: Tstrata_types_FieldId;
let mut v_784: Tstrata_types_FieldId;
v_782 = __f0.clone();
v_783 = __f1.clone();
v_784 = __f2.clone();
r_935 = k_strata_kernel_dependencies_footprint_f71459f1_u_o3(v_782, v_783, v_784);
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
let mut v_801: Tstrata_types_ObjectTypeId;
let mut v_802: Tstrata_types_FieldId;
let mut v_803: Tstrata_types_FieldId;
let mut v_804: Tstrata_types_FieldId;
v_801 = __f0.clone();
v_802 = __f1.clone();
v_803 = __f2.clone();
v_804 = __f3.clone();
r_935 = k_strata_kernel_dependencies_footprint_f71459f1_u_o4(v_801, v_802, a1, v_803, v_804);
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
let mut v_826: Tstrata_types_ObjectTypeId;
let mut v_827: Tstrata_types_FieldId;
v_826 = __f0.clone();
v_827 = __f1.clone();
r_935 = k_strata_kernel_dependencies_footprint_f71459f1_u_o5(a1, v_826, v_827);
}
_ => {
r_935 = k_strata_kernel_dependencies_footprint_f71459f1_u_o6(a0);
}
}
}
return r_935;
}

pub fn k_strata_kernel_dependencies_footprint_f71459f1_u_o0(mut a1: Tstrata_types_TenantSchema, mut v_15: Tstrata_types_ObjectTypeId, mut v_16: Tstrata_types_FieldDef) -> Tstrata_kernel_dependencies_Footprint {
let mut t_17: Tstd_Option_0e9265c3;
let mut r_40: Tstrata_kernel_dependencies_Footprint;
let mut r_935: Tstrata_kernel_dependencies_Footprint;
t_17 = k_strata_kernel_dependencies_existing_fiel_baf0d425_u(a1, v_15.clone(), v_16.f_0.clone());
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut t_18: Tstd_Set_bdc8c710;
let mut t_19: Tstd_Set_ea0251ef;
let mut t_20: Tstd_Set_af8caed9;
let mut t_21: Tstd_Set_bdc8c710;
t_18 = k_std_set_empty_3e935d9a();
t_19 = k_std_set_empty_a40026b3();
t_20 = k_std_set_empty_d71be67b();
t_21 = k_std_set_empty_3e935d9a();
r_40 = Tstrata_kernel_dependencies_Footprint { f_0: t_18, f_1: t_19, f_2: t_20, f_3: t_21 };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_22: Tstrata_types_FieldDef;
let mut t_23: u8;
let mut t_24: u8;
let mut r_39: Tstrata_kernel_dependencies_Footprint;
v_22 = __f0;
t_23 = k_strata_types_FieldDef_eq_2d64e660_u(v_22, v_16.clone());
t_24 = ((t_23) ^ (1u8));
if (t_24) != 0 {
let mut t_25: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_26: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>;
let mut t_27: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_28: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>;
let mut t_29: Tstd_Set_bdc8c710;
let mut t_30: Tstd_Tuple2_8f02d251;
let mut t_31: Tstd_Set_bdc8c710;
let mut t_32: Tstd_Set_ea0251ef;
let mut t_33: Tstd_Set_af8caed9;
let mut t_34: Tstd_Set_bdc8c710;
t_25 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_26 = k_std_Tuple2_cmp_04ec56b6(t_25);
t_27 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_28 = (&*(t_26))(t_27);
t_29 = k_std_set_empty_3e935d9a();
t_30 = Tstd_Tuple2_8f02d251 { f_0: v_15, f_1: v_16.f_0 };
t_31 = k_std_set_insert_cf303724_u(t_28, t_29, t_30);
t_32 = k_std_set_empty_a40026b3();
t_33 = k_std_set_empty_d71be67b();
t_34 = k_std_set_empty_3e935d9a();
r_39 = Tstrata_kernel_dependencies_Footprint { f_0: t_31, f_1: t_32, f_2: t_33, f_3: t_34 };
} else {
let mut t_35: Tstd_Set_bdc8c710;
let mut t_36: Tstd_Set_ea0251ef;
let mut t_37: Tstd_Set_af8caed9;
let mut t_38: Tstd_Set_bdc8c710;
t_35 = k_std_set_empty_3e935d9a();
t_36 = k_std_set_empty_a40026b3();
t_37 = k_std_set_empty_d71be67b();
t_38 = k_std_set_empty_3e935d9a();
r_39 = Tstrata_kernel_dependencies_Footprint { f_0: t_35, f_1: t_36, f_2: t_37, f_3: t_38 };
}
r_40 = r_39;
}
_ => {
__nm_trap();
}
}
}
r_935 = r_40;
return r_935;
}

pub fn k_strata_kernel_dependencies_footprint_f71459f1_u_o1(mut a1: Tstrata_types_TenantSchema, mut v_41: Tstrata_types_ObjectTypeId, mut v_42: Tstrata_types_FieldId) -> Tstrata_kernel_dependencies_Footprint {
let mut t_47: Tstd_Option_0e9265c3;
let mut r_49: u8;
let mut r_64: Tstrata_kernel_dependencies_Footprint;
let mut r_935: Tstrata_kernel_dependencies_Footprint;
t_47 = k_strata_kernel_dependencies_existing_fiel_baf0d425_u(a1, v_41.clone(), v_42.clone());
{ let __nm_s = t_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_49 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
r_49 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_49) != 0 {
let mut t_50: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_51: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>;
let mut t_52: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_53: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>;
let mut t_54: Tstd_Set_bdc8c710;
let mut t_55: Tstd_Tuple2_8f02d251;
let mut t_56: Tstd_Set_bdc8c710;
let mut t_57: Tstd_Set_ea0251ef;
let mut t_58: Tstd_Set_af8caed9;
let mut t_59: Tstd_Set_bdc8c710;
t_50 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_51 = k_std_Tuple2_cmp_04ec56b6(t_50);
t_52 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_53 = (&*(t_51))(t_52);
t_54 = k_std_set_empty_3e935d9a();
t_55 = Tstd_Tuple2_8f02d251 { f_0: v_41, f_1: v_42 };
t_56 = k_std_set_insert_cf303724_u(t_53, t_54, t_55);
t_57 = k_std_set_empty_a40026b3();
t_58 = k_std_set_empty_d71be67b();
t_59 = k_std_set_empty_3e935d9a();
r_64 = Tstrata_kernel_dependencies_Footprint { f_0: t_56, f_1: t_57, f_2: t_58, f_3: t_59 };
} else {
let mut t_60: Tstd_Set_bdc8c710;
let mut t_61: Tstd_Set_ea0251ef;
let mut t_62: Tstd_Set_af8caed9;
let mut t_63: Tstd_Set_bdc8c710;
t_60 = k_std_set_empty_3e935d9a();
t_61 = k_std_set_empty_a40026b3();
t_62 = k_std_set_empty_d71be67b();
t_63 = k_std_set_empty_3e935d9a();
r_64 = Tstrata_kernel_dependencies_Footprint { f_0: t_60, f_1: t_61, f_2: t_62, f_3: t_63 };
}
r_935 = r_64;
return r_935;
}

pub fn k_strata_kernel_dependencies_footprint_f71459f1_u_o2(mut a1: Tstrata_types_TenantSchema, mut v_590: Tstrata_types_ObjectTypeId) -> Tstrata_kernel_dependencies_Footprint {
let mut t_592: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_593: Tstd_Option_c840c1c2;
let mut r_607: Tstd_Set_bdc8c710;
let mut t_608: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_609: Tstd_Set_ea0251ef;
let mut t_610: Tstd_Set_ea0251ef;
let mut t_611: Tstd_Set_af8caed9;
let mut t_612: Tstd_Set_bdc8c710;
let mut r_935: Tstrata_kernel_dependencies_Footprint;
t_592 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_593 = k_std_map_get_72d7be2b_u(t_592, a1.f_1, v_590.clone());
{ let __nm_s = t_593;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_607 = k_std_set_empty_3e935d9a();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_594: Tstrata_types_ObjectTypeDef;
let mut t_595: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_596: Tstd_Set_bdc8c710;
let mut t_597: Tstd_Set_bdc8c710;
let mut t_599: u64;
let mut t_600: u64;
v_594 = __f0;
t_595 = k_std_map_keys_76c50f89(v_594.f_2);
t_596 = k_std_set_empty_3e935d9a();
t_597 = t_596;
t_599 = 0u64;
t_600 = (t_595.len() as u64);
'l_L_601: loop {
__nm_tick("strata.kernel.dependencies.footprint");
let mut t_598: Tstrata_types_FieldId;
let mut t_602: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_603: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>;
let mut t_604: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_605: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>;
let mut t_606: Tstd_Tuple2_8f02d251;
if ((((t_599) >= (t_600)) as u8)) != 0 {
break 'l_L_601;
} else {
}
t_598 = t_595[__nm_ix(t_599)].clone();
t_602 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_603 = k_std_Tuple2_cmp_04ec56b6(t_602);
t_604 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_605 = (&*(t_603))(t_604);
t_606 = Tstd_Tuple2_8f02d251 { f_0: v_590.clone(), f_1: t_598 };
t_597 = k_std_set_insert_cf303724_u(t_605, t_597, t_606);
t_599 = (t_599).wrapping_add(1u64);
}
r_607 = t_597;
}
_ => {
__nm_trap();
}
}
}
t_608 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_609 = k_std_set_empty_a40026b3();
t_610 = k_std_set_insert_05310601_u(t_608, t_609, v_590);
t_611 = k_std_set_empty_d71be67b();
t_612 = k_std_set_empty_3e935d9a();
r_935 = Tstrata_kernel_dependencies_Footprint { f_0: r_607, f_1: t_610, f_2: t_611, f_3: t_612 };
return r_935;
}

pub fn k_strata_kernel_dependencies_footprint_f71459f1_u_o3(mut v_782: Tstrata_types_ObjectTypeId, mut v_783: Tstrata_types_FieldId, mut v_784: Tstrata_types_FieldId) -> Tstrata_kernel_dependencies_Footprint {
let mut t_785: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_786: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>;
let mut t_787: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_788: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>;
let mut t_789: Tstd_Set_bdc8c710;
let mut t_790: Tstd_Tuple2_8f02d251;
let mut t_791: Tstd_Set_bdc8c710;
let mut t_792: Tstd_Set_ea0251ef;
let mut t_793: Tstd_Set_af8caed9;
let mut t_794: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_795: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>;
let mut t_796: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_797: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>;
let mut t_798: Tstd_Set_bdc8c710;
let mut t_799: Tstd_Tuple2_8f02d251;
let mut t_800: Tstd_Set_bdc8c710;
let mut r_935: Tstrata_kernel_dependencies_Footprint;
t_785 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_786 = k_std_Tuple2_cmp_04ec56b6(t_785);
t_787 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_788 = (&*(t_786))(t_787);
t_789 = k_std_set_empty_3e935d9a();
t_790 = Tstd_Tuple2_8f02d251 { f_0: v_782.clone(), f_1: v_783 };
t_791 = k_std_set_insert_cf303724_u(t_788, t_789, t_790);
t_792 = k_std_set_empty_a40026b3();
t_793 = k_std_set_empty_d71be67b();
t_794 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_795 = k_std_Tuple2_cmp_04ec56b6(t_794);
t_796 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_797 = (&*(t_795))(t_796);
t_798 = k_std_set_empty_3e935d9a();
t_799 = Tstd_Tuple2_8f02d251 { f_0: v_782, f_1: v_784 };
t_800 = k_std_set_insert_cf303724_u(t_797, t_798, t_799);
r_935 = Tstrata_kernel_dependencies_Footprint { f_0: t_791, f_1: t_792, f_2: t_793, f_3: t_800 };
return r_935;
}

pub fn k_strata_kernel_dependencies_footprint_f71459f1_u_o4(mut v_801: Tstrata_types_ObjectTypeId, mut v_802: Tstrata_types_FieldId, mut a1: Tstrata_types_TenantSchema, mut v_803: Tstrata_types_FieldId, mut v_804: Tstrata_types_FieldId) -> Tstrata_kernel_dependencies_Footprint {
let mut t_805: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_806: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>;
let mut t_807: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_808: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>;
let mut t_809: Tstd_Set_bdc8c710;
let mut t_810: Tstd_Tuple2_8f02d251;
let mut t_811: Tstd_Set_bdc8c710;
let mut t_812: Tstd_Set_ea0251ef;
let mut t_813: Tstd_Set_af8caed9;
let mut t_814: Tstd_Option_0e9265c3;
let mut r_825: Tstd_Set_bdc8c710;
let mut r_935: Tstrata_kernel_dependencies_Footprint;
t_805 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_806 = k_std_Tuple2_cmp_04ec56b6(t_805);
t_807 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_808 = (&*(t_806))(t_807);
t_809 = k_std_set_empty_3e935d9a();
t_810 = Tstd_Tuple2_8f02d251 { f_0: v_801.clone(), f_1: v_802 };
t_811 = k_std_set_insert_cf303724_u(t_808, t_809, t_810);
t_812 = k_std_set_empty_a40026b3();
t_813 = k_std_set_empty_d71be67b();
t_814 = k_strata_kernel_dependencies_existing_fiel_baf0d425_u(a1, v_801, v_803);
{ let __nm_s = t_814;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_825 = k_std_set_empty_3e935d9a();
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_815: Tstrata_types_FieldDef;
let mut t_816: Tstd_Option_7c596d00;
let mut r_824: Tstd_Set_bdc8c710;
v_815 = __f0;
t_816 = k_strata_kernel_types_FieldType_ref_target_01044950(v_815.f_2);
{ let __nm_s = t_816;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_824 = k_std_set_empty_3e935d9a();
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_817: Tstd_Tuple3_80823475;
let mut t_818: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_819: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>;
let mut t_820: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_821: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>;
let mut t_822: Tstd_Set_bdc8c710;
let mut t_823: Tstd_Tuple2_8f02d251;
v_817 = __f0;
t_818 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_819 = k_std_Tuple2_cmp_04ec56b6(t_818);
t_820 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_821 = (&*(t_819))(t_820);
t_822 = k_std_set_empty_3e935d9a();
t_823 = Tstd_Tuple2_8f02d251 { f_0: v_817.f_0, f_1: v_804 };
r_824 = k_std_set_insert_cf303724_u(t_821, t_822, t_823);
}
_ => {
__nm_trap();
}
}
}
r_825 = r_824;
}
_ => {
__nm_trap();
}
}
}
r_935 = Tstrata_kernel_dependencies_Footprint { f_0: t_811, f_1: t_812, f_2: t_813, f_3: r_825 };
return r_935;
}

pub fn k_strata_kernel_dependencies_footprint_f71459f1_u_o5(mut a1: Tstrata_types_TenantSchema, mut v_826: Tstrata_types_ObjectTypeId, mut v_827: Tstrata_types_FieldId) -> Tstrata_kernel_dependencies_Footprint {
let mut t_832: Tstd_Option_0e9265c3;
let mut r_834: u8;
let mut r_849: Tstrata_kernel_dependencies_Footprint;
let mut r_935: Tstrata_kernel_dependencies_Footprint;
t_832 = k_strata_kernel_dependencies_existing_fiel_baf0d425_u(a1, v_826.clone(), v_827.clone());
{ let __nm_s = t_832;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_834 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
r_834 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_834) != 0 {
let mut t_835: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_836: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>;
let mut t_837: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_838: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>;
let mut t_839: Tstd_Set_bdc8c710;
let mut t_840: Tstd_Tuple2_8f02d251;
let mut t_841: Tstd_Set_bdc8c710;
let mut t_842: Tstd_Set_ea0251ef;
let mut t_843: Tstd_Set_af8caed9;
let mut t_844: Tstd_Set_bdc8c710;
t_835 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_836 = k_std_Tuple2_cmp_04ec56b6(t_835);
t_837 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_838 = (&*(t_836))(t_837);
t_839 = k_std_set_empty_3e935d9a();
t_840 = Tstd_Tuple2_8f02d251 { f_0: v_826, f_1: v_827 };
t_841 = k_std_set_insert_cf303724_u(t_838, t_839, t_840);
t_842 = k_std_set_empty_a40026b3();
t_843 = k_std_set_empty_d71be67b();
t_844 = k_std_set_empty_3e935d9a();
r_849 = Tstrata_kernel_dependencies_Footprint { f_0: t_841, f_1: t_842, f_2: t_843, f_3: t_844 };
} else {
let mut t_845: Tstd_Set_bdc8c710;
let mut t_846: Tstd_Set_ea0251ef;
let mut t_847: Tstd_Set_af8caed9;
let mut t_848: Tstd_Set_bdc8c710;
t_845 = k_std_set_empty_3e935d9a();
t_846 = k_std_set_empty_a40026b3();
t_847 = k_std_set_empty_d71be67b();
t_848 = k_std_set_empty_3e935d9a();
r_849 = Tstrata_kernel_dependencies_Footprint { f_0: t_845, f_1: t_846, f_2: t_847, f_3: t_848 };
}
r_935 = r_849;
return r_935;
}

pub fn k_strata_kernel_dependencies_footprint_f71459f1_u_o6(mut a0: Tstrata_types_SchemaChange) -> Tstrata_kernel_dependencies_Footprint {
let mut t_2: Tstd_Option_2c93d708;
let mut r_14: Tstrata_kernel_dependencies_Footprint;
let mut r_935: Tstrata_kernel_dependencies_Footprint;
t_2 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
let mut t_3: Tstd_Set_bdc8c710;
let mut t_4: Tstd_Set_ea0251ef;
let mut t_5: Tstd_Set_af8caed9;
let mut t_6: Tstd_Set_bdc8c710;
t_3 = k_std_set_empty_3e935d9a();
t_4 = k_std_set_empty_a40026b3();
t_5 = k_std_set_empty_d71be67b();
t_6 = k_std_set_empty_3e935d9a();
r_14 = Tstrata_kernel_dependencies_Footprint { f_0: t_3, f_1: t_4, f_2: t_5, f_3: t_6 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
let mut v_7: Tstrata_kernel_dependencies_DependentId;
let mut t_8: Tstd_Set_bdc8c710;
let mut t_9: Tstd_Set_ea0251ef;
let mut t_10: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_11: Tstd_Set_af8caed9;
let mut t_12: Tstd_Set_af8caed9;
let mut t_13: Tstd_Set_bdc8c710;
v_7 = __f0;
t_8 = k_std_set_empty_3e935d9a();
t_9 = k_std_set_empty_a40026b3();
t_10 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_11 = k_std_set_empty_d71be67b();
t_12 = k_std_set_insert_a9d5ad60_u(t_10, t_11, v_7);
t_13 = k_std_set_empty_3e935d9a();
r_14 = Tstrata_kernel_dependencies_Footprint { f_0: t_8, f_1: t_9, f_2: t_12, f_3: t_13 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_14;
return r_935;
}

pub fn k_strata_kernel_dependencies_impact_betwee_82a95028_u(mut a0: Tstrata_kernel_dependencies_Footprint, mut a1: Tstrata_kernel_dependencies_DependencyGraph, mut a2: Tstrata_kernel_dependencies_DependencyGraph) -> Tstd_Set_af8caed9 {
let mut t_0: Arc<Vec<Tstd_Tuple4_6e012bfc>>;
t_0 = k_strata_kernel_dependencies_bound_between_02c538fa_u(a1, a2);
return k_strata_kernel_dependencies_impact_over_f4c4006d_u(a0, t_0);
}

pub fn k_strata_kernel_dependencies_impact_d8f7b008_u(mut a0: Tstrata_types_SchemaChange, mut a1: Tstrata_types_TenantSchema) -> Tstd_Set_af8caed9 {
let mut x_0: Tstrata_kernel_dependencies_DependencyGraph;
let mut t_1: Tstrata_kernel_dependencies_Footprint;
x_0 = k_strata_kernel_dependencies_DependencyGra_2f45dfad(a1.clone());
t_1 = k_strata_kernel_dependencies_footprint_f71459f1_u(a0, a1);
return k_strata_kernel_dependencies_impact_betwee_82a95028_u(t_1, x_0.clone(), x_0.clone());
}

pub fn k_strata_kernel_dependencies_impact_over_f4c4006d_u(mut a0: Tstrata_kernel_dependencies_Footprint, mut a1: Arc<Vec<Tstd_Tuple4_6e012bfc>>) -> Tstd_Set_af8caed9 {
let mut x_0: Big;
let mut t_1: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_2: Tstd_Set_faa657b3;
let mut t_3: Tstd_Set_faa657b3;
let mut t_5: u64;
let mut t_6: u64;
let mut x_16: Tstd_Set_faa657b3;
let mut t_17: Big;
let mut t_18: Arc<Vec<Big>>;
let mut t_19: Tstd_Set_faa657b3;
let mut t_20: Tstd_Set_faa657b3;
let mut t_22: u64;
let mut t_23: u64;
let mut x_46: Tstd_Set_faa657b3;
let mut x_47: Tstd_Set_faa657b3;
let mut t_48: Arc<Vec<Big>>;
let mut t_53: Arc<dyn Fn(Big) -> Tstrata_kernel_dependencies_DependentId>;
let mut t_54: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_55: u64;
let mut t_56: u64;
x_0 = __nm_bofu((((a1.len() as u64)) as u128));
t_1 = k_std_set_elements_1e0e2f82(a0.f_2.clone());
t_2 = k_std_set_empty_f7660750();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.dependencies.impact_over");
let mut t_4: Tstrata_kernel_dependencies_DependentId;
let mut t_8: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_10: Arc<dyn Fn(Tstd_Tuple4_6e012bfc) -> Tstrata_kernel_dependencies_DependentId>;
let mut x_11: Big;
let mut t_12: Big;
let mut t_13: u8;
let mut r_15: Tstd_Set_faa657b3;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_10 = { (Arc::new(move |_a0: Tstd_Tuple4_6e012bfc| -> Tstrata_kernel_dependencies_DependentId { k_strata_kernel_dependencies_impact_over_f4c4006d_u_l_9(_a0) }) as Arc<dyn Fn(Tstd_Tuple4_6e012bfc) -> Tstrata_kernel_dependencies_DependentId>) };
x_11 = k_std_array_bsearch_67bb3e07_u(t_8, t_10, a1.clone(), t_4);
t_12 = Big::S(0i64);
t_13 = __nm_ble(t_12, x_11.clone());
if (t_13) != 0 {
let mut t_14: Arc<dyn Fn(Big) -> Arc<dyn Fn(Big) -> Tstd_Ordering>>;
t_14 = { (Arc::new(move |_a0: Big| -> Arc<dyn Fn(Big) -> Tstd_Ordering> { k_std_cmp_int_5ed9dfa4(_a0) }) as Arc<dyn Fn(Big) -> Arc<dyn Fn(Big) -> Tstd_Ordering>>) };
r_15 = k_std_set_insert_28153eaf_u(t_14, t_3, x_11);
} else {
r_15 = t_3;
}
t_3 = r_15;
t_5 = (t_5).wrapping_add(1u64);
}
x_16 = t_3;
t_17 = Big::S(0i64);
t_18 = k_std_array_range_b5e8a0dd_u(t_17, x_0.clone());
t_19 = k_std_set_empty_f7660750();
t_20 = t_19;
t_22 = 0u64;
t_23 = (t_18.len() as u64);
'l_L_24: loop {
__nm_tick("strata.kernel.dependencies.impact_over");
let mut t_21: Big;
let mut t_25: Arc<dyn Fn(Big) -> Arc<dyn Fn(Big) -> Tstd_Ordering>>;
let mut t_26: u8;
let mut r_45: Tstd_Set_faa657b3;
if ((((t_22) >= (t_23)) as u8)) != 0 {
break 'l_L_24;
} else {
}
t_21 = t_18[__nm_ix(t_22)].clone();
t_25 = { (Arc::new(move |_a0: Big| -> Arc<dyn Fn(Big) -> Tstd_Ordering> { k_std_cmp_int_5ed9dfa4(_a0) }) as Arc<dyn Fn(Big) -> Arc<dyn Fn(Big) -> Tstd_Ordering>>) };
t_26 = k_std_set_has_8170ac45_u(t_25, x_16.clone(), t_21.clone());
if (t_26) != 0 {
r_45 = t_20;
} else {
let mut t_27: Big;
let mut t_28: Tstd_Tuple4_6e012bfc;
let mut t_35: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>;
let mut t_36: u8;
let mut t_40: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>;
let mut t_41: u8;
let mut t_42: u8;
let mut r_44: Tstd_Set_faa657b3;
t_27 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_21.clone(), Big::S(0i64))) | (__nm_ble(t_27, t_21.clone())))) != 0 {
__nm_fail("strata.kernel.dependencies.impact_over", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_28 = a1[__nm_ix(((__nm_btos(t_21.clone())) as u64))].clone();
t_35 = { let __c0 = a0.f_0.clone(); (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> u8 { k_strata_kernel_dependencies_impact_over_f4c4006d_u_l_29(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>) };
t_36 = k_std_array_any_d95f9cce_u(t_35, t_28.f_1);
t_40 = { let __c0 = a0.f_1.clone(); (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> u8 { k_strata_kernel_dependencies_impact_over_f4c4006d_u_l_37(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>) };
t_41 = k_std_array_any_77ece951_u(t_40, t_28.f_2);
t_42 = ((t_36) | (t_41));
if (t_42) != 0 {
let mut t_43: Arc<dyn Fn(Big) -> Arc<dyn Fn(Big) -> Tstd_Ordering>>;
t_43 = { (Arc::new(move |_a0: Big| -> Arc<dyn Fn(Big) -> Tstd_Ordering> { k_std_cmp_int_5ed9dfa4(_a0) }) as Arc<dyn Fn(Big) -> Arc<dyn Fn(Big) -> Tstd_Ordering>>) };
r_44 = k_std_set_insert_28153eaf_u(t_43, t_20, t_21);
} else {
r_44 = t_20;
}
r_45 = r_44;
}
t_20 = r_45;
t_22 = (t_22).wrapping_add(1u64);
}
x_46 = t_20;
x_47 = k_strata_kernel_dependencies_impact_over_l_d95fd999_u(x_16, x_0, a0.f_2, a1.clone(), x_46);
t_48 = k_std_set_elements_99646e91(x_47);
t_53 = { let __c0 = a1; (Arc::new(move |_a0: Big| -> Tstrata_kernel_dependencies_DependentId { k_strata_kernel_dependencies_impact_over_f4c4006d_u_l_49(__c0.clone(), _a0) }) as Arc<dyn Fn(Big) -> Tstrata_kernel_dependencies_DependentId>) };
t_54 = Arc::new(Vec::<Tstrata_kernel_dependencies_DependentId>::new());
t_55 = 0u64;
t_56 = (t_48.len() as u64);
'l_L_57: loop {
__nm_tick("strata.kernel.dependencies.impact_over");
if ((((t_55) >= (t_56)) as u8)) != 0 {
break 'l_L_57;
} else {
}
{ let __v = (&*(t_53.clone()))(t_48[__nm_ix(t_55)].clone()); __nm_push("strata.kernel.dependencies.impact_over", &mut t_54, __v); }
t_55 = (t_55).wrapping_add(1u64);
}
return Tstd_Set_af8caed9 { f_0: t_54 };
}

pub fn k_strata_kernel_dependencies_impact_over_f4c4006d_u_l_29(mut cp_34: Tstd_Set_bdc8c710, mut a0: Tstd_Tuple2_8f02d251) -> u8 {
let mut t_30: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_31: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>;
let mut t_32: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_33: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>;
t_30 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_31 = k_std_Tuple2_cmp_04ec56b6(t_30);
t_32 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_33 = (&*(t_31))(t_32);
return k_std_set_has_fc4c0a4e_u(t_33, cp_34, a0);
}

pub fn k_strata_kernel_dependencies_impact_over_f4c4006d_u_l_37(mut cp_39: Tstd_Set_ea0251ef, mut a0: Tstrata_types_ObjectTypeId) -> u8 {
let mut t_38: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
t_38 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
return k_std_set_has_8a7a6b7d_u(t_38, cp_39, a0);
}

pub fn k_strata_kernel_dependencies_impact_over_f4c4006d_u_l_49(mut cp_50: Arc<Vec<Tstd_Tuple4_6e012bfc>>, mut a0: Big) -> Tstrata_kernel_dependencies_DependentId {
let mut t_51: Big;
let mut t_52: Tstd_Tuple4_6e012bfc;
t_51 = __nm_bofu((((cp_50.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_51, a0.clone())))) != 0 {
__nm_fail("strata.kernel.dependencies.impact_over", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_52 = {cp_50}[__nm_ix(((__nm_btos(a0)) as u64))].clone();
return t_52.f_0;
}

pub fn k_strata_kernel_dependencies_impact_over_f4c4006d_u_l_9(mut a0: Tstd_Tuple4_6e012bfc) -> Tstrata_kernel_dependencies_DependentId {
return a0.f_0;
}

pub fn k_strata_kernel_dependencies_impact_over_l_d95fd999_u(mut a0: Tstd_Set_faa657b3, mut a1: Big, mut a2: Tstd_Set_af8caed9, mut a3: Arc<Vec<Tstd_Tuple4_6e012bfc>>, mut a4: Tstd_Set_faa657b3) -> Tstd_Set_faa657b3 {
'l_tail: loop {
__nm_tick("strata.kernel.dependencies.impact_over/loop0");
let mut t_0: Big;
let mut t_1: Arc<Vec<Big>>;
let mut t_2: Tstd_Set_faa657b3;
let mut t_4: u64;
let mut t_5: u64;
let mut x_31: Tstd_Set_faa657b3;
let mut t_32: Big;
let mut t_33: Big;
let mut t_34: u8;
let mut r_35: Tstd_Set_faa657b3;
t_0 = Big::S(0i64);
t_1 = k_std_array_range_b5e8a0dd_u(t_0, a1.clone());
t_2 = a4.clone();
t_4 = 0u64;
t_5 = (t_1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.dependencies.impact_over/loop0");
let mut t_3: Big;
let mut t_7: Arc<dyn Fn(Big) -> Arc<dyn Fn(Big) -> Tstd_Ordering>>;
let mut t_8: u8;
let mut t_9: Arc<dyn Fn(Big) -> Arc<dyn Fn(Big) -> Tstd_Ordering>>;
let mut t_10: u8;
let mut t_11: u8;
let mut r_30: Tstd_Set_faa657b3;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_1[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Big| -> Arc<dyn Fn(Big) -> Tstd_Ordering> { k_std_cmp_int_5ed9dfa4(_a0) }) as Arc<dyn Fn(Big) -> Arc<dyn Fn(Big) -> Tstd_Ordering>>) };
t_8 = k_std_set_has_8170ac45_u(t_7, t_2.clone(), t_3.clone());
t_9 = { (Arc::new(move |_a0: Big| -> Arc<dyn Fn(Big) -> Tstd_Ordering> { k_std_cmp_int_5ed9dfa4(_a0) }) as Arc<dyn Fn(Big) -> Arc<dyn Fn(Big) -> Tstd_Ordering>>) };
t_10 = k_std_set_has_8170ac45_u(t_9, a0.clone(), t_3.clone());
t_11 = ((t_8) | (t_10));
if (t_11) != 0 {
r_30 = t_2;
} else {
let mut t_12: Big;
let mut t_13: Tstd_Tuple4_6e012bfc;
let mut t_26: Arc<dyn Fn(Tstd_Tuple2_742034e3) -> u8>;
let mut t_27: u8;
let mut r_29: Tstd_Set_faa657b3;
t_12 = __nm_bofu((((a3.len() as u64)) as u128));
if (((__nm_blt(t_3.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_3.clone())))) != 0 {
__nm_fail("strata.kernel.dependencies.impact_over/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = a3[__nm_ix(((__nm_btos(t_3.clone())) as u64))].clone();
t_26 = { let __c0 = t_2.clone(); let __c1 = a0.clone(); let __c2 = a2.clone(); (Arc::new(move |_a0: Tstd_Tuple2_742034e3| -> u8 { k_strata_kernel_dependencies_impact_over_l_d95fd999_u_l_14(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_742034e3) -> u8>) };
t_27 = k_std_array_any_0b86cf78_u(t_26, t_13.f_3);
if (t_27) != 0 {
let mut t_28: Arc<dyn Fn(Big) -> Arc<dyn Fn(Big) -> Tstd_Ordering>>;
t_28 = { (Arc::new(move |_a0: Big| -> Arc<dyn Fn(Big) -> Tstd_Ordering> { k_std_cmp_int_5ed9dfa4(_a0) }) as Arc<dyn Fn(Big) -> Arc<dyn Fn(Big) -> Tstd_Ordering>>) };
r_29 = k_std_set_insert_28153eaf_u(t_28, t_2, t_3);
} else {
r_29 = t_2;
}
r_30 = r_29;
}
t_2 = r_30;
t_4 = (t_4).wrapping_add(1u64);
}
x_31 = t_2;
t_32 = k_std_set_size_5af20e1d(a4);
t_33 = k_std_set_size_5af20e1d(x_31.clone());
t_34 = __nm_blt(t_32, t_33);
if (t_34) != 0 {
let mut tcp_a0: Tstd_Set_faa657b3;
let mut tcp_a1: Big;
let mut tcp_a2: Tstd_Set_af8caed9;
let mut tcp_a3: Arc<Vec<Tstd_Tuple4_6e012bfc>>;
let mut tcp_a4: Tstd_Set_faa657b3;
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = x_31;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
continue 'l_tail;
} else {
r_35 = x_31;
}
return r_35;
}
}

pub fn k_strata_kernel_dependencies_impact_over_l_d95fd999_u_l_14(mut cp_18: Tstd_Set_faa657b3, mut cp_21: Tstd_Set_faa657b3, mut cp_24: Tstd_Set_af8caed9, mut a0: Tstd_Tuple2_742034e3) -> u8 {
let mut t_15: Big;
let mut t_16: u8;
let mut r_25: u8;
t_15 = Big::S(0i64);
t_16 = __nm_ble(t_15, a0.f_1.clone());
if (t_16) != 0 {
let mut t_17: Arc<dyn Fn(Big) -> Arc<dyn Fn(Big) -> Tstd_Ordering>>;
let mut t_19: u8;
let mut t_20: Arc<dyn Fn(Big) -> Arc<dyn Fn(Big) -> Tstd_Ordering>>;
let mut t_22: u8;
t_17 = { (Arc::new(move |_a0: Big| -> Arc<dyn Fn(Big) -> Tstd_Ordering> { k_std_cmp_int_5ed9dfa4(_a0) }) as Arc<dyn Fn(Big) -> Arc<dyn Fn(Big) -> Tstd_Ordering>>) };
t_19 = k_std_set_has_8170ac45_u(t_17, cp_18, a0.f_1.clone());
t_20 = { (Arc::new(move |_a0: Big| -> Arc<dyn Fn(Big) -> Tstd_Ordering> { k_std_cmp_int_5ed9dfa4(_a0) }) as Arc<dyn Fn(Big) -> Arc<dyn Fn(Big) -> Tstd_Ordering>>) };
t_22 = k_std_set_has_8170ac45_u(t_20, cp_21, a0.f_1);
r_25 = ((t_19) | (t_22));
} else {
let mut t_23: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
t_23 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
r_25 = k_std_set_has_e18df56a_u(t_23, cp_24, a0.f_0);
}
return r_25;
}

pub fn k_strata_kernel_dependencies_same_or_wider_7224cb26_u(mut a0: Tstrata_types_FieldType, mut a1: Tstrata_types_FieldType) -> u8 {
'l_tail: loop {
__nm_tick("strata.kernel.dependencies.same_or_wider");
let mut r_32: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
let mut t_0: Tstrata_types_FieldType;
t_0 = k_strata_kernel_dependencies_same_or_wider_7224cb26_u_k126744ec();
r_32 = k_strata_types_FieldType_eq_ed28b960_u(t_0, a1);
}
__nm_Tstrata_types_FieldType::C1 => {
let mut t_1: Tstrata_types_FieldType;
t_1 = k_strata_kernel_dependencies_same_or_wider_7224cb26_u_k8ee72604();
r_32 = k_strata_types_FieldType_eq_ed28b960_u(t_1, a1);
}
__nm_Tstrata_types_FieldType::C2 => {
let mut t_2: Tstrata_types_FieldType;
t_2 = k_strata_kernel_dependencies_same_or_wider_7224cb26_u_kfa15c366();
r_32 = k_strata_types_FieldType_eq_ed28b960_u(t_2, a1);
}
__nm_Tstrata_types_FieldType::C3 => {
let mut t_3: Tstrata_types_FieldType;
t_3 = k_strata_kernel_dependencies_same_or_wider_7224cb26_u_kd84a9beb();
r_32 = k_strata_types_FieldType_eq_ed28b960_u(t_3, a1);
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
let mut v_4: Tstrata_types_ObjectTypeId;
let mut r_12: u8;
v_4 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
let mut v_6: Tstrata_types_ObjectTypeId;
v_6 = __f0;
r_12 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_4, v_6);
}
_ => {
r_12 = 0u8;
}
}
}
r_32 = r_12;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
let mut v_13: Tstrata_types_FieldType;
let mut r_20: u8;
v_13 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C5(__f0) => {
let mut v_16: Tstrata_types_FieldType;
let mut tcp_a0: Tstrata_types_FieldType;
let mut tcp_a1: Tstrata_types_FieldType;
v_16 = __f0;
tcp_a0 = v_13;
tcp_a1 = v_16;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
_ => {
r_20 = 0u8;
}
}
}
r_32 = r_20;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
let mut v_21: Arc<Vec<Arc<String>>>;
let mut v_22: u64;
let mut v_23: Arc<Vec<Tstrata_types_RenditionDef>>;
let mut t_24: Tstrata_types_FieldType;
v_21 = __f0;
v_22 = __f1;
v_23 = __f2;
t_24 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C6(v_21, v_22, v_23)) };
r_32 = k_strata_types_FieldType_eq_ed28b960_u(t_24, a1);
}
__nm_Tstrata_types_FieldType::C7 => {
let mut r_31: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_31 = 1u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_31 = 1u8;
}
_ => {
r_31 = 0u8;
}
}
}
r_32 = r_31;
}
_ => {
__nm_trap();
}
}
}
return r_32;
}
}

fn k_strata_kernel_dependencies_same_or_wider_7224cb26_u_k126744ec__nm_init() -> Tstrata_types_FieldType {
return Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) };
}

pub fn k_strata_kernel_dependencies_same_or_wider_7224cb26_u_k126744ec() -> Tstrata_types_FieldType { __nm_konst(6001829323167034521u64, "k_strata_kernel_dependencies_same_or_wider_7224cb26_u_k126744ec", k_strata_kernel_dependencies_same_or_wider_7224cb26_u_k126744ec__nm_init) }

fn k_strata_kernel_dependencies_same_or_wider_7224cb26_u_k8ee72604__nm_init() -> Tstrata_types_FieldType {
return Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C1) };
}

pub fn k_strata_kernel_dependencies_same_or_wider_7224cb26_u_k8ee72604() -> Tstrata_types_FieldType { __nm_konst(11214487767004254754u64, "k_strata_kernel_dependencies_same_or_wider_7224cb26_u_k8ee72604", k_strata_kernel_dependencies_same_or_wider_7224cb26_u_k8ee72604__nm_init) }

fn k_strata_kernel_dependencies_same_or_wider_7224cb26_u_kd84a9beb__nm_init() -> Tstrata_types_FieldType {
return Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C3) };
}

pub fn k_strata_kernel_dependencies_same_or_wider_7224cb26_u_kd84a9beb() -> Tstrata_types_FieldType { __nm_konst(11357627864782829594u64, "k_strata_kernel_dependencies_same_or_wider_7224cb26_u_kd84a9beb", k_strata_kernel_dependencies_same_or_wider_7224cb26_u_kd84a9beb__nm_init) }

fn k_strata_kernel_dependencies_same_or_wider_7224cb26_u_kfa15c366__nm_init() -> Tstrata_types_FieldType {
return Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C2) };
}

pub fn k_strata_kernel_dependencies_same_or_wider_7224cb26_u_kfa15c366() -> Tstrata_types_FieldType { __nm_konst(10314034161822293710u64, "k_strata_kernel_dependencies_same_or_wider_7224cb26_u_kfa15c366", k_strata_kernel_dependencies_same_or_wider_7224cb26_u_kfa15c366__nm_init) }

pub fn k_strata_kernel_duties_conflicts_f8895411_u(mut a0: Tstd_Map_b4c7e4e8, mut a1: Tstrata_types_TenantSchema) -> Tstd_Set_dc075c48 {
let mut t_0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_1: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_2: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_3: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_4: Tstd_Set_129b97bf;
let mut t_5: Arc<Vec<Tstrata_types_TeamDef>>;
let mut t_6: Tstd_Set_129b97bf;
let mut t_7: Tstd_Set_129b97bf;
let mut t_9: u64;
let mut t_10: u64;
let mut t_13: Tstd_Set_129b97bf;
let mut r_22: Tstd_Set_129b97bf;
let mut t_23: Tstd_Set_129b97bf;
let mut t_24: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_25: Tstd_Set_dc075c48;
let mut t_26: Tstd_Set_dc075c48;
let mut t_28: u64;
let mut t_29: u64;
t_0 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_1 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_2 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_3 = k_std_map_keys_3a6562bb(a0.clone());
t_4 = k_std_set_of_array_c128c3e2_u(t_2, t_3);
t_5 = k_strata_kernel_schema_TenantSchema_all_te_331d645c(a1.clone());
t_6 = k_std_set_empty_f826041f();
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.duties.conflicts");
let mut t_8: Tstrata_types_TeamDef;
let mut t_12: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
t_12 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_7 = k_std_set_union_8196d67e_u(t_12, t_7, t_8.f_2);
t_9 = (t_9).wrapping_add(1u64);
}
t_13 = k_std_set_union_8196d67e_u(t_1, t_4, t_7);
{ let __nm_s = a1.f_21.clone();
match &*__nm_s.v {
__nm_Tstd_Option_5ecd551b::C0 => {
r_22 = k_std_set_empty_f826041f();
}
__nm_Tstd_Option_5ecd551b::C1(__f0) => {
let mut v_14: Arc<Vec<Tstrata_types_ScopedRole>>;
let mut t_15: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_17: Arc<dyn Fn(Tstrata_types_ScopedRole) -> Tstrata_types_PrincipalId>;
let mut t_18: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_19: u64;
let mut t_20: u64;
v_14 = __f0.clone();
t_15 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_17 = { (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> Tstrata_types_PrincipalId { k_strata_kernel_duties_conflicts_f8895411_u_l_16(_a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> Tstrata_types_PrincipalId>) };
t_18 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_19 = 0u64;
t_20 = (v_14.len() as u64);
'l_L_21: loop {
__nm_tick("strata.kernel.duties.conflicts");
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
{ let __v = (&*(t_17.clone()))(v_14[__nm_ix(t_19)].clone()); __nm_push("strata.kernel.duties.conflicts", &mut t_18, __v); }
t_19 = (t_19).wrapping_add(1u64);
}
r_22 = k_std_set_of_array_c128c3e2_u(t_15, t_18);
}
_ => {
__nm_trap();
}
}
}
t_23 = k_std_set_union_8196d67e_u(t_0, t_13, r_22);
t_24 = k_std_set_elements_46e3272e(t_23);
t_25 = k_std_set_empty_79e6692b();
t_26 = t_25;
t_28 = 0u64;
t_29 = (t_24.len() as u64);
'l_L_30: loop {
__nm_tick("strata.kernel.duties.conflicts");
let mut t_27: Tstrata_types_PrincipalId;
let mut x_31: Tstd_Set_a4e5261e;
let mut t_32: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_33: Tstrata_types_RoleId;
let mut t_34: u8;
let mut r_71: Tstd_Set_dc075c48;
if ((((t_28) >= (t_29)) as u8)) != 0 {
break 'l_L_30;
} else {
}
t_27 = t_24[__nm_ix(t_28)].clone();
x_31 = k_strata_kernel_duties_roles_held_f95cc0d8_u(a0.clone(), a1.clone(), t_27.clone());
t_32 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_33 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_34 = k_std_set_has_4580e789_u(t_32, x_31.clone(), t_33);
if (t_34) != 0 {
r_71 = t_26;
} else {
let mut t_35: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_36: Tstd_Set_284063f7;
let mut t_37: Tstd_Set_284063f7;
let mut t_39: u64;
let mut t_40: u64;
let mut x_44: Tstd_Set_284063f7;
let mut t_45: Arc<Vec<Tstrata_types_SeparationDef>>;
let mut t_46: Tstd_Set_dc075c48;
let mut t_48: u64;
let mut t_49: u64;
t_35 = k_std_set_elements_7ed4fff1(x_31);
t_36 = k_std_set_empty_f00da84b();
t_37 = t_36;
t_39 = 0u64;
t_40 = (t_35.len() as u64);
'l_L_41: loop {
__nm_tick("strata.kernel.duties.conflicts");
let mut t_38: Tstrata_types_RoleId;
let mut t_42: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_43: Tstd_Set_284063f7;
if ((((t_39) >= (t_40)) as u8)) != 0 {
break 'l_L_41;
} else {
}
t_38 = t_35[__nm_ix(t_39)].clone();
t_42 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_43 = k_strata_kernel_rules_role_capabilities_72752e36_u(a1.clone(), t_38);
t_37 = k_std_set_union_d531662b_u(t_42, t_37, t_43);
t_39 = (t_39).wrapping_add(1u64);
}
x_44 = t_37;
t_45 = k_strata_kernel_duties_effective_cbf989f4(a1.clone());
t_46 = t_26;
t_48 = 0u64;
t_49 = (t_45.len() as u64);
'l_L_50: loop {
__nm_tick("strata.kernel.duties.conflicts");
let mut t_47: Tstrata_types_SeparationDef;
let mut t_51: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_52: Arc<String>;
let mut t_53: u8;
let mut t_54: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_55: Arc<String>;
let mut t_56: u8;
let mut t_57: u8;
let mut r_70: Tstd_Set_dc075c48;
if ((((t_48) >= (t_49)) as u8)) != 0 {
break 'l_L_50;
} else {
}
t_47 = t_45[__nm_ix(t_48)].clone();
t_51 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_52 = t_47.f_1.f_0.clone();
t_53 = k_std_set_has_d3ea80de_u(t_51, x_44.clone(), t_52);
t_54 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_55 = t_47.f_3.f_0.clone();
t_56 = k_std_set_has_d3ea80de_u(t_54, x_44.clone(), t_55);
t_57 = ((t_53) & (t_56));
if (t_57) != 0 {
let mut t_58: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_59: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>>>;
let mut t_60: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_61: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>>;
let mut t_62: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_63: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>;
let mut t_64: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_65: Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Tstd_Tuple4_ff2235b7;
t_58 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_59 = k_std_Tuple4_cmp_6ba4ded7(t_58);
t_60 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_61 = (&*(t_59))(t_60);
t_62 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_63 = (&*(t_61))(t_62);
t_64 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_65 = (&*(t_63))(t_64);
t_66 = t_47.f_0.f_0;
t_67 = t_47.f_1.f_0;
t_68 = t_47.f_3.f_0;
t_69 = Tstd_Tuple4_ff2235b7 { f_0: t_27.clone(), f_1: t_66, f_2: t_67, f_3: t_68 };
r_70 = k_std_set_insert_d1341d3e_u(t_65, t_46, t_69);
} else {
r_70 = t_46;
}
t_46 = r_70;
t_48 = (t_48).wrapping_add(1u64);
}
r_71 = t_46;
}
t_26 = r_71;
t_28 = (t_28).wrapping_add(1u64);
}
return t_26;
}

pub fn k_strata_kernel_duties_conflicts_f8895411_u_l_16(mut a0: Tstrata_types_ScopedRole) -> Tstrata_types_PrincipalId {
return a0.f_0;
}

pub fn k_strata_kernel_duties_effective_cbf989f4(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_types_SeparationDef>> {
let mut t_0: Arc<Vec<Tstrata_kernel_duties_Separation>>;
let mut t_5: Arc<dyn Fn(Tstrata_kernel_duties_Separation) -> Tstrata_types_SeparationDef>;
let mut t_6: Arc<Vec<Tstrata_types_SeparationDef>>;
let mut t_7: u64;
let mut t_8: u64;
let mut r_11: Arc<Vec<Tstrata_types_SeparationDef>>;
t_0 = k_strata_kernel_duties_SEPARATIONS_54ab75b5(0u8);
t_5 = { (Arc::new(move |_a0: Tstrata_kernel_duties_Separation| -> Tstrata_types_SeparationDef { k_strata_kernel_duties_effective_cbf989f4_l_1(_a0) }) as Arc<dyn Fn(Tstrata_kernel_duties_Separation) -> Tstrata_types_SeparationDef>) };
t_6 = Arc::new(Vec::<Tstrata_types_SeparationDef>::new());
t_7 = 0u64;
t_8 = (t_0.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.duties.effective");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
{ let __v = (&*(t_5.clone()))(t_0[__nm_ix(t_7)].clone()); __nm_push("strata.kernel.duties.effective", &mut t_6, __v); }
t_7 = (t_7).wrapping_add(1u64);
}
{ let __nm_s = a0.f_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a89b1db4::C0 => {
r_11 = k_strata_kernel_duties_effective_cbf989f4_k676a28e6();
}
__nm_Tstd_Option_a89b1db4::C1(__f0) => {
let mut v_10: Tstd_Map_f76c967d;
v_10 = __f0;
r_11 = k_std_map_values_e9e333c4(v_10);
}
_ => {
__nm_trap();
}
}
}
return k_std_array_concat_77768f39_u(t_6, r_11);
}

fn k_strata_kernel_duties_effective_cbf989f4_k676a28e6__nm_init() -> Arc<Vec<Tstrata_types_SeparationDef>> {
return Arc::new(Vec::<Tstrata_types_SeparationDef>::new());
}

pub fn k_strata_kernel_duties_effective_cbf989f4_k676a28e6() -> Arc<Vec<Tstrata_types_SeparationDef>> { __nm_konst(13389867355270670784u64, "k_strata_kernel_duties_effective_cbf989f4_k676a28e6", k_strata_kernel_duties_effective_cbf989f4_k676a28e6__nm_init) }

pub fn k_strata_kernel_duties_effective_cbf989f4_l_1(mut a0: Tstrata_kernel_duties_Separation) -> Tstrata_types_SeparationDef {
let mut t_2: Tstrata_types_SeparationId;
let mut t_3: Tstrata_types_CapabilityName;
let mut t_4: Tstrata_types_CapabilityName;
t_2 = Tstrata_types_SeparationId { f_0: a0.f_0 };
t_3 = Tstrata_types_CapabilityName { f_0: a0.f_2 };
t_4 = Tstrata_types_CapabilityName { f_0: a0.f_4 };
return Tstrata_types_SeparationDef { f_0: t_2, f_1: t_3, f_2: a0.f_1, f_3: t_4, f_4: a0.f_3 };
}

pub fn k_strata_kernel_duties_made_by_87134150_u(mut a0: Tstd_Tuple2_aa4f8bcf, mut a1: Tstd_Tuple2_aa4f8bcf) -> Tstd_Option_ac72a09a {
let mut t_13: Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> u8>;
let mut t_14: Tstd_Set_dc075c48;
let mut t_15: Arc<Vec<Tstd_Tuple4_ff2235b7>>;
let mut t_16: Arc<Vec<Tstd_Tuple4_ff2235b7>>;
let mut t_17: Big;
let mut t_18: Big;
let mut t_19: u8;
let mut r_82: Tstd_Option_ac72a09a;
t_13 = { let __c0 = a0.f_0.clone(); let __c1 = a0.f_1.clone(); (Arc::new(move |_a0: Tstd_Tuple4_ff2235b7| -> u8 { k_strata_kernel_duties_made_by_87134150_u_l_0(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> u8>) };
t_14 = k_strata_kernel_duties_conflicts_f8895411_u(a1.f_0.clone(), a1.f_1.clone());
t_15 = k_std_set_elements_471df1d4(t_14);
t_16 = k_std_array_filter_66e6161d_u(t_13, t_15);
t_17 = __nm_bofu(((({t_16}.len() as u64)) as u128));
t_18 = Big::S(0i64);
t_19 = __nm_beq(t_17, t_18);
if (t_19) != 0 {
r_82 = k_strata_kernel_duties_made_by_87134150_u_kb1f183b7();
} else {
let mut t_33: Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> u8>;
let mut t_34: Tstd_Set_dc075c48;
let mut t_35: Arc<Vec<Tstd_Tuple4_ff2235b7>>;
let mut t_36: Arc<Vec<Tstd_Tuple4_ff2235b7>>;
let mut t_37: Big;
let mut t_38: Big;
let mut x_39: Tstd_Tuple4_ff2235b7;
let mut t_51: Arc<dyn Fn(Tstrata_types_SeparationDef) -> u8>;
let mut t_52: Arc<Vec<Tstrata_types_SeparationDef>>;
let mut t_53: Arc<Vec<Tstrata_types_SeparationDef>>;
let mut t_54: Big;
let mut t_55: Big;
let mut t_56: u8;
let mut r_81: Tstd_Option_ac72a09a;
t_33 = { let __c0 = a0.f_0; let __c1 = a0.f_1; (Arc::new(move |_a0: Tstd_Tuple4_ff2235b7| -> u8 { k_strata_kernel_duties_made_by_87134150_u_l_20(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> u8>) };
t_34 = k_strata_kernel_duties_conflicts_f8895411_u(a1.f_0, a1.f_1.clone());
t_35 = k_std_set_elements_471df1d4(t_34);
t_36 = k_std_array_filter_66e6161d_u(t_33, t_35);
t_37 = Big::S(0i64);
t_38 = __nm_bofu((((t_36.len() as u64)) as u128));
if (((__nm_blt(t_37.clone(), Big::S(0i64))) | (__nm_ble(t_38, t_37.clone())))) != 0 {
__nm_fail("strata.kernel.duties.made_by", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_39 = {t_36}[__nm_ix(((__nm_btos(t_37)) as u64))].clone();
t_51 = { let __c0 = x_39.f_1.clone(); let __c1 = x_39.f_2.clone(); let __c2 = x_39.f_3.clone(); (Arc::new(move |_a0: Tstrata_types_SeparationDef| -> u8 { k_strata_kernel_duties_made_by_87134150_u_l_40(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SeparationDef) -> u8>) };
t_52 = k_strata_kernel_duties_effective_cbf989f4(a1.f_1.clone());
t_53 = k_std_array_filter_917370f7_u(t_51, t_52);
t_54 = __nm_bofu(((({t_53}.len() as u64)) as u128));
t_55 = Big::S(0i64);
t_56 = __nm_beq(t_54, t_55);
if (t_56) != 0 {
r_81 = k_strata_kernel_duties_made_by_87134150_u_kb1f183b7();
} else {
let mut t_68: Arc<dyn Fn(Tstrata_types_SeparationDef) -> u8>;
let mut t_69: Arc<Vec<Tstrata_types_SeparationDef>>;
let mut t_70: Arc<Vec<Tstrata_types_SeparationDef>>;
let mut t_71: Big;
let mut t_72: Big;
let mut x_73: Tstrata_types_SeparationDef;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
t_68 = { let __c0 = x_39.f_1; let __c1 = x_39.f_2; let __c2 = x_39.f_3; (Arc::new(move |_a0: Tstrata_types_SeparationDef| -> u8 { k_strata_kernel_duties_made_by_87134150_u_l_57(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SeparationDef) -> u8>) };
t_69 = k_strata_kernel_duties_effective_cbf989f4(a1.f_1);
t_70 = k_std_array_filter_917370f7_u(t_68, t_69);
t_71 = Big::S(0i64);
t_72 = __nm_bofu((((t_70.len() as u64)) as u128));
if (((__nm_blt(t_71.clone(), Big::S(0i64))) | (__nm_ble(t_72, t_71.clone())))) != 0 {
__nm_fail("strata.kernel.duties.made_by", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_73 = {t_70}[__nm_ix(((__nm_btos(t_71)) as u64))].clone();
t_74 = x_39.f_0.f_0;
t_75 = k_strata_kernel_duties_made_by_87134150_u_k7d66dea8();
t_76 = k_strata_kernel_duties_made_by_87134150_u_k95dc92d1();
t_77 = __nm_cat(t_76, &*{x_73.f_4});
t_78 = __nm_cat(x_73.f_2, &*{t_77});
t_79 = __nm_cat(t_75, &*{t_78});
t_80 = __nm_cat(t_74, &*{t_79});
r_81 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_80)) };
}
r_82 = r_81;
}
return r_82;
}

fn k_strata_kernel_duties_made_by_87134150_u_k7d66dea8__nm_init() -> Arc<String> {
return Arc::new(String::from(" would hold the role that "));
}

pub fn k_strata_kernel_duties_made_by_87134150_u_k7d66dea8() -> Arc<String> { __nm_konst(3452651901909719893u64, "k_strata_kernel_duties_made_by_87134150_u_k7d66dea8", k_strata_kernel_duties_made_by_87134150_u_k7d66dea8__nm_init) }

fn k_strata_kernel_duties_made_by_87134150_u_k95dc92d1__nm_init() -> Arc<String> {
return Arc::new(String::from(" and the role that "));
}

pub fn k_strata_kernel_duties_made_by_87134150_u_k95dc92d1() -> Arc<String> { __nm_konst(16980700918185169568u64, "k_strata_kernel_duties_made_by_87134150_u_k95dc92d1", k_strata_kernel_duties_made_by_87134150_u_k95dc92d1__nm_init) }

fn k_strata_kernel_duties_made_by_87134150_u_kb1f183b7__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_duties_made_by_87134150_u_kb1f183b7() -> Tstd_Option_ac72a09a { __nm_konst(9888877558181495331u64, "k_strata_kernel_duties_made_by_87134150_u_kb1f183b7", k_strata_kernel_duties_made_by_87134150_u_kb1f183b7__nm_init) }

pub fn k_strata_kernel_duties_made_by_87134150_u_l_0(mut cp_9: Tstd_Map_b4c7e4e8, mut cp_10: Tstrata_types_TenantSchema, mut a0: Tstd_Tuple4_ff2235b7) -> u8 {
let mut t_1: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_2: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>>>;
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_4: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>>;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_6: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>;
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_8: Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>;
let mut t_11: Tstd_Set_dc075c48;
let mut t_12: u8;
t_1 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_2 = k_std_Tuple4_cmp_6ba4ded7(t_1);
t_3 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_4 = (&*(t_2))(t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = (&*(t_4))(t_5);
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_8 = (&*(t_6))(t_7);
t_11 = k_strata_kernel_duties_conflicts_f8895411_u(cp_9, cp_10);
t_12 = k_std_set_has_77722f10_u(t_8, t_11, a0);
return ((t_12) ^ (1u8));
}

pub fn k_strata_kernel_duties_made_by_87134150_u_l_20(mut cp_29: Tstd_Map_b4c7e4e8, mut cp_30: Tstrata_types_TenantSchema, mut a0: Tstd_Tuple4_ff2235b7) -> u8 {
let mut t_21: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_22: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>>>;
let mut t_23: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_24: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>>;
let mut t_25: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_26: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>;
let mut t_27: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_28: Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>;
let mut t_31: Tstd_Set_dc075c48;
let mut t_32: u8;
t_21 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_22 = k_std_Tuple4_cmp_6ba4ded7(t_21);
t_23 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_24 = (&*(t_22))(t_23);
t_25 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_26 = (&*(t_24))(t_25);
t_27 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_28 = (&*(t_26))(t_27);
t_31 = k_strata_kernel_duties_conflicts_f8895411_u(cp_29, cp_30);
t_32 = k_std_set_has_77722f10_u(t_28, t_31, a0);
return ((t_32) ^ (1u8));
}

pub fn k_strata_kernel_duties_made_by_87134150_u_l_40(mut cp_42: Arc<String>, mut cp_45: Arc<String>, mut cp_49: Arc<String>, mut a0: Tstrata_types_SeparationDef) -> u8 {
let mut t_41: Arc<String>;
let mut t_43: u8;
let mut t_44: Arc<String>;
let mut t_46: u8;
let mut t_47: u8;
let mut t_48: Arc<String>;
let mut t_50: u8;
t_41 = a0.f_0.f_0;
t_43 = k_std_eq_str_3d2bf7a2_u(t_41, cp_42);
t_44 = a0.f_1.f_0;
t_46 = k_std_eq_str_3d2bf7a2_u(t_44, cp_45);
t_47 = ((t_43) & (t_46));
t_48 = a0.f_3.f_0;
t_50 = k_std_eq_str_3d2bf7a2_u(t_48, cp_49);
return ((t_47) & (t_50));
}

pub fn k_strata_kernel_duties_made_by_87134150_u_l_57(mut cp_59: Arc<String>, mut cp_62: Arc<String>, mut cp_66: Arc<String>, mut a0: Tstrata_types_SeparationDef) -> u8 {
let mut t_58: Arc<String>;
let mut t_60: u8;
let mut t_61: Arc<String>;
let mut t_63: u8;
let mut t_64: u8;
let mut t_65: Arc<String>;
let mut t_67: u8;
t_58 = a0.f_0.f_0;
t_60 = k_std_eq_str_3d2bf7a2_u(t_58, cp_59);
t_61 = a0.f_1.f_0;
t_63 = k_std_eq_str_3d2bf7a2_u(t_61, cp_62);
t_64 = ((t_60) & (t_63));
t_65 = a0.f_3.f_0;
t_67 = k_std_eq_str_3d2bf7a2_u(t_65, cp_66);
return ((t_64) & (t_67));
}

pub fn k_strata_kernel_duties_roles_held_f95cc0d8_u(mut a0: Tstd_Map_b4c7e4e8, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_PrincipalId) -> Tstd_Set_a4e5261e {
let mut t_0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_1: Tstd_Set_a4e5261e;
let mut t_2: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_3: Arc<Vec<Tstrata_types_ScopedRole>>;
let mut t_5: Arc<dyn Fn(Tstrata_types_ScopedRole) -> Tstrata_types_RoleId>;
let mut t_6: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_7: u64;
let mut t_8: u64;
let mut t_10: Tstd_Set_a4e5261e;
t_0 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_rules_assigned_roles_a8e09eeb_u(a0, a1.clone(), a2.clone());
t_2 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_3 = k_strata_kernel_scoped_of_8d431571_u(a1, a2);
t_5 = { (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> Tstrata_types_RoleId { k_strata_kernel_duties_roles_held_f95cc0d8_u_l_4(_a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> Tstrata_types_RoleId>) };
t_6 = Arc::new(Vec::<Tstrata_types_RoleId>::new());
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.duties.roles_held");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
{ let __v = (&*(t_5.clone()))(t_3[__nm_ix(t_7)].clone()); __nm_push("strata.kernel.duties.roles_held", &mut t_6, __v); }
t_7 = (t_7).wrapping_add(1u64);
}
t_10 = k_std_set_of_array_d69bd383_u(t_2, t_6);
return k_std_set_union_8cc807ba_u(t_0, t_1, t_10);
}

pub fn k_strata_kernel_duties_roles_held_f95cc0d8_u_l_4(mut a0: Tstrata_types_ScopedRole) -> Tstrata_types_RoleId {
return a0.f_1;
}

pub fn k_strata_kernel_evolution_PinBook_behind_999bc9a3_u(mut a0: Tstrata_kernel_evolution_PinBook, mut a1: Tstrata_kernel_dependencies_DependentId) -> Tstd_Map_e50d5185 {
let mut t_0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_1: Tstd_Option_cc8b1a0a;
let mut r_18: Tstd_Map_e50d5185;
t_0 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_d32902ca_u(t_0, a0.f_1.clone(), a1);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cc8b1a0a::C0 => {
r_18 = k_std_map_empty_464ab4f9();
}
__nm_Tstd_Option_cc8b1a0a::C1(__f0) => {
let mut v_2: Tstd_Map_59c400e5;
let mut t_3: Arc<Vec<Tstd_Tuple2_8c5ecf16>>;
let mut t_4: Tstd_Map_e50d5185;
let mut t_5: Tstd_Map_e50d5185;
let mut t_7: u64;
let mut t_8: u64;
v_2 = __f0;
t_3 = k_std_map_entries_9d9193c6(v_2);
t_4 = k_std_map_empty_464ab4f9();
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.evolution.PinBook.behind");
let mut t_6: Tstd_Tuple2_8c5ecf16;
let mut x_10: u64;
let mut t_11: u8;
let mut r_17: Tstd_Map_e50d5185;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
x_10 = k_strata_kernel_evolution_PinBook_version_df4e9c58_u(a0.clone(), t_6.f_0.clone());
t_11 = (((t_6.f_1.clone()) < (x_10)) as u8);
if (t_11) != 0 {
let mut t_12: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_13: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>;
let mut t_14: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_15: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>;
let mut t_16: Tstd_Tuple2_e9b2764b;
t_12 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_13 = k_std_Tuple2_cmp_04ec56b6(t_12);
t_14 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_15 = (&*(t_13))(t_14);
t_16 = Tstd_Tuple2_e9b2764b { f_0: t_6.f_1, f_1: x_10 };
r_17 = k_std_map_insert_9d624f97_u(t_15, t_5, t_6.f_0, t_16);
} else {
r_17 = t_5;
}
t_5 = r_17;
t_7 = (t_7).wrapping_add(1u64);
}
r_18 = t_5;
}
_ => {
__nm_trap();
}
}
}
return r_18;
}

pub fn k_strata_kernel_evolution_PinBook_is_pinne_251ff849_u(mut a0: Tstrata_kernel_evolution_PinBook, mut a1: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
t_0 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
return k_std_map_has_0415908f_u(t_0, a0.f_1, a1);
}

pub fn k_strata_kernel_evolution_PinBook_version_df4e9c58_u(mut a0: Tstrata_kernel_evolution_PinBook, mut a1: Tstd_Tuple2_8f02d251) -> u64 {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_1: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>;
let mut t_2: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_3: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>;
let mut t_4: Big;
let mut t_5: u64;
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_Tuple2_cmp_04ec56b6(t_0);
t_2 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_3 = (&*(t_1))(t_2);
t_4 = Big::S(1i64);
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_4.clone())))) != 0 {
__nm_fail("strata.kernel.evolution.PinBook.version", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_5 = ((__nm_btos(t_4)) as u64);
return k_std_map_get_or_71a43b17_u(t_3, a0.f_0, a1, t_5);
}

pub fn k_strata_kernel_evolution_advance_82b40373_u(mut a0: Tstrata_kernel_evolution_PinBook, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>, mut a2: Arc<Vec<Tstrata_kernel_dependencies_Assessment>>) -> Tstrata_kernel_evolution_PinBook {
let mut x_0: Big;
let mut x_1: Big;
let mut t_2: u8;
let mut r_3: Big;
let mut x_4: Big;
let mut t_5: Big;
let mut t_6: Arc<Vec<Big>>;
let mut t_7: Tstrata_kernel_evolution_PinBook;
let mut t_9: u64;
let mut t_10: u64;
x_0 = __nm_bofu((((a1.len() as u64)) as u128));
x_1 = __nm_bofu((((a2.len() as u64)) as u128));
t_2 = __nm_blt(x_0.clone(), x_1.clone());
if (t_2) != 0 {
r_3 = x_0;
} else {
r_3 = x_1;
}
x_4 = r_3;
t_5 = Big::S(0i64);
t_6 = k_std_array_range_b5e8a0dd_u(t_5, x_4);
t_7 = a0;
t_9 = 0u64;
t_10 = (t_6.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.evolution.advance");
let mut t_8: Big;
let mut t_12: Big;
let mut x_13: Tstrata_types_SchemaChange;
let mut t_14: Big;
let mut x_15: Tstrata_kernel_dependencies_Assessment;
let mut r_16: u8;
let mut x_17: u8;
let mut r_137: Tstrata_kernel_evolution_PinBook;
let mut x_138: Tstrata_kernel_evolution_PinBook;
let mut t_139: Tstd_Set_af8caed9;
let mut t_140: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_141: Tstrata_kernel_evolution_PinBook;
let mut t_143: u64;
let mut t_144: u64;
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_6[__nm_ix(t_9)].clone();
t_12 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_8.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_8.clone())))) != 0 {
__nm_fail("strata.kernel.evolution.advance", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_13 = a1[__nm_ix(((__nm_btos(t_8.clone())) as u64))].clone();
t_14 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_8.clone(), Big::S(0i64))) | (__nm_ble(t_14, t_8.clone())))) != 0 {
__nm_fail("strata.kernel.evolution.advance", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_15 = a2[__nm_ix(((__nm_btos(t_8)) as u64))].clone();
{ let __nm_s = x_15.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_ChangeClass::C2 => {
r_16 = 1u8;
}
_ => {
r_16 = 0u8;
}
}
}
x_17 = r_16;
if (x_17) != 0 {
let mut t_18: Tstd_Set_bdc8c710;
let mut t_19: Arc<Vec<Tstd_Tuple2_8f02d251>>;
let mut t_20: Tstrata_kernel_evolution_PinBook;
let mut t_22: u64;
let mut t_23: u64;
t_18 = x_15.f_0.f_0.clone();
t_19 = k_std_set_elements_e635f88a(t_18);
t_20 = t_7;
t_22 = 0u64;
t_23 = (t_19.len() as u64);
'l_L_24: loop {
__nm_tick("strata.kernel.evolution.advance");
let mut t_21: Tstd_Tuple2_8f02d251;
let mut x_25: u64;
let mut r_127: Tstd_Map_f6f6da5f;
let mut x_128: Tstd_Map_f6f6da5f;
let mut t_129: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_130: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>;
let mut t_131: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_132: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>;
let mut t_133: Big;
let mut t_134: u64;
let mut t_135: u64;
let mut x_136: Tstd_Map_59c400e5;
if ((((t_22) >= (t_23)) as u8)) != 0 {
break 'l_L_24;
} else {
}
t_21 = t_19[__nm_ix(t_22)].clone();
x_25 = k_strata_kernel_evolution_PinBook_version_df4e9c58_u(t_20.clone(), t_21.clone());
{ let __nm_s = x_13.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
let mut v_108: Tstrata_types_Expr;
let mut v_109: Tstrata_types_Expr;
let mut v_110: Tstd_Option_b2614e51;
let mut t_111: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_112: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>;
let mut t_113: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_114: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>;
let mut t_115: Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>>;
let mut t_116: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>;
let mut t_117: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>;
let mut t_118: Tstd_Tuple2_8c5ecf16;
let mut t_119: Tstrata_kernel_evolution_Projection;
v_108 = __f3.clone();
v_109 = __f4.clone();
v_110 = __f5.clone();
t_111 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_112 = k_std_Tuple2_cmp_04ec56b6(t_111);
t_113 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_114 = (&*(t_112))(t_113);
t_115 = k_std_Tuple2_cmp_9a099497(t_114);
t_116 = { (Arc::new(move |_a0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { k_std_cmp_u64_e16f91d7(_a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) };
t_117 = (&*(t_115))(t_116);
t_118 = Tstd_Tuple2_8c5ecf16 { f_0: t_21.clone(), f_1: x_25 };
t_119 = Tstrata_kernel_evolution_Projection { f_0: v_108, f_1: v_109, f_2: v_110 };
r_127 = k_std_map_insert_6436cdb0_u(t_117, t_20.f_2, t_118, t_119);
}
_ => {
r_127 = t_20.f_2;
}
}
}
x_128 = r_127;
t_129 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_130 = k_std_Tuple2_cmp_04ec56b6(t_129);
t_131 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_132 = (&*(t_130))(t_131);
t_133 = Big::S(1i64);
if (((__nm_blt(t_133.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_133.clone())))) != 0 {
__nm_fail("strata.kernel.evolution.advance", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_134 = ((__nm_btos(t_133)) as u64);
t_135 = (x_25).wrapping_add(t_134);
x_136 = k_std_map_insert_34d28360_u(t_132, t_20.f_0, t_21, t_135);
t_20 = Tstrata_kernel_evolution_PinBook { f_0: x_136, f_1: t_20.f_1, f_2: x_128 };
t_22 = (t_22).wrapping_add(1u64);
}
r_137 = t_20;
} else {
r_137 = t_7;
}
x_138 = r_137;
t_139 = x_15.f_0.f_2;
t_140 = k_std_set_elements_1e0e2f82(t_139);
t_141 = x_138;
t_143 = 0u64;
t_144 = (t_140.len() as u64);
'l_L_145: loop {
__nm_tick("strata.kernel.evolution.advance");
let mut t_142: Tstrata_kernel_dependencies_DependentId;
let mut t_146: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_147: Tstd_Map_3fb0a56e;
if ((((t_143) >= (t_144)) as u8)) != 0 {
break 'l_L_145;
} else {
}
t_142 = t_140[__nm_ix(t_143)].clone();
t_146 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_147 = k_std_map_remove_0b98dd3d_u(t_146, t_141.f_1, t_142);
t_141 = Tstrata_kernel_evolution_PinBook { f_0: t_141.f_0, f_1: t_147, f_2: t_141.f_2 };
t_143 = (t_143).wrapping_add(1u64);
}
t_7 = t_141;
t_9 = (t_9).wrapping_add(1u64);
}
return t_7;
}

pub fn k_strata_kernel_evolution_check_left_inver_db68cab7_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_types_Expr, mut a2: Arc<Vec<Tstrata_types_Value>>, mut a3: Tstrata_types_Timestamp) -> Tstrata_types_Result_6525f067 {
let mut t_0: Tstrata_types_Result_6525f067;
let mut t_1: Tstrata_types_Result_6525f067;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_strata_kernel_evolution_check_left_inver_db68cab7_u_kfc82cd34();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a2.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.evolution.check_left_inverse");
let mut t_2: Tstrata_types_Value;
let mut r_49: Tstrata_types_Result_6525f067;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a2[__nm_ix(t_3)].clone();
{ let __nm_s = t_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut r_13: u8;
let mut r_47: Tstrata_types_Result_6525f067;
{ let __nm_s = t_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_13 = 1u8;
}
_ => {
r_13 = 0u8;
}
}
}
if (r_13) != 0 {
r_47 = k_strata_kernel_evolution_check_left_inver_db68cab7_u_kfc82cd34();
} else {
let mut t_14: Tstrata_types_Result_fb6d630f;
let mut r_46: Tstrata_types_Result_6525f067;
t_14 = k_strata_kernel_evolution_recode_6acddfe3_u(a0.clone(), t_2.clone(), a3.clone());
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
let mut v_15: Tstrata_types_Value;
let mut t_16: Tstrata_types_Result_fb6d630f;
let mut r_38: Tstrata_types_Result_6525f067;
v_15 = __f0;
t_16 = k_strata_kernel_evolution_recode_6acddfe3_u(a1.clone(), v_15.clone(), a3.clone());
{ let __nm_s = t_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
let mut v_17: Tstrata_types_Value;
let mut t_18: u8;
let mut r_30: Tstrata_types_Result_6525f067;
v_17 = __f0;
t_18 = k_strata_types_Value_eq_f48447d0_u(v_17.clone(), t_2.clone());
if (t_18) != 0 {
r_30 = k_strata_kernel_evolution_check_left_inver_db68cab7_u_kfc82cd34();
} else {
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
t_19 = k_strata_kernel_evolution_check_left_inver_db68cab7_u_k46312914();
t_20 = k_strata_kernel_debug_types_Value_e585e563(t_2);
t_21 = __nm_cat(t_19, &*{t_20});
t_22 = k_strata_kernel_evolution_check_left_inver_db68cab7_u_kdb0a1475();
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = k_strata_kernel_debug_types_Value_e585e563(v_15);
t_25 = __nm_cat(t_23, &*{t_24});
t_26 = k_strata_kernel_evolution_check_left_inver_db68cab7_u_kdee9e8ac();
t_27 = __nm_cat(t_25, &*{t_26});
t_28 = k_strata_kernel_debug_types_Value_e585e563(v_17);
t_29 = __nm_cat(t_27, &*{t_28});
r_30 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_29)) };
}
r_38 = r_30;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
let mut v_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
v_31 = __f0;
t_32 = k_strata_kernel_evolution_check_left_inver_db68cab7_u_k6912c9ec();
t_33 = k_strata_kernel_debug_types_Value_e585e563(v_15);
t_34 = __nm_cat(t_32, &*{t_33});
t_35 = k_strata_kernel_evolution_check_left_inver_db68cab7_u_k29b721a6();
t_36 = __nm_cat(t_34, &*{t_35});
t_37 = __nm_cat(t_36, &*{v_31});
r_38 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_37)) };
}
_ => {
__nm_trap();
}
}
}
r_46 = r_38;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
let mut v_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
v_39 = __f0;
t_40 = k_strata_kernel_evolution_check_left_inver_db68cab7_u_k34a3a1c3();
t_41 = k_strata_kernel_debug_types_Value_e585e563(t_2);
t_42 = __nm_cat(t_40, &*{t_41});
t_43 = k_strata_kernel_evolution_check_left_inver_db68cab7_u_k29b721a6();
t_44 = __nm_cat(t_42, &*{t_43});
t_45 = __nm_cat(t_44, &*{v_39});
r_46 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_45)) };
}
_ => {
__nm_trap();
}
}
}
r_47 = r_46;
}
r_49 = r_47;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
r_49 = t_1;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_49;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_kernel_evolution_check_left_inver_db68cab7_u_k29b721a6__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_evolution_check_left_inver_db68cab7_u_k29b721a6() -> Arc<String> { __nm_konst(6399308873312382610u64, "k_strata_kernel_evolution_check_left_inver_db68cab7_u_k29b721a6", k_strata_kernel_evolution_check_left_inver_db68cab7_u_k29b721a6__nm_init) }

fn k_strata_kernel_evolution_check_left_inver_db68cab7_u_k34a3a1c3__nm_init() -> Arc<String> {
return Arc::new(String::from("encode of "));
}

pub fn k_strata_kernel_evolution_check_left_inver_db68cab7_u_k34a3a1c3() -> Arc<String> { __nm_konst(4860128697808498925u64, "k_strata_kernel_evolution_check_left_inver_db68cab7_u_k34a3a1c3", k_strata_kernel_evolution_check_left_inver_db68cab7_u_k34a3a1c3__nm_init) }

fn k_strata_kernel_evolution_check_left_inver_db68cab7_u_k46312914__nm_init() -> Arc<String> {
return Arc::new(String::from("decode does not undo encode: "));
}

pub fn k_strata_kernel_evolution_check_left_inver_db68cab7_u_k46312914() -> Arc<String> { __nm_konst(2404345239877126492u64, "k_strata_kernel_evolution_check_left_inver_db68cab7_u_k46312914", k_strata_kernel_evolution_check_left_inver_db68cab7_u_k46312914__nm_init) }

fn k_strata_kernel_evolution_check_left_inver_db68cab7_u_k6912c9ec__nm_init() -> Arc<String> {
return Arc::new(String::from("decode of "));
}

pub fn k_strata_kernel_evolution_check_left_inver_db68cab7_u_k6912c9ec() -> Arc<String> { __nm_konst(9657741678172400072u64, "k_strata_kernel_evolution_check_left_inver_db68cab7_u_k6912c9ec", k_strata_kernel_evolution_check_left_inver_db68cab7_u_k6912c9ec__nm_init) }

fn k_strata_kernel_evolution_check_left_inver_db68cab7_u_kdb0a1475__nm_init() -> Arc<String> {
return Arc::new(String::from(" encodes to "));
}

pub fn k_strata_kernel_evolution_check_left_inver_db68cab7_u_kdb0a1475() -> Arc<String> { __nm_konst(3846120105145082425u64, "k_strata_kernel_evolution_check_left_inver_db68cab7_u_kdb0a1475", k_strata_kernel_evolution_check_left_inver_db68cab7_u_kdb0a1475__nm_init) }

fn k_strata_kernel_evolution_check_left_inver_db68cab7_u_kdee9e8ac__nm_init() -> Arc<String> {
return Arc::new(String::from(" and decodes to "));
}

pub fn k_strata_kernel_evolution_check_left_inver_db68cab7_u_kdee9e8ac() -> Arc<String> { __nm_konst(18426783308443786155u64, "k_strata_kernel_evolution_check_left_inver_db68cab7_u_kdee9e8ac", k_strata_kernel_evolution_check_left_inver_db68cab7_u_kdee9e8ac__nm_init) }

fn k_strata_kernel_evolution_check_left_inver_db68cab7_u_kfc82cd34__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_kernel_evolution_check_left_inver_db68cab7_u_kfc82cd34() -> Tstrata_types_Result_6525f067 { __nm_konst(12232896228598676971u64, "k_strata_kernel_evolution_check_left_inver_db68cab7_u_kfc82cd34", k_strata_kernel_evolution_check_left_inver_db68cab7_u_kfc82cd34__nm_init) }

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u(mut a0: Tstrata_types_SchemaChange, mut a1: Tstrata_kernel_dependencies_Assessment, mut a2: Tstrata_kernel_evolution_PinBook, mut a3: Tstrata_types_Timestamp) -> Tstrata_kernel_evolution_Verdict {
let mut t_3: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>;
let mut t_4: Arc<Vec<Tstd_Tuple2_866c813d>>;
let mut t_6: Arc<dyn Fn(Tstd_Tuple2_866c813d) -> Tstrata_kernel_dependencies_DependentId>;
let mut t_7: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_8: u64;
let mut t_9: u64;
let mut x_11: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_38: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>;
let mut t_39: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut x_40: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_41: Big;
let mut t_42: Big;
let mut t_43: u8;
let mut r_254: Tstrata_kernel_evolution_Verdict;
t_3 = { let __c0 = a1.f_4.clone(); (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> u8 { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>) };
t_4 = k_strata_kernel_evolution_expired_pins_eeec7bb4_u(a2.clone(), a3.clone());
t_6 = { (Arc::new(move |_a0: Tstd_Tuple2_866c813d| -> Tstrata_kernel_dependencies_DependentId { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_5(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_866c813d) -> Tstrata_kernel_dependencies_DependentId>) };
t_7 = Arc::new(Vec::<Tstrata_kernel_dependencies_DependentId>::new());
t_8 = 0u64;
t_9 = (t_4.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.evolution.decide_breaking");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
{ let __v = (&*(t_6.clone()))(t_4[__nm_ix(t_8)].clone()); __nm_push("strata.kernel.evolution.decide_breaking", &mut t_7, __v); }
t_8 = (t_8).wrapping_add(1u64);
}
x_11 = k_std_array_filter_c2822460_u(t_3, t_7);
t_38 = { let __c0 = a2.f_1.clone(); let __c1 = a2.clone(); let __c2 = a1.f_0.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> u8 { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_12(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>) };
t_39 = k_std_set_elements_1e0e2f82(a1.f_4.clone());
x_40 = k_std_array_filter_c2822460_u(t_38, t_39);
t_41 = Big::S(0i64);
t_42 = __nm_bofu(((({x_11}.len() as u64)) as u128));
t_43 = __nm_blt(t_41, t_42);
if (t_43) != 0 {
r_254 = k_strata_kernel_evolution_decide_breaking_605bc9a0_u_o0(a1, a2, a3);
} else {
r_254 = k_strata_kernel_evolution_decide_breaking_605bc9a0_u_o1(x_40, a2, a1, a0);
}
return r_254;
}

fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k0a9ac4a7__nm_init() -> Arc<String> {
return Arc::new(String::from(" end (MIG-599)"));
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k0a9ac4a7() -> Arc<String> { __nm_konst(3694283861874617426u64, "k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k0a9ac4a7", k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k0a9ac4a7__nm_init) }

fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k3b069187__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k3b069187() -> Arc<String> { __nm_konst(2627041924279299484u64, "k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k3b069187", k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k3b069187__nm_init) }

fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k3b9ca1e2__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k3b9ca1e2() -> Tstd_Option_ac72a09a { __nm_konst(6418188059805242515u64, "k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k3b9ca1e2", k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k3b9ca1e2__nm_init) }

fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k61fa477d__nm_init() -> Arc<String> {
return Arc::new(String::from(" has no left inverse (MIG-557), so it is not projected and waits until the pins of "));
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k61fa477d() -> Arc<String> { __nm_konst(7690788878259718089u64, "k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k61fa477d", k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k61fa477d__nm_init) }

fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k65a9464c__nm_init() -> Tstrata_kernel_evolution_Verdict {
return Tstrata_kernel_evolution_Verdict { v: Arc::new(__nm_Tstrata_kernel_evolution_Verdict::C0) };
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k65a9464c() -> Tstrata_kernel_evolution_Verdict { __nm_konst(16478827661874050u64, "k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k65a9464c", k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k65a9464c__nm_init) }

fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k7e3ce4a9__nm_init() -> Arc<String> {
return Arc::new(String::from(" is a breaking change that reaches "));
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k7e3ce4a9() -> Arc<String> { __nm_konst(16909060769152471797u64, "k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k7e3ce4a9", k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k7e3ce4a9__nm_init) }

fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k9c821003__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k9c821003() -> Arc<String> { __nm_konst(5990067188217615217u64, "k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k9c821003", k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k9c821003__nm_init) }

fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_kc71dd802__nm_init() -> Arc<String> {
return Arc::new(String::from(": the pin of "));
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_kc71dd802() -> Arc<String> { __nm_konst(2003798272838324078u64, "k_strata_kernel_evolution_decide_breaking_605bc9a0_u_kc71dd802", k_strata_kernel_evolution_decide_breaking_605bc9a0_u_kc71dd802__nm_init) }

fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_kcd56da12__nm_init() -> Arc<String> {
return Arc::new(String::from(" is held past its deprecation window (MIG-598)"));
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_kcd56da12() -> Arc<String> { __nm_konst(5711079593934475055u64, "k_strata_kernel_evolution_decide_breaking_605bc9a0_u_kcd56da12", k_strata_kernel_evolution_decide_breaking_605bc9a0_u_kcd56da12__nm_init) }

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_0(mut cp_2: Tstd_Set_af8caed9, mut a0: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_1: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
t_1 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
return k_std_set_has_e18df56a_u(t_1, cp_2, a0);
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_113(mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<String> {
return k_strata_kernel_dependencies_DependentId_d_e324a192(a0);
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_12(mut cp_14: Tstd_Map_3fb0a56e, mut cp_33: Tstrata_kernel_evolution_PinBook, mut cp_35: Tstd_Set_bdc8c710, mut a0: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_13: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_15: Tstd_Option_cc8b1a0a;
let mut r_37: u8;
t_13 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_15 = k_std_map_get_d32902ca_u(t_13, cp_14, a0);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cc8b1a0a::C0 => {
r_37 = 1u8;
}
__nm_Tstd_Option_cc8b1a0a::C1(__f0) => {
let mut v_16: Tstd_Map_59c400e5;
let mut t_34: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>;
let mut t_36: Arc<Vec<Tstd_Tuple2_8f02d251>>;
v_16 = __f0;
t_34 = { let __c0 = v_16; let __c1 = cp_33; (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> u8 { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_17(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>) };
t_36 = k_std_set_elements_e635f88a(cp_35);
r_37 = k_std_array_any_d95f9cce_u(t_34, t_36);
}
_ => {
__nm_trap();
}
}
}
return r_37;
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_17(mut cp_22: Tstd_Map_59c400e5, mut cp_29: Tstrata_kernel_evolution_PinBook, mut a0: Tstd_Tuple2_8f02d251) -> u8 {
let mut t_18: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_19: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>;
let mut t_20: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_21: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>;
let mut t_23: u8;
let mut t_24: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_25: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>;
let mut t_26: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_27: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>;
let mut t_28: u64;
let mut t_30: u64;
let mut t_31: u8;
let mut t_32: u8;
t_18 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_19 = k_std_Tuple2_cmp_04ec56b6(t_18);
t_20 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_21 = (&*(t_19))(t_20);
t_23 = k_std_map_has_e7f2ba0f_u(t_21, cp_22.clone(), a0.clone());
t_24 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_25 = k_std_Tuple2_cmp_04ec56b6(t_24);
t_26 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_27 = (&*(t_25))(t_26);
t_28 = k_std_map_get_or_71a43b17_u(t_27, cp_22, a0.clone(), 0u64);
t_30 = k_strata_kernel_evolution_PinBook_version_df4e9c58_u(cp_29, a0);
t_31 = (((t_28) == (t_30)) as u8);
t_32 = ((t_31) ^ (1u8));
return ((t_23) & (t_32));
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_229(mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<String> {
return k_strata_kernel_dependencies_DependentId_d_e324a192(a0);
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_45(mut cp_47: Tstd_Set_af8caed9, mut a0: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_46: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
t_46 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
return k_std_set_has_e18df56a_u(t_46, cp_47, a0);
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_5(mut a0: Tstd_Tuple2_866c813d) -> Tstrata_kernel_dependencies_DependentId {
return a0.f_0;
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_50(mut a0: Tstd_Tuple2_866c813d) -> Tstrata_kernel_dependencies_DependentId {
return a0.f_0;
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_57(mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<String> {
return k_strata_kernel_dependencies_DependentId_d_e324a192(a0);
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_84(mut cp_86: Tstd_Map_3fb0a56e, mut cp_105: Tstrata_kernel_evolution_PinBook, mut cp_107: Tstd_Set_bdc8c710, mut a0: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_85: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_87: Tstd_Option_cc8b1a0a;
let mut r_109: u8;
t_85 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_87 = k_std_map_get_d32902ca_u(t_85, cp_86, a0);
{ let __nm_s = t_87;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cc8b1a0a::C0 => {
r_109 = 1u8;
}
__nm_Tstd_Option_cc8b1a0a::C1(__f0) => {
let mut v_88: Tstd_Map_59c400e5;
let mut t_106: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>;
let mut t_108: Arc<Vec<Tstd_Tuple2_8f02d251>>;
v_88 = __f0;
t_106 = { let __c0 = v_88; let __c1 = cp_105; (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> u8 { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_89(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>) };
t_108 = k_std_set_elements_e635f88a(cp_107);
r_109 = k_std_array_any_d95f9cce_u(t_106, t_108);
}
_ => {
__nm_trap();
}
}
}
return r_109;
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_89(mut cp_94: Tstd_Map_59c400e5, mut cp_101: Tstrata_kernel_evolution_PinBook, mut a0: Tstd_Tuple2_8f02d251) -> u8 {
let mut t_90: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_91: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>;
let mut t_92: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_93: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>;
let mut t_95: u8;
let mut t_96: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_97: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>;
let mut t_98: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_99: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>;
let mut t_100: u64;
let mut t_102: u64;
let mut t_103: u8;
let mut t_104: u8;
t_90 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_91 = k_std_Tuple2_cmp_04ec56b6(t_90);
t_92 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_93 = (&*(t_91))(t_92);
t_95 = k_std_map_has_e7f2ba0f_u(t_93, cp_94.clone(), a0.clone());
t_96 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_97 = k_std_Tuple2_cmp_04ec56b6(t_96);
t_98 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_99 = (&*(t_97))(t_98);
t_100 = k_std_map_get_or_71a43b17_u(t_99, cp_94, a0.clone(), 0u64);
t_102 = k_strata_kernel_evolution_PinBook_version_df4e9c58_u(cp_101, a0);
t_103 = (((t_100) == (t_102)) as u8);
t_104 = ((t_103) ^ (1u8));
return ((t_95) & (t_104));
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_o0(mut a1: Tstrata_kernel_dependencies_Assessment, mut a2: Tstrata_kernel_evolution_PinBook, mut a3: Tstrata_types_Timestamp) -> Tstrata_kernel_evolution_Verdict {
let mut t_44: Arc<String>;
let mut t_48: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>;
let mut t_49: Arc<Vec<Tstd_Tuple2_866c813d>>;
let mut t_51: Arc<dyn Fn(Tstd_Tuple2_866c813d) -> Tstrata_kernel_dependencies_DependentId>;
let mut t_52: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_53: u64;
let mut t_54: u64;
let mut t_56: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_58: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>>;
let mut t_59: Arc<Vec<Arc<String>>>;
let mut t_60: u64;
let mut t_61: u64;
let mut t_63: Tstd_Option_ac72a09a;
let mut t_64: Tstd_Option_ac72a09a;
let mut t_66: u64;
let mut t_67: u64;
let mut r_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Arc<String>;
let mut r_254: Tstrata_kernel_evolution_Verdict;
t_44 = k_strata_kernel_evolution_decide_breaking_605bc9a0_u_kc71dd802();
t_48 = { let __c0 = a1.f_4; (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> u8 { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_45(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>) };
t_49 = k_strata_kernel_evolution_expired_pins_eeec7bb4_u(a2, a3);
t_51 = { (Arc::new(move |_a0: Tstd_Tuple2_866c813d| -> Tstrata_kernel_dependencies_DependentId { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_50(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_866c813d) -> Tstrata_kernel_dependencies_DependentId>) };
t_52 = Arc::new(Vec::<Tstrata_kernel_dependencies_DependentId>::new());
t_53 = 0u64;
t_54 = (t_49.len() as u64);
'l_L_55: loop {
__nm_tick("strata.kernel.evolution.decide_breaking");
if ((((t_53) >= (t_54)) as u8)) != 0 {
break 'l_L_55;
} else {
}
{ let __v = (&*(t_51.clone()))(t_49[__nm_ix(t_53)].clone()); __nm_push("strata.kernel.evolution.decide_breaking", &mut t_52, __v); }
t_53 = (t_53).wrapping_add(1u64);
}
t_56 = k_std_array_filter_c2822460_u(t_48, t_52);
t_58 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<String> { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_57(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>>) };
t_59 = Arc::new(Vec::<Arc<String>>::new());
t_60 = 0u64;
t_61 = (t_56.len() as u64);
'l_L_62: loop {
__nm_tick("strata.kernel.evolution.decide_breaking");
if ((((t_60) >= (t_61)) as u8)) != 0 {
break 'l_L_62;
} else {
}
{ let __v = (&*(t_58.clone()))(t_56[__nm_ix(t_60)].clone()); __nm_push("strata.kernel.evolution.decide_breaking", &mut t_59, __v); }
t_60 = (t_60).wrapping_add(1u64);
}
t_63 = k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k3b9ca1e2();
t_64 = t_63;
t_66 = 0u64;
t_67 = (t_59.len() as u64);
'l_L_68: loop {
__nm_tick("strata.kernel.evolution.decide_breaking");
let mut t_65: Arc<String>;
let mut r_73: Tstd_Option_ac72a09a;
if ((((t_66) >= (t_67)) as u8)) != 0 {
break 'l_L_68;
} else {
}
t_65 = t_59[__nm_ix(t_66)].clone();
{ let __nm_s = t_64;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_73 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_65)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
v_69 = __f0;
t_70 = k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k9c821003();
t_71 = __nm_cat(t_70, &*{t_65});
t_72 = __nm_cat(v_69, &*{t_71});
r_73 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_72)) };
}
_ => {
__nm_trap();
}
}
}
t_64 = r_73;
t_66 = (t_66).wrapping_add(1u64);
}
{ let __nm_s = t_64;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_75 = k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k3b069187();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_74: Arc<String>;
v_74 = __f0;
r_75 = v_74;
}
_ => {
__nm_trap();
}
}
}
t_76 = k_strata_kernel_evolution_decide_breaking_605bc9a0_u_kcd56da12();
t_77 = __nm_cat(r_75, &*{t_76});
t_78 = __nm_cat(t_44, &*{t_77});
t_79 = __nm_cat(a1.f_2, &*{t_78});
r_254 = Tstrata_kernel_evolution_Verdict { v: Arc::new(__nm_Tstrata_kernel_evolution_Verdict::C1(t_79)) };
return r_254;
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_o1(mut x_40: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>, mut a2: Tstrata_kernel_evolution_PinBook, mut a1: Tstrata_kernel_dependencies_Assessment, mut a0: Tstrata_types_SchemaChange) -> Tstrata_kernel_evolution_Verdict {
let mut t_80: Big;
let mut t_81: Big;
let mut t_82: u8;
let mut r_253: Tstrata_kernel_evolution_Verdict;
let mut r_254: Tstrata_kernel_evolution_Verdict;
t_80 = Big::S(0i64);
t_81 = __nm_bofu(((({x_40}.len() as u64)) as u128));
t_82 = __nm_blt(t_80, t_81);
if (t_82) != 0 {
let mut t_83: Arc<String>;
let mut t_110: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>;
let mut t_111: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_112: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_114: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>>;
let mut t_115: Arc<Vec<Arc<String>>>;
let mut t_116: u64;
let mut t_117: u64;
let mut t_119: Tstd_Option_ac72a09a;
let mut t_120: Tstd_Option_ac72a09a;
let mut t_122: u64;
let mut t_123: u64;
let mut r_131: Arc<String>;
let mut t_132: Arc<String>;
let mut t_133: Arc<String>;
t_83 = k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k7e3ce4a9();
t_110 = { let __c0 = a2.f_1.clone(); let __c1 = a2.clone(); let __c2 = a1.f_0.f_0; (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> u8 { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_84(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>) };
t_111 = k_std_set_elements_1e0e2f82(a1.f_4);
t_112 = k_std_array_filter_c2822460_u(t_110, t_111);
t_114 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<String> { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_113(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>>) };
t_115 = Arc::new(Vec::<Arc<String>>::new());
t_116 = 0u64;
t_117 = (t_112.len() as u64);
'l_L_118: loop {
__nm_tick("strata.kernel.evolution.decide_breaking");
if ((((t_116) >= (t_117)) as u8)) != 0 {
break 'l_L_118;
} else {
}
{ let __v = (&*(t_114.clone()))(t_112[__nm_ix(t_116)].clone()); __nm_push("strata.kernel.evolution.decide_breaking", &mut t_115, __v); }
t_116 = (t_116).wrapping_add(1u64);
}
t_119 = k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k3b9ca1e2();
t_120 = t_119;
t_122 = 0u64;
t_123 = (t_115.len() as u64);
'l_L_124: loop {
__nm_tick("strata.kernel.evolution.decide_breaking");
let mut t_121: Arc<String>;
let mut r_129: Tstd_Option_ac72a09a;
if ((((t_122) >= (t_123)) as u8)) != 0 {
break 'l_L_124;
} else {
}
t_121 = t_115[__nm_ix(t_122)].clone();
{ let __nm_s = t_120;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_129 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_121)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_125: Arc<String>;
let mut t_126: Arc<String>;
let mut t_127: Arc<String>;
let mut t_128: Arc<String>;
v_125 = __f0;
t_126 = k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k9c821003();
t_127 = __nm_cat(t_126, &*{t_121});
t_128 = __nm_cat(v_125, &*{t_127});
r_129 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_128)) };
}
_ => {
__nm_trap();
}
}
}
t_120 = r_129;
t_122 = (t_122).wrapping_add(1u64);
}
{ let __nm_s = t_120;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_131 = k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k3b069187();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_130: Arc<String>;
v_130 = __f0;
r_131 = v_130;
}
_ => {
__nm_trap();
}
}
}
t_132 = __nm_cat(t_83, &*{r_131});
t_133 = __nm_cat(a1.f_2, &*{t_132});
r_253 = Tstrata_kernel_evolution_Verdict { v: Arc::new(__nm_Tstrata_kernel_evolution_Verdict::C1(t_133)) };
} else {
let mut r_226: u8;
let mut r_252: Tstrata_kernel_evolution_Verdict;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
r_226 = 1u8;
}
_ => {
r_226 = 0u8;
}
}
}
if (r_226) != 0 {
r_252 = k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k65a9464c();
} else {
let mut t_227: Arc<String>;
let mut t_228: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_230: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>>;
let mut t_231: Arc<Vec<Arc<String>>>;
let mut t_232: u64;
let mut t_233: u64;
let mut t_235: Tstd_Option_ac72a09a;
let mut t_236: Tstd_Option_ac72a09a;
let mut t_238: u64;
let mut t_239: u64;
let mut r_247: Arc<String>;
let mut t_248: Arc<String>;
let mut t_249: Arc<String>;
let mut t_250: Arc<String>;
let mut t_251: Arc<String>;
t_227 = k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k61fa477d();
t_228 = k_std_set_elements_1e0e2f82(a1.f_4);
t_230 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<String> { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_229(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>>) };
t_231 = Arc::new(Vec::<Arc<String>>::new());
t_232 = 0u64;
t_233 = (t_228.len() as u64);
'l_L_234: loop {
__nm_tick("strata.kernel.evolution.decide_breaking");
if ((((t_232) >= (t_233)) as u8)) != 0 {
break 'l_L_234;
} else {
}
{ let __v = (&*(t_230.clone()))(t_228[__nm_ix(t_232)].clone()); __nm_push("strata.kernel.evolution.decide_breaking", &mut t_231, __v); }
t_232 = (t_232).wrapping_add(1u64);
}
t_235 = k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k3b9ca1e2();
t_236 = t_235;
t_238 = 0u64;
t_239 = (t_231.len() as u64);
'l_L_240: loop {
__nm_tick("strata.kernel.evolution.decide_breaking");
let mut t_237: Arc<String>;
let mut r_245: Tstd_Option_ac72a09a;
if ((((t_238) >= (t_239)) as u8)) != 0 {
break 'l_L_240;
} else {
}
t_237 = t_231[__nm_ix(t_238)].clone();
{ let __nm_s = t_236;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_245 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_237)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_241: Arc<String>;
let mut t_242: Arc<String>;
let mut t_243: Arc<String>;
let mut t_244: Arc<String>;
v_241 = __f0;
t_242 = k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k9c821003();
t_243 = __nm_cat(t_242, &*{t_237});
t_244 = __nm_cat(v_241, &*{t_243});
r_245 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_244)) };
}
_ => {
__nm_trap();
}
}
}
t_236 = r_245;
t_238 = (t_238).wrapping_add(1u64);
}
{ let __nm_s = t_236;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_247 = k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k3b069187();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_246: Arc<String>;
v_246 = __f0;
r_247 = v_246;
}
_ => {
__nm_trap();
}
}
}
t_248 = k_strata_kernel_evolution_decide_breaking_605bc9a0_u_k0a9ac4a7();
t_249 = __nm_cat(r_247, &*{t_248});
t_250 = __nm_cat(t_227, &*{t_249});
t_251 = __nm_cat(a1.f_2, &*{t_250});
r_252 = Tstrata_kernel_evolution_Verdict { v: Arc::new(__nm_Tstrata_kernel_evolution_Verdict::C1(t_251)) };
}
r_253 = r_252;
}
r_254 = r_253;
return r_254;
}

pub fn k_strata_kernel_evolution_expired_pins_eeec7bb4_u(mut a0: Tstrata_kernel_evolution_PinBook, mut a1: Tstrata_types_Timestamp) -> Arc<Vec<Tstd_Tuple2_866c813d>> {
let mut t_0: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_1: Arc<Vec<Tstd_Tuple2_866c813d>>;
let mut t_2: Arc<Vec<Tstd_Tuple2_866c813d>>;
let mut t_4: u64;
let mut t_5: u64;
t_0 = k_std_map_keys_6a130b9c(a0.f_1.clone());
t_1 = k_strata_kernel_evolution_expired_pins_eeec7bb4_u_k57644820();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.evolution.expired_pins");
let mut t_3: Tstrata_kernel_dependencies_DependentId;
let mut t_7: Tstd_Map_e50d5185;
let mut t_8: Arc<Vec<Tstd_Tuple2_d518395d>>;
let mut t_9: Arc<Vec<Tstd_Tuple2_866c813d>>;
let mut t_11: u64;
let mut t_12: u64;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = k_strata_kernel_evolution_PinBook_behind_999bc9a3_u(a0.clone(), t_3.clone());
t_8 = k_std_map_entries_ef1a3783(t_7);
t_9 = t_2;
t_11 = 0u64;
t_12 = (t_8.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.evolution.expired_pins");
let mut t_10: Tstd_Tuple2_d518395d;
let mut t_32: Arc<dyn Fn(Big) -> u8>;
let mut t_33: u64;
let mut t_34: Big;
let mut t_35: u64;
let mut t_36: Big;
let mut t_37: Arc<Vec<Big>>;
let mut t_38: u8;
let mut r_40: Arc<Vec<Tstd_Tuple2_866c813d>>;
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = t_8[__nm_ix(t_11)].clone();
t_32 = { let __c0 = a0.f_2.clone(); let __c1 = t_10.f_0.clone(); let __c2 = a1.f_0.clone(); (Arc::new(move |_a0: Big| -> u8 { k_strata_kernel_evolution_expired_pins_eeec7bb4_u_l_14(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Big) -> u8>) };
t_33 = t_10.f_1.f_0.clone();
t_34 = __nm_bofu(((t_33) as u128));
t_35 = t_10.f_1.f_1;
t_36 = __nm_bofu(((t_35) as u128));
t_37 = k_std_array_range_b5e8a0dd_u(t_34, t_36);
t_38 = k_std_array_any_c5927897_u(t_32, t_37);
if (t_38) != 0 {
let mut t_39: Tstd_Tuple2_866c813d;
t_39 = Tstd_Tuple2_866c813d { f_0: t_3.clone(), f_1: t_10.f_0 };
r_40 = { let mut __t = t_9; let __v = t_39; __nm_push("strata.kernel.evolution.expired_pins", &mut __t, __v); __t };
} else {
r_40 = t_9;
}
t_9 = r_40;
t_11 = (t_11).wrapping_add(1u64);
}
t_2 = t_9;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

fn k_strata_kernel_evolution_expired_pins_eeec7bb4_u_k57644820__nm_init() -> Arc<Vec<Tstd_Tuple2_866c813d>> {
return Arc::new(Vec::<Tstd_Tuple2_866c813d>::new());
}

pub fn k_strata_kernel_evolution_expired_pins_eeec7bb4_u_k57644820() -> Arc<Vec<Tstd_Tuple2_866c813d>> { __nm_konst(11919637822055740324u64, "k_strata_kernel_evolution_expired_pins_eeec7bb4_u_k57644820", k_strata_kernel_evolution_expired_pins_eeec7bb4_u_k57644820__nm_init) }

pub fn k_strata_kernel_evolution_expired_pins_eeec7bb4_u_l_14(mut cp_22: Tstd_Map_f6f6da5f, mut cp_23: Tstd_Tuple2_8f02d251, mut cp_29: i64, mut a0: Big) -> u8 {
let mut t_15: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_16: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>;
let mut t_17: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_18: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>;
let mut t_19: Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>>;
let mut t_20: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>;
let mut t_21: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>;
let mut t_24: u64;
let mut t_25: Tstd_Tuple2_8c5ecf16;
let mut t_26: Tstd_Option_598fb299;
let mut r_31: u8;
t_15 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_16 = k_std_Tuple2_cmp_04ec56b6(t_15);
t_17 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_18 = (&*(t_16))(t_17);
t_19 = k_std_Tuple2_cmp_9a099497(t_18);
t_20 = { (Arc::new(move |_a0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { k_std_cmp_u64_e16f91d7(_a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) };
t_21 = (&*(t_19))(t_20);
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), a0.clone())))) != 0 {
__nm_fail("strata.kernel.evolution.expired_pins", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_24 = ((__nm_btos(a0)) as u64);
t_25 = Tstd_Tuple2_8c5ecf16 { f_0: cp_23, f_1: t_24 };
t_26 = k_std_map_get_c5c3c554_u(t_21, cp_22, t_25);
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_598fb299::C0 => {
r_31 = 0u8;
}
__nm_Tstd_Option_598fb299::C1(__f0) => {
let mut v_27: Tstrata_kernel_evolution_Projection;
let mut r_30: u8;
v_27 = __f0;
{ let __nm_s = v_27.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b2614e51::C0 => {
r_30 = 0u8;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
let mut v_28: Tstrata_types_Timestamp;
v_28 = __f0;
r_30 = (((v_28.f_0) <= (cp_29)) as u8);
}
_ => {
__nm_trap();
}
}
}
r_31 = r_30;
}
_ => {
__nm_trap();
}
}
}
return r_31;
}

pub fn k_strata_kernel_evolution_recode_6acddfe3_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_types_Value, mut a2: Tstrata_types_Timestamp) -> Tstrata_types_Result_fb6d630f {
let mut t_0: Arc<String>;
let mut t_1: Tstrata_types_Result_b389dc1d;
let mut r_30: Tstrata_types_Result_fb6d630f;
t_0 = k_strata_kernel_evolution_recode_6acddfe3_u_kd217c4cb();
t_1 = k_strata_kernel_model_FieldId_new_e8fb91f0(t_0);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
let mut v_2: Tstrata_types_FieldId;
let mut t_3: Arc<String>;
let mut t_4: Tstrata_types_Result_7a93bc8b;
let mut r_27: Tstrata_types_Result_fb6d630f;
v_2 = __f0;
t_3 = k_strata_kernel_evolution_recode_6acddfe3_u_kf280a12f();
t_4 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(t_3);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
let mut v_5: Tstrata_types_ObjectTypeId;
let mut t_6: Tstrata_types_RecordId;
let mut t_7: Tstd_Option_1e1b3699;
let mut t_8: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_9: Tstd_Map_53439446;
let mut t_10: Tstd_Map_53439446;
let mut x_11: Tstrata_types_Record;
let mut t_12: Tstd_Option_f8e46209;
let mut t_13: Tstd_Option_f8e46209;
let mut t_14: Tstd_Option_f8e46209;
let mut t_15: Tstd_Map_7ba94ddd;
let mut t_16: Tstrata_types_Principal;
let mut t_17: Tstd_Set_a4e5261e;
let mut t_18: Tstd_Option_af2ab5ca;
let mut x_19: Tstrata_kernel_expr_Env;
let mut x_20: Tstrata_types_Result_862bda5f;
let mut r_24: Tstrata_types_Result_fb6d630f;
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
let mut v_21: Tstrata_types_Value;
v_21 = __f0;
r_24 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(v_21)) };
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_22: Tstrata_types_EvalError;
let mut t_23: Arc<String>;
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
let mut v_25: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_26: Arc<String>;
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
let mut v_28: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_29: Arc<String>;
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

pub fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d(mut a0: Tstrata_kernel_expr_TypeEnv) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067> { k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067>>) };
}

fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k43a26a39__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a single reference to "));
}

pub fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k43a26a39() -> Arc<String> { __nm_konst(15497622482472899167u64, "k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k43a26a39", k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k43a26a39__nm_init) }

fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k4c5e2285__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k4c5e2285() -> Tstrata_types_Result_6525f067 { __nm_konst(8712327737373119228u64, "k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k4c5e2285", k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k4c5e2285__nm_init) }

fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k5c0af857__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown object type "));
}

pub fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k5c0af857() -> Arc<String> { __nm_konst(7885535937850735270u64, "k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k5c0af857", k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k5c0af857__nm_init) }

fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_kb8b2e429__nm_init() -> Arc<String> {
return Arc::new(String::from(" of "));
}

pub fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_kb8b2e429() -> Arc<String> { __nm_konst(15457475985704835743u64, "k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_kb8b2e429", k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_kb8b2e429__nm_init) }

fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_ke71ea542__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown field "));
}

pub fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_ke71ea542() -> Arc<String> { __nm_konst(8090204606513495668u64, "k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_ke71ea542", k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_ke71ea542__nm_init) }

pub fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_l_0(mut cp_44: Tstrata_kernel_expr_TypeEnv, mut a0: Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067> {
return { let __c0 = cp_44; let __c1 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_6525f067 { k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067>) };
}

pub fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_l_1(mut cp_2: Tstrata_kernel_expr_TypeEnv, mut cp_3: Arc<String>, mut a0: Arc<String>) -> Tstrata_types_Result_6525f067 {
let mut t_4: Tstrata_types_Result_7a93bc8b;
let mut r_43: Tstrata_types_Result_6525f067;
t_4 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(cp_3.clone());
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
let mut v_5: Tstrata_types_ObjectTypeId;
let mut t_6: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_7: Tstd_Option_c840c1c2;
let mut r_40: Tstrata_types_Result_6525f067;
v_5 = __f0;
t_6 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_7 = k_std_map_get_72d7be2b_u(t_6, cp_2.f_3, v_5.clone());
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
t_8 = k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k5c0af857();
t_9 = __nm_cat(t_8, &*{cp_3});
r_40 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_9)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_10: Tstrata_types_ObjectTypeDef;
let mut t_11: Tstrata_types_Result_b389dc1d;
let mut r_39: Tstrata_types_Result_6525f067;
v_10 = __f0;
t_11 = k_strata_kernel_model_FieldId_new_e8fb91f0(a0.clone());
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
let mut v_12: Tstrata_types_FieldId;
let mut t_13: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_14: Tstd_Option_0e9265c3;
let mut r_36: Tstrata_types_Result_6525f067;
v_12 = __f0;
t_13 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_14 = k_std_map_get_57f6cd71_u(t_13, v_10.f_2, v_12);
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
t_15 = k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_ke71ea542();
t_16 = __nm_cat(t_15, &*{a0});
t_17 = k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_kb8b2e429();
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = __nm_cat(t_18, &*{cp_3});
r_36 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_19)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_20: Tstrata_types_FieldDef;
let mut t_21: Tstd_Option_7c596d00;
let mut r_35: Tstrata_types_Result_6525f067;
v_20 = __f0;
t_21 = k_strata_kernel_types_FieldType_ref_target_01044950(v_20.f_2);
{ let __nm_s = t_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
t_22 = k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k43a26a39();
t_23 = __nm_cat(a0, &*{t_22});
t_24 = __nm_cat(t_23, &*{cp_3});
r_35 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_24)) };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_25: Tstd_Tuple3_80823475;
let mut r_34: Tstrata_types_Result_6525f067;
v_25 = __f0;
if (v_25.f_2) != 0 {
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
t_26 = k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k43a26a39();
t_27 = __nm_cat(a0, &*{t_26});
t_28 = __nm_cat(t_27, &*{cp_3});
r_34 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_28)) };
} else {
let mut t_29: u8;
let mut r_33: Tstrata_types_Result_6525f067;
t_29 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_25.f_0, v_5);
if (t_29) != 0 {
r_33 = k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k4c5e2285();
} else {
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
t_30 = k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k43a26a39();
t_31 = __nm_cat(a0, &*{t_30});
t_32 = __nm_cat(t_31, &*{cp_3});
r_33 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_32)) };
}
r_34 = r_33;
}
r_35 = r_34;
}
_ => {
__nm_trap();
}
}
}
r_36 = r_35;
}
_ => {
__nm_trap();
}
}
}
r_39 = r_36;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
let mut v_37: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_38: Arc<String>;
v_37 = __f0;
t_38 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_37);
r_39 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_38)) };
}
_ => {
__nm_trap();
}
}
}
r_40 = r_39;
}
_ => {
__nm_trap();
}
}
}
r_43 = r_40;
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
let mut v_41: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_42: Arc<String>;
v_41 = __f0;
t_42 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_41);
r_43 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_42)) };
}
_ => {
__nm_trap();
}
}
}
return r_43;
}

pub fn k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(mut a0: Tstrata_kernel_expr_TypeEnv) -> Tstrata_kernel_model_core_tenant_rule_language_TypeEnv {
let mut t_0: Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5281cd8e>>;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067>;
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067>>;
let mut t_3: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_4: Arc<dyn Fn(Arc<String>) -> u8>;
t_0 = k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207(a0.clone());
t_1 = k_strata_kernel_expr_TypeEnv_follow_98027282(a0.clone());
t_2 = k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d(a0.clone());
t_3 = k_strata_kernel_expr_TypeEnv_has_param_49feff54(a0.clone());
t_4 = k_strata_kernel_expr_TypeEnv_has_role_2dc6deae(a0);
return Tstrata_kernel_model_core_tenant_rule_language_TypeEnv { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: t_4 };
}

pub fn k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207(mut a0: Tstrata_kernel_expr_TypeEnv) -> Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5281cd8e>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Option_ac72a09a| -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5281cd8e> { k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5281cd8e>>) };
}

fn k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_k80199d0a__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown field "));
}

pub fn k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_k80199d0a() -> Arc<String> { __nm_konst(6804835340878447243u64, "k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_k80199d0a", k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_k80199d0a__nm_init) }

pub fn k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_l_0(mut cp_34: Tstrata_kernel_expr_TypeEnv, mut a0: Tstd_Option_ac72a09a) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5281cd8e> {
return { let __c0 = cp_34; let __c1 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_5281cd8e { k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5281cd8e>) };
}

pub fn k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_l_1(mut cp_2: Tstrata_kernel_expr_TypeEnv, mut cp_3: Tstd_Option_ac72a09a, mut a0: Arc<String>) -> Tstrata_types_Result_5281cd8e {
let mut r_33: Tstrata_types_Result_5281cd8e;
{ let __nm_s = cp_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_4: Tstrata_types_Result_b389dc1d;
let mut r_15: Tstrata_types_Result_5281cd8e;
t_4 = k_strata_kernel_model_FieldId_new_e8fb91f0(a0.clone());
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
let mut v_5: Tstrata_types_FieldId;
let mut t_6: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_7: Tstd_Option_0e9265c3;
let mut r_12: Tstrata_types_Result_5281cd8e;
v_5 = __f0;
t_6 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_7 = k_std_map_get_57f6cd71_u(t_6, cp_2.f_0, v_5);
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
t_8 = k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_k80199d0a();
t_9 = __nm_cat(t_8, &*{a0});
r_12 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_9)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_10: Tstrata_types_FieldDef;
let mut t_11: Tstrata_types_Shape;
v_10 = __f0;
t_11 = k_strata_kernel_expr_shape_of_type_4894fda3(v_10.f_2);
r_12 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_11)) };
}
_ => {
__nm_trap();
}
}
}
r_15 = r_12;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
let mut v_13: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_14: Arc<String>;
v_13 = __f0;
t_14 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_13);
r_15 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_14)) };
}
_ => {
__nm_trap();
}
}
}
r_33 = r_15;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_16: Arc<String>;
let mut t_17: Tstrata_types_Result_e536e12a;
let mut r_32: Tstrata_types_Result_5281cd8e;
v_16 = __f0;
t_17 = k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u(cp_2, v_16);
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
let mut v_18: Tstrata_types_ObjectTypeDef;
let mut t_19: Tstrata_types_Result_b389dc1d;
let mut r_30: Tstrata_types_Result_5281cd8e;
v_18 = __f0;
t_19 = k_strata_kernel_model_FieldId_new_e8fb91f0(a0.clone());
{ let __nm_s = t_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
let mut v_20: Tstrata_types_FieldId;
let mut t_21: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_22: Tstd_Option_0e9265c3;
let mut r_27: Tstrata_types_Result_5281cd8e;
v_20 = __f0;
t_21 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_22 = k_std_map_get_57f6cd71_u(t_21, v_18.f_2, v_20);
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
t_23 = k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_k80199d0a();
t_24 = __nm_cat(t_23, &*{a0});
r_27 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_24)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_25: Tstrata_types_FieldDef;
let mut t_26: Tstrata_types_Shape;
v_25 = __f0;
t_26 = k_strata_kernel_expr_shape_of_type_4894fda3(v_25.f_2);
r_27 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_26)) };
}
_ => {
__nm_trap();
}
}
}
r_30 = r_27;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
let mut v_28: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_29: Arc<String>;
v_28 = __f0;
t_29 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_28);
r_30 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_29)) };
}
_ => {
__nm_trap();
}
}
}
r_32 = r_30;
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
let mut v_31: Arc<String>;
v_31 = __f0;
r_32 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_31)) };
}
_ => {
__nm_trap();
}
}
}
r_33 = r_32;
}
_ => {
__nm_trap();
}
}
}
return r_33;
}

pub fn k_strata_kernel_expr_TypeEnv_follow_98027282(mut a0: Tstrata_kernel_expr_TypeEnv) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_6525f067 { k_strata_kernel_expr_TypeEnv_follow_98027282_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067>) };
}

fn k_strata_kernel_expr_TypeEnv_follow_98027282_k420db05e__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_kernel_expr_TypeEnv_follow_98027282_k420db05e() -> Tstrata_types_Result_6525f067 { __nm_konst(15123217349328074441u64, "k_strata_kernel_expr_TypeEnv_follow_98027282_k420db05e", k_strata_kernel_expr_TypeEnv_follow_98027282_k420db05e__nm_init) }

pub fn k_strata_kernel_expr_TypeEnv_follow_98027282_l_0(mut cp_1: Tstrata_kernel_expr_TypeEnv, mut a0: Arc<String>) -> Tstrata_types_Result_6525f067 {
let mut t_2: Tstrata_types_Result_e536e12a;
let mut r_5: Tstrata_types_Result_6525f067;
t_2 = k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u(cp_1, a0);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
r_5 = k_strata_kernel_expr_TypeEnv_follow_98027282_k420db05e();
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
let mut v_4: Arc<String>;
v_4 = __f0;
r_5 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_4)) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_kernel_expr_TypeEnv_has_param_49feff54(mut a0: Tstrata_kernel_expr_TypeEnv) -> Arc<dyn Fn(Arc<String>) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_expr_TypeEnv_has_param_49feff54_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
}

pub fn k_strata_kernel_expr_TypeEnv_has_param_49feff54_l_0(mut cp_1: Tstrata_kernel_expr_TypeEnv, mut a0: Arc<String>) -> u8 {
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
return k_std_set_has_d3ea80de_u(t_2, cp_1.f_1, a0);
}

pub fn k_strata_kernel_expr_TypeEnv_has_role_2dc6deae(mut a0: Tstrata_kernel_expr_TypeEnv) -> Arc<dyn Fn(Arc<String>) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_expr_TypeEnv_has_role_2dc6deae_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
}

pub fn k_strata_kernel_expr_TypeEnv_has_role_2dc6deae_l_0(mut cp_1: Tstrata_kernel_expr_TypeEnv, mut a0: Arc<String>) -> u8 {
let mut t_4: Arc<dyn Fn(Tstrata_types_RoleId) -> u8>;
let mut t_5: Arc<Vec<Tstrata_types_RoleId>>;
t_4 = { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_RoleId| -> u8 { k_strata_kernel_expr_TypeEnv_has_role_2dc6deae_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>) };
t_5 = k_std_set_elements_7ed4fff1(cp_1.f_2);
return k_std_array_any_223d1bcd_u(t_4, t_5);
}

pub fn k_strata_kernel_expr_TypeEnv_has_role_2dc6deae_l_2(mut cp_3: Arc<String>, mut a0: Tstrata_types_RoleId) -> u8 {
return __nm_seq(&*{a0.f_0}, &*{cp_3});
}

pub fn k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u(mut a0: Tstrata_kernel_expr_TypeEnv, mut a1: Arc<String>) -> Tstrata_types_Result_e536e12a {
let mut t_0: Tstrata_types_Result_b389dc1d;
let mut r_26: Tstrata_types_Result_e536e12a;
t_0 = k_strata_kernel_model_FieldId_new_e8fb91f0(a1.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
let mut v_1: Tstrata_types_FieldId;
let mut t_2: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_3: Tstd_Option_0e9265c3;
let mut r_23: Tstrata_types_Result_e536e12a;
v_1 = __f0;
t_2 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_3 = k_std_map_get_57f6cd71_u(t_2, a0.f_0, v_1);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_4 = k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_kc3fe891e();
t_5 = __nm_cat(t_4, &*{a1});
r_23 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_5)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_6: Tstrata_types_FieldDef;
let mut x_7: Tstrata_types_FieldType;
let mut x_8: Tstd_Option_7c596d00;
let mut r_22: Tstrata_types_Result_e536e12a;
v_6 = __f0;
x_7 = v_6.f_2;
x_8 = k_strata_kernel_types_FieldType_ref_target_01044950(x_7);
{ let __nm_s = x_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
t_9 = k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_k9c5fb38e();
t_10 = __nm_cat(a1, &*{t_9});
r_22 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_10)) };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_11: Tstd_Tuple3_80823475;
let mut r_21: Tstrata_types_Result_e536e12a;
v_11 = __f0;
if (v_11.f_2) != 0 {
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
t_12 = k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_k9c5fb38e();
t_13 = __nm_cat(a1, &*{t_12});
r_21 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_13)) };
} else {
let mut t_14: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_15: Tstd_Option_c840c1c2;
let mut r_20: Tstrata_types_Result_e536e12a;
t_14 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_15 = k_std_map_get_72d7be2b_u(t_14, a0.f_3, v_11.f_0.clone());
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
t_16 = k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_k2f123c71();
t_17 = v_11.f_0.f_0;
t_18 = __nm_cat(t_16, &*{t_17});
r_20 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_18)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_19: Tstrata_types_ObjectTypeDef;
v_19 = __f0;
r_20 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C0(v_19)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_20;
}
r_22 = r_21;
}
_ => {
__nm_trap();
}
}
}
r_23 = r_22;
}
_ => {
__nm_trap();
}
}
}
r_26 = r_23;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
let mut v_24: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_25: Arc<String>;
v_24 = __f0;
t_25 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_24);
r_26 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_25)) };
}
_ => {
__nm_trap();
}
}
}
return r_26;
}

fn k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_k2f123c71__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown object type "));
}

pub fn k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_k2f123c71() -> Arc<String> { __nm_konst(12448543831749260332u64, "k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_k2f123c71", k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_k2f123c71__nm_init) }

fn k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_k9c5fb38e__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a single reference"));
}

pub fn k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_k9c5fb38e() -> Arc<String> { __nm_konst(17389514102730691365u64, "k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_k9c5fb38e", k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_k9c5fb38e__nm_init) }

fn k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_kc3fe891e__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown field "));
}

pub fn k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_kc3fe891e() -> Arc<String> { __nm_konst(7197517971343295781u64, "k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_kc3fe891e", k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_kc3fe891e__nm_init) }

pub fn k_strata_kernel_expr_shape_of_type_4894fda3(mut a0: Tstrata_types_FieldType) -> Tstrata_types_Shape {
let mut r_6: Tstrata_types_Shape;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C1 => {
r_6 = k_strata_kernel_expr_shape_of_type_4894fda3_k5614b6dc();
}
__nm_Tstrata_types_FieldType::C2 => {
r_6 = k_strata_kernel_expr_shape_of_type_4894fda3_k544f0336();
}
__nm_Tstrata_types_FieldType::C3 => {
r_6 = k_strata_kernel_expr_shape_of_type_4894fda3_k43ea601c();
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
r_6 = k_strata_kernel_expr_shape_of_type_4894fda3_k50666b8a();
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
r_6 = k_strata_kernel_expr_shape_of_type_4894fda3_kc29c95af();
}
_ => {
r_6 = k_strata_kernel_expr_shape_of_type_4894fda3_kccb4b47a();
}
}
}
return r_6;
}

fn k_strata_kernel_expr_shape_of_type_4894fda3_k43ea601c__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
}

pub fn k_strata_kernel_expr_shape_of_type_4894fda3_k43ea601c() -> Tstrata_types_Shape { __nm_konst(17057180508090018966u64, "k_strata_kernel_expr_shape_of_type_4894fda3_k43ea601c", k_strata_kernel_expr_shape_of_type_4894fda3_k43ea601c__nm_init) }

fn k_strata_kernel_expr_shape_of_type_4894fda3_k50666b8a__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C4) };
}

pub fn k_strata_kernel_expr_shape_of_type_4894fda3_k50666b8a() -> Tstrata_types_Shape { __nm_konst(9238088361682484975u64, "k_strata_kernel_expr_shape_of_type_4894fda3_k50666b8a", k_strata_kernel_expr_shape_of_type_4894fda3_k50666b8a__nm_init) }

fn k_strata_kernel_expr_shape_of_type_4894fda3_k544f0336__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
}

pub fn k_strata_kernel_expr_shape_of_type_4894fda3_k544f0336() -> Tstrata_types_Shape { __nm_konst(16721096346188557914u64, "k_strata_kernel_expr_shape_of_type_4894fda3_k544f0336", k_strata_kernel_expr_shape_of_type_4894fda3_k544f0336__nm_init) }

fn k_strata_kernel_expr_shape_of_type_4894fda3_k5614b6dc__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
}

pub fn k_strata_kernel_expr_shape_of_type_4894fda3_k5614b6dc() -> Tstrata_types_Shape { __nm_konst(8573683874082578224u64, "k_strata_kernel_expr_shape_of_type_4894fda3_k5614b6dc", k_strata_kernel_expr_shape_of_type_4894fda3_k5614b6dc__nm_init) }

fn k_strata_kernel_expr_shape_of_type_4894fda3_kc29c95af__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C5) };
}

pub fn k_strata_kernel_expr_shape_of_type_4894fda3_kc29c95af() -> Tstrata_types_Shape { __nm_konst(17948641274992235868u64, "k_strata_kernel_expr_shape_of_type_4894fda3_kc29c95af", k_strata_kernel_expr_shape_of_type_4894fda3_kc29c95af__nm_init) }

fn k_strata_kernel_expr_shape_of_type_4894fda3_kccb4b47a__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
}

pub fn k_strata_kernel_expr_shape_of_type_4894fda3_kccb4b47a() -> Tstrata_types_Shape { __nm_konst(7408546294938622518u64, "k_strata_kernel_expr_shape_of_type_4894fda3_kccb4b47a", k_strata_kernel_expr_shape_of_type_4894fda3_kccb4b47a__nm_init) }

pub fn k_strata_kernel_holds_DECIDED_RETENTION_MS_51b496bd(mut a0: u8) -> i64 {
return (7776000000u64 as i64);
}

pub fn k_strata_kernel_holds_HOLD_LIFETIME_MS_9701f018(mut a0: u8) -> i64 {
return (604800000u64 as i64);
}

pub fn k_strata_kernel_holds_MAX_PENDING_HOLDS_9b3aa698(mut a0: u8) -> Big {
return Big::S(1000i64);
}

pub fn k_strata_kernel_holds_approver_problem_c6c0a820_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<String>;
let mut t_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_13: Tstd_Option_ac72a09a;
t_0 = k_std_str_trim_f3b21b62(a1.clone());
t_1 = __nm_bofu(((__nm_sblen(&*{t_0})) as u128));
t_2 = Big::S(0i64);
t_3 = __nm_beq(t_1, t_2);
if (t_3) != 0 {
r_13 = k_strata_kernel_holds_approver_problem_c6c0a820_u_k45ea362f();
} else {
let mut t_4: u8;
let mut t_5: u8;
let mut t_6: u8;
let mut t_7: u8;
let mut r_12: Tstd_Option_ac72a09a;
t_4 = k_strata_kernel_capabilities_is_product_fo_509ee255(a1.clone());
t_5 = k_strata_kernel_capabilities_is_declared_8719de03_u(a0, a1.clone());
t_6 = ((t_5) ^ (1u8));
t_7 = ((t_4) & (t_6));
if (t_7) != 0 {
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
t_8 = k_strata_kernel_holds_approver_problem_c6c0a820_u_k9af1c027();
t_9 = __nm_cat(t_8, &*{a1});
t_10 = k_strata_kernel_holds_approver_problem_c6c0a820_u_ka244f610();
t_11 = __nm_cat(t_9, &*{t_10});
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_11)) };
} else {
r_12 = k_strata_kernel_holds_approver_problem_c6c0a820_u_k58f4a6d9();
}
r_13 = r_12;
}
return r_13;
}

fn k_strata_kernel_holds_approver_problem_c6c0a820_u_k45ea362f__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("a hold names the capability its approver needs")))) };
}

pub fn k_strata_kernel_holds_approver_problem_c6c0a820_u_k45ea362f() -> Tstd_Option_ac72a09a { __nm_konst(6546664832922764576u64, "k_strata_kernel_holds_approver_problem_c6c0a820_u_k45ea362f", k_strata_kernel_holds_approver_problem_c6c0a820_u_k45ea362f__nm_init) }

fn k_strata_kernel_holds_approver_problem_c6c0a820_u_k58f4a6d9__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_holds_approver_problem_c6c0a820_u_k58f4a6d9() -> Tstd_Option_ac72a09a { __nm_konst(15607582783445039899u64, "k_strata_kernel_holds_approver_problem_c6c0a820_u_k58f4a6d9", k_strata_kernel_holds_approver_problem_c6c0a820_u_k58f4a6d9__nm_init) }

fn k_strata_kernel_holds_approver_problem_c6c0a820_u_k9af1c027__nm_init() -> Arc<String> {
return Arc::new(String::from("capability "));
}

pub fn k_strata_kernel_holds_approver_problem_c6c0a820_u_k9af1c027() -> Arc<String> { __nm_konst(10070209993951358726u64, "k_strata_kernel_holds_approver_problem_c6c0a820_u_k9af1c027", k_strata_kernel_holds_approver_problem_c6c0a820_u_k9af1c027__nm_init) }

fn k_strata_kernel_holds_approver_problem_c6c0a820_u_ka244f610__nm_init() -> Arc<String> {
return Arc::new(String::from(" is neither a platform capability nor declared in the tenant"));
}

pub fn k_strata_kernel_holds_approver_problem_c6c0a820_u_ka244f610() -> Arc<String> { __nm_konst(15927553232802227843u64, "k_strata_kernel_holds_approver_problem_c6c0a820_u_ka244f610", k_strata_kernel_holds_approver_problem_c6c0a820_u_ka244f610__nm_init) }

fn k_strata_kernel_holds_file_a8909d19_u_k08b76974__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_holds_file_a8909d19_u_k08b76974() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(18135617158305453500u64, "k_strata_kernel_holds_file_a8909d19_u_k08b76974", k_strata_kernel_holds_file_a8909d19_u_k08b76974__nm_init) }

fn k_strata_kernel_holds_file_a8909d19_u_k198988e5__nm_init() -> Arc<String> {
return Arc::new(String::from(" holds wait for a decision, the most a tenant keeps"));
}

pub fn k_strata_kernel_holds_file_a8909d19_u_k198988e5() -> Arc<String> { __nm_konst(9443822025093859354u64, "k_strata_kernel_holds_file_a8909d19_u_k198988e5", k_strata_kernel_holds_file_a8909d19_u_k198988e5__nm_init) }

fn k_strata_kernel_holds_file_a8909d19_u_k1a3b3189__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_holds_file_a8909d19_u_k1a3b3189() -> Tstd_Option_ac72a09a { __nm_konst(15955209004769984693u64, "k_strata_kernel_holds_file_a8909d19_u_k1a3b3189", k_strata_kernel_holds_file_a8909d19_u_k1a3b3189__nm_init) }

fn k_strata_kernel_holds_file_a8909d19_u_k28a4d935__nm_init() -> Arc<String> {
return Arc::new(String::from("only a signed-in person files a change for approval"));
}

pub fn k_strata_kernel_holds_file_a8909d19_u_k28a4d935() -> Arc<String> { __nm_konst(3177338327657425105u64, "k_strata_kernel_holds_file_a8909d19_u_k28a4d935", k_strata_kernel_holds_file_a8909d19_u_k28a4d935__nm_init) }

fn k_strata_kernel_holds_file_a8909d19_u_k2cc1ff61__nm_init() -> Arc<String> {
return Arc::new(String::from("h-"));
}

pub fn k_strata_kernel_holds_file_a8909d19_u_k2cc1ff61() -> Arc<String> { __nm_konst(5610182717232941288u64, "k_strata_kernel_holds_file_a8909d19_u_k2cc1ff61", k_strata_kernel_holds_file_a8909d19_u_k2cc1ff61__nm_init) }

fn k_strata_kernel_holds_file_a8909d19_u_k333c4262__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_holds_file_a8909d19_u_k333c4262() -> Tstrata_types_ErrorKind { __nm_konst(8500122569934108135u64, "k_strata_kernel_holds_file_a8909d19_u_k333c4262", k_strata_kernel_holds_file_a8909d19_u_k333c4262__nm_init) }

fn k_strata_kernel_holds_file_a8909d19_u_k3515895d__nm_init() -> Arc<String> {
return Arc::new(String::from("hold:filed"));
}

pub fn k_strata_kernel_holds_file_a8909d19_u_k3515895d() -> Arc<String> { __nm_konst(6334428650338843948u64, "k_strata_kernel_holds_file_a8909d19_u_k3515895d", k_strata_kernel_holds_file_a8909d19_u_k3515895d__nm_init) }

fn k_strata_kernel_holds_file_a8909d19_u_k380c3197__nm_init() -> Tstd_Option_1e1b3699 {
return Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}

pub fn k_strata_kernel_holds_file_a8909d19_u_k380c3197() -> Tstd_Option_1e1b3699 { __nm_konst(14246645305540180997u64, "k_strata_kernel_holds_file_a8909d19_u_k380c3197", k_strata_kernel_holds_file_a8909d19_u_k380c3197__nm_init) }

fn k_strata_kernel_holds_file_a8909d19_u_k458e5e7d__nm_init() -> Big {
let mut t_0: Big;
t_0 = __nm_blit("9223372036854775808");
return __nm_bneg(t_0);
}

pub fn k_strata_kernel_holds_file_a8909d19_u_k458e5e7d() -> Big { __nm_konst(9352826361137263284u64, "k_strata_kernel_holds_file_a8909d19_u_k458e5e7d", k_strata_kernel_holds_file_a8909d19_u_k458e5e7d__nm_init) }

fn k_strata_kernel_holds_file_a8909d19_u_k5aaebd1e__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_holds_file_a8909d19_u_k5aaebd1e() -> Arc<String> { __nm_konst(15327250443853344721u64, "k_strata_kernel_holds_file_a8909d19_u_k5aaebd1e", k_strata_kernel_holds_file_a8909d19_u_k5aaebd1e__nm_init) }

fn k_strata_kernel_holds_file_a8909d19_u_k5e1bf241__nm_init() -> Tstrata_types_HoldState {
return Tstrata_types_HoldState { v: Arc::new(__nm_Tstrata_types_HoldState::C0) };
}

pub fn k_strata_kernel_holds_file_a8909d19_u_k5e1bf241() -> Tstrata_types_HoldState { __nm_konst(951398882383124307u64, "k_strata_kernel_holds_file_a8909d19_u_k5e1bf241", k_strata_kernel_holds_file_a8909d19_u_k5e1bf241__nm_init) }

fn k_strata_kernel_holds_file_a8909d19_u_k6b1e9161__nm_init() -> Arc<String> {
return Arc::new(String::from("hold:approver_is_declared"));
}

pub fn k_strata_kernel_holds_file_a8909d19_u_k6b1e9161() -> Arc<String> { __nm_konst(6148388556705486148u64, "k_strata_kernel_holds_file_a8909d19_u_k6b1e9161", k_strata_kernel_holds_file_a8909d19_u_k6b1e9161__nm_init) }

fn k_strata_kernel_holds_file_a8909d19_u_k701dabcd__nm_init() -> Tstd_Option_b2614e51 {
return Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
}

pub fn k_strata_kernel_holds_file_a8909d19_u_k701dabcd() -> Tstd_Option_b2614e51 { __nm_konst(6203603326997750339u64, "k_strata_kernel_holds_file_a8909d19_u_k701dabcd", k_strata_kernel_holds_file_a8909d19_u_k701dabcd__nm_init) }

fn k_strata_kernel_holds_file_a8909d19_u_ka3a622f3__nm_init() -> Arc<String> {
return Arc::new(String::from("hold:limit"));
}

pub fn k_strata_kernel_holds_file_a8909d19_u_ka3a622f3() -> Arc<String> { __nm_konst(4769921498200134756u64, "k_strata_kernel_holds_file_a8909d19_u_ka3a622f3", k_strata_kernel_holds_file_a8909d19_u_ka3a622f3__nm_init) }

fn k_strata_kernel_holds_file_a8909d19_u_kb9406d8b__nm_init() -> Arc<String> {
return Arc::new(String::from("hold:requester_is_a_person"));
}

pub fn k_strata_kernel_holds_file_a8909d19_u_kb9406d8b() -> Arc<String> { __nm_konst(309222538744661938u64, "k_strata_kernel_holds_file_a8909d19_u_kb9406d8b", k_strata_kernel_holds_file_a8909d19_u_kb9406d8b__nm_init) }

fn k_strata_kernel_holds_file_a8909d19_u_kcd049a68__nm_init() -> Arc<String> {
return Arc::new(String::from(", expires at "));
}

pub fn k_strata_kernel_holds_file_a8909d19_u_kcd049a68() -> Arc<String> { __nm_konst(18285322169213711893u64, "k_strata_kernel_holds_file_a8909d19_u_kcd049a68", k_strata_kernel_holds_file_a8909d19_u_kcd049a68__nm_init) }

fn k_strata_kernel_holds_file_a8909d19_u_ke3d7f03e__nm_init() -> Arc<Vec<Tstrata_types_HeldOperation>> {
return Arc::new(Vec::<Tstrata_types_HeldOperation>::new());
}

pub fn k_strata_kernel_holds_file_a8909d19_u_ke3d7f03e() -> Arc<Vec<Tstrata_types_HeldOperation>> { __nm_konst(5699675389513452418u64, "k_strata_kernel_holds_file_a8909d19_u_ke3d7f03e", k_strata_kernel_holds_file_a8909d19_u_ke3d7f03e__nm_init) }

fn k_strata_kernel_holds_file_a8909d19_u_ke791b547__nm_init() -> Arc<String> {
return Arc::new(String::from(", approver "));
}

pub fn k_strata_kernel_holds_file_a8909d19_u_ke791b547() -> Arc<String> { __nm_konst(16687906206243638107u64, "k_strata_kernel_holds_file_a8909d19_u_ke791b547", k_strata_kernel_holds_file_a8909d19_u_ke791b547__nm_init) }

fn k_strata_kernel_holds_file_a8909d19_u_kfd40b843__nm_init() -> Arc<String> {
return Arc::new(String::from(" files "));
}

pub fn k_strata_kernel_holds_file_a8909d19_u_kfd40b843() -> Arc<String> { __nm_konst(9353819438824756677u64, "k_strata_kernel_holds_file_a8909d19_u_kfd40b843", k_strata_kernel_holds_file_a8909d19_u_kfd40b843__nm_init) }

fn k_strata_kernel_holds_file_a8909d19_u_kff279ff7__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_holds_file_a8909d19_u_kff279ff7() -> Tstrata_types_ErrorKind { __nm_konst(1295774551335862677u64, "k_strata_kernel_holds_file_a8909d19_u_kff279ff7", k_strata_kernel_holds_file_a8909d19_u_kff279ff7__nm_init) }

pub fn k_strata_kernel_holds_file_a8909d19_u_l_25(mut a0: Tstrata_types_HeldOperation) -> u8 {
let mut t_26: Tstrata_types_HoldState;
t_26 = k_strata_kernel_holds_file_a8909d19_u_k5e1bf241();
return k_strata_types_HoldState_eq_953db6cf_u(a0.f_10, t_26);
}

pub fn k_strata_kernel_holds_file_a8909d19_u_l_60(mut cp_62: u64, mut cp_69: Tstrata_types_Context, mut a0: Tstd_Tuple2_e6fda874) -> u8 {
let mut t_61: u64;
let mut t_63: u8;
let mut t_64: Tstrata_types_HoldState;
let mut t_65: Tstrata_types_HoldState;
let mut t_66: u8;
let mut t_67: Tstd_Option_b2614e51;
let mut r_76: u8;
let mut t_77: u8;
t_61 = k_strata_kernel_holds_number_of_8700ed1c(a0.f_0);
t_63 = (((t_61) == (cp_62)) as u8);
t_64 = a0.f_1.f_10.clone();
t_65 = k_strata_kernel_holds_file_a8909d19_u_k5e1bf241();
t_66 = k_strata_types_HoldState_eq_953db6cf_u(t_64, t_65);
t_67 = a0.f_1.f_12;
{ let __nm_s = t_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b2614e51::C0 => {
r_76 = 1u8;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
let mut v_68: Tstrata_types_Timestamp;
let mut t_70: i64;
let mut t_71: Big;
let mut t_72: Big;
let mut t_73: Big;
let mut t_74: i64;
let mut t_75: Big;
v_68 = __f0;
t_70 = cp_69.f_3.f_0;
t_71 = __nm_bofs(((t_70) as i128));
t_72 = __nm_bofs(((v_68.f_0) as i128));
t_73 = __nm_bsub(t_71, t_72);
t_74 = k_strata_kernel_holds_DECIDED_RETENTION_MS_51b496bd(0u8);
t_75 = __nm_bofs(((t_74) as i128));
r_76 = __nm_blt(t_73, t_75);
}
_ => {
__nm_trap();
}
}
}
t_77 = ((t_66) | (r_76));
return ((t_63) | (t_77));
}

pub fn k_strata_kernel_holds_input_hash_829adf54_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_HeldChange) -> Tstrata_types_Result_e830d00b {
let mut t_0: Tstrata_types_Result_97c8c0c9;
let mut r_13: Tstrata_types_Result_e830d00b;
t_0 = k_strata_kernel_holds_witness_52016e7b_u(a0, a1.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_97c8c0c9::C0(__f0) => {
let mut v_1: Tstrata_types_Json;
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<String>;
let mut t_6: Tstrata_types_Json;
let mut t_7: Tstd_Map_3e2222ea;
let mut t_8: Arc<String>;
let mut t_9: Tstd_Map_3e2222ea;
let mut t_10: Tstrata_types_Json;
let mut t_11: Arc<String>;
v_1 = __f0;
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_3 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_4 = k_std_map_empty_0cbb3f3c();
t_5 = k_strata_kernel_holds_input_hash_829adf54_u_ka2f92c36();
t_6 = k_strata_kernel_json_types_HeldChange_dcea72e7(a1);
t_7 = k_std_map_insert_a965dc39_u(t_3, t_4, t_5, t_6);
t_8 = k_strata_kernel_holds_input_hash_829adf54_u_k380467a9();
t_9 = k_std_map_insert_a965dc39_u(t_2, t_7, t_8, v_1);
t_10 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_9)) };
t_11 = k_strata_kernel_canon_hash_of_d98d0076(t_10);
r_13 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(t_11)) };
}
__nm_Tstrata_types_Result_97c8c0c9::C1(__f0) => {
let mut v_12: Tstrata_types_DomainError;
v_12 = __f0;
r_13 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(v_12)) };
}
_ => {
__nm_trap();
}
}
}
return r_13;
}

fn k_strata_kernel_holds_input_hash_829adf54_u_k380467a9__nm_init() -> Arc<String> {
return Arc::new(String::from("read"));
}

pub fn k_strata_kernel_holds_input_hash_829adf54_u_k380467a9() -> Arc<String> { __nm_konst(16948560997460189440u64, "k_strata_kernel_holds_input_hash_829adf54_u_k380467a9", k_strata_kernel_holds_input_hash_829adf54_u_k380467a9__nm_init) }

fn k_strata_kernel_holds_input_hash_829adf54_u_ka2f92c36__nm_init() -> Arc<String> {
return Arc::new(String::from("change"));
}

pub fn k_strata_kernel_holds_input_hash_829adf54_u_ka2f92c36() -> Arc<String> { __nm_konst(4945677357174334784u64, "k_strata_kernel_holds_input_hash_829adf54_u_ka2f92c36", k_strata_kernel_holds_input_hash_829adf54_u_ka2f92c36__nm_init) }

pub fn k_strata_kernel_holds_intent_name_02dcf8c8(mut a0: Tstrata_types_HeldChange) -> Arc<String> {
let mut r_23: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_HeldChange::C0(__f0, __f1, __f2) => {
r_23 = k_strata_kernel_holds_intent_name_02dcf8c8_k7e2914c1();
}
__nm_Tstrata_types_HeldChange::C1(__f0, __f1) => {
r_23 = k_strata_kernel_holds_intent_name_02dcf8c8_kc402669b();
}
__nm_Tstrata_types_HeldChange::C2(__f0, __f1) => {
r_23 = k_strata_kernel_holds_intent_name_02dcf8c8_k8b8f24ab();
}
__nm_Tstrata_types_HeldChange::C3(__f0, __f1) => {
r_23 = k_strata_kernel_holds_intent_name_02dcf8c8_k2ac6315d();
}
__nm_Tstrata_types_HeldChange::C4(__f0, __f1) => {
r_23 = k_strata_kernel_holds_intent_name_02dcf8c8_k07d06aee();
}
__nm_Tstrata_types_HeldChange::C5(__f0, __f1) => {
r_23 = k_strata_kernel_holds_intent_name_02dcf8c8_k533bba85();
}
__nm_Tstrata_types_HeldChange::C6(__f0, __f1) => {
r_23 = k_strata_kernel_holds_intent_name_02dcf8c8_kef81eb6d();
}
__nm_Tstrata_types_HeldChange::C7(__f0, __f1, __f2) => {
r_23 = k_strata_kernel_holds_intent_name_02dcf8c8_kbe8a236b();
}
__nm_Tstrata_types_HeldChange::C8(__f0, __f1, __f2, __f3, __f4) => {
r_23 = k_strata_kernel_holds_intent_name_02dcf8c8_k2ec1e128();
}
_ => {
__nm_trap();
}
}
}
return r_23;
}

fn k_strata_kernel_holds_intent_name_02dcf8c8_k07d06aee__nm_init() -> Arc<String> {
return Arc::new(String::from("revoke-team-role"));
}

pub fn k_strata_kernel_holds_intent_name_02dcf8c8_k07d06aee() -> Arc<String> { __nm_konst(10529613459931365808u64, "k_strata_kernel_holds_intent_name_02dcf8c8_k07d06aee", k_strata_kernel_holds_intent_name_02dcf8c8_k07d06aee__nm_init) }

fn k_strata_kernel_holds_intent_name_02dcf8c8_k2ac6315d__nm_init() -> Arc<String> {
return Arc::new(String::from("assign-team-role"));
}

pub fn k_strata_kernel_holds_intent_name_02dcf8c8_k2ac6315d() -> Arc<String> { __nm_konst(7035267713882974720u64, "k_strata_kernel_holds_intent_name_02dcf8c8_k2ac6315d", k_strata_kernel_holds_intent_name_02dcf8c8_k2ac6315d__nm_init) }

fn k_strata_kernel_holds_intent_name_02dcf8c8_k2ec1e128__nm_init() -> Arc<String> {
return Arc::new(String::from("write-setting"));
}

pub fn k_strata_kernel_holds_intent_name_02dcf8c8_k2ec1e128() -> Arc<String> { __nm_konst(17144016356687677124u64, "k_strata_kernel_holds_intent_name_02dcf8c8_k2ec1e128", k_strata_kernel_holds_intent_name_02dcf8c8_k2ec1e128__nm_init) }

fn k_strata_kernel_holds_intent_name_02dcf8c8_k533bba85__nm_init() -> Arc<String> {
return Arc::new(String::from("add-team-member"));
}

pub fn k_strata_kernel_holds_intent_name_02dcf8c8_k533bba85() -> Arc<String> { __nm_konst(7440718535898784346u64, "k_strata_kernel_holds_intent_name_02dcf8c8_k533bba85", k_strata_kernel_holds_intent_name_02dcf8c8_k533bba85__nm_init) }

fn k_strata_kernel_holds_intent_name_02dcf8c8_k7e2914c1__nm_init() -> Arc<String> {
return Arc::new(String::from("invoke-operation"));
}

pub fn k_strata_kernel_holds_intent_name_02dcf8c8_k7e2914c1() -> Arc<String> { __nm_konst(4027958440182135739u64, "k_strata_kernel_holds_intent_name_02dcf8c8_k7e2914c1", k_strata_kernel_holds_intent_name_02dcf8c8_k7e2914c1__nm_init) }

fn k_strata_kernel_holds_intent_name_02dcf8c8_k8b8f24ab__nm_init() -> Arc<String> {
return Arc::new(String::from("revoke-role"));
}

pub fn k_strata_kernel_holds_intent_name_02dcf8c8_k8b8f24ab() -> Arc<String> { __nm_konst(1864089283519222000u64, "k_strata_kernel_holds_intent_name_02dcf8c8_k8b8f24ab", k_strata_kernel_holds_intent_name_02dcf8c8_k8b8f24ab__nm_init) }

fn k_strata_kernel_holds_intent_name_02dcf8c8_kbe8a236b__nm_init() -> Arc<String> {
return Arc::new(String::from("create-invitation"));
}

pub fn k_strata_kernel_holds_intent_name_02dcf8c8_kbe8a236b() -> Arc<String> { __nm_konst(4516181685085405266u64, "k_strata_kernel_holds_intent_name_02dcf8c8_kbe8a236b", k_strata_kernel_holds_intent_name_02dcf8c8_kbe8a236b__nm_init) }

fn k_strata_kernel_holds_intent_name_02dcf8c8_kc402669b__nm_init() -> Arc<String> {
return Arc::new(String::from("assign-role"));
}

pub fn k_strata_kernel_holds_intent_name_02dcf8c8_kc402669b() -> Arc<String> { __nm_konst(6041776662574029516u64, "k_strata_kernel_holds_intent_name_02dcf8c8_kc402669b", k_strata_kernel_holds_intent_name_02dcf8c8_kc402669b__nm_init) }

fn k_strata_kernel_holds_intent_name_02dcf8c8_kef81eb6d__nm_init() -> Arc<String> {
return Arc::new(String::from("remove-team-member"));
}

pub fn k_strata_kernel_holds_intent_name_02dcf8c8_kef81eb6d() -> Arc<String> { __nm_konst(6897651614841899107u64, "k_strata_kernel_holds_intent_name_02dcf8c8_kef81eb6d", k_strata_kernel_holds_intent_name_02dcf8c8_kef81eb6d__nm_init) }

pub fn k_strata_kernel_holds_number_of_8700ed1c(mut a0: Tstrata_types_HeldOperationId) -> u64 {
let mut x_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: u8;
let mut r_9: Arc<String>;
let mut x_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: u8;
let mut r_19: Arc<String>;
let mut x_20: Arc<String>;
let mut t_21: Big;
let mut t_22: Big;
let mut t_23: u8;
let mut r_26: u8;
let mut x_27: u8;
let mut t_28: Arc<Vec<u32>>;
let mut t_29: Big;
let mut t_30: Big;
let mut t_32: u64;
let mut t_33: u64;
let mut x_40: Big;
let mut r_46: u64;
x_0 = a0.f_0;
t_1 = k_strata_kernel_holds_number_of_8700ed1c_ke01c8c46();
t_2 = k_std_str_starts_with_27c40306_u(x_0.clone(), t_1);
if (t_2) != 0 {
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: u64;
t_3 = Big::S(2i64);
t_4 = __nm_bofu(((__nm_sblen(&*{x_0.clone()})) as u128));
t_5 = Big::S(2i64);
t_6 = __nm_bsub(t_4, t_5);
t_7 = __nm_bofu(((__nm_sblen(&*{x_0.clone()})) as u128));
if (((__nm_blt(t_3.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), Big::S(0i64))) | (((__nm_blt(t_7.clone(), t_3.clone())) | (__nm_blt(__nm_bsub(t_7.clone(), t_3.clone()), t_6.clone())))))))) != 0 {
__nm_fail("strata.kernel.holds.number_of", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_8 = (((__nm_btos(t_3.clone())) as u64)).wrapping_add(((__nm_btos(t_6.clone())) as u64));
if ((((((__nm_sbound(&*{x_0.clone()}, ((__nm_btos(t_3.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_0.clone()}, t_8)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.holds.number_of", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
r_9 = __nm_sslice(&*{x_0}, ((__nm_btos(t_3)) as u64), ((__nm_btos(t_6)) as u64));
} else {
r_9 = k_strata_kernel_holds_number_of_8700ed1c_k37ad1014();
}
x_10 = r_9;
t_11 = k_strata_kernel_holds_number_of_8700ed1c_k67a078c5();
t_12 = k_std_str_starts_with_27c40306_u(x_10.clone(), t_11);
if (t_12) != 0 {
let mut t_13: Big;
let mut t_14: Big;
let mut t_15: Big;
let mut t_16: Big;
let mut t_17: Big;
let mut t_18: u64;
t_13 = Big::S(1i64);
t_14 = __nm_bofu(((__nm_sblen(&*{x_10.clone()})) as u128));
t_15 = Big::S(1i64);
t_16 = __nm_bsub(t_14, t_15);
t_17 = __nm_bofu(((__nm_sblen(&*{x_10.clone()})) as u128));
if (((__nm_blt(t_13.clone(), Big::S(0i64))) | (((__nm_blt(t_16.clone(), Big::S(0i64))) | (((__nm_blt(t_17.clone(), t_13.clone())) | (__nm_blt(__nm_bsub(t_17.clone(), t_13.clone()), t_16.clone())))))))) != 0 {
__nm_fail("strata.kernel.holds.number_of", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_18 = (((__nm_btos(t_13.clone())) as u64)).wrapping_add(((__nm_btos(t_16.clone())) as u64));
if ((((((__nm_sbound(&*{x_10.clone()}, ((__nm_btos(t_13.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_10.clone()}, t_18)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.holds.number_of", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
r_19 = __nm_sslice(&*{x_10}, ((__nm_btos(t_13)) as u64), ((__nm_btos(t_16)) as u64));
} else {
r_19 = x_10;
}
x_20 = r_19;
t_21 = Big::S(0i64);
t_22 = k_std_str_char_len_96e96389(x_20.clone());
t_23 = __nm_blt(t_21, t_22);
if (t_23) != 0 {
let mut t_25: Arc<dyn Fn(u32) -> u8>;
t_25 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_holds_number_of_8700ed1c_l_24(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_26 = k_std_str_all_chars_2cab6ee1_u(x_20.clone(), t_25);
} else {
r_26 = 0u8;
}
x_27 = r_26;
t_28 = k_std_str_chars_34ebed42(x_20);
t_29 = Big::S(0i64);
t_30 = t_29;
t_32 = 0u64;
t_33 = (t_28.len() as u64);
'l_L_34: loop {
__nm_tick("strata.kernel.holds.number_of");
let mut t_31: u32;
let mut t_35: Big;
let mut t_36: Big;
let mut t_37: Big;
let mut t_38: Big;
let mut t_39: Big;
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
t_31 = t_28[__nm_ix(t_32)].clone();
t_35 = Big::S(10i64);
t_36 = __nm_bmul(t_30, t_35);
t_37 = k_std_char_code_b1b749bb(t_31);
t_38 = Big::S(48i64);
t_39 = __nm_bsub(t_37, t_38);
t_30 = __nm_badd(t_36, t_39);
t_32 = (t_32).wrapping_add(1u64);
}
x_40 = t_30;
if (x_27) != 0 {
let mut t_41: Big;
let mut t_42: u8;
let mut r_44: u64;
t_41 = k_strata_kernel_holds_number_of_8700ed1c_k4233f6ce();
t_42 = __nm_ble(x_40.clone(), t_41);
if (t_42) != 0 {
if (((__nm_blt(x_40.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), x_40.clone())))) != 0 {
__nm_fail("strata.kernel.holds.number_of", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
r_44 = ((__nm_btos(x_40)) as u64);
} else {
let mut t_43: Big;
t_43 = Big::S(0i64);
if (((__nm_blt(t_43.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_43.clone())))) != 0 {
__nm_fail("strata.kernel.holds.number_of", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
r_44 = ((__nm_btos(t_43)) as u64);
}
r_46 = r_44;
} else {
let mut t_45: Big;
t_45 = Big::S(0i64);
if (((__nm_blt(t_45.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_45.clone())))) != 0 {
__nm_fail("strata.kernel.holds.number_of", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
r_46 = ((__nm_btos(t_45)) as u64);
}
return r_46;
}

fn k_strata_kernel_holds_number_of_8700ed1c_k37ad1014__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_holds_number_of_8700ed1c_k37ad1014() -> Arc<String> { __nm_konst(14049738706051942392u64, "k_strata_kernel_holds_number_of_8700ed1c_k37ad1014", k_strata_kernel_holds_number_of_8700ed1c_k37ad1014__nm_init) }

fn k_strata_kernel_holds_number_of_8700ed1c_k4233f6ce__nm_init() -> Big {
return __nm_blit("18446744073709551615");
}

pub fn k_strata_kernel_holds_number_of_8700ed1c_k4233f6ce() -> Big { __nm_konst(5238476602101423184u64, "k_strata_kernel_holds_number_of_8700ed1c_k4233f6ce", k_strata_kernel_holds_number_of_8700ed1c_k4233f6ce__nm_init) }

fn k_strata_kernel_holds_number_of_8700ed1c_k67a078c5__nm_init() -> Arc<String> {
return Arc::new(String::from("+"));
}

pub fn k_strata_kernel_holds_number_of_8700ed1c_k67a078c5() -> Arc<String> { __nm_konst(4686149411955565857u64, "k_strata_kernel_holds_number_of_8700ed1c_k67a078c5", k_strata_kernel_holds_number_of_8700ed1c_k67a078c5__nm_init) }

fn k_strata_kernel_holds_number_of_8700ed1c_ke01c8c46__nm_init() -> Arc<String> {
return Arc::new(String::from("h-"));
}

pub fn k_strata_kernel_holds_number_of_8700ed1c_ke01c8c46() -> Arc<String> { __nm_konst(7893766224770698959u64, "k_strata_kernel_holds_number_of_8700ed1c_ke01c8c46", k_strata_kernel_holds_number_of_8700ed1c_ke01c8c46__nm_init) }

pub fn k_strata_kernel_holds_number_of_8700ed1c_l_24(mut a0: u32) -> u8 {
return k_std_char_is_ascii_digit_17c11b4a(a0);
}

pub fn k_strata_kernel_holds_refuse_fb6a6ea4_u(mut a0: Arc<Vec<Tstrata_types_Check>>, mut a1: Tstrata_types_ErrorKind, mut a2: Arc<String>, mut a3: Arc<String>) -> Tstrata_types_DomainError {
let mut x_0: Tstrata_types_Check;
let mut t_1: Tstrata_types_DomainError;
let mut t_2: Arc<Vec<Tstrata_types_Check>>;
x_0 = k_strata_kernel_intent_Check_fail_a37ca752_u(a2, a3.clone());
t_1 = k_strata_kernel_intent_DomainError_new_996df661_u(a1, a3);
t_2 = { let mut __t = a0; let __v = x_0; __nm_push("strata.kernel.holds.refuse", &mut __t, __v); __t };
return k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_1, t_2);
}

pub fn k_strata_kernel_holds_rule_holding_1b376d7c_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_HeldChange) -> Tstd_Option_e1c79640 {
let mut r_1: u8;
let mut r_37: Tstd_Option_e1c79640;
{ let __nm_s = a1.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_1 = 1u8;
}
_ => {
r_1 = 0u8;
}
}
}
if (r_1) != 0 {
r_37 = k_strata_kernel_holds_rule_holding_1b376d7c_u_k936ef8f3();
} else {
let mut t_2: Tstd_Option_ad3387a8;
let mut r_36: Tstd_Option_e1c79640;
t_2 = a0.f_5.f_22.clone();
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ad3387a8::C0 => {
r_36 = k_strata_kernel_holds_rule_holding_1b376d7c_u_k936ef8f3();
}
__nm_Tstd_Option_ad3387a8::C1(__f0) => {
let mut v_3: Tstd_Map_b34b1416;
let mut t_4: Arc<Vec<Tstrata_types_HoldRule>>;
let mut t_5: Tstd_Option_e1c79640;
let mut t_6: Tstd_Option_e1c79640;
let mut t_8: u64;
let mut t_9: u64;
v_3 = __f0;
t_4 = k_std_map_values_94d30da9(v_3);
t_5 = k_strata_kernel_holds_rule_holding_1b376d7c_u_k936ef8f3();
t_6 = t_5;
t_8 = 0u64;
t_9 = (t_4.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.holds.rule_holding");
let mut t_7: Tstrata_types_HoldRule;
let mut r_35: Tstd_Option_e1c79640;
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = t_4[__nm_ix(t_8)].clone();
{ let __nm_s = t_6.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e1c79640::C0 => {
let mut t_11: u8;
let mut r_31: u8;
let mut t_32: u8;
let mut r_33: Tstd_Option_e1c79640;
t_11 = k_strata_kernel_holds_names_7e981c9f_u(t_7.f_2.clone(), a0.clone(), a2.clone());
{ let __nm_s = t_7.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_31 = 1u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_12: Tstrata_types_Expr;
let mut t_13: Tstd_Option_f8e46209;
let mut t_14: Tstd_Option_f8e46209;
let mut t_15: Tstd_Option_f8e46209;
let mut t_16: Tstd_Map_7ba94ddd;
let mut t_17: Tstd_Set_a4e5261e;
let mut t_18: Tstd_Option_af2ab5ca;
let mut t_19: Tstrata_kernel_expr_Env;
let mut t_20: Tstrata_types_Result_862bda5f;
let mut r_30: u8;
v_12 = __f0.clone();
t_13 = k_strata_kernel_holds_rule_holding_1b376d7c_u_ke89ca2de();
t_14 = k_strata_kernel_holds_rule_holding_1b376d7c_u_ke89ca2de();
t_15 = k_strata_kernel_holds_rule_holding_1b376d7c_u_ke89ca2de();
t_16 = k_strata_kernel_holds_params_of_785dfc91(a2.clone());
t_17 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.clone(), a1.f_1.clone());
t_18 = k_strata_kernel_holds_rule_holding_1b376d7c_u_k59771c25();
t_19 = Tstrata_kernel_expr_Env { f_0: t_13, f_1: t_14, f_2: t_15, f_3: t_16, f_4: a1.f_3.clone(), f_5: a1.f_1.clone(), f_6: t_17, f_7: t_18 };
t_20 = k_strata_kernel_expr_eval_1a19cd7b_u(v_12, t_19);
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_21: Tstrata_types_Value;
let mut r_28: u8;
v_21 = __f0;
{ let __nm_s = v_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_22: u8;
v_22 = __f0;
r_28 = ((v_22) ^ (1u8));
}
_ => {
r_28 = 0u8;
}
}
}
r_30 = r_28;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
r_30 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_31 = ((r_30) ^ (1u8));
}
_ => {
__nm_trap();
}
}
}
t_32 = ((t_11) & (r_31));
if (t_32) != 0 {
r_33 = Tstd_Option_e1c79640 { v: Arc::new(__nm_Tstd_Option_e1c79640::C1(t_7)) };
} else {
r_33 = k_strata_kernel_holds_rule_holding_1b376d7c_u_k936ef8f3();
}
r_35 = r_33;
}
__nm_Tstd_Option_e1c79640::C1(__f0) => {
r_35 = t_6;
}
_ => {
__nm_trap();
}
}
}
t_6 = r_35;
t_8 = (t_8).wrapping_add(1u64);
}
r_36 = t_6;
}
_ => {
__nm_trap();
}
}
}
r_37 = r_36;
}
return r_37;
}

pub fn k_strata_kernel_holds_schema_transition_47fcf75e_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_TenantSchema, mut a2: Arc<Vec<Tstrata_types_Check>>, mut a3: Tstrata_types_Output) -> Tstrata_types_TransitionResult {
let mut t_0: Tstd_Option_41bef1c5;
let mut t_1: u64;
let mut t_2: u64;
let mut t_3: Tstrata_types_StateRevision;
let mut t_4: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_5: Tstrata_types_DeltaOp;
let mut t_6: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_7: Tstrata_types_StateDelta;
let mut t_8: Arc<Vec<Tstrata_types_DomainEvent>>;
let mut t_9: Arc<Vec<Tstrata_types_Effect>>;
t_0 = Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C1(a0.f_2.clone())) };
t_1 = a0.f_2.f_0;
t_2 = (t_1).wrapping_add(1u64);
if ((((t_2) < (t_1)) as u8)) != 0 {
__nm_fail("strata.kernel.holds.schema_transition", &*{Arc::new(String::from("u64 overflow"))});
} else {
}
t_3 = Tstrata_types_StateRevision { f_0: t_2 };
t_4 = k_strata_kernel_holds_schema_transition_47fcf75e_u_ke9e9bfe0();
t_5 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(a1)) };
t_6 = { let mut __t = t_4; let __v = t_5; __nm_push("strata.kernel.holds.schema_transition", &mut __t, __v); __t };
t_7 = Tstrata_types_StateDelta { f_0: a0.f_0, f_1: t_0, f_2: t_3, f_3: a0.f_3, f_4: a0.f_4, f_5: t_6 };
t_8 = k_strata_kernel_holds_schema_transition_47fcf75e_u_k69fb1451();
t_9 = k_strata_kernel_holds_schema_transition_47fcf75e_u_k6727ce6c();
return Tstrata_types_TransitionResult { f_0: t_7, f_1: t_8, f_2: t_9, f_3: a2, f_4: a3 };
}

fn k_strata_kernel_holds_schema_transition_47fcf75e_u_k6727ce6c__nm_init() -> Arc<Vec<Tstrata_types_Effect>> {
return Arc::new(Vec::<Tstrata_types_Effect>::new());
}

pub fn k_strata_kernel_holds_schema_transition_47fcf75e_u_k6727ce6c() -> Arc<Vec<Tstrata_types_Effect>> { __nm_konst(9067124675399594280u64, "k_strata_kernel_holds_schema_transition_47fcf75e_u_k6727ce6c", k_strata_kernel_holds_schema_transition_47fcf75e_u_k6727ce6c__nm_init) }

fn k_strata_kernel_holds_schema_transition_47fcf75e_u_k69fb1451__nm_init() -> Arc<Vec<Tstrata_types_DomainEvent>> {
return Arc::new(Vec::<Tstrata_types_DomainEvent>::new());
}

pub fn k_strata_kernel_holds_schema_transition_47fcf75e_u_k69fb1451() -> Arc<Vec<Tstrata_types_DomainEvent>> { __nm_konst(2807833007970813361u64, "k_strata_kernel_holds_schema_transition_47fcf75e_u_k69fb1451", k_strata_kernel_holds_schema_transition_47fcf75e_u_k69fb1451__nm_init) }

fn k_strata_kernel_holds_schema_transition_47fcf75e_u_ke9e9bfe0__nm_init() -> Arc<Vec<Tstrata_types_DeltaOp>> {
return Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
}

pub fn k_strata_kernel_holds_schema_transition_47fcf75e_u_ke9e9bfe0() -> Arc<Vec<Tstrata_types_DeltaOp>> { __nm_konst(6888865830219886089u64, "k_strata_kernel_holds_schema_transition_47fcf75e_u_ke9e9bfe0", k_strata_kernel_holds_schema_transition_47fcf75e_u_ke9e9bfe0__nm_init) }

pub fn k_strata_kernel_holds_witness_52016e7b_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_HeldChange) -> Tstrata_types_Result_97c8c0c9 {
let mut r_143: Tstrata_types_Result_97c8c0c9;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_HeldChange::C0(__f0, __f1, __f2) => {
let mut v_0: Tstrata_types_TenantOperationId;
let mut v_1: Tstd_Map_7ba94ddd;
v_0 = __f0;
v_1 = __f1;
r_143 = k_strata_kernel_holds_witness_52016e7b_u_o0(a0, v_0, v_1);
}
__nm_Tstrata_types_HeldChange::C1(__f0, __f1) => {
let mut v_47: Tstrata_types_PrincipalId;
v_47 = __f0;
r_143 = k_strata_kernel_holds_witness_52016e7b_u_o1(a0, v_47);
}
__nm_Tstrata_types_HeldChange::C2(__f0, __f1) => {
let mut v_60: Tstrata_types_PrincipalId;
v_60 = __f0;
r_143 = k_strata_kernel_holds_witness_52016e7b_u_o2(a0, v_60);
}
__nm_Tstrata_types_HeldChange::C3(__f0, __f1) => {
let mut v_73: Tstrata_types_TeamId;
v_73 = __f0;
r_143 = k_strata_kernel_holds_witness_52016e7b_u_o3(a0, v_73);
}
__nm_Tstrata_types_HeldChange::C4(__f0, __f1) => {
let mut v_86: Tstrata_types_TeamId;
v_86 = __f0;
r_143 = k_strata_kernel_holds_witness_52016e7b_u_o4(a0, v_86);
}
__nm_Tstrata_types_HeldChange::C5(__f0, __f1) => {
let mut v_99: Tstrata_types_TeamId;
v_99 = __f0;
r_143 = k_strata_kernel_holds_witness_52016e7b_u_o5(a0, v_99);
}
__nm_Tstrata_types_HeldChange::C6(__f0, __f1) => {
let mut v_112: Tstrata_types_TeamId;
v_112 = __f0;
r_143 = k_strata_kernel_holds_witness_52016e7b_u_o6(a0, v_112);
}
__nm_Tstrata_types_HeldChange::C7(__f0, __f1, __f2) => {
let mut v_125: Tstrata_types_InvitationId;
v_125 = __f0;
r_143 = k_strata_kernel_holds_witness_52016e7b_u_o7(a0, v_125);
}
__nm_Tstrata_types_HeldChange::C8(__f0, __f1, __f2, __f3, __f4) => {
r_143 = k_strata_kernel_holds_witness_52016e7b_u_k0e80542d();
}
_ => {
__nm_trap();
}
}
}
return r_143;
}

fn k_strata_kernel_holds_witness_52016e7b_u_k0e80542d__nm_init() -> Tstrata_types_Result_97c8c0c9 {
let mut t_0: Tstd_Map_3e2222ea;
let mut t_1: Tstrata_types_Json;
t_0 = k_std_map_empty_0cbb3f3c();
t_1 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_0)) };
return Tstrata_types_Result_97c8c0c9 { v: Arc::new(__nm_Tstrata_types_Result_97c8c0c9::C0(t_1)) };
}

pub fn k_strata_kernel_holds_witness_52016e7b_u_k0e80542d() -> Tstrata_types_Result_97c8c0c9 { __nm_konst(5829223060887114932u64, "k_strata_kernel_holds_witness_52016e7b_u_k0e80542d", k_strata_kernel_holds_witness_52016e7b_u_k0e80542d__nm_init) }

fn k_strata_kernel_holds_witness_52016e7b_u_k27d39862__nm_init() -> Tstrata_types_Result_10f6ef81 {
let mut t_0: Tstd_Option_dc91a3d8;
t_0 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
return Tstrata_types_Result_10f6ef81 { v: Arc::new(__nm_Tstrata_types_Result_10f6ef81::C0(t_0)) };
}

pub fn k_strata_kernel_holds_witness_52016e7b_u_k27d39862() -> Tstrata_types_Result_10f6ef81 { __nm_konst(16257457478320008641u64, "k_strata_kernel_holds_witness_52016e7b_u_k27d39862", k_strata_kernel_holds_witness_52016e7b_u_k27d39862__nm_init) }

fn k_strata_kernel_holds_witness_52016e7b_u_k52b1b350__nm_init() -> Arc<String> {
return Arc::new(String::from("subject"));
}

pub fn k_strata_kernel_holds_witness_52016e7b_u_k52b1b350() -> Arc<String> { __nm_konst(8478749892050406477u64, "k_strata_kernel_holds_witness_52016e7b_u_k52b1b350", k_strata_kernel_holds_witness_52016e7b_u_k52b1b350__nm_init) }

fn k_strata_kernel_holds_witness_52016e7b_u_k5969b538__nm_init() -> Arc<String> {
return Arc::new(String::from("taken"));
}

pub fn k_strata_kernel_holds_witness_52016e7b_u_k5969b538() -> Arc<String> { __nm_konst(5024697291738267629u64, "k_strata_kernel_holds_witness_52016e7b_u_k5969b538", k_strata_kernel_holds_witness_52016e7b_u_k5969b538__nm_init) }

fn k_strata_kernel_holds_witness_52016e7b_u_k768dcad7__nm_init() -> Tstd_Option_113152d7 {
return Tstd_Option_113152d7 { v: Arc::new(__nm_Tstd_Option_113152d7::C0) };
}

pub fn k_strata_kernel_holds_witness_52016e7b_u_k768dcad7() -> Tstd_Option_113152d7 { __nm_konst(4816953028864305596u64, "k_strata_kernel_holds_witness_52016e7b_u_k768dcad7", k_strata_kernel_holds_witness_52016e7b_u_k768dcad7__nm_init) }

fn k_strata_kernel_holds_witness_52016e7b_u_ka83d4976__nm_init() -> Arc<String> {
return Arc::new(String::from("team"));
}

pub fn k_strata_kernel_holds_witness_52016e7b_u_ka83d4976() -> Arc<String> { __nm_konst(12245306293965579728u64, "k_strata_kernel_holds_witness_52016e7b_u_ka83d4976", k_strata_kernel_holds_witness_52016e7b_u_ka83d4976__nm_init) }

fn k_strata_kernel_holds_witness_52016e7b_u_kad76dd54__nm_init() -> Tstd_Option_dc91a3d8 {
return Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}

pub fn k_strata_kernel_holds_witness_52016e7b_u_kad76dd54() -> Tstd_Option_dc91a3d8 { __nm_konst(3953446054356317760u64, "k_strata_kernel_holds_witness_52016e7b_u_kad76dd54", k_strata_kernel_holds_witness_52016e7b_u_kad76dd54__nm_init) }

fn k_strata_kernel_holds_witness_52016e7b_u_ke59efc4c__nm_init() -> Arc<String> {
return Arc::new(String::from("operation"));
}

pub fn k_strata_kernel_holds_witness_52016e7b_u_ke59efc4c() -> Arc<String> { __nm_konst(9674710588945017307u64, "k_strata_kernel_holds_witness_52016e7b_u_ke59efc4c", k_strata_kernel_holds_witness_52016e7b_u_ke59efc4c__nm_init) }

fn k_strata_kernel_holds_witness_52016e7b_u_kecf9e408__nm_init() -> Arc<String> {
return Arc::new(String::from("roles"));
}

pub fn k_strata_kernel_holds_witness_52016e7b_u_kecf9e408() -> Arc<String> { __nm_konst(9104258452920842664u64, "k_strata_kernel_holds_witness_52016e7b_u_kecf9e408", k_strata_kernel_holds_witness_52016e7b_u_kecf9e408__nm_init) }

fn k_strata_kernel_holds_witness_52016e7b_u_kf72cd9db__nm_init() -> Tstd_Option_f234e490 {
return Tstd_Option_f234e490 { v: Arc::new(__nm_Tstd_Option_f234e490::C0) };
}

pub fn k_strata_kernel_holds_witness_52016e7b_u_kf72cd9db() -> Tstd_Option_f234e490 { __nm_konst(2346478319246060487u64, "k_strata_kernel_holds_witness_52016e7b_u_kf72cd9db", k_strata_kernel_holds_witness_52016e7b_u_kf72cd9db__nm_init) }

pub fn k_strata_kernel_holds_witness_52016e7b_u_o0(mut a0: Tstrata_kernel_rules_Lookup, mut v_0: Tstrata_types_TenantOperationId, mut v_1: Tstd_Map_7ba94ddd) -> Tstrata_types_Result_97c8c0c9 {
let mut t_3: Tstrata_types_TenantSchema;
let mut r_6: Tstd_Option_113152d7;
let mut r_27: Tstrata_types_Result_10f6ef81;
let mut r_46: Tstrata_types_Result_97c8c0c9;
let mut r_143: Tstrata_types_Result_97c8c0c9;
t_3 = a0.f_0.f_5.clone();
{ let __nm_s = t_3.f_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_6 = k_strata_kernel_holds_witness_52016e7b_u_k768dcad7();
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
let mut v_4: Tstd_Map_4319e4a8;
let mut t_5: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>;
v_4 = __f0;
t_5 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
r_6 = k_std_map_get_086d788b_u(t_5, v_4, v_0.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_113152d7::C0 => {
r_27 = k_strata_kernel_holds_witness_52016e7b_u_k27d39862();
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
let mut v_7: Tstrata_types_TenantOperationDef;
let mut r_26: Tstrata_types_Result_10f6ef81;
v_7 = __f0;
{ let __nm_s = v_7.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_36a743c9::C0 => {
r_26 = k_strata_kernel_holds_witness_52016e7b_u_k27d39862();
}
__nm_Tstd_Option_36a743c9::C1(__f0) => {
let mut v_8: Tstrata_types_TenantOperationSubject;
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_10: Tstd_Option_c822ccc5;
let mut r_25: Tstrata_types_Result_10f6ef81;
v_8 = __f0;
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_std_map_get_ede6dc89_u(t_9, v_1, v_8.f_1);
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_25 = k_strata_kernel_holds_witness_52016e7b_u_k27d39862();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_11: Tstrata_types_Value;
let mut r_24: Tstrata_types_Result_10f6ef81;
v_11 = __f0;
{ let __nm_s = v_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_16: Tstrata_types_RecordId;
let mut t_17: Tstrata_types_Result_0fb4ac60;
let mut r_22: Tstrata_types_Result_10f6ef81;
v_16 = __f0;
t_17 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a0.clone(), v_8.f_0, v_16);
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
let mut v_18: Tstd_Option_f8e46209;
let mut r_20: Tstd_Option_dc91a3d8;
v_18 = __f0;
{ let __nm_s = v_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_20 = k_strata_kernel_holds_witness_52016e7b_u_kad76dd54();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_19: Tstrata_types_Record;
v_19 = __f0;
r_20 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(v_19.f_2)) };
}
_ => {
__nm_trap();
}
}
}
r_22 = Tstrata_types_Result_10f6ef81 { v: Arc::new(__nm_Tstrata_types_Result_10f6ef81::C0(r_20)) };
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
let mut v_21: Tstrata_types_DomainError;
v_21 = __f0;
r_22 = Tstrata_types_Result_10f6ef81 { v: Arc::new(__nm_Tstrata_types_Result_10f6ef81::C1(v_21)) };
}
_ => {
__nm_trap();
}
}
}
r_24 = r_22;
}
_ => {
r_24 = k_strata_kernel_holds_witness_52016e7b_u_k27d39862();
}
}
}
r_25 = r_24;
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
r_27 = r_26;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_10f6ef81::C0(__f0) => {
let mut v_28: Tstd_Option_dc91a3d8;
let mut t_29: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_30: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_31: Tstd_Map_3e2222ea;
let mut t_32: Arc<String>;
let mut t_33: Arc<dyn Fn(Tstrata_types_TenantOperationDef) -> Tstrata_types_Json>;
let mut t_34: Tstrata_types_TenantSchema;
let mut r_37: Tstd_Option_113152d7;
let mut t_38: Tstrata_types_Json;
let mut t_39: Tstd_Map_3e2222ea;
let mut t_40: Arc<String>;
let mut t_41: Arc<dyn Fn(u64) -> Tstrata_types_Json>;
let mut t_42: Tstrata_types_Json;
let mut t_43: Tstd_Map_3e2222ea;
let mut t_44: Tstrata_types_Json;
v_28 = __f0;
t_29 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_30 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_31 = k_std_map_empty_0cbb3f3c();
t_32 = k_strata_kernel_holds_witness_52016e7b_u_ke59efc4c();
t_33 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationDef| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_98c2ba6f(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationDef) -> Tstrata_types_Json>) };
t_34 = a0.f_0.f_5;
{ let __nm_s = t_34.f_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_37 = k_strata_kernel_holds_witness_52016e7b_u_k768dcad7();
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
let mut v_35: Tstd_Map_4319e4a8;
let mut t_36: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>;
v_35 = __f0;
t_36 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
r_37 = k_std_map_get_086d788b_u(t_36, v_35, v_0);
}
_ => {
__nm_trap();
}
}
}
t_38 = k_strata_kernel_json_option_6232c0f8_u(t_33, r_37);
t_39 = k_std_map_insert_a965dc39_u(t_30, t_31, t_32, t_38);
t_40 = k_strata_kernel_holds_witness_52016e7b_u_k52b1b350();
t_41 = { (Arc::new(move |_a0: u64| -> Tstrata_types_Json { k_strata_kernel_json_u64_08c95e84(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>) };
t_42 = k_strata_kernel_json_option_9f9e26de_u(t_41, v_28);
t_43 = k_std_map_insert_a965dc39_u(t_29, t_39, t_40, t_42);
t_44 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_43)) };
r_46 = Tstrata_types_Result_97c8c0c9 { v: Arc::new(__nm_Tstrata_types_Result_97c8c0c9::C0(t_44)) };
}
__nm_Tstrata_types_Result_10f6ef81::C1(__f0) => {
let mut v_45: Tstrata_types_DomainError;
v_45 = __f0;
r_46 = Tstrata_types_Result_97c8c0c9 { v: Arc::new(__nm_Tstrata_types_Result_97c8c0c9::C1(v_45)) };
}
_ => {
__nm_trap();
}
}
}
r_143 = r_46;
return r_143;
}

pub fn k_strata_kernel_holds_witness_52016e7b_u_o1(mut a0: Tstrata_kernel_rules_Lookup, mut v_47: Tstrata_types_PrincipalId) -> Tstrata_types_Result_97c8c0c9 {
let mut t_49: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_50: Tstd_Map_3e2222ea;
let mut t_51: Arc<String>;
let mut t_52: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>;
let mut t_53: Arc<dyn Fn(Tstd_Set_a4e5261e) -> Tstrata_types_Json>;
let mut t_54: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_55: Tstd_Map_b4c7e4e8;
let mut t_56: Tstd_Option_c3522f9c;
let mut t_57: Tstrata_types_Json;
let mut t_58: Tstd_Map_3e2222ea;
let mut t_59: Tstrata_types_Json;
let mut r_143: Tstrata_types_Result_97c8c0c9;
t_49 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_50 = k_std_map_empty_0cbb3f3c();
t_51 = k_strata_kernel_holds_witness_52016e7b_u_kecf9e408();
t_52 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Tstrata_types_Json { k_strata_kernel_json_types_RoleId_1a2b3752(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>) };
t_53 = k_strata_kernel_json_set_31bb4736(t_52);
t_54 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_55 = a0.f_0.f_6;
t_56 = k_std_map_get_30473c54_u(t_54, t_55, v_47);
t_57 = k_strata_kernel_json_option_0da92973_u(t_53, t_56);
t_58 = k_std_map_insert_a965dc39_u(t_49, t_50, t_51, t_57);
t_59 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_58)) };
r_143 = Tstrata_types_Result_97c8c0c9 { v: Arc::new(__nm_Tstrata_types_Result_97c8c0c9::C0(t_59)) };
return r_143;
}

pub fn k_strata_kernel_holds_witness_52016e7b_u_o2(mut a0: Tstrata_kernel_rules_Lookup, mut v_60: Tstrata_types_PrincipalId) -> Tstrata_types_Result_97c8c0c9 {
let mut t_62: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_63: Tstd_Map_3e2222ea;
let mut t_64: Arc<String>;
let mut t_65: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>;
let mut t_66: Arc<dyn Fn(Tstd_Set_a4e5261e) -> Tstrata_types_Json>;
let mut t_67: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_68: Tstd_Map_b4c7e4e8;
let mut t_69: Tstd_Option_c3522f9c;
let mut t_70: Tstrata_types_Json;
let mut t_71: Tstd_Map_3e2222ea;
let mut t_72: Tstrata_types_Json;
let mut r_143: Tstrata_types_Result_97c8c0c9;
t_62 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_63 = k_std_map_empty_0cbb3f3c();
t_64 = k_strata_kernel_holds_witness_52016e7b_u_kecf9e408();
t_65 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Tstrata_types_Json { k_strata_kernel_json_types_RoleId_1a2b3752(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>) };
t_66 = k_strata_kernel_json_set_31bb4736(t_65);
t_67 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_68 = a0.f_0.f_6;
t_69 = k_std_map_get_30473c54_u(t_67, t_68, v_60);
t_70 = k_strata_kernel_json_option_0da92973_u(t_66, t_69);
t_71 = k_std_map_insert_a965dc39_u(t_62, t_63, t_64, t_70);
t_72 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_71)) };
r_143 = Tstrata_types_Result_97c8c0c9 { v: Arc::new(__nm_Tstrata_types_Result_97c8c0c9::C0(t_72)) };
return r_143;
}

pub fn k_strata_kernel_holds_witness_52016e7b_u_o3(mut a0: Tstrata_kernel_rules_Lookup, mut v_73: Tstrata_types_TeamId) -> Tstrata_types_Result_97c8c0c9 {
let mut t_75: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_76: Tstd_Map_3e2222ea;
let mut t_77: Arc<String>;
let mut t_78: Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json>;
let mut t_79: Tstrata_types_TenantSchema;
let mut r_82: Tstd_Option_f234e490;
let mut t_83: Tstrata_types_Json;
let mut t_84: Tstd_Map_3e2222ea;
let mut t_85: Tstrata_types_Json;
let mut r_143: Tstrata_types_Result_97c8c0c9;
t_75 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_76 = k_std_map_empty_0cbb3f3c();
t_77 = k_strata_kernel_holds_witness_52016e7b_u_ka83d4976();
t_78 = { (Arc::new(move |_a0: Tstrata_types_TeamDef| -> Tstrata_types_Json { k_strata_kernel_json_types_TeamDef_841579b8(_a0) }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json>) };
t_79 = a0.f_0.f_5;
{ let __nm_s = t_79.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c530722e::C0 => {
r_82 = k_strata_kernel_holds_witness_52016e7b_u_kf72cd9db();
}
__nm_Tstd_Option_c530722e::C1(__f0) => {
let mut v_80: Tstd_Map_190c4ff7;
let mut t_81: Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>;
v_80 = __f0;
t_81 = { (Arc::new(move |_a0: Tstrata_types_TeamId| -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering> { k_strata_types_TeamId_cmp_a2d988ce(_a0) }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>) };
r_82 = k_std_map_get_16f7a146_u(t_81, v_80, v_73);
}
_ => {
__nm_trap();
}
}
}
t_83 = k_strata_kernel_json_option_b6d06282_u(t_78, r_82);
t_84 = k_std_map_insert_a965dc39_u(t_75, t_76, t_77, t_83);
t_85 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_84)) };
r_143 = Tstrata_types_Result_97c8c0c9 { v: Arc::new(__nm_Tstrata_types_Result_97c8c0c9::C0(t_85)) };
return r_143;
}

pub fn k_strata_kernel_holds_witness_52016e7b_u_o4(mut a0: Tstrata_kernel_rules_Lookup, mut v_86: Tstrata_types_TeamId) -> Tstrata_types_Result_97c8c0c9 {
let mut t_88: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_89: Tstd_Map_3e2222ea;
let mut t_90: Arc<String>;
let mut t_91: Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json>;
let mut t_92: Tstrata_types_TenantSchema;
let mut r_95: Tstd_Option_f234e490;
let mut t_96: Tstrata_types_Json;
let mut t_97: Tstd_Map_3e2222ea;
let mut t_98: Tstrata_types_Json;
let mut r_143: Tstrata_types_Result_97c8c0c9;
t_88 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_89 = k_std_map_empty_0cbb3f3c();
t_90 = k_strata_kernel_holds_witness_52016e7b_u_ka83d4976();
t_91 = { (Arc::new(move |_a0: Tstrata_types_TeamDef| -> Tstrata_types_Json { k_strata_kernel_json_types_TeamDef_841579b8(_a0) }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json>) };
t_92 = a0.f_0.f_5;
{ let __nm_s = t_92.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c530722e::C0 => {
r_95 = k_strata_kernel_holds_witness_52016e7b_u_kf72cd9db();
}
__nm_Tstd_Option_c530722e::C1(__f0) => {
let mut v_93: Tstd_Map_190c4ff7;
let mut t_94: Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>;
v_93 = __f0;
t_94 = { (Arc::new(move |_a0: Tstrata_types_TeamId| -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering> { k_strata_types_TeamId_cmp_a2d988ce(_a0) }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>) };
r_95 = k_std_map_get_16f7a146_u(t_94, v_93, v_86);
}
_ => {
__nm_trap();
}
}
}
t_96 = k_strata_kernel_json_option_b6d06282_u(t_91, r_95);
t_97 = k_std_map_insert_a965dc39_u(t_88, t_89, t_90, t_96);
t_98 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_97)) };
r_143 = Tstrata_types_Result_97c8c0c9 { v: Arc::new(__nm_Tstrata_types_Result_97c8c0c9::C0(t_98)) };
return r_143;
}

pub fn k_strata_kernel_holds_witness_52016e7b_u_o5(mut a0: Tstrata_kernel_rules_Lookup, mut v_99: Tstrata_types_TeamId) -> Tstrata_types_Result_97c8c0c9 {
let mut t_101: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_102: Tstd_Map_3e2222ea;
let mut t_103: Arc<String>;
let mut t_104: Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json>;
let mut t_105: Tstrata_types_TenantSchema;
let mut r_108: Tstd_Option_f234e490;
let mut t_109: Tstrata_types_Json;
let mut t_110: Tstd_Map_3e2222ea;
let mut t_111: Tstrata_types_Json;
let mut r_143: Tstrata_types_Result_97c8c0c9;
t_101 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_102 = k_std_map_empty_0cbb3f3c();
t_103 = k_strata_kernel_holds_witness_52016e7b_u_ka83d4976();
t_104 = { (Arc::new(move |_a0: Tstrata_types_TeamDef| -> Tstrata_types_Json { k_strata_kernel_json_types_TeamDef_841579b8(_a0) }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json>) };
t_105 = a0.f_0.f_5;
{ let __nm_s = t_105.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c530722e::C0 => {
r_108 = k_strata_kernel_holds_witness_52016e7b_u_kf72cd9db();
}
__nm_Tstd_Option_c530722e::C1(__f0) => {
let mut v_106: Tstd_Map_190c4ff7;
let mut t_107: Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>;
v_106 = __f0;
t_107 = { (Arc::new(move |_a0: Tstrata_types_TeamId| -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering> { k_strata_types_TeamId_cmp_a2d988ce(_a0) }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>) };
r_108 = k_std_map_get_16f7a146_u(t_107, v_106, v_99);
}
_ => {
__nm_trap();
}
}
}
t_109 = k_strata_kernel_json_option_b6d06282_u(t_104, r_108);
t_110 = k_std_map_insert_a965dc39_u(t_101, t_102, t_103, t_109);
t_111 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_110)) };
r_143 = Tstrata_types_Result_97c8c0c9 { v: Arc::new(__nm_Tstrata_types_Result_97c8c0c9::C0(t_111)) };
return r_143;
}

pub fn k_strata_kernel_holds_witness_52016e7b_u_o6(mut a0: Tstrata_kernel_rules_Lookup, mut v_112: Tstrata_types_TeamId) -> Tstrata_types_Result_97c8c0c9 {
let mut t_114: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_115: Tstd_Map_3e2222ea;
let mut t_116: Arc<String>;
let mut t_117: Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json>;
let mut t_118: Tstrata_types_TenantSchema;
let mut r_121: Tstd_Option_f234e490;
let mut t_122: Tstrata_types_Json;
let mut t_123: Tstd_Map_3e2222ea;
let mut t_124: Tstrata_types_Json;
let mut r_143: Tstrata_types_Result_97c8c0c9;
t_114 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_115 = k_std_map_empty_0cbb3f3c();
t_116 = k_strata_kernel_holds_witness_52016e7b_u_ka83d4976();
t_117 = { (Arc::new(move |_a0: Tstrata_types_TeamDef| -> Tstrata_types_Json { k_strata_kernel_json_types_TeamDef_841579b8(_a0) }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json>) };
t_118 = a0.f_0.f_5;
{ let __nm_s = t_118.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c530722e::C0 => {
r_121 = k_strata_kernel_holds_witness_52016e7b_u_kf72cd9db();
}
__nm_Tstd_Option_c530722e::C1(__f0) => {
let mut v_119: Tstd_Map_190c4ff7;
let mut t_120: Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>;
v_119 = __f0;
t_120 = { (Arc::new(move |_a0: Tstrata_types_TeamId| -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering> { k_strata_types_TeamId_cmp_a2d988ce(_a0) }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>) };
r_121 = k_std_map_get_16f7a146_u(t_120, v_119, v_112);
}
_ => {
__nm_trap();
}
}
}
t_122 = k_strata_kernel_json_option_b6d06282_u(t_117, r_121);
t_123 = k_std_map_insert_a965dc39_u(t_114, t_115, t_116, t_122);
t_124 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_123)) };
r_143 = Tstrata_types_Result_97c8c0c9 { v: Arc::new(__nm_Tstrata_types_Result_97c8c0c9::C0(t_124)) };
return r_143;
}

pub fn k_strata_kernel_holds_witness_52016e7b_u_o7(mut a0: Tstrata_kernel_rules_Lookup, mut v_125: Tstrata_types_InvitationId) -> Tstrata_types_Result_97c8c0c9 {
let mut t_128: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_129: Tstd_Map_3e2222ea;
let mut t_130: Arc<String>;
let mut t_131: Tstrata_types_TenantSchema;
let mut r_134: u8;
let mut t_135: Tstrata_types_Json;
let mut t_136: Tstd_Map_3e2222ea;
let mut t_137: Tstrata_types_Json;
let mut r_143: Tstrata_types_Result_97c8c0c9;
t_128 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_129 = k_std_map_empty_0cbb3f3c();
t_130 = k_strata_kernel_holds_witness_52016e7b_u_k5969b538();
t_131 = a0.f_0.f_5;
{ let __nm_s = t_131.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e14a480e::C0 => {
r_134 = 0u8;
}
__nm_Tstd_Option_e14a480e::C1(__f0) => {
let mut v_132: Tstd_Map_ba2d27d0;
let mut t_133: Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>;
v_132 = __f0;
t_133 = { (Arc::new(move |_a0: Tstrata_types_InvitationId| -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering> { k_strata_types_InvitationId_cmp_faf3d958(_a0) }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>) };
r_134 = k_std_map_has_bcf68d4e_u(t_133, v_132, v_125);
}
_ => {
__nm_trap();
}
}
}
t_135 = k_strata_kernel_json_bool_34b91b0e(r_134);
t_136 = k_std_map_insert_a965dc39_u(t_128, t_129, t_130, t_135);
t_137 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_136)) };
r_143 = Tstrata_types_Result_97c8c0c9 { v: Arc::new(__nm_Tstrata_types_Result_97c8c0c9::C0(t_137)) };
return r_143;
}

pub fn k_strata_kernel_json_key_6b191010(mut a0: Tstrata_types_Json) -> Arc<String> {
let mut r_9: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut r_0: Arc<String>;
__nm_fail("strata.kernel.json.key", &*{Arc::new(String::from("key must be a string"))});
r_9 = r_0;
}
__nm_Tstrata_types_Json::C1(__f0) => {
let mut r_2: Arc<String>;
__nm_fail("strata.kernel.json.key", &*{Arc::new(String::from("key must be a string"))});
r_9 = r_2;
}
__nm_Tstrata_types_Json::C2(__f0) => {
let mut v_3: Arc<String>;
v_3 = __f0;
r_9 = v_3;
}
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_4: Arc<String>;
v_4 = __f0;
r_9 = v_4;
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut r_6: Arc<String>;
__nm_fail("strata.kernel.json.key", &*{Arc::new(String::from("key must be a string"))});
r_9 = r_6;
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut r_8: Arc<String>;
__nm_fail("strata.kernel.json.key", &*{Arc::new(String::from("key must be a string"))});
r_9 = r_8;
}
_ => {
__nm_trap();
}
}
}
return r_9;
}

pub fn k_strata_kernel_json_map_089c358e_u(mut a0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>, mut a2: Tstd_Map_7ba94ddd) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_21f6e423>>;
let mut t_1: Tstd_Map_3e2222ea;
let mut t_2: Tstd_Map_3e2222ea;
let mut t_4: u64;
let mut t_5: u64;
t_0 = k_std_map_entries_a322c2ae(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
let mut t_3: Tstd_Tuple2_21f6e423;
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_8: Tstrata_types_Json;
let mut t_9: Arc<String>;
let mut t_10: Tstrata_types_Json;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_8 = (&*(a0.clone()))(t_3.f_0);
t_9 = k_strata_kernel_json_key_6b191010(t_8);
t_10 = (&*(a1.clone()))(t_3.f_1);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_9, t_10);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_map_4ec21cea_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>, mut a2: Tstd_Map_43abfc77) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>;
let mut t_1: Tstd_Map_3e2222ea;
let mut t_2: Tstd_Map_3e2222ea;
let mut t_4: u64;
let mut t_5: u64;
t_0 = k_std_map_entries_72a575c4(a2);
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.json.map");
let mut t_3: Tstd_Tuple2_a2ca5eaf;
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_8: Tstrata_types_Json;
let mut t_9: Arc<String>;
let mut t_10: Tstrata_types_Json;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_8 = (&*(a0.clone()))(t_3.f_0);
t_9 = k_strata_kernel_json_key_6b191010(t_8);
t_10 = (&*(a1.clone()))(t_3.f_1);
t_2 = k_std_map_insert_a965dc39_u(t_7, t_2, t_9, t_10);
t_4 = (t_4).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_2)) };
}

pub fn k_strata_kernel_json_types_AgentPolicy_768f4c28(mut a0: Tstrata_types_AgentPolicy) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AgentPolicy::C0 => {
r_0 = k_strata_kernel_json_types_AgentPolicy_768f4c28_kfa579ba8();
}
__nm_Tstrata_types_AgentPolicy::C1 => {
r_0 = k_strata_kernel_json_types_AgentPolicy_768f4c28_ka1df3bba();
}
__nm_Tstrata_types_AgentPolicy::C2 => {
r_0 = k_strata_kernel_json_types_AgentPolicy_768f4c28_k8ceb474a();
}
__nm_Tstrata_types_AgentPolicy::C3 => {
r_0 = k_strata_kernel_json_types_AgentPolicy_768f4c28_ke629cdb1();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_AgentPolicy_768f4c28_k8ceb474a__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("approval")))) };
}

pub fn k_strata_kernel_json_types_AgentPolicy_768f4c28_k8ceb474a() -> Tstrata_types_Json { __nm_konst(7972350479640009284u64, "k_strata_kernel_json_types_AgentPolicy_768f4c28_k8ceb474a", k_strata_kernel_json_types_AgentPolicy_768f4c28_k8ceb474a__nm_init) }

fn k_strata_kernel_json_types_AgentPolicy_768f4c28_ka1df3bba__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("preview")))) };
}

pub fn k_strata_kernel_json_types_AgentPolicy_768f4c28_ka1df3bba() -> Tstrata_types_Json { __nm_konst(2783855619132504499u64, "k_strata_kernel_json_types_AgentPolicy_768f4c28_ka1df3bba", k_strata_kernel_json_types_AgentPolicy_768f4c28_ka1df3bba__nm_init) }

fn k_strata_kernel_json_types_AgentPolicy_768f4c28_ke629cdb1__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("deny")))) };
}

pub fn k_strata_kernel_json_types_AgentPolicy_768f4c28_ke629cdb1() -> Tstrata_types_Json { __nm_konst(10880040228126625402u64, "k_strata_kernel_json_types_AgentPolicy_768f4c28_ke629cdb1", k_strata_kernel_json_types_AgentPolicy_768f4c28_ke629cdb1__nm_init) }

fn k_strata_kernel_json_types_AgentPolicy_768f4c28_kfa579ba8__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("direct")))) };
}

pub fn k_strata_kernel_json_types_AgentPolicy_768f4c28_kfa579ba8() -> Tstrata_types_Json { __nm_konst(16527553820152265624u64, "k_strata_kernel_json_types_AgentPolicy_768f4c28_kfa579ba8", k_strata_kernel_json_types_AgentPolicy_768f4c28_kfa579ba8__nm_init) }

pub fn k_strata_kernel_json_types_BranchTest_f5c6328b(mut a0: Tstrata_types_BranchTest) -> Tstrata_types_Json {
let mut r_22: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_BranchTest::C0(__f0) => {
let mut v_0: Arc<String>;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Tstd_Map_3e2222ea;
let mut t_3: Arc<String>;
let mut x_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_6: Arc<String>;
let mut t_7: Tstrata_types_Json;
let mut x_8: Tstd_Map_3e2222ea;
let mut t_9: Tstrata_types_Json;
let mut t_10: Tstd_Map_3e2222ea;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_std_map_empty_0cbb3f3c();
t_3 = k_strata_kernel_json_types_BranchTest_f5c6328b_k3ae6a52f();
x_4 = k_std_map_empty_0cbb3f3c();
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_BranchTest_f5c6328b_k646f95b4();
t_7 = k_strata_kernel_json_str_a5e0b490(v_0);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
t_9 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_8)) };
t_10 = k_std_map_insert_a965dc39_u(t_1, t_2, t_3, t_9);
r_22 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_10)) };
}
__nm_Tstrata_types_BranchTest::C1(__f0) => {
let mut v_11: Tstrata_types_Expr;
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_13: Tstd_Map_3e2222ea;
let mut t_14: Arc<String>;
let mut x_15: Tstd_Map_3e2222ea;
let mut t_16: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_17: Arc<String>;
let mut t_18: Tstrata_types_Json;
let mut x_19: Tstd_Map_3e2222ea;
let mut t_20: Tstrata_types_Json;
let mut t_21: Tstd_Map_3e2222ea;
v_11 = __f0;
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = k_std_map_empty_0cbb3f3c();
t_14 = k_strata_kernel_json_types_BranchTest_f5c6328b_kdd4eb4d4();
x_15 = k_std_map_empty_0cbb3f3c();
t_16 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_17 = k_strata_kernel_json_types_BranchTest_f5c6328b_k09a07b5b();
t_18 = k_strata_kernel_json_types_Expr_91450e05(v_11);
x_19 = k_std_map_insert_a965dc39_u(t_16, x_15, t_17, t_18);
t_20 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_19)) };
t_21 = k_std_map_insert_a965dc39_u(t_12, t_13, t_14, t_20);
r_22 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_21)) };
}
_ => {
__nm_trap();
}
}
}
return r_22;
}

fn k_strata_kernel_json_types_BranchTest_f5c6328b_k09a07b5b__nm_init() -> Arc<String> {
return Arc::new(String::from("expr"));
}

pub fn k_strata_kernel_json_types_BranchTest_f5c6328b_k09a07b5b() -> Arc<String> { __nm_konst(7437219311920725292u64, "k_strata_kernel_json_types_BranchTest_f5c6328b_k09a07b5b", k_strata_kernel_json_types_BranchTest_f5c6328b_k09a07b5b__nm_init) }

fn k_strata_kernel_json_types_BranchTest_f5c6328b_k3ae6a52f__nm_init() -> Arc<String> {
return Arc::new(String::from("Found"));
}

pub fn k_strata_kernel_json_types_BranchTest_f5c6328b_k3ae6a52f() -> Arc<String> { __nm_konst(6599962456768659343u64, "k_strata_kernel_json_types_BranchTest_f5c6328b_k3ae6a52f", k_strata_kernel_json_types_BranchTest_f5c6328b_k3ae6a52f__nm_init) }

fn k_strata_kernel_json_types_BranchTest_f5c6328b_k646f95b4__nm_init() -> Arc<String> {
return Arc::new(String::from("binding"));
}

pub fn k_strata_kernel_json_types_BranchTest_f5c6328b_k646f95b4() -> Arc<String> { __nm_konst(5614988344795443520u64, "k_strata_kernel_json_types_BranchTest_f5c6328b_k646f95b4", k_strata_kernel_json_types_BranchTest_f5c6328b_k646f95b4__nm_init) }

fn k_strata_kernel_json_types_BranchTest_f5c6328b_kdd4eb4d4__nm_init() -> Arc<String> {
return Arc::new(String::from("Condition"));
}

pub fn k_strata_kernel_json_types_BranchTest_f5c6328b_kdd4eb4d4() -> Arc<String> { __nm_konst(13693495611524283095u64, "k_strata_kernel_json_types_BranchTest_f5c6328b_kdd4eb4d4", k_strata_kernel_json_types_BranchTest_f5c6328b_kdd4eb4d4__nm_init) }

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7(mut a0: Tstrata_types_HeldChange) -> Tstrata_types_Json {
let mut r_174: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_HeldChange::C0(__f0, __f1, __f2) => {
let mut v_0: Tstrata_types_TenantOperationId;
let mut v_1: Tstd_Map_7ba94ddd;
let mut v_2: Arc<String>;
v_0 = __f0;
v_1 = __f1;
v_2 = __f2;
r_174 = k_strata_kernel_json_types_HeldChange_dcea72e7_o0(v_0, v_1, v_2);
}
__nm_Tstrata_types_HeldChange::C1(__f0, __f1) => {
let mut v_23: Tstrata_types_PrincipalId;
let mut v_24: Tstrata_types_RoleId;
v_23 = __f0;
v_24 = __f1;
r_174 = k_strata_kernel_json_types_HeldChange_dcea72e7_o1(v_23, v_24);
}
__nm_Tstrata_types_HeldChange::C2(__f0, __f1) => {
let mut v_39: Tstrata_types_PrincipalId;
let mut v_40: Tstrata_types_RoleId;
v_39 = __f0;
v_40 = __f1;
r_174 = k_strata_kernel_json_types_HeldChange_dcea72e7_o2(v_39, v_40);
}
__nm_Tstrata_types_HeldChange::C3(__f0, __f1) => {
let mut v_55: Tstrata_types_TeamId;
let mut v_56: Tstrata_types_RoleId;
v_55 = __f0;
v_56 = __f1;
r_174 = k_strata_kernel_json_types_HeldChange_dcea72e7_o3(v_55, v_56);
}
__nm_Tstrata_types_HeldChange::C4(__f0, __f1) => {
let mut v_71: Tstrata_types_TeamId;
let mut v_72: Tstrata_types_RoleId;
v_71 = __f0;
v_72 = __f1;
r_174 = k_strata_kernel_json_types_HeldChange_dcea72e7_o4(v_71, v_72);
}
__nm_Tstrata_types_HeldChange::C5(__f0, __f1) => {
let mut v_87: Tstrata_types_TeamId;
let mut v_88: Tstrata_types_PrincipalId;
v_87 = __f0;
v_88 = __f1;
r_174 = k_strata_kernel_json_types_HeldChange_dcea72e7_o5(v_87, v_88);
}
__nm_Tstrata_types_HeldChange::C6(__f0, __f1) => {
let mut v_103: Tstrata_types_TeamId;
let mut v_104: Tstrata_types_PrincipalId;
v_103 = __f0;
v_104 = __f1;
r_174 = k_strata_kernel_json_types_HeldChange_dcea72e7_o6(v_103, v_104);
}
__nm_Tstrata_types_HeldChange::C7(__f0, __f1, __f2) => {
let mut v_119: Tstrata_types_InvitationId;
let mut v_120: Arc<String>;
let mut v_121: Tstd_Set_a4e5261e;
v_119 = __f0;
v_120 = __f1;
v_121 = __f2;
r_174 = k_strata_kernel_json_types_HeldChange_dcea72e7_o7(v_119, v_120, v_121);
}
__nm_Tstrata_types_HeldChange::C8(__f0, __f1, __f2, __f3, __f4) => {
let mut v_141: Tstrata_types_SettingId;
let mut v_142: Tstrata_types_SettingLevel;
let mut v_143: Tstd_Option_55a4d743;
let mut v_144: Tstd_Option_c822ccc5;
let mut v_145: u64;
v_141 = __f0;
v_142 = __f1;
v_143 = __f2;
v_144 = __f3;
v_145 = __f4;
r_174 = k_strata_kernel_json_types_HeldChange_dcea72e7_o8(v_141, v_142, v_143, v_144, v_145);
}
_ => {
__nm_trap();
}
}
}
return r_174;
}

fn k_strata_kernel_json_types_HeldChange_dcea72e7_k0075848d__nm_init() -> Arc<String> {
return Arc::new(String::from("AddTeamMember"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_k0075848d() -> Arc<String> { __nm_konst(15286524046059176248u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_k0075848d", k_strata_kernel_json_types_HeldChange_dcea72e7_k0075848d__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_k035be309__nm_init() -> Arc<String> {
return Arc::new(String::from("principal"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_k035be309() -> Arc<String> { __nm_konst(9619609333218880581u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_k035be309", k_strata_kernel_json_types_HeldChange_dcea72e7_k035be309__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_k0a6c7b64__nm_init() -> Arc<String> {
return Arc::new(String::from("expected_revision"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_k0a6c7b64() -> Arc<String> { __nm_konst(7506872364393281599u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_k0a6c7b64", k_strata_kernel_json_types_HeldChange_dcea72e7_k0a6c7b64__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_k0e82ff8c__nm_init() -> Arc<String> {
return Arc::new(String::from("operation"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_k0e82ff8c() -> Arc<String> { __nm_konst(13835814317221298756u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_k0e82ff8c", k_strata_kernel_json_types_HeldChange_dcea72e7_k0e82ff8c__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_k12de358f__nm_init() -> Arc<String> {
return Arc::new(String::from("CreateInvitation"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_k12de358f() -> Arc<String> { __nm_konst(3970097839932699401u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_k12de358f", k_strata_kernel_json_types_HeldChange_dcea72e7_k12de358f__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_k19f117c2__nm_init() -> Arc<String> {
return Arc::new(String::from("AssignRole"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_k19f117c2() -> Arc<String> { __nm_konst(9779844973235307283u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_k19f117c2", k_strata_kernel_json_types_HeldChange_dcea72e7_k19f117c2__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_k32fd4d29__nm_init() -> Arc<String> {
return Arc::new(String::from("invitation"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_k32fd4d29() -> Arc<String> { __nm_konst(8072183335619402799u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_k32fd4d29", k_strata_kernel_json_types_HeldChange_dcea72e7_k32fd4d29__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_k36e76270__nm_init() -> Arc<String> {
return Arc::new(String::from("level"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_k36e76270() -> Arc<String> { __nm_konst(16537901574640829346u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_k36e76270", k_strata_kernel_json_types_HeldChange_dcea72e7_k36e76270__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_k3c86b15a__nm_init() -> Arc<String> {
return Arc::new(String::from("value"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_k3c86b15a() -> Arc<String> { __nm_konst(6867241905741560883u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_k3c86b15a", k_strata_kernel_json_types_HeldChange_dcea72e7_k3c86b15a__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_k4afff4e1__nm_init() -> Arc<String> {
return Arc::new(String::from("inputs"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_k4afff4e1() -> Arc<String> { __nm_konst(15179213111088266618u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_k4afff4e1", k_strata_kernel_json_types_HeldChange_dcea72e7_k4afff4e1__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_k7f304176__nm_init() -> Arc<String> {
return Arc::new(String::from("team"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_k7f304176() -> Arc<String> { __nm_konst(6382140632072630081u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_k7f304176", k_strata_kernel_json_types_HeldChange_dcea72e7_k7f304176__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_k843ec8f9__nm_init() -> Arc<String> {
return Arc::new(String::from("role"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_k843ec8f9() -> Arc<String> { __nm_konst(12980568151214655143u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_k843ec8f9", k_strata_kernel_json_types_HeldChange_dcea72e7_k843ec8f9__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_k8802f237__nm_init() -> Arc<String> {
return Arc::new(String::from("roles"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_k8802f237() -> Arc<String> { __nm_konst(7000456062515702128u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_k8802f237", k_strata_kernel_json_types_HeldChange_dcea72e7_k8802f237__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_k9176dc5c__nm_init() -> Arc<String> {
return Arc::new(String::from("RevokeTeamRole"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_k9176dc5c() -> Arc<String> { __nm_konst(4500981715618421397u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_k9176dc5c", k_strata_kernel_json_types_HeldChange_dcea72e7_k9176dc5c__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_k98bb29f9__nm_init() -> Arc<String> {
return Arc::new(String::from("AssignTeamRole"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_k98bb29f9() -> Arc<String> { __nm_konst(5688551725403179120u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_k98bb29f9", k_strata_kernel_json_types_HeldChange_dcea72e7_k98bb29f9__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_ka2ef1194__nm_init() -> Arc<String> {
return Arc::new(String::from("RevokeRole"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_ka2ef1194() -> Arc<String> { __nm_konst(4143822802329874070u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_ka2ef1194", k_strata_kernel_json_types_HeldChange_dcea72e7_ka2ef1194__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_ka9920d78__nm_init() -> Arc<String> {
return Arc::new(String::from("WriteSetting"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_ka9920d78() -> Arc<String> { __nm_konst(14045159228251616019u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_ka9920d78", k_strata_kernel_json_types_HeldChange_dcea72e7_ka9920d78__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_kaf0c7366__nm_init() -> Arc<String> {
return Arc::new(String::from("setting"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_kaf0c7366() -> Arc<String> { __nm_konst(5828997325024058877u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_kaf0c7366", k_strata_kernel_json_types_HeldChange_dcea72e7_kaf0c7366__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_kaf668026__nm_init() -> Arc<String> {
return Arc::new(String::from("address"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_kaf668026() -> Arc<String> { __nm_konst(8231571008806864297u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_kaf668026", k_strata_kernel_json_types_HeldChange_dcea72e7_kaf668026__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_kbbcefa1c__nm_init() -> Arc<String> {
return Arc::new(String::from("InvokeOperation"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_kbbcefa1c() -> Arc<String> { __nm_konst(14571381611686644077u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_kbbcefa1c", k_strata_kernel_json_types_HeldChange_dcea72e7_kbbcefa1c__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_kce58f8c6__nm_init() -> Arc<String> {
return Arc::new(String::from("idempotency_key"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_kce58f8c6() -> Arc<String> { __nm_konst(1839981344862339230u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_kce58f8c6", k_strata_kernel_json_types_HeldChange_dcea72e7_kce58f8c6__nm_init) }

fn k_strata_kernel_json_types_HeldChange_dcea72e7_keb5dd684__nm_init() -> Arc<String> {
return Arc::new(String::from("RemoveTeamMember"));
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_keb5dd684() -> Arc<String> { __nm_konst(10814584126048109347u64, "k_strata_kernel_json_types_HeldChange_dcea72e7_keb5dd684", k_strata_kernel_json_types_HeldChange_dcea72e7_keb5dd684__nm_init) }

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_o0(mut v_0: Tstrata_types_TenantOperationId, mut v_1: Tstd_Map_7ba94ddd, mut v_2: Arc<String>) -> Tstrata_types_Json {
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<String>;
let mut x_6: Tstd_Map_3e2222ea;
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_8: Arc<String>;
let mut t_9: Tstrata_types_Json;
let mut x_10: Tstd_Map_3e2222ea;
let mut t_11: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_12: Arc<String>;
let mut t_13: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_14: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>;
let mut t_15: Tstrata_types_Json;
let mut x_16: Tstd_Map_3e2222ea;
let mut t_17: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_18: Arc<String>;
let mut t_19: Tstrata_types_Json;
let mut x_20: Tstd_Map_3e2222ea;
let mut t_21: Tstrata_types_Json;
let mut t_22: Tstd_Map_3e2222ea;
let mut r_174: Tstrata_types_Json;
t_3 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_4 = k_std_map_empty_0cbb3f3c();
t_5 = k_strata_kernel_json_types_HeldChange_dcea72e7_kbbcefa1c();
x_6 = k_std_map_empty_0cbb3f3c();
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_json_types_HeldChange_dcea72e7_k0e82ff8c();
t_9 = k_strata_kernel_json_types_TenantOperation_7d0fdbff(v_0);
x_10 = k_std_map_insert_a965dc39_u(t_7, x_6, t_8, t_9);
t_11 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_12 = k_strata_kernel_json_types_HeldChange_dcea72e7_k4afff4e1();
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_14 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Tstrata_types_Json { k_strata_kernel_json_types_Value_9f8198f0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>) };
t_15 = k_strata_kernel_json_map_089c358e_u(t_13, t_14, v_1);
x_16 = k_std_map_insert_a965dc39_u(t_11, x_10, t_12, t_15);
t_17 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_18 = k_strata_kernel_json_types_HeldChange_dcea72e7_kce58f8c6();
t_19 = k_strata_kernel_json_str_a5e0b490(v_2);
x_20 = k_std_map_insert_a965dc39_u(t_17, x_16, t_18, t_19);
t_21 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_20)) };
t_22 = k_std_map_insert_a965dc39_u(t_3, t_4, t_5, t_21);
r_174 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_22)) };
return r_174;
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_o1(mut v_23: Tstrata_types_PrincipalId, mut v_24: Tstrata_types_RoleId) -> Tstrata_types_Json {
let mut t_25: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_26: Tstd_Map_3e2222ea;
let mut t_27: Arc<String>;
let mut x_28: Tstd_Map_3e2222ea;
let mut t_29: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_30: Arc<String>;
let mut t_31: Tstrata_types_Json;
let mut x_32: Tstd_Map_3e2222ea;
let mut t_33: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_34: Arc<String>;
let mut t_35: Tstrata_types_Json;
let mut x_36: Tstd_Map_3e2222ea;
let mut t_37: Tstrata_types_Json;
let mut t_38: Tstd_Map_3e2222ea;
let mut r_174: Tstrata_types_Json;
t_25 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_26 = k_std_map_empty_0cbb3f3c();
t_27 = k_strata_kernel_json_types_HeldChange_dcea72e7_k19f117c2();
x_28 = k_std_map_empty_0cbb3f3c();
t_29 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_30 = k_strata_kernel_json_types_HeldChange_dcea72e7_k035be309();
t_31 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_23);
x_32 = k_std_map_insert_a965dc39_u(t_29, x_28, t_30, t_31);
t_33 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_34 = k_strata_kernel_json_types_HeldChange_dcea72e7_k843ec8f9();
t_35 = k_strata_kernel_json_types_RoleId_1a2b3752(v_24);
x_36 = k_std_map_insert_a965dc39_u(t_33, x_32, t_34, t_35);
t_37 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_36)) };
t_38 = k_std_map_insert_a965dc39_u(t_25, t_26, t_27, t_37);
r_174 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_38)) };
return r_174;
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_o2(mut v_39: Tstrata_types_PrincipalId, mut v_40: Tstrata_types_RoleId) -> Tstrata_types_Json {
let mut t_41: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_42: Tstd_Map_3e2222ea;
let mut t_43: Arc<String>;
let mut x_44: Tstd_Map_3e2222ea;
let mut t_45: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_46: Arc<String>;
let mut t_47: Tstrata_types_Json;
let mut x_48: Tstd_Map_3e2222ea;
let mut t_49: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_50: Arc<String>;
let mut t_51: Tstrata_types_Json;
let mut x_52: Tstd_Map_3e2222ea;
let mut t_53: Tstrata_types_Json;
let mut t_54: Tstd_Map_3e2222ea;
let mut r_174: Tstrata_types_Json;
t_41 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_42 = k_std_map_empty_0cbb3f3c();
t_43 = k_strata_kernel_json_types_HeldChange_dcea72e7_ka2ef1194();
x_44 = k_std_map_empty_0cbb3f3c();
t_45 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_46 = k_strata_kernel_json_types_HeldChange_dcea72e7_k035be309();
t_47 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_39);
x_48 = k_std_map_insert_a965dc39_u(t_45, x_44, t_46, t_47);
t_49 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_50 = k_strata_kernel_json_types_HeldChange_dcea72e7_k843ec8f9();
t_51 = k_strata_kernel_json_types_RoleId_1a2b3752(v_40);
x_52 = k_std_map_insert_a965dc39_u(t_49, x_48, t_50, t_51);
t_53 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_52)) };
t_54 = k_std_map_insert_a965dc39_u(t_41, t_42, t_43, t_53);
r_174 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_54)) };
return r_174;
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_o3(mut v_55: Tstrata_types_TeamId, mut v_56: Tstrata_types_RoleId) -> Tstrata_types_Json {
let mut t_57: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_58: Tstd_Map_3e2222ea;
let mut t_59: Arc<String>;
let mut x_60: Tstd_Map_3e2222ea;
let mut t_61: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_62: Arc<String>;
let mut t_63: Tstrata_types_Json;
let mut x_64: Tstd_Map_3e2222ea;
let mut t_65: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_66: Arc<String>;
let mut t_67: Tstrata_types_Json;
let mut x_68: Tstd_Map_3e2222ea;
let mut t_69: Tstrata_types_Json;
let mut t_70: Tstd_Map_3e2222ea;
let mut r_174: Tstrata_types_Json;
t_57 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_58 = k_std_map_empty_0cbb3f3c();
t_59 = k_strata_kernel_json_types_HeldChange_dcea72e7_k98bb29f9();
x_60 = k_std_map_empty_0cbb3f3c();
t_61 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_62 = k_strata_kernel_json_types_HeldChange_dcea72e7_k7f304176();
t_63 = k_strata_kernel_json_types_TeamId_a4d4d83e(v_55);
x_64 = k_std_map_insert_a965dc39_u(t_61, x_60, t_62, t_63);
t_65 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_66 = k_strata_kernel_json_types_HeldChange_dcea72e7_k843ec8f9();
t_67 = k_strata_kernel_json_types_RoleId_1a2b3752(v_56);
x_68 = k_std_map_insert_a965dc39_u(t_65, x_64, t_66, t_67);
t_69 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_68)) };
t_70 = k_std_map_insert_a965dc39_u(t_57, t_58, t_59, t_69);
r_174 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_70)) };
return r_174;
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_o4(mut v_71: Tstrata_types_TeamId, mut v_72: Tstrata_types_RoleId) -> Tstrata_types_Json {
let mut t_73: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_74: Tstd_Map_3e2222ea;
let mut t_75: Arc<String>;
let mut x_76: Tstd_Map_3e2222ea;
let mut t_77: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_78: Arc<String>;
let mut t_79: Tstrata_types_Json;
let mut x_80: Tstd_Map_3e2222ea;
let mut t_81: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_82: Arc<String>;
let mut t_83: Tstrata_types_Json;
let mut x_84: Tstd_Map_3e2222ea;
let mut t_85: Tstrata_types_Json;
let mut t_86: Tstd_Map_3e2222ea;
let mut r_174: Tstrata_types_Json;
t_73 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_74 = k_std_map_empty_0cbb3f3c();
t_75 = k_strata_kernel_json_types_HeldChange_dcea72e7_k9176dc5c();
x_76 = k_std_map_empty_0cbb3f3c();
t_77 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_78 = k_strata_kernel_json_types_HeldChange_dcea72e7_k7f304176();
t_79 = k_strata_kernel_json_types_TeamId_a4d4d83e(v_71);
x_80 = k_std_map_insert_a965dc39_u(t_77, x_76, t_78, t_79);
t_81 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_82 = k_strata_kernel_json_types_HeldChange_dcea72e7_k843ec8f9();
t_83 = k_strata_kernel_json_types_RoleId_1a2b3752(v_72);
x_84 = k_std_map_insert_a965dc39_u(t_81, x_80, t_82, t_83);
t_85 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_84)) };
t_86 = k_std_map_insert_a965dc39_u(t_73, t_74, t_75, t_85);
r_174 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_86)) };
return r_174;
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_o5(mut v_87: Tstrata_types_TeamId, mut v_88: Tstrata_types_PrincipalId) -> Tstrata_types_Json {
let mut t_89: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_90: Tstd_Map_3e2222ea;
let mut t_91: Arc<String>;
let mut x_92: Tstd_Map_3e2222ea;
let mut t_93: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_94: Arc<String>;
let mut t_95: Tstrata_types_Json;
let mut x_96: Tstd_Map_3e2222ea;
let mut t_97: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_98: Arc<String>;
let mut t_99: Tstrata_types_Json;
let mut x_100: Tstd_Map_3e2222ea;
let mut t_101: Tstrata_types_Json;
let mut t_102: Tstd_Map_3e2222ea;
let mut r_174: Tstrata_types_Json;
t_89 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_90 = k_std_map_empty_0cbb3f3c();
t_91 = k_strata_kernel_json_types_HeldChange_dcea72e7_k0075848d();
x_92 = k_std_map_empty_0cbb3f3c();
t_93 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_94 = k_strata_kernel_json_types_HeldChange_dcea72e7_k7f304176();
t_95 = k_strata_kernel_json_types_TeamId_a4d4d83e(v_87);
x_96 = k_std_map_insert_a965dc39_u(t_93, x_92, t_94, t_95);
t_97 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_98 = k_strata_kernel_json_types_HeldChange_dcea72e7_k035be309();
t_99 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_88);
x_100 = k_std_map_insert_a965dc39_u(t_97, x_96, t_98, t_99);
t_101 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_100)) };
t_102 = k_std_map_insert_a965dc39_u(t_89, t_90, t_91, t_101);
r_174 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_102)) };
return r_174;
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_o6(mut v_103: Tstrata_types_TeamId, mut v_104: Tstrata_types_PrincipalId) -> Tstrata_types_Json {
let mut t_105: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_106: Tstd_Map_3e2222ea;
let mut t_107: Arc<String>;
let mut x_108: Tstd_Map_3e2222ea;
let mut t_109: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_110: Arc<String>;
let mut t_111: Tstrata_types_Json;
let mut x_112: Tstd_Map_3e2222ea;
let mut t_113: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_114: Arc<String>;
let mut t_115: Tstrata_types_Json;
let mut x_116: Tstd_Map_3e2222ea;
let mut t_117: Tstrata_types_Json;
let mut t_118: Tstd_Map_3e2222ea;
let mut r_174: Tstrata_types_Json;
t_105 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_106 = k_std_map_empty_0cbb3f3c();
t_107 = k_strata_kernel_json_types_HeldChange_dcea72e7_keb5dd684();
x_108 = k_std_map_empty_0cbb3f3c();
t_109 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_110 = k_strata_kernel_json_types_HeldChange_dcea72e7_k7f304176();
t_111 = k_strata_kernel_json_types_TeamId_a4d4d83e(v_103);
x_112 = k_std_map_insert_a965dc39_u(t_109, x_108, t_110, t_111);
t_113 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_114 = k_strata_kernel_json_types_HeldChange_dcea72e7_k035be309();
t_115 = k_strata_kernel_json_types_PrincipalId_5e3136ca(v_104);
x_116 = k_std_map_insert_a965dc39_u(t_113, x_112, t_114, t_115);
t_117 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_116)) };
t_118 = k_std_map_insert_a965dc39_u(t_105, t_106, t_107, t_117);
r_174 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_118)) };
return r_174;
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_o7(mut v_119: Tstrata_types_InvitationId, mut v_120: Arc<String>, mut v_121: Tstd_Set_a4e5261e) -> Tstrata_types_Json {
let mut t_122: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_123: Tstd_Map_3e2222ea;
let mut t_124: Arc<String>;
let mut x_125: Tstd_Map_3e2222ea;
let mut t_126: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_127: Arc<String>;
let mut t_128: Tstrata_types_Json;
let mut x_129: Tstd_Map_3e2222ea;
let mut t_130: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_131: Arc<String>;
let mut t_132: Tstrata_types_Json;
let mut x_133: Tstd_Map_3e2222ea;
let mut t_134: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_135: Arc<String>;
let mut t_136: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>;
let mut t_137: Tstrata_types_Json;
let mut x_138: Tstd_Map_3e2222ea;
let mut t_139: Tstrata_types_Json;
let mut t_140: Tstd_Map_3e2222ea;
let mut r_174: Tstrata_types_Json;
t_122 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_123 = k_std_map_empty_0cbb3f3c();
t_124 = k_strata_kernel_json_types_HeldChange_dcea72e7_k12de358f();
x_125 = k_std_map_empty_0cbb3f3c();
t_126 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_127 = k_strata_kernel_json_types_HeldChange_dcea72e7_k32fd4d29();
t_128 = k_strata_kernel_json_types_InvitationId_50323595(v_119);
x_129 = k_std_map_insert_a965dc39_u(t_126, x_125, t_127, t_128);
t_130 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_131 = k_strata_kernel_json_types_HeldChange_dcea72e7_kaf668026();
t_132 = k_strata_kernel_json_str_a5e0b490(v_120);
x_133 = k_std_map_insert_a965dc39_u(t_130, x_129, t_131, t_132);
t_134 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_135 = k_strata_kernel_json_types_HeldChange_dcea72e7_k8802f237();
t_136 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Tstrata_types_Json { k_strata_kernel_json_types_RoleId_1a2b3752(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>) };
t_137 = k_strata_kernel_json_set_31bb4736_u(t_136, v_121);
x_138 = k_std_map_insert_a965dc39_u(t_134, x_133, t_135, t_137);
t_139 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_138)) };
t_140 = k_std_map_insert_a965dc39_u(t_122, t_123, t_124, t_139);
r_174 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_140)) };
return r_174;
}

pub fn k_strata_kernel_json_types_HeldChange_dcea72e7_o8(mut v_141: Tstrata_types_SettingId, mut v_142: Tstrata_types_SettingLevel, mut v_143: Tstd_Option_55a4d743, mut v_144: Tstd_Option_c822ccc5, mut v_145: u64) -> Tstrata_types_Json {
let mut t_146: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_147: Tstd_Map_3e2222ea;
let mut t_148: Arc<String>;
let mut x_149: Tstd_Map_3e2222ea;
let mut t_150: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_151: Arc<String>;
let mut t_152: Tstrata_types_Json;
let mut x_153: Tstd_Map_3e2222ea;
let mut t_154: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_155: Arc<String>;
let mut t_156: Tstrata_types_Json;
let mut x_157: Tstd_Map_3e2222ea;
let mut t_158: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_159: Arc<String>;
let mut t_160: Arc<dyn Fn(Tstrata_types_TeamId) -> Tstrata_types_Json>;
let mut t_161: Tstrata_types_Json;
let mut x_162: Tstd_Map_3e2222ea;
let mut t_163: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_164: Arc<String>;
let mut t_165: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>;
let mut t_166: Tstrata_types_Json;
let mut x_167: Tstd_Map_3e2222ea;
let mut t_168: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_169: Arc<String>;
let mut t_170: Tstrata_types_Json;
let mut x_171: Tstd_Map_3e2222ea;
let mut t_172: Tstrata_types_Json;
let mut t_173: Tstd_Map_3e2222ea;
let mut r_174: Tstrata_types_Json;
t_146 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_147 = k_std_map_empty_0cbb3f3c();
t_148 = k_strata_kernel_json_types_HeldChange_dcea72e7_ka9920d78();
x_149 = k_std_map_empty_0cbb3f3c();
t_150 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_151 = k_strata_kernel_json_types_HeldChange_dcea72e7_kaf0c7366();
t_152 = k_strata_kernel_json_types_SettingId_1233f38a(v_141);
x_153 = k_std_map_insert_a965dc39_u(t_150, x_149, t_151, t_152);
t_154 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_155 = k_strata_kernel_json_types_HeldChange_dcea72e7_k36e76270();
t_156 = k_strata_kernel_json_types_SettingLevel_3fd15606(v_142);
x_157 = k_std_map_insert_a965dc39_u(t_154, x_153, t_155, t_156);
t_158 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_159 = k_strata_kernel_json_types_HeldChange_dcea72e7_k7f304176();
t_160 = { (Arc::new(move |_a0: Tstrata_types_TeamId| -> Tstrata_types_Json { k_strata_kernel_json_types_TeamId_a4d4d83e(_a0) }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Tstrata_types_Json>) };
t_161 = k_strata_kernel_json_option_1b2c3a45_u(t_160, v_143);
x_162 = k_std_map_insert_a965dc39_u(t_158, x_157, t_159, t_161);
t_163 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_164 = k_strata_kernel_json_types_HeldChange_dcea72e7_k3c86b15a();
t_165 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Tstrata_types_Json { k_strata_kernel_json_types_Value_9f8198f0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>) };
t_166 = k_strata_kernel_json_option_8fb20fcc_u(t_165, v_144);
x_167 = k_std_map_insert_a965dc39_u(t_163, x_162, t_164, t_166);
t_168 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_169 = k_strata_kernel_json_types_HeldChange_dcea72e7_k0a6c7b64();
t_170 = k_strata_kernel_json_u64_08c95e84(v_145);
x_171 = k_std_map_insert_a965dc39_u(t_168, x_167, t_169, t_170);
t_172 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_171)) };
t_173 = k_std_map_insert_a965dc39_u(t_146, t_147, t_148, t_172);
r_174 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_173)) };
return r_174;
}

pub fn k_strata_kernel_json_types_InvitationId_50323595(mut a0: Tstrata_types_InvitationId) -> Tstrata_types_Json {
return k_strata_kernel_json_str_a5e0b490(a0.f_0);
}

pub fn k_strata_kernel_json_types_OperationSettin_d76f5ae6(mut a0: Tstrata_types_OperationSettingLevel) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_OperationSettingLevel::C0 => {
r_0 = k_strata_kernel_json_types_OperationSettin_d76f5ae6_k92d0e3e5();
}
__nm_Tstrata_types_OperationSettingLevel::C1 => {
r_0 = k_strata_kernel_json_types_OperationSettin_d76f5ae6_k5075ca79();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_OperationSettin_d76f5ae6_k5075ca79__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("tenant")))) };
}

pub fn k_strata_kernel_json_types_OperationSettin_d76f5ae6_k5075ca79() -> Tstrata_types_Json { __nm_konst(15860552469397126142u64, "k_strata_kernel_json_types_OperationSettin_d76f5ae6_k5075ca79", k_strata_kernel_json_types_OperationSettin_d76f5ae6_k5075ca79__nm_init) }

fn k_strata_kernel_json_types_OperationSettin_d76f5ae6_k92d0e3e5__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("person")))) };
}

pub fn k_strata_kernel_json_types_OperationSettin_d76f5ae6_k92d0e3e5() -> Tstrata_types_Json { __nm_konst(17206993829272025884u64, "k_strata_kernel_json_types_OperationSettin_d76f5ae6_k92d0e3e5", k_strata_kernel_json_types_OperationSettin_d76f5ae6_k92d0e3e5__nm_init) }

pub fn k_strata_kernel_json_types_SettingId_1233f38a(mut a0: Tstrata_types_SettingId) -> Tstrata_types_Json {
return k_strata_kernel_json_str_a5e0b490(a0.f_0);
}

pub fn k_strata_kernel_json_types_SettingLevel_3fd15606(mut a0: Tstrata_types_SettingLevel) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingLevel::C0 => {
r_0 = k_strata_kernel_json_types_SettingLevel_3fd15606_k204736d4();
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_0 = k_strata_kernel_json_types_SettingLevel_3fd15606_k45650b75();
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_0 = k_strata_kernel_json_types_SettingLevel_3fd15606_k99ea920b();
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_0 = k_strata_kernel_json_types_SettingLevel_3fd15606_k44c661c4();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_SettingLevel_3fd15606_k204736d4__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("platform")))) };
}

pub fn k_strata_kernel_json_types_SettingLevel_3fd15606_k204736d4() -> Tstrata_types_Json { __nm_konst(458844657604423156u64, "k_strata_kernel_json_types_SettingLevel_3fd15606_k204736d4", k_strata_kernel_json_types_SettingLevel_3fd15606_k204736d4__nm_init) }

fn k_strata_kernel_json_types_SettingLevel_3fd15606_k44c661c4__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("person")))) };
}

pub fn k_strata_kernel_json_types_SettingLevel_3fd15606_k44c661c4() -> Tstrata_types_Json { __nm_konst(1810254784287184017u64, "k_strata_kernel_json_types_SettingLevel_3fd15606_k44c661c4", k_strata_kernel_json_types_SettingLevel_3fd15606_k44c661c4__nm_init) }

fn k_strata_kernel_json_types_SettingLevel_3fd15606_k45650b75__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("tenant")))) };
}

pub fn k_strata_kernel_json_types_SettingLevel_3fd15606_k45650b75() -> Tstrata_types_Json { __nm_konst(13905002814980191519u64, "k_strata_kernel_json_types_SettingLevel_3fd15606_k45650b75", k_strata_kernel_json_types_SettingLevel_3fd15606_k45650b75__nm_init) }

fn k_strata_kernel_json_types_SettingLevel_3fd15606_k99ea920b__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("team")))) };
}

pub fn k_strata_kernel_json_types_SettingLevel_3fd15606_k99ea920b() -> Tstrata_types_Json { __nm_konst(11849404887839025970u64, "k_strata_kernel_json_types_SettingLevel_3fd15606_k99ea920b", k_strata_kernel_json_types_SettingLevel_3fd15606_k99ea920b__nm_init) }

pub fn k_strata_kernel_json_types_TeamDef_841579b8(mut a0: Tstrata_types_TeamDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_Json;
let mut x_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_6: Arc<String>;
let mut t_7: Tstrata_types_Json;
let mut x_8: Tstd_Map_3e2222ea;
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_10: Arc<String>;
let mut t_11: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Json>;
let mut t_12: Tstrata_types_Json;
let mut x_13: Tstd_Map_3e2222ea;
let mut t_14: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_15: Arc<String>;
let mut t_16: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>;
let mut t_17: Tstrata_types_Json;
let mut x_18: Tstd_Map_3e2222ea;
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_TeamDef_841579b8_kbdb7fd7c();
t_3 = k_strata_kernel_json_types_TeamId_a4d4d83e(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_TeamDef_841579b8_kd241addb();
t_7 = k_strata_kernel_json_str_a5e0b490(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_json_types_TeamDef_841579b8_k1dc8c4ea();
t_11 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Tstrata_types_Json { k_strata_kernel_json_types_PrincipalId_5e3136ca(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Json>) };
t_12 = k_strata_kernel_json_set_ee4419bf_u(t_11, a0.f_2);
x_13 = k_std_map_insert_a965dc39_u(t_9, x_8, t_10, t_12);
t_14 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_15 = k_strata_kernel_json_types_TeamDef_841579b8_kf83f9319();
t_16 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Tstrata_types_Json { k_strata_kernel_json_types_RoleId_1a2b3752(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>) };
t_17 = k_strata_kernel_json_set_31bb4736_u(t_16, a0.f_3);
x_18 = k_std_map_insert_a965dc39_u(t_14, x_13, t_15, t_17);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_18)) };
}

fn k_strata_kernel_json_types_TeamDef_841579b8_k1dc8c4ea__nm_init() -> Arc<String> {
return Arc::new(String::from("members"));
}

pub fn k_strata_kernel_json_types_TeamDef_841579b8_k1dc8c4ea() -> Arc<String> { __nm_konst(5394835530258742141u64, "k_strata_kernel_json_types_TeamDef_841579b8_k1dc8c4ea", k_strata_kernel_json_types_TeamDef_841579b8_k1dc8c4ea__nm_init) }

fn k_strata_kernel_json_types_TeamDef_841579b8_kbdb7fd7c__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_kernel_json_types_TeamDef_841579b8_kbdb7fd7c() -> Arc<String> { __nm_konst(13135282101530423287u64, "k_strata_kernel_json_types_TeamDef_841579b8_kbdb7fd7c", k_strata_kernel_json_types_TeamDef_841579b8_kbdb7fd7c__nm_init) }

fn k_strata_kernel_json_types_TeamDef_841579b8_kd241addb__nm_init() -> Arc<String> {
return Arc::new(String::from("label"));
}

pub fn k_strata_kernel_json_types_TeamDef_841579b8_kd241addb() -> Arc<String> { __nm_konst(13649419401359424804u64, "k_strata_kernel_json_types_TeamDef_841579b8_kd241addb", k_strata_kernel_json_types_TeamDef_841579b8_kd241addb__nm_init) }

fn k_strata_kernel_json_types_TeamDef_841579b8_kf83f9319__nm_init() -> Arc<String> {
return Arc::new(String::from("roles"));
}

pub fn k_strata_kernel_json_types_TeamDef_841579b8_kf83f9319() -> Arc<String> { __nm_konst(10315273984921864527u64, "k_strata_kernel_json_types_TeamDef_841579b8_kf83f9319", k_strata_kernel_json_types_TeamDef_841579b8_kf83f9319__nm_init) }

pub fn k_strata_kernel_json_types_TeamId_a4d4d83e(mut a0: Tstrata_types_TeamId) -> Tstrata_types_Json {
return k_strata_kernel_json_str_a5e0b490(a0.f_0);
}

pub fn k_strata_kernel_json_types_TenantOperation_200957cc(mut a0: Tstrata_types_TenantOperationInput) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_Json;
let mut x_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_6: Arc<String>;
let mut t_7: Tstrata_types_Json;
let mut x_8: Tstd_Map_3e2222ea;
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_10: Arc<String>;
let mut t_11: Tstrata_types_Json;
let mut x_12: Tstd_Map_3e2222ea;
let mut r_17: Tstd_Map_3e2222ea;
let mut x_18: Tstd_Map_3e2222ea;
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_TenantOperation_200957cc_k74fbad8e();
t_3 = k_strata_kernel_json_str_a5e0b490(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_TenantOperation_200957cc_kdf9b9909();
t_7 = k_strata_kernel_json_types_FieldType_82f7fbc6(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_json_types_TenantOperation_200957cc_k34ca94ae();
t_11 = k_strata_kernel_json_bool_34b91b0e(a0.f_2);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, t_10, t_11);
{ let __nm_s = a0.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_17 = x_12;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_13: Arc<String>;
let mut t_14: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_15: Arc<String>;
let mut t_16: Tstrata_types_Json;
v_13 = __f0;
t_14 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_15 = k_strata_kernel_json_types_TenantOperation_200957cc_kd5b4e9b0();
t_16 = k_strata_kernel_json_str_a5e0b490(v_13);
r_17 = k_std_map_insert_a965dc39_u(t_14, x_12, t_15, t_16);
}
_ => {
__nm_trap();
}
}
}
x_18 = r_17;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_18)) };
}

fn k_strata_kernel_json_types_TenantOperation_200957cc_k34ca94ae__nm_init() -> Arc<String> {
return Arc::new(String::from("required"));
}

pub fn k_strata_kernel_json_types_TenantOperation_200957cc_k34ca94ae() -> Arc<String> { __nm_konst(11082094775992517652u64, "k_strata_kernel_json_types_TenantOperation_200957cc_k34ca94ae", k_strata_kernel_json_types_TenantOperation_200957cc_k34ca94ae__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_200957cc_k74fbad8e__nm_init() -> Arc<String> {
return Arc::new(String::from("name"));
}

pub fn k_strata_kernel_json_types_TenantOperation_200957cc_k74fbad8e() -> Arc<String> { __nm_konst(12273253301057919466u64, "k_strata_kernel_json_types_TenantOperation_200957cc_k74fbad8e", k_strata_kernel_json_types_TenantOperation_200957cc_k74fbad8e__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_200957cc_kd5b4e9b0__nm_init() -> Arc<String> {
return Arc::new(String::from("label"));
}

pub fn k_strata_kernel_json_types_TenantOperation_200957cc_kd5b4e9b0() -> Arc<String> { __nm_konst(15284114993830576642u64, "k_strata_kernel_json_types_TenantOperation_200957cc_kd5b4e9b0", k_strata_kernel_json_types_TenantOperation_200957cc_kd5b4e9b0__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_200957cc_kdf9b9909__nm_init() -> Arc<String> {
return Arc::new(String::from("ty"));
}

pub fn k_strata_kernel_json_types_TenantOperation_200957cc_kdf9b9909() -> Arc<String> { __nm_konst(9208828443944590962u64, "k_strata_kernel_json_types_TenantOperation_200957cc_kdf9b9909", k_strata_kernel_json_types_TenantOperation_200957cc_kdf9b9909__nm_init) }

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6(mut a0: Tstrata_types_TenantOperationStep) -> Tstrata_types_Json {
let mut r_275: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
let mut v_0: Arc<String>;
let mut v_1: Tstrata_types_ObjectTypeId;
let mut v_2: Tstd_Map_43abfc77;
v_0 = __f0;
v_1 = __f1;
v_2 = __f2;
r_275 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_o0(v_0, v_1, v_2);
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
let mut v_23: Arc<String>;
let mut v_24: Tstrata_types_ObjectTypeId;
let mut v_25: Tstrata_types_Expr;
let mut v_26: Tstd_Map_43abfc77;
v_23 = __f0;
v_24 = __f1;
v_25 = __f2;
v_26 = __f3;
r_275 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_o1(v_23, v_24, v_25, v_26);
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
let mut v_51: Arc<String>;
let mut v_52: Tstrata_types_ObjectTypeId;
let mut v_53: Tstrata_types_Expr;
v_51 = __f0;
v_52 = __f1;
v_53 = __f2;
r_275 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_o2(v_51, v_52, v_53);
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
let mut v_72: Arc<String>;
let mut v_73: Tstrata_types_TenantOperationPostingOwner;
let mut v_74: Tstrata_types_LedgerUnit;
let mut v_75: Tstd_Option_28e54c83;
let mut v_76: Tstrata_types_Expr;
let mut v_77: Arc<String>;
let mut v_78: Tstd_Option_28e54c83;
v_72 = __f0;
v_73 = __f1;
v_74 = __f2;
v_75 = __f3;
v_76 = __f4;
v_77 = __f5;
v_78 = __f6;
r_275 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_o3(v_72, v_73, v_74, v_75, v_76, v_77, v_78);
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
let mut v_115: Arc<String>;
let mut v_116: Arc<String>;
let mut v_117: Tstrata_types_Expr;
let mut v_118: Arc<String>;
v_115 = __f0;
v_116 = __f1;
v_117 = __f2;
v_118 = __f3;
r_275 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_o4(v_115, v_116, v_117, v_118);
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
let mut v_141: Arc<String>;
let mut v_142: Arc<Vec<Tstrata_types_TenantOperationLeg>>;
let mut v_143: Arc<String>;
let mut v_144: Tstd_Option_28e54c83;
v_141 = __f0;
v_142 = __f1;
v_143 = __f2;
v_144 = __f3;
r_275 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_o5(v_141, v_142, v_143, v_144);
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
let mut v_169: Arc<String>;
let mut v_170: Arc<String>;
let mut v_171: Tstrata_types_Expr;
let mut v_172: Arc<String>;
v_169 = __f0;
v_170 = __f1;
v_171 = __f2;
v_172 = __f3;
r_275 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_o6(v_169, v_170, v_171, v_172);
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
let mut v_195: Arc<String>;
let mut v_196: Tstrata_types_ObjectTypeId;
let mut v_197: Tstrata_types_Expr;
let mut v_198: Arc<String>;
v_195 = __f0;
v_196 = __f1;
v_197 = __f2;
v_198 = __f3;
r_275 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_o7(v_195, v_196, v_197, v_198);
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
let mut v_221: Arc<String>;
let mut v_222: Tstrata_types_BranchTest;
let mut v_223: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut v_224: Arc<Vec<Tstrata_types_TenantOperationStep>>;
v_221 = __f0;
v_222 = __f1;
v_223 = __f2;
v_224 = __f3;
r_275 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_o8(v_221, v_222, v_223, v_224);
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
let mut v_249: Arc<String>;
let mut v_250: Tstrata_types_SettingId;
let mut v_251: Tstrata_types_OperationSettingLevel;
let mut v_252: Tstrata_types_Expr;
v_249 = __f0;
v_250 = __f1;
v_251 = __f2;
v_252 = __f3;
r_275 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_o9(v_249, v_250, v_251, v_252);
}
_ => {
__nm_trap();
}
}
}
return r_275;
}

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k01c94447__nm_init() -> Arc<String> {
return Arc::new(String::from("posting"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k01c94447() -> Arc<String> { __nm_konst(8121699431677158298u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k01c94447", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k01c94447__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k083b6823__nm_init() -> Arc<String> {
return Arc::new(String::from("DeleteRecord"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k083b6823() -> Arc<String> { __nm_konst(9318369435847822337u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k083b6823", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k083b6823__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k1290077f__nm_init() -> Arc<String> {
return Arc::new(String::from("scope"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k1290077f() -> Arc<String> { __nm_konst(405642305584796327u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k1290077f", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k1290077f__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k154018c3__nm_init() -> Arc<String> {
return Arc::new(String::from("reference"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k154018c3() -> Arc<String> { __nm_konst(13831135017749894212u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k154018c3", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k154018c3__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k1a80bd3f__nm_init() -> Arc<String> {
return Arc::new(String::from("unmatched"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k1a80bd3f() -> Arc<String> { __nm_konst(13845371828913880374u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k1a80bd3f", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k1a80bd3f__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k23dbeac3__nm_init() -> Arc<String> {
return Arc::new(String::from("predicate"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k23dbeac3() -> Arc<String> { __nm_konst(8140459033247920520u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k23dbeac3", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k23dbeac3__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k274afad2__nm_init() -> Arc<String> {
return Arc::new(String::from("test"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k274afad2() -> Arc<String> { __nm_konst(14044627828216754726u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k274afad2", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k274afad2__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k2c91b8cb__nm_init() -> Arc<String> {
return Arc::new(String::from("ReverseLedgerTransaction"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k2c91b8cb() -> Arc<String> { __nm_konst(14864660954801400704u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k2c91b8cb", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k2c91b8cb__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k2de36558__nm_init() -> Arc<String> {
return Arc::new(String::from("object"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k2de36558() -> Arc<String> { __nm_konst(527383985231996259u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k2de36558", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k2de36558__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3066da05__nm_init() -> Arc<String> {
return Arc::new(String::from("value"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3066da05() -> Arc<String> { __nm_konst(8155388522996522151u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3066da05", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3066da05__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k309a904c__nm_init() -> Arc<String> {
return Arc::new(String::from("reason"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k309a904c() -> Arc<String> { __nm_konst(12453964633067638343u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k309a904c", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k309a904c__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3aee9ec7__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3aee9ec7() -> Arc<String> { __nm_konst(3415443483834584991u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3aee9ec7", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3aee9ec7__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3ffa6273__nm_init() -> Arc<String> {
return Arc::new(String::from("amount"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3ffa6273() -> Arc<String> { __nm_konst(15787710313385561421u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3ffa6273", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3ffa6273__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k45292b23__nm_init() -> Arc<String> {
return Arc::new(String::from("owner"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k45292b23() -> Arc<String> { __nm_konst(7203410647193452026u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k45292b23", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k45292b23__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k4a4d4358__nm_init() -> Arc<String> {
return Arc::new(String::from("FindRecord"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k4a4d4358() -> Arc<String> { __nm_konst(7168683247331432663u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k4a4d4358", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k4a4d4358__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k55541a1e__nm_init() -> Arc<String> {
return Arc::new(String::from("PostLedgerTransaction"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k55541a1e() -> Arc<String> { __nm_konst(17918589018656230237u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k55541a1e", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k55541a1e__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k60206b18__nm_init() -> Arc<String> {
return Arc::new(String::from("Branch"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k60206b18() -> Arc<String> { __nm_konst(12530188504649044235u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k60206b18", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k60206b18__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k6a6ef995__nm_init() -> Arc<String> {
return Arc::new(String::from("transaction"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k6a6ef995() -> Arc<String> { __nm_konst(15973213074309948814u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k6a6ef995", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k6a6ef995__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k7d4601cb__nm_init() -> Arc<String> {
return Arc::new(String::from("setting"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k7d4601cb() -> Arc<String> { __nm_konst(1019854066535382873u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k7d4601cb", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k7d4601cb__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k8ff9638e__nm_init() -> Arc<String> {
return Arc::new(String::from("legs"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k8ff9638e() -> Arc<String> { __nm_konst(18346631705530883102u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k8ff9638e", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k8ff9638e__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k90314bec__nm_init() -> Arc<String> {
return Arc::new(String::from("matched"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k90314bec() -> Arc<String> { __nm_konst(6216470804787676682u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k90314bec", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k90314bec__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k9210e9cf__nm_init() -> Arc<String> {
return Arc::new(String::from("ReverseLedger"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k9210e9cf() -> Arc<String> { __nm_konst(15876710217494938402u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k9210e9cf", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k9210e9cf__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k9cb6a83b__nm_init() -> Arc<String> {
return Arc::new(String::from("error"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_k9cb6a83b() -> Arc<String> { __nm_konst(5500332849024003313u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_k9cb6a83b", k_strata_kernel_json_types_TenantOperation_40bf7fd6_k9cb6a83b__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_ka4e31e18__nm_init() -> Arc<String> {
return Arc::new(String::from("PostLedger"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_ka4e31e18() -> Arc<String> { __nm_konst(10300585783617773231u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_ka4e31e18", k_strata_kernel_json_types_TenantOperation_40bf7fd6_ka4e31e18__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_kaee2d172__nm_init() -> Arc<String> {
return Arc::new(String::from("UpdateRecord"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_kaee2d172() -> Arc<String> { __nm_konst(14214757266036300000u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_kaee2d172", k_strata_kernel_json_types_TenantOperation_40bf7fd6_kaee2d172__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_kcbd8d7df__nm_init() -> Arc<String> {
return Arc::new(String::from("record"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_kcbd8d7df() -> Arc<String> { __nm_konst(7870671817612044487u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_kcbd8d7df", k_strata_kernel_json_types_TenantOperation_40bf7fd6_kcbd8d7df__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_kd66d0887__nm_init() -> Arc<String> {
return Arc::new(String::from("WriteSetting"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_kd66d0887() -> Arc<String> { __nm_konst(7925672470556592450u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_kd66d0887", k_strata_kernel_json_types_TenantOperation_40bf7fd6_kd66d0887__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_kddff7cd0__nm_init() -> Arc<String> {
return Arc::new(String::from("fields"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_kddff7cd0() -> Arc<String> { __nm_konst(7012895744920455234u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_kddff7cd0", k_strata_kernel_json_types_TenantOperation_40bf7fd6_kddff7cd0__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_ke677271f__nm_init() -> Arc<String> {
return Arc::new(String::from("level"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_ke677271f() -> Arc<String> { __nm_konst(9946376747938497333u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_ke677271f", k_strata_kernel_json_types_TenantOperation_40bf7fd6_ke677271f__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_ke6cf7d30__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_ke6cf7d30() -> Arc<String> { __nm_konst(10161179733726208054u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_ke6cf7d30", k_strata_kernel_json_types_TenantOperation_40bf7fd6_ke6cf7d30__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_kfa2ed148__nm_init() -> Arc<String> {
return Arc::new(String::from("CreateRecord"));
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_kfa2ed148() -> Arc<String> { __nm_konst(15820680818477170991u64, "k_strata_kernel_json_types_TenantOperation_40bf7fd6_kfa2ed148", k_strata_kernel_json_types_TenantOperation_40bf7fd6_kfa2ed148__nm_init) }

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_o0(mut v_0: Arc<String>, mut v_1: Tstrata_types_ObjectTypeId, mut v_2: Tstd_Map_43abfc77) -> Tstrata_types_Json {
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<String>;
let mut x_6: Tstd_Map_3e2222ea;
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_8: Arc<String>;
let mut t_9: Tstrata_types_Json;
let mut x_10: Tstd_Map_3e2222ea;
let mut t_11: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_12: Arc<String>;
let mut t_13: Tstrata_types_Json;
let mut x_14: Tstd_Map_3e2222ea;
let mut t_15: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_16: Arc<String>;
let mut t_17: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>;
let mut t_18: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>;
let mut t_19: Tstrata_types_Json;
let mut x_20: Tstd_Map_3e2222ea;
let mut t_21: Tstrata_types_Json;
let mut t_22: Tstd_Map_3e2222ea;
let mut r_275: Tstrata_types_Json;
t_3 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_4 = k_std_map_empty_0cbb3f3c();
t_5 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_kfa2ed148();
x_6 = k_std_map_empty_0cbb3f3c();
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3aee9ec7();
t_9 = k_strata_kernel_json_str_a5e0b490(v_0);
x_10 = k_std_map_insert_a965dc39_u(t_7, x_6, t_8, t_9);
t_11 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_12 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k2de36558();
t_13 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_1);
x_14 = k_std_map_insert_a965dc39_u(t_11, x_10, t_12, t_13);
t_15 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_16 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_kddff7cd0();
t_17 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldId_83f6a6f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_18 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_19 = k_strata_kernel_json_map_4ec21cea_u(t_17, t_18, v_2);
x_20 = k_std_map_insert_a965dc39_u(t_15, x_14, t_16, t_19);
t_21 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_20)) };
t_22 = k_std_map_insert_a965dc39_u(t_3, t_4, t_5, t_21);
r_275 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_22)) };
return r_275;
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_o1(mut v_23: Arc<String>, mut v_24: Tstrata_types_ObjectTypeId, mut v_25: Tstrata_types_Expr, mut v_26: Tstd_Map_43abfc77) -> Tstrata_types_Json {
let mut t_27: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_28: Tstd_Map_3e2222ea;
let mut t_29: Arc<String>;
let mut x_30: Tstd_Map_3e2222ea;
let mut t_31: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_32: Arc<String>;
let mut t_33: Tstrata_types_Json;
let mut x_34: Tstd_Map_3e2222ea;
let mut t_35: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_36: Arc<String>;
let mut t_37: Tstrata_types_Json;
let mut x_38: Tstd_Map_3e2222ea;
let mut t_39: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_40: Arc<String>;
let mut t_41: Tstrata_types_Json;
let mut x_42: Tstd_Map_3e2222ea;
let mut t_43: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_44: Arc<String>;
let mut t_45: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>;
let mut t_46: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>;
let mut t_47: Tstrata_types_Json;
let mut x_48: Tstd_Map_3e2222ea;
let mut t_49: Tstrata_types_Json;
let mut t_50: Tstd_Map_3e2222ea;
let mut r_275: Tstrata_types_Json;
t_27 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_28 = k_std_map_empty_0cbb3f3c();
t_29 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_kaee2d172();
x_30 = k_std_map_empty_0cbb3f3c();
t_31 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_32 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3aee9ec7();
t_33 = k_strata_kernel_json_str_a5e0b490(v_23);
x_34 = k_std_map_insert_a965dc39_u(t_31, x_30, t_32, t_33);
t_35 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_36 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k2de36558();
t_37 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_24);
x_38 = k_std_map_insert_a965dc39_u(t_35, x_34, t_36, t_37);
t_39 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_40 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_kcbd8d7df();
t_41 = k_strata_kernel_json_types_Expr_91450e05(v_25);
x_42 = k_std_map_insert_a965dc39_u(t_39, x_38, t_40, t_41);
t_43 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_44 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_kddff7cd0();
t_45 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldId_83f6a6f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_46 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_47 = k_strata_kernel_json_map_4ec21cea_u(t_45, t_46, v_26);
x_48 = k_std_map_insert_a965dc39_u(t_43, x_42, t_44, t_47);
t_49 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_48)) };
t_50 = k_std_map_insert_a965dc39_u(t_27, t_28, t_29, t_49);
r_275 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_50)) };
return r_275;
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_o2(mut v_51: Arc<String>, mut v_52: Tstrata_types_ObjectTypeId, mut v_53: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_54: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_55: Tstd_Map_3e2222ea;
let mut t_56: Arc<String>;
let mut x_57: Tstd_Map_3e2222ea;
let mut t_58: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_59: Arc<String>;
let mut t_60: Tstrata_types_Json;
let mut x_61: Tstd_Map_3e2222ea;
let mut t_62: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_63: Arc<String>;
let mut t_64: Tstrata_types_Json;
let mut x_65: Tstd_Map_3e2222ea;
let mut t_66: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_67: Arc<String>;
let mut t_68: Tstrata_types_Json;
let mut x_69: Tstd_Map_3e2222ea;
let mut t_70: Tstrata_types_Json;
let mut t_71: Tstd_Map_3e2222ea;
let mut r_275: Tstrata_types_Json;
t_54 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_55 = k_std_map_empty_0cbb3f3c();
t_56 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k083b6823();
x_57 = k_std_map_empty_0cbb3f3c();
t_58 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_59 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3aee9ec7();
t_60 = k_strata_kernel_json_str_a5e0b490(v_51);
x_61 = k_std_map_insert_a965dc39_u(t_58, x_57, t_59, t_60);
t_62 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_63 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k2de36558();
t_64 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_52);
x_65 = k_std_map_insert_a965dc39_u(t_62, x_61, t_63, t_64);
t_66 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_67 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_kcbd8d7df();
t_68 = k_strata_kernel_json_types_Expr_91450e05(v_53);
x_69 = k_std_map_insert_a965dc39_u(t_66, x_65, t_67, t_68);
t_70 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_69)) };
t_71 = k_std_map_insert_a965dc39_u(t_54, t_55, t_56, t_70);
r_275 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_71)) };
return r_275;
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_o3(mut v_72: Arc<String>, mut v_73: Tstrata_types_TenantOperationPostingOwner, mut v_74: Tstrata_types_LedgerUnit, mut v_75: Tstd_Option_28e54c83, mut v_76: Tstrata_types_Expr, mut v_77: Arc<String>, mut v_78: Tstd_Option_28e54c83) -> Tstrata_types_Json {
let mut t_79: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_80: Tstd_Map_3e2222ea;
let mut t_81: Arc<String>;
let mut x_82: Tstd_Map_3e2222ea;
let mut t_83: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_84: Arc<String>;
let mut t_85: Tstrata_types_Json;
let mut x_86: Tstd_Map_3e2222ea;
let mut t_87: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_88: Arc<String>;
let mut t_89: Tstrata_types_Json;
let mut x_90: Tstd_Map_3e2222ea;
let mut t_91: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_92: Arc<String>;
let mut t_93: Tstrata_types_Json;
let mut x_94: Tstd_Map_3e2222ea;
let mut t_95: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_96: Arc<String>;
let mut t_97: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>;
let mut t_98: Tstrata_types_Json;
let mut x_99: Tstd_Map_3e2222ea;
let mut t_100: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_101: Arc<String>;
let mut t_102: Tstrata_types_Json;
let mut x_103: Tstd_Map_3e2222ea;
let mut t_104: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_105: Arc<String>;
let mut t_106: Tstrata_types_Json;
let mut x_107: Tstd_Map_3e2222ea;
let mut t_108: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_109: Arc<String>;
let mut t_110: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>;
let mut t_111: Tstrata_types_Json;
let mut x_112: Tstd_Map_3e2222ea;
let mut t_113: Tstrata_types_Json;
let mut t_114: Tstd_Map_3e2222ea;
let mut r_275: Tstrata_types_Json;
t_79 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_80 = k_std_map_empty_0cbb3f3c();
t_81 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_ka4e31e18();
x_82 = k_std_map_empty_0cbb3f3c();
t_83 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_84 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3aee9ec7();
t_85 = k_strata_kernel_json_str_a5e0b490(v_72);
x_86 = k_std_map_insert_a965dc39_u(t_83, x_82, t_84, t_85);
t_87 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_88 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k45292b23();
t_89 = k_strata_kernel_json_types_TenantOperation_d815211b(v_73);
x_90 = k_std_map_insert_a965dc39_u(t_87, x_86, t_88, t_89);
t_91 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_92 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_ke6cf7d30();
t_93 = k_strata_kernel_json_types_LedgerUnit_249374ef(v_74);
x_94 = k_std_map_insert_a965dc39_u(t_91, x_90, t_92, t_93);
t_95 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_96 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k1290077f();
t_97 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_98 = k_strata_kernel_json_option_267e642b_u(t_97, v_75);
x_99 = k_std_map_insert_a965dc39_u(t_95, x_94, t_96, t_98);
t_100 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_101 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3ffa6273();
t_102 = k_strata_kernel_json_types_Expr_91450e05(v_76);
x_103 = k_std_map_insert_a965dc39_u(t_100, x_99, t_101, t_102);
t_104 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_105 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k309a904c();
t_106 = k_strata_kernel_json_str_a5e0b490(v_77);
x_107 = k_std_map_insert_a965dc39_u(t_104, x_103, t_105, t_106);
t_108 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_109 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k154018c3();
t_110 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_111 = k_strata_kernel_json_option_267e642b_u(t_110, v_78);
x_112 = k_std_map_insert_a965dc39_u(t_108, x_107, t_109, t_111);
t_113 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_112)) };
t_114 = k_std_map_insert_a965dc39_u(t_79, t_80, t_81, t_113);
r_275 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_114)) };
return r_275;
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_o4(mut v_115: Arc<String>, mut v_116: Arc<String>, mut v_117: Tstrata_types_Expr, mut v_118: Arc<String>) -> Tstrata_types_Json {
let mut t_119: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_120: Tstd_Map_3e2222ea;
let mut t_121: Arc<String>;
let mut x_122: Tstd_Map_3e2222ea;
let mut t_123: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_124: Arc<String>;
let mut t_125: Tstrata_types_Json;
let mut x_126: Tstd_Map_3e2222ea;
let mut t_127: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_128: Arc<String>;
let mut t_129: Tstrata_types_Json;
let mut x_130: Tstd_Map_3e2222ea;
let mut t_131: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_132: Arc<String>;
let mut t_133: Tstrata_types_Json;
let mut x_134: Tstd_Map_3e2222ea;
let mut t_135: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_136: Arc<String>;
let mut t_137: Tstrata_types_Json;
let mut x_138: Tstd_Map_3e2222ea;
let mut t_139: Tstrata_types_Json;
let mut t_140: Tstd_Map_3e2222ea;
let mut r_275: Tstrata_types_Json;
t_119 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_120 = k_std_map_empty_0cbb3f3c();
t_121 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k9210e9cf();
x_122 = k_std_map_empty_0cbb3f3c();
t_123 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_124 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3aee9ec7();
t_125 = k_strata_kernel_json_str_a5e0b490(v_115);
x_126 = k_std_map_insert_a965dc39_u(t_123, x_122, t_124, t_125);
t_127 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_128 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k01c94447();
t_129 = k_strata_kernel_json_str_a5e0b490(v_116);
x_130 = k_std_map_insert_a965dc39_u(t_127, x_126, t_128, t_129);
t_131 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_132 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k154018c3();
t_133 = k_strata_kernel_json_types_Expr_91450e05(v_117);
x_134 = k_std_map_insert_a965dc39_u(t_131, x_130, t_132, t_133);
t_135 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_136 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k309a904c();
t_137 = k_strata_kernel_json_str_a5e0b490(v_118);
x_138 = k_std_map_insert_a965dc39_u(t_135, x_134, t_136, t_137);
t_139 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_138)) };
t_140 = k_std_map_insert_a965dc39_u(t_119, t_120, t_121, t_139);
r_275 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_140)) };
return r_275;
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_o5(mut v_141: Arc<String>, mut v_142: Arc<Vec<Tstrata_types_TenantOperationLeg>>, mut v_143: Arc<String>, mut v_144: Tstd_Option_28e54c83) -> Tstrata_types_Json {
let mut t_145: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_146: Tstd_Map_3e2222ea;
let mut t_147: Arc<String>;
let mut x_148: Tstd_Map_3e2222ea;
let mut t_149: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_150: Arc<String>;
let mut t_151: Tstrata_types_Json;
let mut x_152: Tstd_Map_3e2222ea;
let mut t_153: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_154: Arc<String>;
let mut t_155: Arc<dyn Fn(Tstrata_types_TenantOperationLeg) -> Tstrata_types_Json>;
let mut t_156: Tstrata_types_Json;
let mut x_157: Tstd_Map_3e2222ea;
let mut t_158: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_159: Arc<String>;
let mut t_160: Tstrata_types_Json;
let mut x_161: Tstd_Map_3e2222ea;
let mut t_162: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_163: Arc<String>;
let mut t_164: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>;
let mut t_165: Tstrata_types_Json;
let mut x_166: Tstd_Map_3e2222ea;
let mut t_167: Tstrata_types_Json;
let mut t_168: Tstd_Map_3e2222ea;
let mut r_275: Tstrata_types_Json;
t_145 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_146 = k_std_map_empty_0cbb3f3c();
t_147 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k55541a1e();
x_148 = k_std_map_empty_0cbb3f3c();
t_149 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_150 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3aee9ec7();
t_151 = k_strata_kernel_json_str_a5e0b490(v_141);
x_152 = k_std_map_insert_a965dc39_u(t_149, x_148, t_150, t_151);
t_153 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_154 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k8ff9638e();
t_155 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationLeg| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_7b0a599d(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationLeg) -> Tstrata_types_Json>) };
t_156 = k_strata_kernel_json_array_4687d4fb_u(t_155, v_142);
x_157 = k_std_map_insert_a965dc39_u(t_153, x_152, t_154, t_156);
t_158 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_159 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k309a904c();
t_160 = k_strata_kernel_json_str_a5e0b490(v_143);
x_161 = k_std_map_insert_a965dc39_u(t_158, x_157, t_159, t_160);
t_162 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_163 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k154018c3();
t_164 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_165 = k_strata_kernel_json_option_267e642b_u(t_164, v_144);
x_166 = k_std_map_insert_a965dc39_u(t_162, x_161, t_163, t_165);
t_167 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_166)) };
t_168 = k_std_map_insert_a965dc39_u(t_145, t_146, t_147, t_167);
r_275 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_168)) };
return r_275;
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_o6(mut v_169: Arc<String>, mut v_170: Arc<String>, mut v_171: Tstrata_types_Expr, mut v_172: Arc<String>) -> Tstrata_types_Json {
let mut t_173: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_174: Tstd_Map_3e2222ea;
let mut t_175: Arc<String>;
let mut x_176: Tstd_Map_3e2222ea;
let mut t_177: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_178: Arc<String>;
let mut t_179: Tstrata_types_Json;
let mut x_180: Tstd_Map_3e2222ea;
let mut t_181: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_182: Arc<String>;
let mut t_183: Tstrata_types_Json;
let mut x_184: Tstd_Map_3e2222ea;
let mut t_185: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_186: Arc<String>;
let mut t_187: Tstrata_types_Json;
let mut x_188: Tstd_Map_3e2222ea;
let mut t_189: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_190: Arc<String>;
let mut t_191: Tstrata_types_Json;
let mut x_192: Tstd_Map_3e2222ea;
let mut t_193: Tstrata_types_Json;
let mut t_194: Tstd_Map_3e2222ea;
let mut r_275: Tstrata_types_Json;
t_173 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_174 = k_std_map_empty_0cbb3f3c();
t_175 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k2c91b8cb();
x_176 = k_std_map_empty_0cbb3f3c();
t_177 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_178 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3aee9ec7();
t_179 = k_strata_kernel_json_str_a5e0b490(v_169);
x_180 = k_std_map_insert_a965dc39_u(t_177, x_176, t_178, t_179);
t_181 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_182 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k6a6ef995();
t_183 = k_strata_kernel_json_str_a5e0b490(v_170);
x_184 = k_std_map_insert_a965dc39_u(t_181, x_180, t_182, t_183);
t_185 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_186 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k154018c3();
t_187 = k_strata_kernel_json_types_Expr_91450e05(v_171);
x_188 = k_std_map_insert_a965dc39_u(t_185, x_184, t_186, t_187);
t_189 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_190 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k309a904c();
t_191 = k_strata_kernel_json_str_a5e0b490(v_172);
x_192 = k_std_map_insert_a965dc39_u(t_189, x_188, t_190, t_191);
t_193 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_192)) };
t_194 = k_std_map_insert_a965dc39_u(t_173, t_174, t_175, t_193);
r_275 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_194)) };
return r_275;
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_o7(mut v_195: Arc<String>, mut v_196: Tstrata_types_ObjectTypeId, mut v_197: Tstrata_types_Expr, mut v_198: Arc<String>) -> Tstrata_types_Json {
let mut t_199: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_200: Tstd_Map_3e2222ea;
let mut t_201: Arc<String>;
let mut x_202: Tstd_Map_3e2222ea;
let mut t_203: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_204: Arc<String>;
let mut t_205: Tstrata_types_Json;
let mut x_206: Tstd_Map_3e2222ea;
let mut t_207: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_208: Arc<String>;
let mut t_209: Tstrata_types_Json;
let mut x_210: Tstd_Map_3e2222ea;
let mut t_211: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_212: Arc<String>;
let mut t_213: Tstrata_types_Json;
let mut x_214: Tstd_Map_3e2222ea;
let mut t_215: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_216: Arc<String>;
let mut t_217: Tstrata_types_Json;
let mut x_218: Tstd_Map_3e2222ea;
let mut t_219: Tstrata_types_Json;
let mut t_220: Tstd_Map_3e2222ea;
let mut r_275: Tstrata_types_Json;
t_199 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_200 = k_std_map_empty_0cbb3f3c();
t_201 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k4a4d4358();
x_202 = k_std_map_empty_0cbb3f3c();
t_203 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_204 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3aee9ec7();
t_205 = k_strata_kernel_json_str_a5e0b490(v_195);
x_206 = k_std_map_insert_a965dc39_u(t_203, x_202, t_204, t_205);
t_207 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_208 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k2de36558();
t_209 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(v_196);
x_210 = k_std_map_insert_a965dc39_u(t_207, x_206, t_208, t_209);
t_211 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_212 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k23dbeac3();
t_213 = k_strata_kernel_json_types_Expr_91450e05(v_197);
x_214 = k_std_map_insert_a965dc39_u(t_211, x_210, t_212, t_213);
t_215 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_216 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k9cb6a83b();
t_217 = k_strata_kernel_json_str_a5e0b490(v_198);
x_218 = k_std_map_insert_a965dc39_u(t_215, x_214, t_216, t_217);
t_219 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_218)) };
t_220 = k_std_map_insert_a965dc39_u(t_199, t_200, t_201, t_219);
r_275 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_220)) };
return r_275;
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_o8(mut v_221: Arc<String>, mut v_222: Tstrata_types_BranchTest, mut v_223: Arc<Vec<Tstrata_types_TenantOperationStep>>, mut v_224: Arc<Vec<Tstrata_types_TenantOperationStep>>) -> Tstrata_types_Json {
let mut t_225: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_226: Tstd_Map_3e2222ea;
let mut t_227: Arc<String>;
let mut x_228: Tstd_Map_3e2222ea;
let mut t_229: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_230: Arc<String>;
let mut t_231: Tstrata_types_Json;
let mut x_232: Tstd_Map_3e2222ea;
let mut t_233: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_234: Arc<String>;
let mut t_235: Tstrata_types_Json;
let mut x_236: Tstd_Map_3e2222ea;
let mut t_237: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_238: Arc<String>;
let mut t_239: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json>;
let mut t_240: Tstrata_types_Json;
let mut x_241: Tstd_Map_3e2222ea;
let mut t_242: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_243: Arc<String>;
let mut t_244: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json>;
let mut t_245: Tstrata_types_Json;
let mut x_246: Tstd_Map_3e2222ea;
let mut t_247: Tstrata_types_Json;
let mut t_248: Tstd_Map_3e2222ea;
let mut r_275: Tstrata_types_Json;
t_225 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_226 = k_std_map_empty_0cbb3f3c();
t_227 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k60206b18();
x_228 = k_std_map_empty_0cbb3f3c();
t_229 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_230 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3aee9ec7();
t_231 = k_strata_kernel_json_str_a5e0b490(v_221);
x_232 = k_std_map_insert_a965dc39_u(t_229, x_228, t_230, t_231);
t_233 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_234 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k274afad2();
t_235 = k_strata_kernel_json_types_BranchTest_f5c6328b(v_222);
x_236 = k_std_map_insert_a965dc39_u(t_233, x_232, t_234, t_235);
t_237 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_238 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k90314bec();
t_239 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_40bf7fd6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json>) };
t_240 = k_strata_kernel_json_array_1590090c_u(t_239, v_223);
x_241 = k_std_map_insert_a965dc39_u(t_237, x_236, t_238, t_240);
t_242 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_243 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k1a80bd3f();
t_244 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_40bf7fd6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json>) };
t_245 = k_strata_kernel_json_array_1590090c_u(t_244, v_224);
x_246 = k_std_map_insert_a965dc39_u(t_242, x_241, t_243, t_245);
t_247 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_246)) };
t_248 = k_std_map_insert_a965dc39_u(t_225, t_226, t_227, t_247);
r_275 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_248)) };
return r_275;
}

pub fn k_strata_kernel_json_types_TenantOperation_40bf7fd6_o9(mut v_249: Arc<String>, mut v_250: Tstrata_types_SettingId, mut v_251: Tstrata_types_OperationSettingLevel, mut v_252: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_253: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_254: Tstd_Map_3e2222ea;
let mut t_255: Arc<String>;
let mut x_256: Tstd_Map_3e2222ea;
let mut t_257: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_258: Arc<String>;
let mut t_259: Tstrata_types_Json;
let mut x_260: Tstd_Map_3e2222ea;
let mut t_261: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_262: Arc<String>;
let mut t_263: Tstrata_types_Json;
let mut x_264: Tstd_Map_3e2222ea;
let mut t_265: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_266: Arc<String>;
let mut t_267: Tstrata_types_Json;
let mut x_268: Tstd_Map_3e2222ea;
let mut t_269: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_270: Arc<String>;
let mut t_271: Tstrata_types_Json;
let mut x_272: Tstd_Map_3e2222ea;
let mut t_273: Tstrata_types_Json;
let mut t_274: Tstd_Map_3e2222ea;
let mut r_275: Tstrata_types_Json;
t_253 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_254 = k_std_map_empty_0cbb3f3c();
t_255 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_kd66d0887();
x_256 = k_std_map_empty_0cbb3f3c();
t_257 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_258 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3aee9ec7();
t_259 = k_strata_kernel_json_str_a5e0b490(v_249);
x_260 = k_std_map_insert_a965dc39_u(t_257, x_256, t_258, t_259);
t_261 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_262 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k7d4601cb();
t_263 = k_strata_kernel_json_types_SettingId_1233f38a(v_250);
x_264 = k_std_map_insert_a965dc39_u(t_261, x_260, t_262, t_263);
t_265 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_266 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_ke677271f();
t_267 = k_strata_kernel_json_types_OperationSettin_d76f5ae6(v_251);
x_268 = k_std_map_insert_a965dc39_u(t_265, x_264, t_266, t_267);
t_269 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_270 = k_strata_kernel_json_types_TenantOperation_40bf7fd6_k3066da05();
t_271 = k_strata_kernel_json_types_Expr_91450e05(v_252);
x_272 = k_std_map_insert_a965dc39_u(t_269, x_268, t_270, t_271);
t_273 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_272)) };
t_274 = k_std_map_insert_a965dc39_u(t_253, t_254, t_255, t_273);
r_275 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_274)) };
return r_275;
}

pub fn k_strata_kernel_json_types_TenantOperation_4aa1e3d9(mut a0: Tstrata_types_TenantOperationSubject) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_Json;
let mut x_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_6: Arc<String>;
let mut t_7: Tstrata_types_Json;
let mut x_8: Tstd_Map_3e2222ea;
let mut r_13: Tstd_Map_3e2222ea;
let mut x_14: Tstd_Map_3e2222ea;
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_TenantOperation_4aa1e3d9_k05558982();
t_3 = k_strata_kernel_json_types_ObjectTypeId_e0e13bc5(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_TenantOperation_4aa1e3d9_kedb530c7();
t_7 = k_strata_kernel_json_str_a5e0b490(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_13 = x_8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_9: Tstrata_types_FieldId;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Arc<String>;
let mut t_12: Tstrata_types_Json;
v_9 = __f0;
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_strata_kernel_json_types_TenantOperation_4aa1e3d9_k6b9e23da();
t_12 = k_strata_kernel_json_types_FieldId_83f6a6f5(v_9);
r_13 = k_std_map_insert_a965dc39_u(t_10, x_8, t_11, t_12);
}
_ => {
__nm_trap();
}
}
}
x_14 = r_13;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_14)) };
}

fn k_strata_kernel_json_types_TenantOperation_4aa1e3d9_k05558982__nm_init() -> Arc<String> {
return Arc::new(String::from("object"));
}

pub fn k_strata_kernel_json_types_TenantOperation_4aa1e3d9_k05558982() -> Arc<String> { __nm_konst(18121286409053920614u64, "k_strata_kernel_json_types_TenantOperation_4aa1e3d9_k05558982", k_strata_kernel_json_types_TenantOperation_4aa1e3d9_k05558982__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_4aa1e3d9_k6b9e23da__nm_init() -> Arc<String> {
return Arc::new(String::from("self_action"));
}

pub fn k_strata_kernel_json_types_TenantOperation_4aa1e3d9_k6b9e23da() -> Arc<String> { __nm_konst(8315348601593657463u64, "k_strata_kernel_json_types_TenantOperation_4aa1e3d9_k6b9e23da", k_strata_kernel_json_types_TenantOperation_4aa1e3d9_k6b9e23da__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_4aa1e3d9_kedb530c7__nm_init() -> Arc<String> {
return Arc::new(String::from("input"));
}

pub fn k_strata_kernel_json_types_TenantOperation_4aa1e3d9_kedb530c7() -> Arc<String> { __nm_konst(2935667422067070166u64, "k_strata_kernel_json_types_TenantOperation_4aa1e3d9_kedb530c7", k_strata_kernel_json_types_TenantOperation_4aa1e3d9_kedb530c7__nm_init) }

pub fn k_strata_kernel_json_types_TenantOperation_7b0a599d(mut a0: Tstrata_types_TenantOperationLeg) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_Json;
let mut x_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_6: Arc<String>;
let mut t_7: Tstrata_types_Json;
let mut x_8: Tstd_Map_3e2222ea;
let mut r_13: Tstd_Map_3e2222ea;
let mut x_14: Tstd_Map_3e2222ea;
let mut t_15: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_16: Arc<String>;
let mut t_17: Tstrata_types_Json;
let mut x_18: Tstd_Map_3e2222ea;
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_TenantOperation_7b0a599d_ka9eea0fb();
t_3 = k_strata_kernel_json_types_TenantOperation_d815211b(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_TenantOperation_7b0a599d_kb0969ebc();
t_7 = k_strata_kernel_json_types_LedgerUnit_249374ef(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_13 = x_8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_9: Tstrata_types_Expr;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Arc<String>;
let mut t_12: Tstrata_types_Json;
v_9 = __f0;
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_strata_kernel_json_types_TenantOperation_7b0a599d_kcb46e5a6();
t_12 = k_strata_kernel_json_types_Expr_91450e05(v_9);
r_13 = k_std_map_insert_a965dc39_u(t_10, x_8, t_11, t_12);
}
_ => {
__nm_trap();
}
}
}
x_14 = r_13;
t_15 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_16 = k_strata_kernel_json_types_TenantOperation_7b0a599d_ke9e36b74();
t_17 = k_strata_kernel_json_types_Expr_91450e05(a0.f_3);
x_18 = k_std_map_insert_a965dc39_u(t_15, x_14, t_16, t_17);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_18)) };
}

fn k_strata_kernel_json_types_TenantOperation_7b0a599d_ka9eea0fb__nm_init() -> Arc<String> {
return Arc::new(String::from("owner"));
}

pub fn k_strata_kernel_json_types_TenantOperation_7b0a599d_ka9eea0fb() -> Arc<String> { __nm_konst(10017027334701231380u64, "k_strata_kernel_json_types_TenantOperation_7b0a599d_ka9eea0fb", k_strata_kernel_json_types_TenantOperation_7b0a599d_ka9eea0fb__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_7b0a599d_kb0969ebc__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_types_TenantOperation_7b0a599d_kb0969ebc() -> Arc<String> { __nm_konst(17978554597456593038u64, "k_strata_kernel_json_types_TenantOperation_7b0a599d_kb0969ebc", k_strata_kernel_json_types_TenantOperation_7b0a599d_kb0969ebc__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_7b0a599d_kcb46e5a6__nm_init() -> Arc<String> {
return Arc::new(String::from("scope"));
}

pub fn k_strata_kernel_json_types_TenantOperation_7b0a599d_kcb46e5a6() -> Arc<String> { __nm_konst(3245611349580145449u64, "k_strata_kernel_json_types_TenantOperation_7b0a599d_kcb46e5a6", k_strata_kernel_json_types_TenantOperation_7b0a599d_kcb46e5a6__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_7b0a599d_ke9e36b74__nm_init() -> Arc<String> {
return Arc::new(String::from("amount"));
}

pub fn k_strata_kernel_json_types_TenantOperation_7b0a599d_ke9e36b74() -> Arc<String> { __nm_konst(15513536826226481598u64, "k_strata_kernel_json_types_TenantOperation_7b0a599d_ke9e36b74", k_strata_kernel_json_types_TenantOperation_7b0a599d_ke9e36b74__nm_init) }

pub fn k_strata_kernel_json_types_TenantOperation_7d0fdbff(mut a0: Tstrata_types_TenantOperationId) -> Tstrata_types_Json {
return k_strata_kernel_json_str_a5e0b490(a0.f_0);
}

pub fn k_strata_kernel_json_types_TenantOperation_98c2ba6f(mut a0: Tstrata_types_TenantOperationDef) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_Json;
let mut x_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_6: Arc<String>;
let mut t_7: Tstrata_types_Json;
let mut x_8: Tstd_Map_3e2222ea;
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_10: Arc<String>;
let mut t_11: Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Tstrata_types_Json>;
let mut t_12: Tstrata_types_Json;
let mut x_13: Tstd_Map_3e2222ea;
let mut t_14: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_15: Arc<String>;
let mut t_16: Tstrata_types_Json;
let mut x_17: Tstd_Map_3e2222ea;
let mut t_18: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_19: Arc<String>;
let mut t_20: Arc<dyn Fn(Tstrata_types_TenantOperationSubject) -> Tstrata_types_Json>;
let mut t_21: Tstrata_types_Json;
let mut x_22: Tstd_Map_3e2222ea;
let mut t_23: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_24: Arc<String>;
let mut t_25: Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Tstrata_types_Json>;
let mut t_26: Tstrata_types_Json;
let mut x_27: Tstd_Map_3e2222ea;
let mut t_28: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_29: Arc<String>;
let mut t_30: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json>;
let mut t_31: Tstrata_types_Json;
let mut x_32: Tstd_Map_3e2222ea;
let mut r_37: Tstd_Map_3e2222ea;
let mut x_38: Tstd_Map_3e2222ea;
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_TenantOperation_98c2ba6f_kb2d0a300();
t_3 = k_strata_kernel_json_types_TenantOperation_7d0fdbff(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_TenantOperation_98c2ba6f_k5bb03d64();
t_7 = k_strata_kernel_json_str_a5e0b490(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_json_types_TenantOperation_98c2ba6f_k28f68c80();
t_11 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationInput| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_200957cc(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Tstrata_types_Json>) };
t_12 = k_strata_kernel_json_array_cae96dfd_u(t_11, a0.f_2);
x_13 = k_std_map_insert_a965dc39_u(t_9, x_8, t_10, t_12);
t_14 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_15 = k_strata_kernel_json_types_TenantOperation_98c2ba6f_kfcc641c7();
t_16 = k_strata_kernel_json_types_TenantOperation_bc33b4e1(a0.f_3);
x_17 = k_std_map_insert_a965dc39_u(t_14, x_13, t_15, t_16);
t_18 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_19 = k_strata_kernel_json_types_TenantOperation_98c2ba6f_k682e3be6();
t_20 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationSubject| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_4aa1e3d9(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationSubject) -> Tstrata_types_Json>) };
t_21 = k_strata_kernel_json_option_2f10ff15_u(t_20, a0.f_4);
x_22 = k_std_map_insert_a965dc39_u(t_18, x_17, t_19, t_21);
t_23 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_24 = k_strata_kernel_json_types_TenantOperation_98c2ba6f_kb18cf686();
t_25 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationCondition| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_e1958ce0(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Tstrata_types_Json>) };
t_26 = k_strata_kernel_json_array_dc70fd3b_u(t_25, a0.f_5);
x_27 = k_std_map_insert_a965dc39_u(t_23, x_22, t_24, t_26);
t_28 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_29 = k_strata_kernel_json_types_TenantOperation_98c2ba6f_k3ede385f();
t_30 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantOperation_40bf7fd6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Tstrata_types_Json>) };
t_31 = k_strata_kernel_json_array_1590090c_u(t_30, a0.f_6);
x_32 = k_std_map_insert_a965dc39_u(t_28, x_27, t_29, t_31);
{ let __nm_s = a0.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2a84d40::C0 => {
r_37 = x_32;
}
__nm_Tstd_Option_f2a84d40::C1(__f0) => {
let mut v_33: Tstrata_types_AgentPolicy;
let mut t_34: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_35: Arc<String>;
let mut t_36: Tstrata_types_Json;
v_33 = __f0;
t_34 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_35 = k_strata_kernel_json_types_TenantOperation_98c2ba6f_ke4860325();
t_36 = k_strata_kernel_json_types_AgentPolicy_768f4c28(v_33);
r_37 = k_std_map_insert_a965dc39_u(t_34, x_32, t_35, t_36);
}
_ => {
__nm_trap();
}
}
}
x_38 = r_37;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_38)) };
}

fn k_strata_kernel_json_types_TenantOperation_98c2ba6f_k28f68c80__nm_init() -> Arc<String> {
return Arc::new(String::from("inputs"));
}

pub fn k_strata_kernel_json_types_TenantOperation_98c2ba6f_k28f68c80() -> Arc<String> { __nm_konst(10378001540041421555u64, "k_strata_kernel_json_types_TenantOperation_98c2ba6f_k28f68c80", k_strata_kernel_json_types_TenantOperation_98c2ba6f_k28f68c80__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_98c2ba6f_k3ede385f__nm_init() -> Arc<String> {
return Arc::new(String::from("steps"));
}

pub fn k_strata_kernel_json_types_TenantOperation_98c2ba6f_k3ede385f() -> Arc<String> { __nm_konst(5140829949337465566u64, "k_strata_kernel_json_types_TenantOperation_98c2ba6f_k3ede385f", k_strata_kernel_json_types_TenantOperation_98c2ba6f_k3ede385f__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_98c2ba6f_k5bb03d64__nm_init() -> Arc<String> {
return Arc::new(String::from("label"));
}

pub fn k_strata_kernel_json_types_TenantOperation_98c2ba6f_k5bb03d64() -> Arc<String> { __nm_konst(9532912944204013867u64, "k_strata_kernel_json_types_TenantOperation_98c2ba6f_k5bb03d64", k_strata_kernel_json_types_TenantOperation_98c2ba6f_k5bb03d64__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_98c2ba6f_k682e3be6__nm_init() -> Arc<String> {
return Arc::new(String::from("subject"));
}

pub fn k_strata_kernel_json_types_TenantOperation_98c2ba6f_k682e3be6() -> Arc<String> { __nm_konst(11970354267389676797u64, "k_strata_kernel_json_types_TenantOperation_98c2ba6f_k682e3be6", k_strata_kernel_json_types_TenantOperation_98c2ba6f_k682e3be6__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_98c2ba6f_kb18cf686__nm_init() -> Arc<String> {
return Arc::new(String::from("conditions"));
}

pub fn k_strata_kernel_json_types_TenantOperation_98c2ba6f_kb18cf686() -> Arc<String> { __nm_konst(17028168472326390207u64, "k_strata_kernel_json_types_TenantOperation_98c2ba6f_kb18cf686", k_strata_kernel_json_types_TenantOperation_98c2ba6f_kb18cf686__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_98c2ba6f_kb2d0a300__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_kernel_json_types_TenantOperation_98c2ba6f_kb2d0a300() -> Arc<String> { __nm_konst(18420757659581446168u64, "k_strata_kernel_json_types_TenantOperation_98c2ba6f_kb2d0a300", k_strata_kernel_json_types_TenantOperation_98c2ba6f_kb2d0a300__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_98c2ba6f_ke4860325__nm_init() -> Arc<String> {
return Arc::new(String::from("agent_policy"));
}

pub fn k_strata_kernel_json_types_TenantOperation_98c2ba6f_ke4860325() -> Arc<String> { __nm_konst(5112510313792652192u64, "k_strata_kernel_json_types_TenantOperation_98c2ba6f_ke4860325", k_strata_kernel_json_types_TenantOperation_98c2ba6f_ke4860325__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_98c2ba6f_kfcc641c7__nm_init() -> Arc<String> {
return Arc::new(String::from("invokers"));
}

pub fn k_strata_kernel_json_types_TenantOperation_98c2ba6f_kfcc641c7() -> Arc<String> { __nm_konst(9905197451299623207u64, "k_strata_kernel_json_types_TenantOperation_98c2ba6f_kfcc641c7", k_strata_kernel_json_types_TenantOperation_98c2ba6f_kfcc641c7__nm_init) }

pub fn k_strata_kernel_json_types_TenantOperation_bc33b4e1(mut a0: Tstrata_types_TenantOperationInvokers) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_Json;
let mut x_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_6: Arc<String>;
let mut t_7: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>;
let mut t_8: Tstrata_types_Json;
let mut x_9: Tstd_Map_3e2222ea;
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_TenantOperation_bc33b4e1_k2f65c45d();
t_3 = k_strata_kernel_json_bool_34b91b0e(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_TenantOperation_bc33b4e1_k695aaf96();
t_7 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Tstrata_types_Json { k_strata_kernel_json_types_RoleId_1a2b3752(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>) };
t_8 = k_strata_kernel_json_set_31bb4736_u(t_7, a0.f_1);
x_9 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_8);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_9)) };
}

fn k_strata_kernel_json_types_TenantOperation_bc33b4e1_k2f65c45d__nm_init() -> Arc<String> {
return Arc::new(String::from("signed_in"));
}

pub fn k_strata_kernel_json_types_TenantOperation_bc33b4e1_k2f65c45d() -> Arc<String> { __nm_konst(8903437245112182192u64, "k_strata_kernel_json_types_TenantOperation_bc33b4e1_k2f65c45d", k_strata_kernel_json_types_TenantOperation_bc33b4e1_k2f65c45d__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_bc33b4e1_k695aaf96__nm_init() -> Arc<String> {
return Arc::new(String::from("roles"));
}

pub fn k_strata_kernel_json_types_TenantOperation_bc33b4e1_k695aaf96() -> Arc<String> { __nm_konst(18047087137153588137u64, "k_strata_kernel_json_types_TenantOperation_bc33b4e1_k695aaf96", k_strata_kernel_json_types_TenantOperation_bc33b4e1_k695aaf96__nm_init) }

pub fn k_strata_kernel_json_types_TenantOperation_d815211b(mut a0: Tstrata_types_TenantOperationPostingOwner) -> Tstrata_types_Json {
let mut r_22: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationPostingOwner::C0 => {
r_22 = k_strata_kernel_json_types_TenantOperation_d815211b_k0437eb59();
}
__nm_Tstrata_types_TenantOperationPostingOwner::C1(__f0) => {
let mut v_0: Tstrata_types_LedgerPoolName;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Tstd_Map_3e2222ea;
let mut t_3: Arc<String>;
let mut x_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_6: Arc<String>;
let mut t_7: Tstrata_types_Json;
let mut x_8: Tstd_Map_3e2222ea;
let mut t_9: Tstrata_types_Json;
let mut t_10: Tstd_Map_3e2222ea;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_std_map_empty_0cbb3f3c();
t_3 = k_strata_kernel_json_types_TenantOperation_d815211b_kaa9d95a9();
x_4 = k_std_map_empty_0cbb3f3c();
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_TenantOperation_d815211b_k28d1da58();
t_7 = k_strata_kernel_json_types_LedgerPoolName_3dad6675(v_0);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
t_9 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_8)) };
t_10 = k_std_map_insert_a965dc39_u(t_1, t_2, t_3, t_9);
r_22 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_10)) };
}
__nm_Tstrata_types_TenantOperationPostingOwner::C2(__f0) => {
let mut v_11: Tstrata_types_Expr;
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_13: Tstd_Map_3e2222ea;
let mut t_14: Arc<String>;
let mut x_15: Tstd_Map_3e2222ea;
let mut t_16: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_17: Arc<String>;
let mut t_18: Tstrata_types_Json;
let mut x_19: Tstd_Map_3e2222ea;
let mut t_20: Tstrata_types_Json;
let mut t_21: Tstd_Map_3e2222ea;
v_11 = __f0;
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = k_std_map_empty_0cbb3f3c();
t_14 = k_strata_kernel_json_types_TenantOperation_d815211b_kdef187b3();
x_15 = k_std_map_empty_0cbb3f3c();
t_16 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_17 = k_strata_kernel_json_types_TenantOperation_d815211b_kec7e30dc();
t_18 = k_strata_kernel_json_types_Expr_91450e05(v_11);
x_19 = k_std_map_insert_a965dc39_u(t_16, x_15, t_17, t_18);
t_20 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_19)) };
t_21 = k_std_map_insert_a965dc39_u(t_12, t_13, t_14, t_20);
r_22 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_21)) };
}
_ => {
__nm_trap();
}
}
}
return r_22;
}

fn k_strata_kernel_json_types_TenantOperation_d815211b_k0437eb59__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Invoker")))) };
}

pub fn k_strata_kernel_json_types_TenantOperation_d815211b_k0437eb59() -> Tstrata_types_Json { __nm_konst(1129300021874569077u64, "k_strata_kernel_json_types_TenantOperation_d815211b_k0437eb59", k_strata_kernel_json_types_TenantOperation_d815211b_k0437eb59__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_d815211b_k28d1da58__nm_init() -> Arc<String> {
return Arc::new(String::from("pool"));
}

pub fn k_strata_kernel_json_types_TenantOperation_d815211b_k28d1da58() -> Arc<String> { __nm_konst(8455275650816230600u64, "k_strata_kernel_json_types_TenantOperation_d815211b_k28d1da58", k_strata_kernel_json_types_TenantOperation_d815211b_k28d1da58__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_d815211b_kaa9d95a9__nm_init() -> Arc<String> {
return Arc::new(String::from("Pool"));
}

pub fn k_strata_kernel_json_types_TenantOperation_d815211b_kaa9d95a9() -> Arc<String> { __nm_konst(1743138073360794138u64, "k_strata_kernel_json_types_TenantOperation_d815211b_kaa9d95a9", k_strata_kernel_json_types_TenantOperation_d815211b_kaa9d95a9__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_d815211b_kdef187b3__nm_init() -> Arc<String> {
return Arc::new(String::from("Principal"));
}

pub fn k_strata_kernel_json_types_TenantOperation_d815211b_kdef187b3() -> Arc<String> { __nm_konst(8178150603304500184u64, "k_strata_kernel_json_types_TenantOperation_d815211b_kdef187b3", k_strata_kernel_json_types_TenantOperation_d815211b_kdef187b3__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_d815211b_kec7e30dc__nm_init() -> Arc<String> {
return Arc::new(String::from("principal"));
}

pub fn k_strata_kernel_json_types_TenantOperation_d815211b_kec7e30dc() -> Arc<String> { __nm_konst(1104424171181190116u64, "k_strata_kernel_json_types_TenantOperation_d815211b_kec7e30dc", k_strata_kernel_json_types_TenantOperation_d815211b_kec7e30dc__nm_init) }

pub fn k_strata_kernel_json_types_TenantOperation_e1958ce0(mut a0: Tstrata_types_TenantOperationCondition) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_Json;
let mut x_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_6: Arc<String>;
let mut t_7: Tstrata_types_Json;
let mut x_8: Tstd_Map_3e2222ea;
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_10: Arc<String>;
let mut t_11: Tstrata_types_Json;
let mut x_12: Tstd_Map_3e2222ea;
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_14: Arc<String>;
let mut t_15: Tstrata_types_Json;
let mut x_16: Tstd_Map_3e2222ea;
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_TenantOperation_e1958ce0_k46b144ea();
t_3 = k_strata_kernel_json_str_a5e0b490(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_TenantOperation_e1958ce0_kebd264d2();
t_7 = k_strata_kernel_json_types_Expr_91450e05(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_json_types_TenantOperation_e1958ce0_kc640e06e();
t_11 = k_strata_kernel_json_str_a5e0b490(a0.f_2);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, t_10, t_11);
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_json_types_TenantOperation_e1958ce0_kc79515e1();
t_15 = k_strata_kernel_json_str_a5e0b490(a0.f_3);
x_16 = k_std_map_insert_a965dc39_u(t_13, x_12, t_14, t_15);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_16)) };
}

fn k_strata_kernel_json_types_TenantOperation_e1958ce0_k46b144ea__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_kernel_json_types_TenantOperation_e1958ce0_k46b144ea() -> Arc<String> { __nm_konst(1749246836259298258u64, "k_strata_kernel_json_types_TenantOperation_e1958ce0_k46b144ea", k_strata_kernel_json_types_TenantOperation_e1958ce0_k46b144ea__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_e1958ce0_kc640e06e__nm_init() -> Arc<String> {
return Arc::new(String::from("error"));
}

pub fn k_strata_kernel_json_types_TenantOperation_e1958ce0_kc640e06e() -> Arc<String> { __nm_konst(11691168132228906834u64, "k_strata_kernel_json_types_TenantOperation_e1958ce0_kc640e06e", k_strata_kernel_json_types_TenantOperation_e1958ce0_kc640e06e__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_e1958ce0_kc79515e1__nm_init() -> Arc<String> {
return Arc::new(String::from("message"));
}

pub fn k_strata_kernel_json_types_TenantOperation_e1958ce0_kc79515e1() -> Arc<String> { __nm_konst(15617002565469354678u64, "k_strata_kernel_json_types_TenantOperation_e1958ce0_kc79515e1", k_strata_kernel_json_types_TenantOperation_e1958ce0_kc79515e1__nm_init) }

fn k_strata_kernel_json_types_TenantOperation_e1958ce0_kebd264d2__nm_init() -> Arc<String> {
return Arc::new(String::from("expr"));
}

pub fn k_strata_kernel_json_types_TenantOperation_e1958ce0_kebd264d2() -> Arc<String> { __nm_konst(17190505113628135559u64, "k_strata_kernel_json_types_TenantOperation_e1958ce0_kebd264d2", k_strata_kernel_json_types_TenantOperation_e1958ce0_kebd264d2__nm_init) }

pub fn k_strata_kernel_ledger_limit_ops_1111b436(mut a0: Arc<Vec<Tstrata_types_SchemaChange>>) -> Arc<Vec<Tstrata_types_DeltaOp>> {
let mut t_0: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_1: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_strata_kernel_ledger_limit_ops_1111b436_k5291bc1f();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.ledger.limit_ops");
let mut t_2: Tstrata_types_SchemaChange;
let mut r_114: Arc<Vec<Tstrata_types_DeltaOp>>;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
let mut v_49: Tstrata_types_LedgerLimit;
let mut r_53: Arc<Vec<Tstrata_types_DeltaOp>>;
v_49 = __f0;
{ let __nm_s = v_49.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_53 = t_1;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
let mut t_51: Tstrata_types_LedgerDelta;
let mut t_52: Tstrata_types_DeltaOp;
t_51 = Tstrata_types_LedgerDelta { v: Arc::new(__nm_Tstrata_types_LedgerDelta::C2(v_49)) };
t_52 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C8(t_51)) };
r_53 = { let mut __t = t_1; let __v = t_52; __nm_push("strata.kernel.ledger.limit_ops", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_114 = r_53;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
let mut v_54: Tstrata_types_LedgerDefinitionRef;
let mut r_66: Arc<Vec<Tstrata_types_DeltaOp>>;
v_54 = __f0;
{ let __nm_s = v_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerDefinitionRef::C2(__f0, __f1, __f2) => {
let mut v_57: Tstrata_types_LedgerUnit;
let mut v_58: Tstd_Option_fa0a2375;
let mut v_59: Tstd_Option_19a690c6;
let mut r_65: Arc<Vec<Tstrata_types_DeltaOp>>;
v_57 = __f0;
v_58 = __f1;
v_59 = __f2;
{ let __nm_s = v_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_65 = t_1;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
let mut v_60: Tstrata_types_LedgerOwner;
let mut t_61: Arc<String>;
let mut t_62: Tstrata_types_LedgerScope;
let mut t_63: Tstrata_types_LedgerDelta;
let mut t_64: Tstrata_types_DeltaOp;
v_60 = __f0;
t_61 = k_strata_kernel_ledger_scope_text_dc8db58d(v_59);
t_62 = k_strata_kernel_ledger_scope_value_6b18bec3(t_61);
t_63 = Tstrata_types_LedgerDelta { v: Arc::new(__nm_Tstrata_types_LedgerDelta::C3(v_60, v_57, t_62)) };
t_64 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C8(t_63)) };
r_65 = { let mut __t = t_1; let __v = t_64; __nm_push("strata.kernel.ledger.limit_ops", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_66 = r_65;
}
_ => {
r_66 = t_1;
}
}
}
r_114 = r_66;
}
_ => {
r_114 = t_1;
}
}
}
t_1 = r_114;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_kernel_ledger_limit_ops_1111b436_k5291bc1f__nm_init() -> Arc<Vec<Tstrata_types_DeltaOp>> {
return Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
}

pub fn k_strata_kernel_ledger_limit_ops_1111b436_k5291bc1f() -> Arc<Vec<Tstrata_types_DeltaOp>> { __nm_konst(14109969817136394924u64, "k_strata_kernel_ledger_limit_ops_1111b436_k5291bc1f", k_strata_kernel_ledger_limit_ops_1111b436_k5291bc1f__nm_init) }

pub fn k_strata_kernel_ledger_policy_fields_b1f74f63(mut a0: u8) -> Tstd_Map_32c06dab {
let mut t_0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_1: Arc<Vec<Tstd_Tuple2_0a298ea2>>;
t_0 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_ledger_policy_fields_b1f74f63_ke0ea281b();
return k_std_map_of_entries_6cbb4cd3_u(t_0, t_1);
}

fn k_strata_kernel_ledger_policy_fields_b1f74f63_ke0ea281b__nm_init() -> Arc<Vec<Tstd_Tuple2_0a298ea2>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_0a298ea2>>;
let mut t_1: Tstrata_types_FieldId;
let mut t_2: Tstrata_types_FieldId;
let mut t_3: Tstrata_types_FieldType;
let mut t_4: Tstd_Option_28e54c83;
let mut t_5: Tstd_Option_28e54c83;
let mut t_6: Tstd_Option_d492c3dc;
let mut t_7: Tstd_Option_256324a5;
let mut t_8: Tstd_Option_28e54c83;
let mut t_9: Tstrata_types_FieldDef;
let mut t_10: Tstd_Tuple2_0a298ea2;
let mut t_11: Arc<Vec<Tstd_Tuple2_0a298ea2>>;
let mut t_12: Tstrata_types_FieldId;
let mut t_13: Tstrata_types_FieldId;
let mut t_14: Tstrata_types_FieldType;
let mut t_15: Tstd_Option_28e54c83;
let mut t_16: Tstd_Option_28e54c83;
let mut t_17: Tstd_Option_d492c3dc;
let mut t_18: Tstd_Option_256324a5;
let mut t_19: Tstd_Option_28e54c83;
let mut t_20: Tstrata_types_FieldDef;
let mut t_21: Tstd_Tuple2_0a298ea2;
let mut t_22: Arc<Vec<Tstd_Tuple2_0a298ea2>>;
let mut t_23: Tstrata_types_FieldId;
let mut t_24: Tstrata_types_FieldId;
let mut t_25: Tstrata_types_FieldType;
let mut t_26: Tstd_Option_28e54c83;
let mut t_27: Tstd_Option_28e54c83;
let mut t_28: Tstd_Option_d492c3dc;
let mut t_29: Tstd_Option_256324a5;
let mut t_30: Tstd_Option_28e54c83;
let mut t_31: Tstrata_types_FieldDef;
let mut t_32: Tstd_Tuple2_0a298ea2;
let mut t_33: Arc<Vec<Tstd_Tuple2_0a298ea2>>;
let mut t_34: Tstrata_types_FieldId;
let mut t_35: Tstrata_types_FieldId;
let mut t_36: Tstrata_types_FieldType;
let mut t_37: Tstd_Option_28e54c83;
let mut t_38: Tstd_Option_28e54c83;
let mut t_39: Tstd_Option_d492c3dc;
let mut t_40: Tstd_Option_256324a5;
let mut t_41: Tstd_Option_28e54c83;
let mut t_42: Tstrata_types_FieldDef;
let mut t_43: Tstd_Tuple2_0a298ea2;
let mut t_44: Arc<Vec<Tstd_Tuple2_0a298ea2>>;
let mut t_45: Tstrata_types_FieldId;
let mut t_46: Tstrata_types_FieldId;
let mut t_47: Tstrata_types_FieldType;
let mut t_48: Tstd_Option_28e54c83;
let mut t_49: Tstd_Option_28e54c83;
let mut t_50: Tstd_Option_d492c3dc;
let mut t_51: Tstd_Option_256324a5;
let mut t_52: Tstd_Option_28e54c83;
let mut t_53: Tstrata_types_FieldDef;
let mut t_54: Tstd_Tuple2_0a298ea2;
let mut t_55: Arc<Vec<Tstd_Tuple2_0a298ea2>>;
let mut t_56: Tstrata_types_FieldId;
let mut t_57: Tstrata_types_FieldId;
let mut t_58: Tstrata_types_FieldType;
let mut t_59: Tstd_Option_28e54c83;
let mut t_60: Tstd_Option_28e54c83;
let mut t_61: Tstd_Option_d492c3dc;
let mut t_62: Tstd_Option_256324a5;
let mut t_63: Tstd_Option_28e54c83;
let mut t_64: Tstrata_types_FieldDef;
let mut t_65: Tstd_Tuple2_0a298ea2;
let mut t_66: Arc<Vec<Tstd_Tuple2_0a298ea2>>;
let mut t_67: Tstrata_types_FieldId;
let mut t_68: Tstrata_types_FieldId;
let mut t_69: Tstrata_types_FieldType;
let mut t_70: Tstd_Option_28e54c83;
let mut t_71: Tstd_Option_28e54c83;
let mut t_72: Tstd_Option_d492c3dc;
let mut t_73: Tstd_Option_256324a5;
let mut t_74: Tstd_Option_28e54c83;
let mut t_75: Tstrata_types_FieldDef;
let mut t_76: Tstd_Tuple2_0a298ea2;
let mut t_77: Arc<Vec<Tstd_Tuple2_0a298ea2>>;
let mut t_78: Tstrata_types_FieldId;
let mut t_79: Tstrata_types_FieldId;
let mut t_80: Tstrata_types_FieldType;
let mut t_81: Tstd_Option_28e54c83;
let mut t_82: Tstd_Option_28e54c83;
let mut t_83: Tstd_Option_d492c3dc;
let mut t_84: Tstd_Option_256324a5;
let mut t_85: Tstd_Option_28e54c83;
let mut t_86: Tstrata_types_FieldDef;
let mut t_87: Tstd_Tuple2_0a298ea2;
t_0 = Arc::new(Vec::<Tstd_Tuple2_0a298ea2>::new());
t_1 = Tstrata_types_FieldId { f_0: Arc::new(String::from("owner")) };
t_2 = Tstrata_types_FieldId { f_0: Arc::new(String::from("owner")) };
t_3 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) };
t_4 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_5 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_6 = Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) };
t_7 = Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) };
t_8 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_9 = Tstrata_types_FieldDef { f_0: t_2, f_1: Arc::new(String::from("owner")), f_2: t_3, f_3: 0u8, f_4: 0u8, f_5: t_4, f_6: t_5, f_7: t_6, f_8: t_7, f_9: t_8 };
t_10 = Tstd_Tuple2_0a298ea2 { f_0: t_1, f_1: t_9 };
t_11 = { let mut __t = t_0; let __v = t_10; __nm_push("strata.kernel.ledger_policy.fields", &mut __t, __v); __t };
t_12 = Tstrata_types_FieldId { f_0: Arc::new(String::from("pool")) };
t_13 = Tstrata_types_FieldId { f_0: Arc::new(String::from("pool")) };
t_14 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) };
t_15 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_16 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_17 = Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) };
t_18 = Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) };
t_19 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_20 = Tstrata_types_FieldDef { f_0: t_13, f_1: Arc::new(String::from("pool")), f_2: t_14, f_3: 0u8, f_4: 0u8, f_5: t_15, f_6: t_16, f_7: t_17, f_8: t_18, f_9: t_19 };
t_21 = Tstd_Tuple2_0a298ea2 { f_0: t_12, f_1: t_20 };
t_22 = { let mut __t = t_11; let __v = t_21; __nm_push("strata.kernel.ledger_policy.fields", &mut __t, __v); __t };
t_23 = Tstrata_types_FieldId { f_0: Arc::new(String::from("unit")) };
t_24 = Tstrata_types_FieldId { f_0: Arc::new(String::from("unit")) };
t_25 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) };
t_26 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_27 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_28 = Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) };
t_29 = Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) };
t_30 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_31 = Tstrata_types_FieldDef { f_0: t_24, f_1: Arc::new(String::from("unit")), f_2: t_25, f_3: 0u8, f_4: 0u8, f_5: t_26, f_6: t_27, f_7: t_28, f_8: t_29, f_9: t_30 };
t_32 = Tstd_Tuple2_0a298ea2 { f_0: t_23, f_1: t_31 };
t_33 = { let mut __t = t_22; let __v = t_32; __nm_push("strata.kernel.ledger_policy.fields", &mut __t, __v); __t };
t_34 = Tstrata_types_FieldId { f_0: Arc::new(String::from("scope")) };
t_35 = Tstrata_types_FieldId { f_0: Arc::new(String::from("scope")) };
t_36 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) };
t_37 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_38 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_39 = Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) };
t_40 = Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) };
t_41 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_42 = Tstrata_types_FieldDef { f_0: t_35, f_1: Arc::new(String::from("scope")), f_2: t_36, f_3: 0u8, f_4: 0u8, f_5: t_37, f_6: t_38, f_7: t_39, f_8: t_40, f_9: t_41 };
t_43 = Tstd_Tuple2_0a298ea2 { f_0: t_34, f_1: t_42 };
t_44 = { let mut __t = t_33; let __v = t_43; __nm_push("strata.kernel.ledger_policy.fields", &mut __t, __v); __t };
t_45 = Tstrata_types_FieldId { f_0: Arc::new(String::from("amount")) };
t_46 = Tstrata_types_FieldId { f_0: Arc::new(String::from("amount")) };
t_47 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C1) };
t_48 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_49 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_50 = Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) };
t_51 = Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) };
t_52 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_53 = Tstrata_types_FieldDef { f_0: t_46, f_1: Arc::new(String::from("amount")), f_2: t_47, f_3: 0u8, f_4: 0u8, f_5: t_48, f_6: t_49, f_7: t_50, f_8: t_51, f_9: t_52 };
t_54 = Tstd_Tuple2_0a298ea2 { f_0: t_45, f_1: t_53 };
t_55 = { let mut __t = t_44; let __v = t_54; __nm_push("strata.kernel.ledger_policy.fields", &mut __t, __v); __t };
t_56 = Tstrata_types_FieldId { f_0: Arc::new(String::from("reason")) };
t_57 = Tstrata_types_FieldId { f_0: Arc::new(String::from("reason")) };
t_58 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) };
t_59 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_60 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_61 = Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) };
t_62 = Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) };
t_63 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_64 = Tstrata_types_FieldDef { f_0: t_57, f_1: Arc::new(String::from("reason")), f_2: t_58, f_3: 0u8, f_4: 0u8, f_5: t_59, f_6: t_60, f_7: t_61, f_8: t_62, f_9: t_63 };
t_65 = Tstd_Tuple2_0a298ea2 { f_0: t_56, f_1: t_64 };
t_66 = { let mut __t = t_55; let __v = t_65; __nm_push("strata.kernel.ledger_policy.fields", &mut __t, __v); __t };
t_67 = Tstrata_types_FieldId { f_0: Arc::new(String::from("caused_by")) };
t_68 = Tstrata_types_FieldId { f_0: Arc::new(String::from("caused_by")) };
t_69 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) };
t_70 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_71 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_72 = Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) };
t_73 = Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) };
t_74 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_75 = Tstrata_types_FieldDef { f_0: t_68, f_1: Arc::new(String::from("caused_by")), f_2: t_69, f_3: 0u8, f_4: 0u8, f_5: t_70, f_6: t_71, f_7: t_72, f_8: t_73, f_9: t_74 };
t_76 = Tstd_Tuple2_0a298ea2 { f_0: t_67, f_1: t_75 };
t_77 = { let mut __t = t_66; let __v = t_76; __nm_push("strata.kernel.ledger_policy.fields", &mut __t, __v); __t };
t_78 = Tstrata_types_FieldId { f_0: Arc::new(String::from("at")) };
t_79 = Tstrata_types_FieldId { f_0: Arc::new(String::from("at")) };
t_80 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C3) };
t_81 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_82 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_83 = Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) };
t_84 = Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) };
t_85 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_86 = Tstrata_types_FieldDef { f_0: t_79, f_1: Arc::new(String::from("at")), f_2: t_80, f_3: 0u8, f_4: 0u8, f_5: t_81, f_6: t_82, f_7: t_83, f_8: t_84, f_9: t_85 };
t_87 = Tstd_Tuple2_0a298ea2 { f_0: t_78, f_1: t_86 };
return { let mut __t = t_77; let __v = t_87; __nm_push("strata.kernel.ledger_policy.fields", &mut __t, __v); __t };
}

pub fn k_strata_kernel_ledger_policy_fields_b1f74f63_ke0ea281b() -> Arc<Vec<Tstd_Tuple2_0a298ea2>> { __nm_konst(17547828993538889204u64, "k_strata_kernel_ledger_policy_fields_b1f74f63_ke0ea281b", k_strata_kernel_ledger_policy_fields_b1f74f63_ke0ea281b__nm_init) }

pub fn k_strata_kernel_limits_MAX_FIELDS_PER_OBJE_ff14ced2(mut a0: u8) -> Big {
return Big::S(100i64);
}

pub fn k_strata_kernel_limits_MAX_OBJECTS_47f36b38(mut a0: u8) -> Big {
return Big::S(200i64);
}

pub fn k_strata_kernel_limits_MAX_PAGE_SIZE_76b179c8(mut a0: u8) -> u32 {
return 200u32;
}

pub fn k_strata_kernel_limits_MAX_POLICIES_c54c2726(mut a0: u8) -> Big {
return Big::S(500i64);
}

pub fn k_strata_kernel_limits_MAX_QUERIES_7fcfd84e(mut a0: u8) -> Big {
return Big::S(500i64);
}

pub fn k_strata_kernel_limits_MAX_TREE_DEPTH_dd22196b(mut a0: u8) -> u32 {
return 32u32;
}

pub fn k_strata_kernel_object_meta_deleted_record_32b54736_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstrata_types_Result_761ff79a {
let mut t_0: Arc<Vec<Tstd_Tuple2_168a05a7>>;
let mut t_1: Tstrata_types_Result_761ff79a;
let mut t_2: Tstrata_types_Result_761ff79a;
let mut t_4: u64;
let mut t_5: u64;
t_0 = k_strata_kernel_object_meta_removals_063464d0(a1);
t_1 = k_strata_kernel_object_meta_deleted_record_32b54736_u_kd56b48b8();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.object_meta.deleted_records");
let mut t_3: Tstd_Tuple2_168a05a7;
let mut r_34: Tstrata_types_Result_761ff79a;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_761ff79a::C0(__f0) => {
let mut v_7: Tstrata_types_Result_05666df5;
let mut r_32: Tstrata_types_Result_761ff79a;
v_7 = __f0.clone();
{ let __nm_s = v_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_05666df5::C0(__f0) => {
let mut v_8: Arc<Vec<Tstrata_types_Record>>;
let mut x_9: Tstrata_types_Result_ead41353;
let mut r_30: Tstrata_types_Result_761ff79a;
v_8 = __f0;
x_9 = k_strata_kernel_rules_Lookup_all_of_217610a1_u(a0.clone(), t_3.f_0.clone());
{ let __nm_s = x_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_10: Arc<Vec<Tstrata_types_Record>>;
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: u8;
let mut r_28: Tstrata_types_Result_761ff79a;
v_10 = __f0;
t_11 = __nm_bofu((((v_10.len() as u64)) as u128));
t_12 = Big::S(0i64);
t_13 = __nm_beq(t_11, t_12);
if (t_13) != 0 {
let mut t_14: Tstrata_types_Result_05666df5;
t_14 = Tstrata_types_Result_05666df5 { v: Arc::new(__nm_Tstrata_types_Result_05666df5::C0(v_8)) };
r_28 = Tstrata_types_Result_761ff79a { v: Arc::new(__nm_Tstrata_types_Result_761ff79a::C0(t_14)) };
} else {
let mut t_15: u8;
let mut r_27: Tstrata_types_Result_761ff79a;
t_15 = ((t_3.f_1) ^ (1u8));
if (t_15) != 0 {
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Big;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Tstrata_types_Result_05666df5;
t_16 = t_3.f_0.f_0;
t_17 = k_strata_kernel_object_meta_deleted_record_32b54736_u_k181f2e6a();
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = __nm_bofu(((({v_10}.len() as u64)) as u128));
t_20 = __nm_bdec(t_19);
t_21 = __nm_cat(t_18, &*{t_20});
t_22 = k_strata_kernel_object_meta_deleted_record_32b54736_u_k0337d9f7();
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = Tstrata_types_Result_05666df5 { v: Arc::new(__nm_Tstrata_types_Result_05666df5::C1(t_23)) };
r_27 = Tstrata_types_Result_761ff79a { v: Arc::new(__nm_Tstrata_types_Result_761ff79a::C0(t_24)) };
} else {
let mut t_25: Arc<Vec<Tstrata_types_Record>>;
let mut t_26: Tstrata_types_Result_05666df5;
t_25 = k_std_array_concat_4edfa6b5_u(v_8, v_10);
t_26 = Tstrata_types_Result_05666df5 { v: Arc::new(__nm_Tstrata_types_Result_05666df5::C0(t_25)) };
r_27 = Tstrata_types_Result_761ff79a { v: Arc::new(__nm_Tstrata_types_Result_761ff79a::C0(t_26)) };
}
r_28 = r_27;
}
r_30 = r_28;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_29: Tstrata_types_DomainError;
v_29 = __f0;
r_30 = Tstrata_types_Result_761ff79a { v: Arc::new(__nm_Tstrata_types_Result_761ff79a::C1(v_29)) };
}
_ => {
__nm_trap();
}
}
}
r_32 = r_30;
}
__nm_Tstrata_types_Result_05666df5::C1(__f0) => {
r_32 = t_2;
}
_ => {
__nm_trap();
}
}
}
r_34 = r_32;
}
__nm_Tstrata_types_Result_761ff79a::C1(__f0) => {
r_34 = t_2;
}
_ => {
__nm_trap();
}
}
}
t_2 = r_34;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

fn k_strata_kernel_object_meta_deleted_record_32b54736_u_k0337d9f7__nm_init() -> Arc<String> {
return Arc::new(String::from(" record(s); removing it deletes them, which the change does not say"));
}

pub fn k_strata_kernel_object_meta_deleted_record_32b54736_u_k0337d9f7() -> Arc<String> { __nm_konst(10664895578440795811u64, "k_strata_kernel_object_meta_deleted_record_32b54736_u_k0337d9f7", k_strata_kernel_object_meta_deleted_record_32b54736_u_k0337d9f7__nm_init) }

fn k_strata_kernel_object_meta_deleted_record_32b54736_u_k181f2e6a__nm_init() -> Arc<String> {
return Arc::new(String::from(" has "));
}

pub fn k_strata_kernel_object_meta_deleted_record_32b54736_u_k181f2e6a() -> Arc<String> { __nm_konst(9271475519557576935u64, "k_strata_kernel_object_meta_deleted_record_32b54736_u_k181f2e6a", k_strata_kernel_object_meta_deleted_record_32b54736_u_k181f2e6a__nm_init) }

fn k_strata_kernel_object_meta_deleted_record_32b54736_u_kd56b48b8__nm_init() -> Tstrata_types_Result_761ff79a {
let mut t_0: Arc<Vec<Tstrata_types_Record>>;
let mut t_1: Tstrata_types_Result_05666df5;
t_0 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_1 = Tstrata_types_Result_05666df5 { v: Arc::new(__nm_Tstrata_types_Result_05666df5::C0(t_0)) };
return Tstrata_types_Result_761ff79a { v: Arc::new(__nm_Tstrata_types_Result_761ff79a::C0(t_1)) };
}

pub fn k_strata_kernel_object_meta_deleted_record_32b54736_u_kd56b48b8() -> Tstrata_types_Result_761ff79a { __nm_konst(13144569076489214468u64, "k_strata_kernel_object_meta_deleted_record_32b54736_u_kd56b48b8", k_strata_kernel_object_meta_deleted_record_32b54736_u_kd56b48b8__nm_init) }

pub fn k_strata_kernel_object_meta_held_roles_6a9b8bde_u(mut a0: Tstrata_types_TenantState, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstd_Option_ac72a09a {
let mut t_0: Tstd_Option_ac72a09a;
let mut t_1: Tstd_Option_ac72a09a;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.object_meta.held_roles");
let mut t_2: Tstrata_types_SchemaChange;
let mut r_123: Tstd_Option_ac72a09a;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut r_121: Tstd_Option_ac72a09a;
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
let mut v_65: Tstrata_types_RoleId;
let mut t_66: Arc<Vec<Tstd_Set_a4e5261e>>;
let mut t_67: Big;
let mut t_68: Big;
let mut t_70: u64;
let mut t_71: u64;
let mut x_77: Big;
let mut t_78: Big;
let mut t_79: u8;
let mut r_88: Tstd_Option_ac72a09a;
v_65 = __f0;
t_66 = k_std_map_values_87b83d1c(a0.f_6.clone());
t_67 = Big::S(0i64);
t_68 = t_67;
t_70 = 0u64;
t_71 = (t_66.len() as u64);
'l_L_72: loop {
__nm_tick("strata.kernel.object_meta.held_roles");
let mut t_69: Tstd_Set_a4e5261e;
let mut t_73: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_74: u8;
let mut r_76: Big;
if ((((t_70) >= (t_71)) as u8)) != 0 {
break 'l_L_72;
} else {
}
t_69 = t_66[__nm_ix(t_70)].clone();
t_73 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_74 = k_std_set_has_4580e789_u(t_73, t_69, v_65.clone());
if (t_74) != 0 {
let mut t_75: Big;
t_75 = Big::S(1i64);
r_76 = __nm_badd(t_68, t_75);
} else {
r_76 = t_68;
}
t_68 = r_76;
t_70 = (t_70).wrapping_add(1u64);
}
x_77 = t_68;
t_78 = Big::S(0i64);
t_79 = __nm_blt(t_78, x_77.clone());
if (t_79) != 0 {
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Arc<String>;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
t_80 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_k742f3a17();
t_81 = __nm_cat(t_80, &*{v_65.f_0});
t_82 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_k56a53c24();
t_83 = __nm_cat(t_81, &*{t_82});
t_84 = __nm_bdec(x_77);
t_85 = __nm_cat(t_83, &*{t_84});
t_86 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kc1871355();
t_87 = __nm_cat(t_85, &*{t_86});
r_88 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_87)) };
} else {
r_88 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
r_121 = r_88;
}
_ => {
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
}
}
r_123 = r_121;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_122: Arc<String>;
v_122 = __f0;
r_123 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_122)) };
}
_ => {
__nm_trap();
}
}
}
t_1 = r_123;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_kernel_object_meta_held_roles_6a9b8bde_u_k56a53c24__nm_init() -> Arc<String> {
return Arc::new(String::from(" is held by "));
}

pub fn k_strata_kernel_object_meta_held_roles_6a9b8bde_u_k56a53c24() -> Arc<String> { __nm_konst(17255916734872860926u64, "k_strata_kernel_object_meta_held_roles_6a9b8bde_u_k56a53c24", k_strata_kernel_object_meta_held_roles_6a9b8bde_u_k56a53c24__nm_init) }

fn k_strata_kernel_object_meta_held_roles_6a9b8bde_u_k742f3a17__nm_init() -> Arc<String> {
return Arc::new(String::from("role "));
}

pub fn k_strata_kernel_object_meta_held_roles_6a9b8bde_u_k742f3a17() -> Arc<String> { __nm_konst(2311563508364427592u64, "k_strata_kernel_object_meta_held_roles_6a9b8bde_u_k742f3a17", k_strata_kernel_object_meta_held_roles_6a9b8bde_u_k742f3a17__nm_init) }

fn k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kc1871355__nm_init() -> Arc<String> {
return Arc::new(String::from(" principal(s); revoke it first"));
}

pub fn k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kc1871355() -> Arc<String> { __nm_konst(14264989402015533652u64, "k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kc1871355", k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kc1871355__nm_init) }

fn k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad() -> Tstd_Option_ac72a09a { __nm_konst(16150777043727257440u64, "k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad", k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad__nm_init) }

pub fn k_strata_kernel_query_plan_QueryPlan_is_sc_086c9319(mut a0: Tstrata_kernel_query_plan_QueryPlan) -> u8 {
let mut r_2: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
r_2 = 1u8;
}
_ => {
r_2 = 0u8;
}
}
}
return r_2;
}

pub fn k_strata_kernel_query_plan_describe_e06a09b4(mut a0: Tstrata_kernel_query_plan_QueryPlan) -> Arc<String> {
let mut r_17: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
r_17 = k_strata_kernel_query_plan_describe_e06a09b4_ke406306c();
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
let mut v_0: Tstrata_kernel_query_plan_IndexPlan;
let mut r_15: Arc<String>;
v_0 = __f0;
{ let __nm_s = v_0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
let mut v_6: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
v_6 = __f0;
t_8 = k_strata_kernel_query_plan_describe_e06a09b4_k8f60fb4e();
t_9 = v_0.f_0.f_0;
t_10 = k_strata_kernel_query_plan_describe_e06a09b4_k590189e7();
t_11 = k_strata_kernel_query_plan_describe_e06a09b4_keab6f0be();
t_12 = __nm_cat(v_6, &*{t_11});
t_13 = __nm_cat(t_10, &*{t_12});
t_14 = __nm_cat(t_9, &*{t_13});
r_15 = __nm_cat(t_8, &*{t_14});
}
_ => {
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
t_1 = k_strata_kernel_query_plan_describe_e06a09b4_kfd83047a();
t_2 = v_0.f_0.f_0;
r_15 = __nm_cat(t_1, &*{t_2});
}
}
}
r_17 = r_15;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
r_17 = k_strata_kernel_query_plan_describe_e06a09b4_kfe70624a();
}
_ => {
__nm_trap();
}
}
}
return r_17;
}

fn k_strata_kernel_query_plan_describe_e06a09b4_k590189e7__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_query_plan_describe_e06a09b4_k590189e7() -> Arc<String> { __nm_konst(8896339365438557352u64, "k_strata_kernel_query_plan_describe_e06a09b4_k590189e7", k_strata_kernel_query_plan_describe_e06a09b4_k590189e7__nm_init) }

fn k_strata_kernel_query_plan_describe_e06a09b4_k8f60fb4e__nm_init() -> Arc<String> {
return Arc::new(String::from("the pair index ("));
}

pub fn k_strata_kernel_query_plan_describe_e06a09b4_k8f60fb4e() -> Arc<String> { __nm_konst(1985153807462455671u64, "k_strata_kernel_query_plan_describe_e06a09b4_k8f60fb4e", k_strata_kernel_query_plan_describe_e06a09b4_k8f60fb4e__nm_init) }

fn k_strata_kernel_query_plan_describe_e06a09b4_ke406306c__nm_init() -> Arc<String> {
return Arc::new(String::from("a window of the type in record id order"));
}

pub fn k_strata_kernel_query_plan_describe_e06a09b4_ke406306c() -> Arc<String> { __nm_konst(18136212870972080563u64, "k_strata_kernel_query_plan_describe_e06a09b4_ke406306c", k_strata_kernel_query_plan_describe_e06a09b4_ke406306c__nm_init) }

fn k_strata_kernel_query_plan_describe_e06a09b4_keab6f0be__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_query_plan_describe_e06a09b4_keab6f0be() -> Arc<String> { __nm_konst(3299359712614024965u64, "k_strata_kernel_query_plan_describe_e06a09b4_keab6f0be", k_strata_kernel_query_plan_describe_e06a09b4_keab6f0be__nm_init) }

fn k_strata_kernel_query_plan_describe_e06a09b4_kfd83047a__nm_init() -> Arc<String> {
return Arc::new(String::from("the index of "));
}

pub fn k_strata_kernel_query_plan_describe_e06a09b4_kfd83047a() -> Arc<String> { __nm_konst(2676577758494425416u64, "k_strata_kernel_query_plan_describe_e06a09b4_kfd83047a", k_strata_kernel_query_plan_describe_e06a09b4_kfd83047a__nm_init) }

fn k_strata_kernel_query_plan_describe_e06a09b4_kfe70624a__nm_init() -> Arc<String> {
return Arc::new(String::from("a scan"));
}

pub fn k_strata_kernel_query_plan_describe_e06a09b4_kfe70624a() -> Arc<String> { __nm_konst(12551668445426219117u64, "k_strata_kernel_query_plan_describe_e06a09b4_kfe70624a", k_strata_kernel_query_plan_describe_e06a09b4_kfe70624a__nm_init) }

pub fn k_strata_kernel_query_plan_orderable_1ea09936_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Arc<String>) -> Tstrata_types_Result_6525f067 {
let mut t_0: Arc<String>;
let mut t_1: u8;
let mut t_2: Arc<String>;
let mut t_3: u8;
let mut t_4: u8;
let mut r_24: Tstrata_types_Result_6525f067;
t_0 = k_strata_kernel_query_plan_orderable_1ea09936_u_kdcc18384();
t_1 = __nm_seq(&*{a1.clone()}, &*{t_0});
t_2 = k_strata_kernel_query_plan_orderable_1ea09936_u_kca906208();
t_3 = __nm_seq(&*{a1.clone()}, &*{t_2});
t_4 = ((t_1) | (t_3));
if (t_4) != 0 {
r_24 = k_strata_kernel_query_plan_orderable_1ea09936_u_k791f50c2();
} else {
let mut t_5: Arc<String>;
let mut t_6: u8;
let mut r_23: Tstrata_types_Result_6525f067;
t_5 = k_strata_kernel_query_plan_orderable_1ea09936_u_k201ad609();
t_6 = k_std_str_starts_with_27c40306_u(a1.clone(), t_5);
if (t_6) != 0 {
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
t_7 = k_strata_kernel_query_plan_orderable_1ea09936_u_ke6f8f281();
t_8 = __nm_cat(a1, &*{t_7});
r_23 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_8)) };
} else {
let mut t_9: Tstrata_types_Result_567d44e7;
let mut r_22: Tstrata_types_Result_6525f067;
t_9 = k_strata_kernel_query_plan_indexable_e8945287_u(a0, a1.clone());
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
let mut v_10: Tstd_Tuple2_0a298ea2;
let mut t_11: Tstrata_types_FieldType;
let mut t_12: u8;
let mut r_20: Tstrata_types_Result_6525f067;
v_10 = __f0;
t_11 = v_10.f_1.f_2;
t_12 = k_strata_kernel_query_plan_rangeable_fa804c60(t_11);
if (t_12) != 0 {
r_20 = k_strata_kernel_query_plan_orderable_1ea09936_u_k791f50c2();
} else {
let mut t_13: Arc<String>;
let mut t_14: Big;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
t_13 = k_strata_kernel_query_plan_orderable_1ea09936_u_kd65465b9();
t_14 = k_strata_kernel_query_plan_INDEX_KEY_BYTES_e1f318cf(0u8);
t_15 = __nm_bdec(t_14);
t_16 = k_strata_kernel_query_plan_orderable_1ea09936_u_ke7d1d46b();
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = __nm_cat(t_13, &*{t_17});
t_19 = __nm_cat(a1, &*{t_18});
r_20 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_19)) };
}
r_22 = r_20;
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
let mut v_21: Arc<String>;
v_21 = __f0;
r_22 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_21)) };
}
_ => {
__nm_trap();
}
}
}
r_23 = r_22;
}
r_24 = r_23;
}
return r_24;
}

fn k_strata_kernel_query_plan_orderable_1ea09936_u_k201ad609__nm_init() -> Arc<String> {
return Arc::new(String::from("$"));
}

pub fn k_strata_kernel_query_plan_orderable_1ea09936_u_k201ad609() -> Arc<String> { __nm_konst(13330169132831165142u64, "k_strata_kernel_query_plan_orderable_1ea09936_u_k201ad609", k_strata_kernel_query_plan_orderable_1ea09936_u_k201ad609__nm_init) }

fn k_strata_kernel_query_plan_orderable_1ea09936_u_k791f50c2__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_kernel_query_plan_orderable_1ea09936_u_k791f50c2() -> Tstrata_types_Result_6525f067 { __nm_konst(11682952465761816954u64, "k_strata_kernel_query_plan_orderable_1ea09936_u_k791f50c2", k_strata_kernel_query_plan_orderable_1ea09936_u_k791f50c2__nm_init) }

fn k_strata_kernel_query_plan_orderable_1ea09936_u_kca906208__nm_init() -> Arc<String> {
return Arc::new(String::from("$updated_at"));
}

pub fn k_strata_kernel_query_plan_orderable_1ea09936_u_kca906208() -> Arc<String> { __nm_konst(5269006204943104847u64, "k_strata_kernel_query_plan_orderable_1ea09936_u_kca906208", k_strata_kernel_query_plan_orderable_1ea09936_u_kca906208__nm_init) }

fn k_strata_kernel_query_plan_orderable_1ea09936_u_kd65465b9__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not an integer or time field, and the pair index orders only integers and times (text longer than "));
}

pub fn k_strata_kernel_query_plan_orderable_1ea09936_u_kd65465b9() -> Arc<String> { __nm_konst(6512935013681597166u64, "k_strata_kernel_query_plan_orderable_1ea09936_u_kd65465b9", k_strata_kernel_query_plan_orderable_1ea09936_u_kd65465b9__nm_init) }

fn k_strata_kernel_query_plan_orderable_1ea09936_u_kdcc18384__nm_init() -> Arc<String> {
return Arc::new(String::from("$created_at"));
}

pub fn k_strata_kernel_query_plan_orderable_1ea09936_u_kdcc18384() -> Arc<String> { __nm_konst(16124999064113411445u64, "k_strata_kernel_query_plan_orderable_1ea09936_u_kdcc18384", k_strata_kernel_query_plan_orderable_1ea09936_u_kdcc18384__nm_init) }

fn k_strata_kernel_query_plan_orderable_1ea09936_u_ke6f8f281__nm_init() -> Arc<String> {
return Arc::new(String::from(" is a system attribute the pair index does not order by (it orders by $created_at, $updated_at and integer and time fields)"));
}

pub fn k_strata_kernel_query_plan_orderable_1ea09936_u_ke6f8f281() -> Arc<String> { __nm_konst(17114519283773059598u64, "k_strata_kernel_query_plan_orderable_1ea09936_u_ke6f8f281", k_strata_kernel_query_plan_orderable_1ea09936_u_ke6f8f281__nm_init) }

fn k_strata_kernel_query_plan_orderable_1ea09936_u_ke7d1d46b__nm_init() -> Arc<String> {
return Arc::new(String::from(" bytes has no key, and references and truth values have no order)"));
}

pub fn k_strata_kernel_query_plan_orderable_1ea09936_u_ke7d1d46b() -> Arc<String> { __nm_konst(13111756689632882118u64, "k_strata_kernel_query_plan_orderable_1ea09936_u_ke7d1d46b", k_strata_kernel_query_plan_orderable_1ea09936_u_ke7d1d46b__nm_init) }

pub fn k_strata_kernel_query_plan_pair_plan_12e77709_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Arc<Vec<Tstd_Tuple2_059acdc9>>, mut a2: Tstrata_types_OrderKey) -> Tstrata_types_Result_e4ffcd7d {
let mut t_0: Tstrata_types_Result_6525f067;
let mut r_83: Tstrata_types_Result_e4ffcd7d;
t_0 = k_strata_kernel_query_plan_orderable_1ea09936_u(a0.clone(), a2.f_0.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_2: Tstd_Tuple2_e4792496;
let mut t_3: Tstd_Tuple2_e4792496;
let mut t_5: u64;
let mut t_6: u64;
let mut x_36: Tstd_Tuple2_e4792496;
let mut t_37: Tstd_Tuple2_e4792496;
let mut t_39: u64;
let mut t_40: u64;
let mut x_69: Tstd_Tuple2_e4792496;
let mut r_76: Tstrata_types_Result_e4ffcd7d;
t_2 = k_strata_kernel_query_plan_pair_plan_12e77709_u_ka9689fbc();
t_3 = t_2;
t_5 = 0u64;
t_6 = (a1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.query_plan.pair_plan");
let mut t_4: Tstd_Tuple2_059acdc9;
let mut r_35: Tstd_Tuple2_e4792496;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = a1[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd91190e::C0 => {
let mut t_8: u8;
let mut r_33: Tstd_Tuple2_e4792496;
t_8 = __nm_seq(&*{t_4.f_0.clone()}, &*{a2.f_0.clone()});
if (t_8) != 0 {
r_33 = t_3;
} else {
let mut r_32: Tstd_Tuple2_e4792496;
{ let __nm_s = t_4.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
let mut v_9: Tstrata_kernel_query_plan_Operand;
let mut t_10: Tstrata_types_Result_567d44e7;
let mut r_28: Tstd_Tuple2_e4792496;
v_9 = __f0;
t_10 = k_strata_kernel_query_plan_indexable_e8945287_u(a0.clone(), t_4.f_0.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
let mut v_11: Tstd_Tuple2_0a298ea2;
let mut t_12: Tstrata_kernel_query_plan_Probe;
let mut t_13: Tstrata_kernel_query_plan_PlanOrder;
let mut t_14: Tstrata_kernel_query_plan_IndexPlan;
let mut t_15: Tstd_Option_cd91190e;
v_11 = __f0;
t_12 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(v_9)) };
t_13 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C2(a2.f_0.clone(), a2.f_1.clone())) };
t_14 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_11.f_0, f_1: t_12, f_2: t_13 };
t_15 = Tstd_Option_cd91190e { v: Arc::new(__nm_Tstd_Option_cd91190e::C1(t_14)) };
r_28 = Tstd_Tuple2_e4792496 { f_0: t_15, f_1: t_3.f_1 };
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
let mut v_16: Arc<String>;
let mut t_17: Tstd_Option_cd91190e;
let mut r_27: Tstd_Option_ac72a09a;
v_16 = __f0;
t_17 = k_strata_kernel_query_plan_pair_plan_12e77709_u_kcda9bd72();
{ let __nm_s = t_3.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
t_18 = k_strata_kernel_query_plan_pair_plan_12e77709_u_k4c9b1bcf();
t_19 = k_strata_kernel_query_plan_pair_plan_12e77709_u_kd995e55a();
t_20 = k_strata_kernel_query_plan_pair_plan_12e77709_u_k0224e432();
t_21 = __nm_cat(t_20, &*{v_16});
t_22 = __nm_cat(a2.f_0.clone(), &*{t_21});
t_23 = __nm_cat(t_19, &*{t_22});
t_24 = __nm_cat(t_4.f_0, &*{t_23});
t_25 = __nm_cat(t_18, &*{t_24});
r_27 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_25)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_27 = t_3.f_1;
}
_ => {
__nm_trap();
}
}
}
r_28 = Tstd_Tuple2_e4792496 { f_0: t_17, f_1: r_27 };
}
_ => {
__nm_trap();
}
}
}
r_32 = r_28;
}
_ => {
r_32 = t_3;
}
}
}
r_33 = r_32;
}
r_35 = r_33;
}
__nm_Tstd_Option_cd91190e::C1(__f0) => {
r_35 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_35;
t_5 = (t_5).wrapping_add(1u64);
}
x_36 = t_3;
t_37 = x_36;
t_39 = 0u64;
t_40 = (a1.len() as u64);
'l_L_41: loop {
__nm_tick("strata.kernel.query_plan.pair_plan");
let mut t_38: Tstd_Tuple2_059acdc9;
let mut r_68: Tstd_Tuple2_e4792496;
if ((((t_39) >= (t_40)) as u8)) != 0 {
break 'l_L_41;
} else {
}
t_38 = a1[__nm_ix(t_39)].clone();
{ let __nm_s = t_37.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd91190e::C0 => {
let mut t_42: u8;
let mut r_66: Tstd_Tuple2_e4792496;
t_42 = __nm_seq(&*{t_38.f_0.clone()}, &*{a2.f_0.clone()});
if (t_42) != 0 {
r_66 = t_37;
} else {
let mut r_65: Tstd_Tuple2_e4792496;
{ let __nm_s = t_38.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
let mut v_44: Tstrata_kernel_query_plan_Probe;
let mut t_45: Tstrata_types_Result_567d44e7;
let mut r_62: Tstd_Tuple2_e4792496;
v_44 = __f0;
t_45 = k_strata_kernel_query_plan_indexable_e8945287_u(a0.clone(), t_38.f_0.clone());
{ let __nm_s = t_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
let mut v_46: Tstd_Tuple2_0a298ea2;
let mut t_47: Tstrata_kernel_query_plan_PlanOrder;
let mut t_48: Tstrata_kernel_query_plan_IndexPlan;
let mut t_49: Tstd_Option_cd91190e;
v_46 = __f0;
t_47 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C2(a2.f_0.clone(), a2.f_1.clone())) };
t_48 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_46.f_0, f_1: v_44, f_2: t_47 };
t_49 = Tstd_Option_cd91190e { v: Arc::new(__nm_Tstd_Option_cd91190e::C1(t_48)) };
r_62 = Tstd_Tuple2_e4792496 { f_0: t_49, f_1: t_37.f_1 };
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
let mut v_50: Arc<String>;
let mut t_51: Tstd_Option_cd91190e;
let mut r_61: Tstd_Option_ac72a09a;
v_50 = __f0;
t_51 = k_strata_kernel_query_plan_pair_plan_12e77709_u_kcda9bd72();
{ let __nm_s = t_37.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_52: Arc<String>;
let mut t_53: Arc<String>;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
t_52 = k_strata_kernel_query_plan_pair_plan_12e77709_u_k4c9b1bcf();
t_53 = k_strata_kernel_query_plan_pair_plan_12e77709_u_kd995e55a();
t_54 = k_strata_kernel_query_plan_pair_plan_12e77709_u_k0224e432();
t_55 = __nm_cat(t_54, &*{v_50});
t_56 = __nm_cat(a2.f_0.clone(), &*{t_55});
t_57 = __nm_cat(t_53, &*{t_56});
t_58 = __nm_cat(t_38.f_0, &*{t_57});
t_59 = __nm_cat(t_52, &*{t_58});
r_61 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_59)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_61 = t_37.f_1;
}
_ => {
__nm_trap();
}
}
}
r_62 = Tstd_Tuple2_e4792496 { f_0: t_51, f_1: r_61 };
}
_ => {
__nm_trap();
}
}
}
r_65 = r_62;
}
_ => {
r_65 = t_37;
}
}
}
r_66 = r_65;
}
r_68 = r_66;
}
__nm_Tstd_Option_cd91190e::C1(__f0) => {
r_68 = t_37;
}
_ => {
__nm_trap();
}
}
}
t_37 = r_68;
t_39 = (t_39).wrapping_add(1u64);
}
x_69 = t_37;
{ let __nm_s = x_69.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd91190e::C0 => {
let mut r_74: Arc<String>;
{ let __nm_s = x_69.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
t_70 = k_strata_kernel_query_plan_pair_plan_12e77709_u_ke971b96b();
t_71 = k_strata_kernel_query_plan_pair_plan_12e77709_u_k67a3db66();
t_72 = __nm_cat(a2.f_0, &*{t_71});
r_74 = __nm_cat(t_70, &*{t_72});
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_73: Arc<String>;
v_73 = __f0;
r_74 = v_73;
}
_ => {
__nm_trap();
}
}
}
r_76 = Tstrata_types_Result_e4ffcd7d { v: Arc::new(__nm_Tstrata_types_Result_e4ffcd7d::C1(r_74)) };
}
__nm_Tstd_Option_cd91190e::C1(__f0) => {
let mut v_75: Tstrata_kernel_query_plan_IndexPlan;
v_75 = __f0;
r_76 = Tstrata_types_Result_e4ffcd7d { v: Arc::new(__nm_Tstrata_types_Result_e4ffcd7d::C0(v_75)) };
}
_ => {
__nm_trap();
}
}
}
r_83 = r_76;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
v_77 = __f0;
t_78 = k_strata_kernel_query_plan_pair_plan_12e77709_u_ke0e13c1f();
t_79 = k_strata_kernel_query_plan_pair_plan_12e77709_u_k14f123df();
t_80 = __nm_cat(t_79, &*{v_77});
t_81 = __nm_cat(a2.f_0, &*{t_80});
t_82 = __nm_cat(t_78, &*{t_81});
r_83 = Tstrata_types_Result_e4ffcd7d { v: Arc::new(__nm_Tstrata_types_Result_e4ffcd7d::C1(t_82)) };
}
_ => {
__nm_trap();
}
}
}
return r_83;
}

fn k_strata_kernel_query_plan_pair_plan_12e77709_u_k0224e432__nm_init() -> Arc<String> {
return Arc::new(String::from(") cannot serve it: "));
}

pub fn k_strata_kernel_query_plan_pair_plan_12e77709_u_k0224e432() -> Arc<String> { __nm_konst(614045462467347031u64, "k_strata_kernel_query_plan_pair_plan_12e77709_u_k0224e432", k_strata_kernel_query_plan_pair_plan_12e77709_u_k0224e432__nm_init) }

fn k_strata_kernel_query_plan_pair_plan_12e77709_u_k14f123df__nm_init() -> Arc<String> {
return Arc::new(String::from(") serves it: "));
}

pub fn k_strata_kernel_query_plan_pair_plan_12e77709_u_k14f123df() -> Arc<String> { __nm_konst(15705547375681431469u64, "k_strata_kernel_query_plan_pair_plan_12e77709_u_k14f123df", k_strata_kernel_query_plan_pair_plan_12e77709_u_k14f123df__nm_init) }

fn k_strata_kernel_query_plan_pair_plan_12e77709_u_k4c9b1bcf__nm_init() -> Arc<String> {
return Arc::new(String::from("the pair index ("));
}

pub fn k_strata_kernel_query_plan_pair_plan_12e77709_u_k4c9b1bcf() -> Arc<String> { __nm_konst(12013228901547984445u64, "k_strata_kernel_query_plan_pair_plan_12e77709_u_k4c9b1bcf", k_strata_kernel_query_plan_pair_plan_12e77709_u_k4c9b1bcf__nm_init) }

fn k_strata_kernel_query_plan_pair_plan_12e77709_u_k67a3db66__nm_init() -> Arc<String> {
return Arc::new(String::from(") would serve."));
}

pub fn k_strata_kernel_query_plan_pair_plan_12e77709_u_k67a3db66() -> Arc<String> { __nm_konst(5048945102207607373u64, "k_strata_kernel_query_plan_pair_plan_12e77709_u_k67a3db66", k_strata_kernel_query_plan_pair_plan_12e77709_u_k67a3db66__nm_init) }

fn k_strata_kernel_query_plan_pair_plan_12e77709_u_ka9689fbc__nm_init() -> Tstd_Tuple2_e4792496 {
let mut t_0: Tstd_Option_cd91190e;
let mut t_1: Tstd_Option_ac72a09a;
t_0 = Tstd_Option_cd91190e { v: Arc::new(__nm_Tstd_Option_cd91190e::C0) };
t_1 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
return Tstd_Tuple2_e4792496 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_query_plan_pair_plan_12e77709_u_ka9689fbc() -> Tstd_Tuple2_e4792496 { __nm_konst(2466518182153952013u64, "k_strata_kernel_query_plan_pair_plan_12e77709_u_ka9689fbc", k_strata_kernel_query_plan_pair_plan_12e77709_u_ka9689fbc__nm_init) }

fn k_strata_kernel_query_plan_pair_plan_12e77709_u_kcda9bd72__nm_init() -> Tstd_Option_cd91190e {
return Tstd_Option_cd91190e { v: Arc::new(__nm_Tstd_Option_cd91190e::C0) };
}

pub fn k_strata_kernel_query_plan_pair_plan_12e77709_u_kcda9bd72() -> Tstd_Option_cd91190e { __nm_konst(13768645303640399882u64, "k_strata_kernel_query_plan_pair_plan_12e77709_u_kcda9bd72", k_strata_kernel_query_plan_pair_plan_12e77709_u_kcda9bd72__nm_init) }

fn k_strata_kernel_query_plan_pair_plan_12e77709_u_kd995e55a__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_query_plan_pair_plan_12e77709_u_kd995e55a() -> Arc<String> { __nm_konst(8131159403459657083u64, "k_strata_kernel_query_plan_pair_plan_12e77709_u_kd995e55a", k_strata_kernel_query_plan_pair_plan_12e77709_u_kd995e55a__nm_init) }

fn k_strata_kernel_query_plan_pair_plan_12e77709_u_ke0e13c1f__nm_init() -> Arc<String> {
return Arc::new(String::from("no pair index (field, "));
}

pub fn k_strata_kernel_query_plan_pair_plan_12e77709_u_ke0e13c1f() -> Arc<String> { __nm_konst(7844887180710020714u64, "k_strata_kernel_query_plan_pair_plan_12e77709_u_ke0e13c1f", k_strata_kernel_query_plan_pair_plan_12e77709_u_ke0e13c1f__nm_init) }

fn k_strata_kernel_query_plan_pair_plan_12e77709_u_ke971b96b__nm_init() -> Arc<String> {
return Arc::new(String::from("its filter has no condition `field == value` or `field in list` at its top level on another field, which a pair index (field, "));
}

pub fn k_strata_kernel_query_plan_pair_plan_12e77709_u_ke971b96b() -> Arc<String> { __nm_konst(4627098884771045050u64, "k_strata_kernel_query_plan_pair_plan_12e77709_u_ke971b96b", k_strata_kernel_query_plan_pair_plan_12e77709_u_ke971b96b__nm_init) }

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef) -> Arc<String> {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut x_1: Tstd_Option_c840c1c2;
let mut t_2: Big;
let mut t_3: Big;
let mut t_4: u8;
let mut r_28: Tstd_Option_ac72a09a;
let mut x_29: Tstd_Option_ac72a09a;
let mut r_183: Arc<String>;
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_1 = k_std_map_get_72d7be2b_u(t_0, a0.f_1.clone(), a1.f_1.clone());
t_2 = Big::S(1i64);
t_3 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
t_4 = __nm_blt(t_2, t_3);
if (t_4) != 0 {
r_28 = k_strata_kernel_query_plan_plan_hint_8300d443_u_o0(a1.clone(), a0.clone());
} else {
r_28 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35();
}
x_29 = r_28;
{ let __nm_s = x_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_183 = k_strata_kernel_query_plan_plan_hint_8300d443_u_o1(a1, a0, x_1);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_182: Arc<String>;
v_182 = __f0;
r_183 = v_182;
}
_ => {
__nm_trap();
}
}
}
return r_183;
}

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k0414b991__nm_init() -> Arc<String> {
return Arc::new(String::from(" instead of "));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k0414b991() -> Arc<String> { __nm_konst(8243589717577259214u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_k0414b991", k_strata_kernel_query_plan_plan_hint_8300d443_u_k0414b991__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k1899d98f__nm_init() -> Arc<String> {
return Arc::new(String::from("ordering by the record id ascending would let "));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k1899d98f() -> Arc<String> { __nm_konst(6021916688275194120u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_k1899d98f", k_strata_kernel_query_plan_plan_hint_8300d443_u_k1899d98f__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k4ea012fb__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k4ea012fb() -> Arc<String> { __nm_konst(743183979473765332u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_k4ea012fb", k_strata_kernel_query_plan_plan_hint_8300d443_u_k4ea012fb__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k4f1a2d71__nm_init() -> Arc<String> {
return Arc::new(String::from(" serve it"));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k4f1a2d71() -> Arc<String> { __nm_konst(3335391725373704847u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_k4f1a2d71", k_strata_kernel_query_plan_plan_hint_8300d443_u_k4f1a2d71__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k52904ba5__nm_init() -> Arc<Vec<Tstrata_types_OrderKey>> {
let mut t_0: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_1: Tstrata_types_OrderKey;
t_0 = Arc::new(Vec::<Tstrata_types_OrderKey>::new());
t_1 = Tstrata_types_OrderKey { f_0: Arc::new(String::from("$id")), f_1: 0u8 };
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.query_plan.plan_hint", &mut __t, __v); __t };
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k52904ba5() -> Arc<Vec<Tstrata_types_OrderKey>> { __nm_konst(2627584853707063036u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_k52904ba5", k_strata_kernel_query_plan_plan_hint_8300d443_u_k52904ba5__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k53aaa762__nm_init() -> Arc<Vec<Tstd_Tuple2_059acdc9>> {
return Arc::new(Vec::<Tstd_Tuple2_059acdc9>::new());
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k53aaa762() -> Arc<Vec<Tstd_Tuple2_059acdc9>> { __nm_konst(7457353035479484686u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_k53aaa762", k_strata_kernel_query_plan_plan_hint_8300d443_u_k53aaa762__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k5468a1f7__nm_init() -> Arc<String> {
return Arc::new(String::from("no single change was found; the pair index ("));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k5468a1f7() -> Arc<String> { __nm_konst(1099844019324604046u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_k5468a1f7", k_strata_kernel_query_plan_plan_hint_8300d443_u_k5468a1f7__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k6ca04423__nm_init() -> Arc<String> {
return Arc::new(String::from("no single change was found; an index serves a top-level condition `field == value` or `field in list` on a field without a read condition, ordered by nothing, by the record id, by that field, or by an integer or time field, $created_at or $updated_at"));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k6ca04423() -> Arc<String> { __nm_konst(1011904628139475927u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_k6ca04423", k_strata_kernel_query_plan_plan_hint_8300d443_u_k6ca04423__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k9a43f801__nm_init() -> Arc<String> {
return Arc::new(String::from(" would let "));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k9a43f801() -> Arc<String> { __nm_konst(16487960374697862100u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_k9a43f801", k_strata_kernel_query_plan_plan_hint_8300d443_u_k9a43f801__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k9e1f6bf0__nm_init() -> Arc<Vec<Tstrata_types_Expr>> {
return Arc::new(Vec::<Tstrata_types_Expr>::new());
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k9e1f6bf0() -> Arc<Vec<Tstrata_types_Expr>> { __nm_konst(14435533399232488543u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_k9e1f6bf0", k_strata_kernel_query_plan_plan_hint_8300d443_u_k9e1f6bf0__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_ka08529dc__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not an object type"));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_ka08529dc() -> Arc<String> { __nm_konst(7810348485018129779u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_ka08529dc", k_strata_kernel_query_plan_plan_hint_8300d443_u_ka08529dc__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_ka5c4421b__nm_init() -> Arc<Vec<Tstrata_types_OrderKey>> {
return Arc::new(Vec::<Tstrata_types_OrderKey>::new());
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_ka5c4421b() -> Arc<Vec<Tstrata_types_OrderKey>> { __nm_konst(11081033226097481670u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_ka5c4421b", k_strata_kernel_query_plan_plan_hint_8300d443_u_ka5c4421b__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kb1c014f3__nm_init() -> Arc<String> {
return Arc::new(String::from("no single change was found"));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kb1c014f3() -> Arc<String> { __nm_konst(208716431632335901u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_kb1c014f3", k_strata_kernel_query_plan_plan_hint_8300d443_u_kb1c014f3__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kb961fcad__nm_init() -> Arc<String> {
return Arc::new(String::from("ordering by "));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kb961fcad() -> Arc<String> { __nm_konst(10369502947116449435u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_kb961fcad", k_strata_kernel_query_plan_plan_hint_8300d443_u_kb961fcad__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kbfc35868__nm_init() -> Arc<String> {
return Arc::new(String::from("removing the read condition of "));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kbfc35868() -> Arc<String> { __nm_konst(15758481770204277734u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_kbfc35868", k_strata_kernel_query_plan_plan_hint_8300d443_u_kbfc35868__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kc2068adb__nm_init() -> Arc<String> {
return Arc::new(String::from(" serve it (a field with a read condition is never indexed, so that neither the order nor the page boundaries show it)"));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kc2068adb() -> Arc<String> { __nm_konst(11818805038737229296u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_kc2068adb", k_strata_kernel_query_plan_plan_hint_8300d443_u_kc2068adb__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kd8db278f__nm_init() -> Arc<String> {
return Arc::new(String::from("$created_at"));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kd8db278f() -> Arc<String> { __nm_konst(14610385115569708015u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_kd8db278f", k_strata_kernel_query_plan_plan_hint_8300d443_u_kd8db278f__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35() -> Tstd_Option_ac72a09a { __nm_konst(15394763953244099067u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35", k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kdaffeae9__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kdaffeae9() -> Arc<String> { __nm_konst(13905129218876017840u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_kdaffeae9", k_strata_kernel_query_plan_plan_hint_8300d443_u_kdaffeae9__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_ke0a00356__nm_init() -> Tstd_Option_28e54c83 {
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_ke0a00356() -> Tstd_Option_28e54c83 { __nm_konst(12624741318348381524u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_ke0a00356", k_strata_kernel_query_plan_plan_hint_8300d443_u_ke0a00356__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_ke436f63e__nm_init() -> Arc<String> {
return Arc::new(String::from("$id"));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_ke436f63e() -> Arc<String> { __nm_konst(3773408654551590055u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_ke436f63e", k_strata_kernel_query_plan_plan_hint_8300d443_u_ke436f63e__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_keafc6b9f__nm_init() -> Arc<String> {
return Arc::new(String::from(" descending"));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_keafc6b9f() -> Arc<String> { __nm_konst(2213478950729756317u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_keafc6b9f", k_strata_kernel_query_plan_plan_hint_8300d443_u_keafc6b9f__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_keb1f9046__nm_init() -> Arc<String> {
return Arc::new(String::from(") is the one its filter and order point at, and "));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_keb1f9046() -> Arc<String> { __nm_konst(17027779476490108993u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_keb1f9046", k_strata_kernel_query_plan_plan_hint_8300d443_u_keb1f9046__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kf097fa52__nm_init() -> Arc<String> {
return Arc::new(String::from(" alone would let "));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kf097fa52() -> Arc<String> { __nm_konst(4578248167677369918u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_kf097fa52", k_strata_kernel_query_plan_plan_hint_8300d443_u_kf097fa52__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kfd553bd0__nm_init() -> Arc<String> {
return Arc::new(String::from("ordering by $created_at"));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kfd553bd0() -> Arc<String> { __nm_konst(5774137478297970017u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_kfd553bd0", k_strata_kernel_query_plan_plan_hint_8300d443_u_kfd553bd0__nm_init) }

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_o0(mut a1: Tstrata_types_QueryDef, mut a0: Tstrata_types_TenantSchema) -> Tstd_Option_ac72a09a {
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_9: Tstrata_types_QueryDef;
let mut x_10: Tstrata_kernel_query_plan_QueryPlan;
let mut r_15: Tstd_Option_ac72a09a;
let mut r_27: Tstd_Option_ac72a09a;
let mut r_28: Tstd_Option_ac72a09a;
t_5 = Big::S(0i64);
t_6 = Big::S(1i64);
t_7 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), Big::S(0i64))) | (((__nm_blt(t_7.clone(), t_5.clone())) | (__nm_blt(__nm_bsub(t_7.clone(), t_5.clone()), t_6.clone())))))))) != 0 {
__nm_fail("strata.kernel.query_plan.plan_hint", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_8 = __nm_arr_slice("strata.kernel.query_plan.plan_hint", a1.f_4.clone(), ((__nm_btos(t_5)) as u64), ((__nm_btos(t_6)) as u64));
t_9 = Tstrata_types_QueryDef { f_0: a1.f_0, f_1: a1.f_1, f_2: a1.f_2, f_3: a1.f_3, f_4: t_8, f_5: a1.f_5, f_6: a1.f_6, f_7: a1.f_7, f_8: a1.f_8 };
x_10 = k_strata_kernel_query_plan_plan_query_4ad84954_u(a0, t_9);
{ let __nm_s = x_10.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
r_15 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35();
}
_ => {
let mut t_11: Arc<String>;
t_11 = k_strata_kernel_query_plan_describe_e06a09b4(x_10);
r_15 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_11)) };
}
}
}
{ let __nm_s = r_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_27 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Big;
let mut t_19: Big;
let mut t_20: Tstrata_types_OrderKey;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
v_16 = __f0;
t_17 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kb961fcad();
t_18 = Big::S(0i64);
t_19 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
if (((__nm_blt(t_18.clone(), Big::S(0i64))) | (__nm_ble(t_19, t_18.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.plan_hint", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_20 = {a1.f_4}[__nm_ix(((__nm_btos(t_18)) as u64))].clone();
t_21 = __nm_cat(t_17, &*{t_20.f_0});
t_22 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kf097fa52();
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = __nm_cat(t_23, &*{v_16});
t_25 = k_strata_kernel_query_plan_plan_hint_8300d443_u_k4f1a2d71();
t_26 = __nm_cat(t_24, &*{t_25});
r_27 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_26)) };
}
_ => {
__nm_trap();
}
}
}
r_28 = r_27;
return r_28;
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_o1(mut a1: Tstrata_types_QueryDef, mut a0: Tstrata_types_TenantSchema, mut x_1: Tstd_Option_c840c1c2) -> Arc<String> {
let mut t_30: Big;
let mut t_31: Big;
let mut t_32: u8;
let mut r_85: Tstd_Option_ac72a09a;
let mut x_86: Tstd_Option_ac72a09a;
let mut r_181: Arc<String>;
let mut r_183: Arc<String>;
t_30 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
t_31 = Big::S(1i64);
t_32 = __nm_beq(t_30, t_31);
if (t_32) != 0 {
r_85 = k_strata_kernel_query_plan_plan_hint_8300d443_u_o2(a1.clone(), a0.clone());
} else {
r_85 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35();
}
x_86 = r_85;
{ let __nm_s = x_86;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_181 = k_strata_kernel_query_plan_plan_hint_8300d443_u_o3(x_1, a1, a0);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_180: Arc<String>;
v_180 = __f0;
r_181 = v_180;
}
_ => {
__nm_trap();
}
}
}
r_183 = r_181;
return r_183;
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_o2(mut a1: Tstrata_types_QueryDef, mut a0: Tstrata_types_TenantSchema) -> Tstd_Option_ac72a09a {
let mut t_33: Big;
let mut t_34: Big;
let mut x_35: Tstrata_types_OrderKey;
let mut t_36: Arc<String>;
let mut t_37: u8;
let mut t_38: u8;
let mut r_53: Tstd_Option_ac72a09a;
let mut x_54: Tstd_Option_ac72a09a;
let mut r_84: Tstd_Option_ac72a09a;
let mut r_85: Tstd_Option_ac72a09a;
t_33 = Big::S(0i64);
t_34 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_ble(t_34, t_33.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.plan_hint", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_35 = {a1.f_4}[__nm_ix(((__nm_btos(t_33)) as u64))].clone();
t_36 = k_strata_kernel_query_plan_plan_hint_8300d443_u_ke436f63e();
t_37 = __nm_seq(&*{x_35.f_0.clone()}, &*{t_36});
t_38 = ((t_37) & (x_35.f_1.clone()));
if (t_38) != 0 {
let mut t_39: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_40: Tstrata_types_QueryDef;
let mut x_41: Tstrata_kernel_query_plan_QueryPlan;
let mut r_46: Tstd_Option_ac72a09a;
let mut r_52: Tstd_Option_ac72a09a;
t_39 = k_strata_kernel_query_plan_plan_hint_8300d443_u_k52904ba5();
t_40 = Tstrata_types_QueryDef { f_0: a1.f_0.clone(), f_1: a1.f_1.clone(), f_2: a1.f_2.clone(), f_3: a1.f_3.clone(), f_4: t_39, f_5: a1.f_5.clone(), f_6: a1.f_6.clone(), f_7: a1.f_7.clone(), f_8: a1.f_8.clone() };
x_41 = k_strata_kernel_query_plan_plan_query_4ad84954_u(a0.clone(), t_40);
{ let __nm_s = x_41.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
r_46 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35();
}
_ => {
let mut t_42: Arc<String>;
t_42 = k_strata_kernel_query_plan_describe_e06a09b4(x_41);
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_42)) };
}
}
}
{ let __nm_s = r_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_52 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_47: Arc<String>;
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
v_47 = __f0;
t_48 = k_strata_kernel_query_plan_plan_hint_8300d443_u_k1899d98f();
t_49 = __nm_cat(t_48, &*{v_47});
t_50 = k_strata_kernel_query_plan_plan_hint_8300d443_u_k4f1a2d71();
t_51 = __nm_cat(t_49, &*{t_50});
r_52 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_51)) };
}
_ => {
__nm_trap();
}
}
}
r_53 = r_52;
} else {
r_53 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35();
}
x_54 = r_53;
{ let __nm_s = x_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_55: Arc<String>;
let mut t_56: u8;
let mut t_57: u8;
let mut r_82: Tstd_Option_ac72a09a;
t_55 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd8db278f();
t_56 = __nm_seq(&*{x_35.f_0.clone()}, &*{t_55});
t_57 = ((t_56) ^ (1u8));
if (t_57) != 0 {
let mut t_58: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_59: Arc<String>;
let mut t_60: Tstrata_types_OrderKey;
let mut t_61: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_62: Tstrata_types_QueryDef;
let mut x_63: Tstrata_kernel_query_plan_QueryPlan;
let mut r_68: Tstd_Option_ac72a09a;
let mut r_81: Tstd_Option_ac72a09a;
t_58 = k_strata_kernel_query_plan_plan_hint_8300d443_u_ka5c4421b();
t_59 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd8db278f();
t_60 = Tstrata_types_OrderKey { f_0: t_59, f_1: x_35.f_1.clone() };
t_61 = { let mut __t = t_58; let __v = t_60; __nm_push("strata.kernel.query_plan.plan_hint", &mut __t, __v); __t };
t_62 = Tstrata_types_QueryDef { f_0: a1.f_0, f_1: a1.f_1, f_2: a1.f_2, f_3: a1.f_3, f_4: t_61, f_5: a1.f_5, f_6: a1.f_6, f_7: a1.f_7, f_8: a1.f_8 };
x_63 = k_strata_kernel_query_plan_plan_query_4ad84954_u(a0, t_62);
{ let __nm_s = x_63.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
r_68 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35();
}
_ => {
let mut t_64: Arc<String>;
t_64 = k_strata_kernel_query_plan_describe_e06a09b4(x_63);
r_68 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_64)) };
}
}
}
{ let __nm_s = r_68;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_81 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_69: Arc<String>;
let mut t_70: Arc<String>;
let mut r_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
v_69 = __f0;
t_70 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kfd553bd0();
if (x_35.f_1) != 0 {
r_71 = k_strata_kernel_query_plan_plan_hint_8300d443_u_keafc6b9f();
} else {
r_71 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kdaffeae9();
}
t_72 = __nm_cat(t_70, &*{r_71});
t_73 = k_strata_kernel_query_plan_plan_hint_8300d443_u_k0414b991();
t_74 = __nm_cat(t_72, &*{t_73});
t_75 = __nm_cat(t_74, &*{x_35.f_0});
t_76 = k_strata_kernel_query_plan_plan_hint_8300d443_u_k9a43f801();
t_77 = __nm_cat(t_75, &*{t_76});
t_78 = __nm_cat(t_77, &*{v_69});
t_79 = k_strata_kernel_query_plan_plan_hint_8300d443_u_k4f1a2d71();
t_80 = __nm_cat(t_78, &*{t_79});
r_81 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_80)) };
}
_ => {
__nm_trap();
}
}
}
r_82 = r_81;
} else {
r_82 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35();
}
r_84 = r_82;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_83: Arc<String>;
v_83 = __f0;
r_84 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_83)) };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_84;
return r_85;
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_o3(mut x_1: Tstd_Option_c840c1c2, mut a1: Tstrata_types_QueryDef, mut a0: Tstrata_types_TenantSchema) -> Arc<String> {
let mut r_179: Arc<String>;
let mut r_181: Arc<String>;
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
t_87 = a1.f_1.f_0;
t_88 = k_strata_kernel_query_plan_plan_hint_8300d443_u_ka08529dc();
r_179 = __nm_cat(t_87, &*{t_88});
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_89: Tstrata_types_ObjectTypeDef;
v_89 = __f0;
r_179 = k_strata_kernel_query_plan_plan_hint_8300d443_u_o4(v_89, a0, a1);
}
_ => {
__nm_trap();
}
}
}
r_181 = r_179;
return r_181;
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_o4(mut v_89: Tstrata_types_ObjectTypeDef, mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef) -> Arc<String> {
let mut t_90: Arc<Vec<Tstd_Tuple2_0a298ea2>>;
let mut t_91: Tstd_Option_ac72a09a;
let mut t_92: Tstd_Option_ac72a09a;
let mut t_94: u64;
let mut t_95: u64;
let mut x_127: Tstd_Option_ac72a09a;
let mut r_178: Arc<String>;
let mut r_179: Arc<String>;
t_90 = k_std_map_entries_c5154c12(v_89.f_2.clone());
t_91 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35();
t_92 = t_91;
t_94 = 0u64;
t_95 = (t_90.len() as u64);
'l_L_96: loop {
__nm_tick("strata.kernel.query_plan.plan_hint");
let mut t_93: Tstd_Tuple2_0a298ea2;
let mut r_126: Tstd_Option_ac72a09a;
if ((((t_94) >= (t_95)) as u8)) != 0 {
break 'l_L_96;
} else {
}
t_93 = t_90[__nm_ix(t_94)].clone();
{ let __nm_s = t_92.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_126 = k_strata_kernel_query_plan_plan_hint_8300d443_u_o5(t_93, v_89.clone(), a0.clone(), a1.clone());
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_126 = t_92;
}
_ => {
__nm_trap();
}
}
}
t_92 = r_126;
t_94 = (t_94).wrapping_add(1u64);
}
x_127 = t_92;
{ let __nm_s = x_127;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_178 = k_strata_kernel_query_plan_plan_hint_8300d443_u_o6(a1, v_89);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_177: Arc<String>;
v_177 = __f0;
r_178 = v_177;
}
_ => {
__nm_trap();
}
}
}
r_179 = r_178;
return r_179;
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_o5(mut t_93: Tstd_Tuple2_0a298ea2, mut v_89: Tstrata_types_ObjectTypeDef, mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef) -> Tstd_Option_ac72a09a {
let mut t_97: Tstd_Option_28e54c83;
let mut r_124: Tstd_Option_ac72a09a;
let mut r_126: Tstd_Option_ac72a09a;
t_97 = t_93.f_1.f_6.clone();
{ let __nm_s = t_97;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_124 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut t_99: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_100: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_101: Tstd_Option_28e54c83;
let mut t_102: Tstrata_types_FieldDef;
let mut t_103: Tstd_Map_32c06dab;
let mut t_104: Tstrata_types_ObjectTypeDef;
let mut t_105: Tstd_Map_8000f1a8;
let mut x_106: Tstrata_types_TenantSchema;
let mut x_107: Tstrata_kernel_query_plan_QueryPlan;
let mut r_112: Tstd_Option_ac72a09a;
let mut x_113: Tstd_Option_ac72a09a;
let mut r_123: Tstd_Option_ac72a09a;
t_99 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_100 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_101 = k_strata_kernel_query_plan_plan_hint_8300d443_u_ke0a00356();
t_102 = Tstrata_types_FieldDef { f_6: t_101, ..t_93.f_1 };
t_103 = k_std_map_insert_26864234_u(t_100, v_89.f_2, t_93.f_0.clone(), t_102);
t_104 = Tstrata_types_ObjectTypeDef { f_0: v_89.f_0, f_1: v_89.f_1, f_2: t_103, f_3: v_89.f_3, f_4: v_89.f_4, f_5: v_89.f_5, f_6: v_89.f_6, f_7: v_89.f_7, f_8: v_89.f_8, f_9: v_89.f_9, f_10: v_89.f_10 };
t_105 = k_std_map_insert_45005843_u(t_99, a0.f_1, a1.f_1.clone(), t_104);
x_106 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: t_105, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
x_107 = k_strata_kernel_query_plan_plan_query_4ad84954_u(x_106, a1);
{ let __nm_s = x_107.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
r_112 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35();
}
_ => {
let mut t_108: Arc<String>;
t_108 = k_strata_kernel_query_plan_describe_e06a09b4(x_107);
r_112 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_108)) };
}
}
}
x_113 = r_112;
{ let __nm_s = x_113;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_123 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_114: Arc<String>;
let mut t_115: Arc<String>;
let mut t_116: Arc<String>;
let mut t_117: Arc<String>;
let mut t_118: Arc<String>;
let mut t_119: Arc<String>;
let mut t_120: Arc<String>;
let mut t_121: Arc<String>;
let mut t_122: Arc<String>;
v_114 = __f0;
t_115 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kbfc35868();
t_116 = t_93.f_0.f_0;
t_117 = __nm_cat(t_115, &*{t_116});
t_118 = k_strata_kernel_query_plan_plan_hint_8300d443_u_k9a43f801();
t_119 = __nm_cat(t_117, &*{t_118});
t_120 = __nm_cat(t_119, &*{v_114});
t_121 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kc2068adb();
t_122 = __nm_cat(t_120, &*{t_121});
r_123 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_122)) };
}
_ => {
__nm_trap();
}
}
}
r_124 = r_123;
}
_ => {
__nm_trap();
}
}
}
r_126 = r_124;
return r_126;
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_o6(mut a1: Tstrata_types_QueryDef, mut v_89: Tstrata_types_ObjectTypeDef) -> Arc<String> {
let mut r_130: Arc<Vec<Tstrata_types_Expr>>;
let mut t_131: Arc<Vec<Tstd_Tuple2_059acdc9>>;
let mut t_132: Arc<Vec<Tstd_Tuple2_059acdc9>>;
let mut t_134: u64;
let mut t_135: u64;
let mut x_140: Arc<Vec<Tstd_Tuple2_059acdc9>>;
let mut t_141: Tstd_Option_ac72a09a;
let mut t_142: Tstd_Option_ac72a09a;
let mut t_144: u64;
let mut t_145: u64;
let mut r_176: Arc<String>;
let mut r_178: Arc<String>;
{ let __nm_s = a1.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_130 = k_strata_kernel_query_plan_plan_hint_8300d443_u_k9e1f6bf0();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_128: Tstrata_types_Expr;
let mut t_129: Arc<Vec<Tstrata_types_Expr>>;
v_128 = __f0.clone();
t_129 = k_strata_kernel_query_plan_plan_hint_8300d443_u_k9e1f6bf0();
r_130 = k_strata_kernel_query_plan_conjuncts_99d2e686_u(v_128, t_129);
}
_ => {
__nm_trap();
}
}
}
t_131 = k_strata_kernel_query_plan_plan_hint_8300d443_u_k53aaa762();
t_132 = t_131;
t_134 = 0u64;
t_135 = (r_130.len() as u64);
'l_L_136: loop {
__nm_tick("strata.kernel.query_plan.plan_hint");
let mut t_133: Tstrata_types_Expr;
let mut t_137: Tstd_Option_51a4190c;
let mut r_139: Arc<Vec<Tstd_Tuple2_059acdc9>>;
if ((((t_134) >= (t_135)) as u8)) != 0 {
break 'l_L_136;
} else {
}
t_133 = r_130[__nm_ix(t_134)].clone();
t_137 = k_strata_kernel_query_plan_atom_of_85006c19_u(t_133, a1.clone());
{ let __nm_s = t_137;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_51a4190c::C0 => {
r_139 = t_132;
}
__nm_Tstd_Option_51a4190c::C1(__f0) => {
let mut v_138: Tstd_Tuple2_059acdc9;
v_138 = __f0;
r_139 = { let mut __t = t_132; let __v = v_138; __nm_push("strata.kernel.query_plan.plan_hint", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_132 = r_139;
t_134 = (t_134).wrapping_add(1u64);
}
x_140 = t_132;
t_141 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35();
t_142 = t_141;
t_144 = 0u64;
t_145 = (x_140.len() as u64);
'l_L_146: loop {
__nm_tick("strata.kernel.query_plan.plan_hint");
let mut t_143: Tstd_Tuple2_059acdc9;
let mut r_153: Tstd_Option_ac72a09a;
if ((((t_144) >= (t_145)) as u8)) != 0 {
break 'l_L_146;
} else {
}
t_143 = x_140[__nm_ix(t_144)].clone();
{ let __nm_s = t_142.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut r_151: Tstd_Option_ac72a09a;
{ let __nm_s = t_143.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
r_151 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35();
}
_ => {
r_151 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_143.f_0)) };
}
}
}
r_153 = r_151;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_153 = t_142;
}
_ => {
__nm_trap();
}
}
}
t_142 = r_153;
t_144 = (t_144).wrapping_add(1u64);
}
{ let __nm_s = t_142;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_176 = k_strata_kernel_query_plan_plan_hint_8300d443_u_k6ca04423();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_154: Arc<String>;
let mut t_155: Big;
let mut t_156: Big;
let mut t_157: u8;
let mut r_175: Arc<String>;
v_154 = __f0;
t_155 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
t_156 = Big::S(1i64);
t_157 = __nm_beq(t_155, t_156);
if (t_157) != 0 {
let mut t_158: Big;
let mut t_159: Big;
let mut t_160: Tstrata_types_OrderKey;
let mut t_161: Tstrata_types_Result_e4ffcd7d;
let mut r_174: Arc<String>;
t_158 = Big::S(0i64);
t_159 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
if (((__nm_blt(t_158.clone(), Big::S(0i64))) | (__nm_ble(t_159, t_158.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.plan_hint", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_160 = a1.f_4[__nm_ix(((__nm_btos(t_158)) as u64))].clone();
t_161 = k_strata_kernel_query_plan_pair_plan_12e77709_u(v_89, x_140, t_160);
{ let __nm_s = t_161;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e4ffcd7d::C0(__f0) => {
r_174 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kb1c014f3();
}
__nm_Tstrata_types_Result_e4ffcd7d::C1(__f0) => {
let mut v_163: Arc<String>;
let mut t_164: Arc<String>;
let mut t_165: Arc<String>;
let mut t_166: Arc<String>;
let mut t_167: Arc<String>;
let mut t_168: Big;
let mut t_169: Big;
let mut t_170: Tstrata_types_OrderKey;
let mut t_171: Arc<String>;
let mut t_172: Arc<String>;
let mut t_173: Arc<String>;
v_163 = __f0;
t_164 = k_strata_kernel_query_plan_plan_hint_8300d443_u_k5468a1f7();
t_165 = __nm_cat(t_164, &*{v_154});
t_166 = k_strata_kernel_query_plan_plan_hint_8300d443_u_k4ea012fb();
t_167 = __nm_cat(t_165, &*{t_166});
t_168 = Big::S(0i64);
t_169 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
if (((__nm_blt(t_168.clone(), Big::S(0i64))) | (__nm_ble(t_169, t_168.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.plan_hint", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_170 = {a1.f_4}[__nm_ix(((__nm_btos(t_168)) as u64))].clone();
t_171 = __nm_cat(t_167, &*{t_170.f_0});
t_172 = k_strata_kernel_query_plan_plan_hint_8300d443_u_keb1f9046();
t_173 = __nm_cat(t_171, &*{t_172});
r_174 = __nm_cat(t_173, &*{v_163});
}
_ => {
__nm_trap();
}
}
}
r_175 = r_174;
} else {
r_175 = k_strata_kernel_query_plan_plan_hint_8300d443_u_k6ca04423();
}
r_176 = r_175;
}
_ => {
__nm_trap();
}
}
}
r_178 = r_176;
return r_178;
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef) -> Tstrata_kernel_query_plan_QueryPlan {
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_203: Tstrata_kernel_query_plan_QueryPlan;
x_0 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
t_1 = Big::S(1i64);
t_2 = __nm_blt(t_1, x_0.clone());
if (t_2) != 0 {
r_203 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k8f8ad435();
} else {
r_203 = k_strata_kernel_query_plan_plan_query_4ad84954_u_o0(x_0, a1, a0);
}
return r_203;
}

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k058d2396__nm_init() -> Tstd_Option_e957be88 {
return Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k058d2396() -> Tstd_Option_e957be88 { __nm_konst(3925861547904108946u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k058d2396", k_strata_kernel_query_plan_plan_query_4ad84954_u_k058d2396__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k12a80f7c__nm_init() -> Arc<Vec<Tstd_Tuple2_3e60253a>> {
return Arc::new(Vec::<Tstd_Tuple2_3e60253a>::new());
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k12a80f7c() -> Arc<Vec<Tstd_Tuple2_3e60253a>> { __nm_konst(2871968160684515984u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k12a80f7c", k_strata_kernel_query_plan_plan_query_4ad84954_u_k12a80f7c__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k19a73912__nm_init() -> Tstrata_kernel_query_plan_QueryPlan {
return Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(Arc::new(String::from("it orders by the record id descending, and an index serves the id ascending")))) };
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k19a73912() -> Tstrata_kernel_query_plan_QueryPlan { __nm_konst(3923712019375400614u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k19a73912", k_strata_kernel_query_plan_plan_query_4ad84954_u_k19a73912__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k1e3de556__nm_init() -> Arc<String> {
return Arc::new(String::from("it orders by "));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k1e3de556() -> Arc<String> { __nm_konst(2398541057876474765u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k1e3de556", k_strata_kernel_query_plan_plan_query_4ad84954_u_k1e3de556__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k2451ecfb__nm_init() -> Arc<String> {
return Arc::new(String::from("$id"));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k2451ecfb() -> Arc<String> { __nm_konst(6270156455959939260u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k2451ecfb", k_strata_kernel_query_plan_plan_query_4ad84954_u_k2451ecfb__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k33973b55__nm_init() -> Arc<String> {
return Arc::new(String::from(" at its top level, and an index serves the field it orders by"));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k33973b55() -> Arc<String> { __nm_konst(4298849640192511979u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k33973b55", k_strata_kernel_query_plan_plan_query_4ad84954_u_k33973b55__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k33e21a0e__nm_init() -> Arc<String> {
return Arc::new(String::from(" with <, <=, > or >=, and the index orders only integer and time fields (text longer than 240 bytes has no index key, and references and truth values have no order)"));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k33e21a0e() -> Arc<String> { __nm_konst(16790421063110857778u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k33e21a0e", k_strata_kernel_query_plan_plan_query_4ad84954_u_k33e21a0e__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k4103a7ae__nm_init() -> Arc<String> {
return Arc::new(String::from("its filter has no condition `field == value` or `field in list` at its top level, which is what an index serves in record id order"));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k4103a7ae() -> Arc<String> { __nm_konst(1156486626179001537u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k4103a7ae", k_strata_kernel_query_plan_plan_query_4ad84954_u_k4103a7ae__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k41deacba__nm_init() -> Tstd_Option_b0897ed0 {
return Tstd_Option_b0897ed0 { v: Arc::new(__nm_Tstd_Option_b0897ed0::C0) };
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k41deacba() -> Tstd_Option_b0897ed0 { __nm_konst(3084957403046842534u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k41deacba", k_strata_kernel_query_plan_plan_query_4ad84954_u_k41deacba__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k5568de60__nm_init() -> Arc<String> {
return Arc::new(String::from("it compares "));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k5568de60() -> Arc<String> { __nm_konst(12779571293241655159u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k5568de60", k_strata_kernel_query_plan_plan_query_4ad84954_u_k5568de60__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k593d8208__nm_init() -> Arc<Vec<Tstrata_types_Expr>> {
return Arc::new(Vec::<Tstrata_types_Expr>::new());
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k593d8208() -> Arc<Vec<Tstrata_types_Expr>> { __nm_konst(16974388560579137928u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k593d8208", k_strata_kernel_query_plan_plan_query_4ad84954_u_k593d8208__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k68a1bf65__nm_init() -> Arc<Vec<Tstd_Tuple2_059acdc9>> {
return Arc::new(Vec::<Tstd_Tuple2_059acdc9>::new());
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k68a1bf65() -> Arc<Vec<Tstd_Tuple2_059acdc9>> { __nm_konst(10645297831612055449u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k68a1bf65", k_strata_kernel_query_plan_plan_query_4ad84954_u_k68a1bf65__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k7f8b1558__nm_init() -> Arc<String> {
return Arc::new(String::from(", but its filter has no condition on "));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k7f8b1558() -> Arc<String> { __nm_konst(7226809442799656562u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k7f8b1558", k_strata_kernel_query_plan_plan_query_4ad84954_u_k7f8b1558__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k8de87ad6__nm_init() -> Tstrata_kernel_query_plan_QueryPlan {
return Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C0) };
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k8de87ad6() -> Tstrata_kernel_query_plan_QueryPlan { __nm_konst(17834589227432568463u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k8de87ad6", k_strata_kernel_query_plan_plan_query_4ad84954_u_k8de87ad6__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k8f8ad435__nm_init() -> Tstrata_kernel_query_plan_QueryPlan {
return Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(Arc::new(String::from("it orders by more than one key, and an index serves an order by one field or by the record id")))) };
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k8f8ad435() -> Tstrata_kernel_query_plan_QueryPlan { __nm_konst(8263549564133854112u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k8f8ad435", k_strata_kernel_query_plan_plan_query_4ad84954_u_k8f8ad435__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k97323c48__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not an object type"));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k97323c48() -> Arc<String> { __nm_konst(10128981730643328382u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k97323c48", k_strata_kernel_query_plan_plan_query_4ad84954_u_k97323c48__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k9746643c__nm_init() -> Arc<String> {
return Arc::new(String::from(": a record without a value of the field takes part in the order, and the index holds no entry for a missing value"));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k9746643c() -> Arc<String> { __nm_konst(4622868717849915286u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k9746643c", k_strata_kernel_query_plan_plan_query_4ad84954_u_k9746643c__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_ka51e2b00__nm_init() -> Tstrata_kernel_query_plan_PlanOrder {
return Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C0) };
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_ka51e2b00() -> Tstrata_kernel_query_plan_PlanOrder { __nm_konst(14453841488675462991u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_ka51e2b00", k_strata_kernel_query_plan_plan_query_4ad84954_u_ka51e2b00__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kb8805b41__nm_init() -> Tstd_Option_4d2b4fbd {
return Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C0) };
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kb8805b41() -> Tstd_Option_4d2b4fbd { __nm_konst(4333579400175820523u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_kb8805b41", k_strata_kernel_query_plan_plan_query_4ad84954_u_kb8805b41__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kc1b480bd__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kc1b480bd() -> Arc<String> { __nm_konst(7218821337757620806u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_kc1b480bd", k_strata_kernel_query_plan_plan_query_4ad84954_u_kc1b480bd__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kc8a1801f__nm_init() -> Tstd_Tuple2_1aab4c24 {
let mut t_0: Tstd_Option_4d2b4fbd;
let mut t_1: Tstd_Option_ac72a09a;
t_0 = Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C0) };
t_1 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
return Tstd_Tuple2_1aab4c24 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kc8a1801f() -> Tstd_Tuple2_1aab4c24 { __nm_konst(2938942757940798482u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_kc8a1801f", k_strata_kernel_query_plan_plan_query_4ad84954_u_kc8a1801f__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kdc0a66db__nm_init() -> Arc<Vec<Tstrata_kernel_query_plan_Atom>> {
return Arc::new(Vec::<Tstrata_kernel_query_plan_Atom>::new());
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kdc0a66db() -> Arc<Vec<Tstrata_kernel_query_plan_Atom>> { __nm_konst(3845321005868145028u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_kdc0a66db", k_strata_kernel_query_plan_plan_query_4ad84954_u_kdc0a66db__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kdf115993__nm_init() -> Arc<String> {
return Arc::new(String::from("; and "));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kdf115993() -> Arc<String> { __nm_konst(14159320366379398721u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_kdf115993", k_strata_kernel_query_plan_plan_query_4ad84954_u_kdf115993__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kf510782a__nm_init() -> Tstd_Option_d8ae6517 {
return Tstd_Option_d8ae6517 { v: Arc::new(__nm_Tstd_Option_d8ae6517::C0) };
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kf510782a() -> Tstd_Option_d8ae6517 { __nm_konst(4974336510574103033u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_kf510782a", k_strata_kernel_query_plan_plan_query_4ad84954_u_kf510782a__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kff908f31__nm_init() -> Arc<String> {
return Arc::new(String::from("it has no filter and orders by "));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kff908f31() -> Arc<String> { __nm_konst(11998047929315700031u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_kff908f31", k_strata_kernel_query_plan_plan_query_4ad84954_u_kff908f31__nm_init) }

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_o0(mut x_0: Big, mut a1: Tstrata_types_QueryDef, mut a0: Tstrata_types_TenantSchema) -> Tstrata_kernel_query_plan_QueryPlan {
let mut t_3: Big;
let mut t_4: u8;
let mut r_13: Tstd_Option_b0897ed0;
let mut x_14: Tstd_Option_b0897ed0;
let mut r_202: Tstrata_kernel_query_plan_QueryPlan;
let mut r_203: Tstrata_kernel_query_plan_QueryPlan;
t_3 = Big::S(0i64);
t_4 = __nm_beq(x_0, t_3);
if (t_4) != 0 {
r_13 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k41deacba();
} else {
r_13 = k_strata_kernel_query_plan_plan_query_4ad84954_u_o1(a1.clone());
}
x_14 = r_13;
{ let __nm_s = a1.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
let mut r_20: Tstrata_kernel_query_plan_QueryPlan;
{ let __nm_s = x_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b0897ed0::C0 => {
r_20 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k8de87ad6();
}
__nm_Tstd_Option_b0897ed0::C1(__f0) => {
let mut v_15: Tstrata_types_OrderKey;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
v_15 = __f0;
t_16 = k_strata_kernel_query_plan_plan_query_4ad84954_u_kff908f31();
t_17 = __nm_cat(t_16, &*{v_15.f_0});
t_18 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k9746643c();
t_19 = __nm_cat(t_17, &*{t_18});
r_20 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(t_19)) };
}
_ => {
__nm_trap();
}
}
}
r_202 = r_20;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_21: Tstrata_types_Expr;
v_21 = __f0.clone();
r_202 = k_strata_kernel_query_plan_plan_query_4ad84954_u_o2(a0, a1, v_21, x_14);
}
_ => {
__nm_trap();
}
}
}
r_203 = r_202;
return r_203;
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_o1(mut a1: Tstrata_types_QueryDef) -> Tstd_Option_b0897ed0 {
let mut t_5: Big;
let mut t_6: Big;
let mut x_7: Tstrata_types_OrderKey;
let mut t_8: Arc<String>;
let mut t_9: u8;
let mut t_10: u8;
let mut t_11: u8;
let mut r_12: Tstd_Option_b0897ed0;
let mut r_13: Tstd_Option_b0897ed0;
t_5 = Big::S(0i64);
t_6 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, t_5.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.plan_query", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_7 = {a1.f_4}[__nm_ix(((__nm_btos(t_5)) as u64))].clone();
t_8 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k2451ecfb();
t_9 = __nm_seq(&*{x_7.f_0.clone()}, &*{t_8});
t_10 = ((x_7.f_1.clone()) ^ (1u8));
t_11 = ((t_9) & (t_10));
if (t_11) != 0 {
r_12 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k41deacba();
} else {
r_12 = Tstd_Option_b0897ed0 { v: Arc::new(__nm_Tstd_Option_b0897ed0::C1(x_7)) };
}
r_13 = r_12;
return r_13;
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_o2(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef, mut v_21: Tstrata_types_Expr, mut x_14: Tstd_Option_b0897ed0) -> Tstrata_kernel_query_plan_QueryPlan {
let mut t_22: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut x_23: Tstd_Option_c840c1c2;
let mut r_201: Tstrata_kernel_query_plan_QueryPlan;
let mut r_202: Tstrata_kernel_query_plan_QueryPlan;
t_22 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_23 = k_std_map_get_72d7be2b_u(t_22, a0.f_1, a1.f_1.clone());
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
t_24 = a1.f_1.f_0;
t_25 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k97323c48();
t_26 = __nm_cat(t_24, &*{t_25});
r_201 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(t_26)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_27: Tstrata_types_ObjectTypeDef;
v_27 = __f0;
r_201 = k_strata_kernel_query_plan_plan_query_4ad84954_u_o3(v_21, a1, x_14, v_27);
}
_ => {
__nm_trap();
}
}
}
r_202 = r_201;
return r_202;
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_o3(mut v_21: Tstrata_types_Expr, mut a1: Tstrata_types_QueryDef, mut x_14: Tstd_Option_b0897ed0, mut v_27: Tstrata_types_ObjectTypeDef) -> Tstrata_kernel_query_plan_QueryPlan {
let mut t_28: Arc<Vec<Tstrata_types_Expr>>;
let mut x_29: Arc<Vec<Tstrata_types_Expr>>;
let mut t_30: Arc<Vec<Tstd_Tuple2_059acdc9>>;
let mut t_31: Arc<Vec<Tstd_Tuple2_059acdc9>>;
let mut t_33: u64;
let mut t_34: u64;
let mut x_39: Arc<Vec<Tstd_Tuple2_059acdc9>>;
let mut r_200: Tstrata_kernel_query_plan_QueryPlan;
let mut r_201: Tstrata_kernel_query_plan_QueryPlan;
t_28 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k593d8208();
x_29 = k_strata_kernel_query_plan_conjuncts_99d2e686_u(v_21, t_28);
t_30 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k68a1bf65();
t_31 = t_30;
t_33 = 0u64;
t_34 = (x_29.len() as u64);
'l_L_35: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
let mut t_32: Tstrata_types_Expr;
let mut t_36: Tstd_Option_51a4190c;
let mut r_38: Arc<Vec<Tstd_Tuple2_059acdc9>>;
if ((((t_33) >= (t_34)) as u8)) != 0 {
break 'l_L_35;
} else {
}
t_32 = x_29[__nm_ix(t_33)].clone();
t_36 = k_strata_kernel_query_plan_atom_of_85006c19_u(t_32, a1.clone());
{ let __nm_s = t_36;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_51a4190c::C0 => {
r_38 = t_31;
}
__nm_Tstd_Option_51a4190c::C1(__f0) => {
let mut v_37: Tstd_Tuple2_059acdc9;
v_37 = __f0;
r_38 = { let mut __t = t_31; let __v = v_37; __nm_push("strata.kernel.query_plan.plan_query", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_31 = r_38;
t_33 = (t_33).wrapping_add(1u64);
}
x_39 = t_31;
{ let __nm_s = x_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b0897ed0::C0 => {
r_200 = k_strata_kernel_query_plan_plan_query_4ad84954_u_o4(x_39, v_27);
}
__nm_Tstd_Option_b0897ed0::C1(__f0) => {
let mut v_94: Tstrata_types_OrderKey;
v_94 = __f0;
r_200 = k_strata_kernel_query_plan_plan_query_4ad84954_u_o5(v_94, v_27, x_39);
}
_ => {
__nm_trap();
}
}
}
r_201 = r_200;
return r_201;
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_o4(mut x_39: Arc<Vec<Tstd_Tuple2_059acdc9>>, mut v_27: Tstrata_types_ObjectTypeDef) -> Tstrata_kernel_query_plan_QueryPlan {
let mut t_40: Tstd_Tuple2_1aab4c24;
let mut t_41: Tstd_Tuple2_1aab4c24;
let mut t_43: u64;
let mut t_44: u64;
let mut x_65: Tstd_Tuple2_1aab4c24;
let mut t_66: Tstd_Tuple2_1aab4c24;
let mut t_68: u64;
let mut t_69: u64;
let mut x_89: Tstd_Tuple2_1aab4c24;
let mut r_93: Tstrata_kernel_query_plan_QueryPlan;
let mut r_200: Tstrata_kernel_query_plan_QueryPlan;
t_40 = k_strata_kernel_query_plan_plan_query_4ad84954_u_kc8a1801f();
t_41 = t_40;
t_43 = 0u64;
t_44 = (x_39.len() as u64);
'l_L_45: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
let mut t_42: Tstd_Tuple2_059acdc9;
let mut r_64: Tstd_Tuple2_1aab4c24;
if ((((t_43) >= (t_44)) as u8)) != 0 {
break 'l_L_45;
} else {
}
t_42 = x_39[__nm_ix(t_43)].clone();
{ let __nm_s = t_42.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
let mut v_46: Tstrata_kernel_query_plan_Operand;
let mut r_60: Tstd_Tuple2_1aab4c24;
v_46 = __f0;
{ let __nm_s = t_41.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_4d2b4fbd::C0 => {
let mut t_47: Tstrata_types_Result_567d44e7;
let mut r_58: Tstd_Tuple2_1aab4c24;
t_47 = k_strata_kernel_query_plan_indexable_e8945287_u(v_27.clone(), t_42.f_0);
{ let __nm_s = t_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
let mut v_48: Tstd_Tuple2_0a298ea2;
let mut t_49: Tstrata_kernel_query_plan_Probe;
let mut t_50: Tstrata_kernel_query_plan_PlanOrder;
let mut t_51: Tstrata_kernel_query_plan_IndexPlan;
let mut t_52: Tstrata_kernel_query_plan_QueryPlan;
let mut t_53: Tstd_Option_4d2b4fbd;
v_48 = __f0;
t_49 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(v_46)) };
t_50 = k_strata_kernel_query_plan_plan_query_4ad84954_u_ka51e2b00();
t_51 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_48.f_0, f_1: t_49, f_2: t_50 };
t_52 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_51)) };
t_53 = Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C1(t_52)) };
r_58 = Tstd_Tuple2_1aab4c24 { f_0: t_53, f_1: t_41.f_1 };
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
let mut v_54: Arc<String>;
let mut t_55: Tstd_Option_4d2b4fbd;
let mut r_57: Tstd_Option_ac72a09a;
v_54 = __f0;
t_55 = k_strata_kernel_query_plan_plan_query_4ad84954_u_kb8805b41();
{ let __nm_s = t_41.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_57 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_54)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_57 = t_41.f_1;
}
_ => {
__nm_trap();
}
}
}
r_58 = Tstd_Tuple2_1aab4c24 { f_0: t_55, f_1: r_57 };
}
_ => {
__nm_trap();
}
}
}
r_60 = r_58;
}
__nm_Tstd_Option_4d2b4fbd::C1(__f0) => {
r_60 = t_41;
}
_ => {
__nm_trap();
}
}
}
r_64 = r_60;
}
_ => {
r_64 = t_41;
}
}
}
t_41 = r_64;
t_43 = (t_43).wrapping_add(1u64);
}
x_65 = t_41;
t_66 = x_65;
t_68 = 0u64;
t_69 = (x_39.len() as u64);
'l_L_70: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
let mut t_67: Tstd_Tuple2_059acdc9;
let mut r_88: Tstd_Tuple2_1aab4c24;
if ((((t_68) >= (t_69)) as u8)) != 0 {
break 'l_L_70;
} else {
}
t_67 = x_39[__nm_ix(t_68)].clone();
{ let __nm_s = t_67.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
let mut v_72: Tstrata_kernel_query_plan_Probe;
let mut r_85: Tstd_Tuple2_1aab4c24;
v_72 = __f0;
{ let __nm_s = t_66.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_4d2b4fbd::C0 => {
let mut t_73: Tstrata_types_Result_567d44e7;
let mut r_83: Tstd_Tuple2_1aab4c24;
t_73 = k_strata_kernel_query_plan_indexable_e8945287_u(v_27.clone(), t_67.f_0);
{ let __nm_s = t_73;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
let mut v_74: Tstd_Tuple2_0a298ea2;
let mut t_75: Tstrata_kernel_query_plan_PlanOrder;
let mut t_76: Tstrata_kernel_query_plan_IndexPlan;
let mut t_77: Tstrata_kernel_query_plan_QueryPlan;
let mut t_78: Tstd_Option_4d2b4fbd;
v_74 = __f0;
t_75 = k_strata_kernel_query_plan_plan_query_4ad84954_u_ka51e2b00();
t_76 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_74.f_0, f_1: v_72, f_2: t_75 };
t_77 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_76)) };
t_78 = Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C1(t_77)) };
r_83 = Tstd_Tuple2_1aab4c24 { f_0: t_78, f_1: t_66.f_1 };
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
let mut v_79: Arc<String>;
let mut t_80: Tstd_Option_4d2b4fbd;
let mut r_82: Tstd_Option_ac72a09a;
v_79 = __f0;
t_80 = k_strata_kernel_query_plan_plan_query_4ad84954_u_kb8805b41();
{ let __nm_s = t_66.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_82 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_79)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_82 = t_66.f_1;
}
_ => {
__nm_trap();
}
}
}
r_83 = Tstd_Tuple2_1aab4c24 { f_0: t_80, f_1: r_82 };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_83;
}
__nm_Tstd_Option_4d2b4fbd::C1(__f0) => {
r_85 = t_66;
}
_ => {
__nm_trap();
}
}
}
r_88 = r_85;
}
_ => {
r_88 = t_66;
}
}
}
t_66 = r_88;
t_68 = (t_68).wrapping_add(1u64);
}
x_89 = t_66;
{ let __nm_s = x_89.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4d2b4fbd::C0 => {
let mut r_91: Arc<String>;
{ let __nm_s = x_89.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_91 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k4103a7ae();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_90: Arc<String>;
v_90 = __f0;
r_91 = v_90;
}
_ => {
__nm_trap();
}
}
}
r_93 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(r_91)) };
}
__nm_Tstd_Option_4d2b4fbd::C1(__f0) => {
let mut v_92: Tstrata_kernel_query_plan_QueryPlan;
v_92 = __f0;
r_93 = v_92;
}
_ => {
__nm_trap();
}
}
}
r_200 = r_93;
return r_200;
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_o5(mut v_94: Tstrata_types_OrderKey, mut v_27: Tstrata_types_ObjectTypeDef, mut x_39: Arc<Vec<Tstd_Tuple2_059acdc9>>) -> Tstrata_kernel_query_plan_QueryPlan {
let mut t_95: Arc<String>;
let mut t_96: u8;
let mut r_199: Tstrata_kernel_query_plan_QueryPlan;
let mut r_200: Tstrata_kernel_query_plan_QueryPlan;
t_95 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k2451ecfb();
t_96 = __nm_seq(&*{v_94.f_0.clone()}, &*{t_95});
if (t_96) != 0 {
r_199 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k19a73912();
} else {
r_199 = k_strata_kernel_query_plan_plan_query_4ad84954_u_o6(v_27, v_94, x_39);
}
r_200 = r_199;
return r_200;
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_o6(mut v_27: Tstrata_types_ObjectTypeDef, mut v_94: Tstrata_types_OrderKey, mut x_39: Arc<Vec<Tstd_Tuple2_059acdc9>>) -> Tstrata_kernel_query_plan_QueryPlan {
let mut t_97: Tstrata_types_Result_567d44e7;
let mut r_187: Tstrata_types_Result_e38d6b4c;
let mut x_188: Tstrata_types_Result_e38d6b4c;
let mut r_198: Tstrata_kernel_query_plan_QueryPlan;
let mut r_199: Tstrata_kernel_query_plan_QueryPlan;
t_97 = k_strata_kernel_query_plan_indexable_e8945287_u(v_27.clone(), v_94.f_0.clone());
{ let __nm_s = t_97;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
let mut v_98: Tstd_Tuple2_0a298ea2;
v_98 = __f0;
r_187 = k_strata_kernel_query_plan_plan_query_4ad84954_u_o7(x_39.clone(), v_94.clone(), v_98);
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
let mut v_181: Arc<String>;
let mut t_182: Arc<String>;
let mut t_183: Arc<String>;
let mut t_184: Arc<String>;
let mut t_185: Arc<String>;
let mut t_186: Arc<String>;
v_181 = __f0;
t_182 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k1e3de556();
t_183 = __nm_cat(t_182, &*{v_94.f_0.clone()});
t_184 = k_strata_kernel_query_plan_plan_query_4ad84954_u_kc1b480bd();
t_185 = __nm_cat(t_183, &*{t_184});
t_186 = __nm_cat(t_185, &*{v_181});
r_187 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C1(t_186)) };
}
_ => {
__nm_trap();
}
}
}
x_188 = r_187;
{ let __nm_s = x_188;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e38d6b4c::C0(__f0) => {
let mut v_189: Tstrata_kernel_query_plan_QueryPlan;
v_189 = __f0;
r_198 = v_189;
}
__nm_Tstrata_types_Result_e38d6b4c::C1(__f0) => {
let mut v_190: Arc<String>;
let mut t_191: Tstrata_types_Result_e4ffcd7d;
let mut r_197: Tstrata_kernel_query_plan_QueryPlan;
v_190 = __f0;
t_191 = k_strata_kernel_query_plan_pair_plan_12e77709_u(v_27, x_39, v_94);
{ let __nm_s = t_191;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e4ffcd7d::C0(__f0) => {
let mut v_192: Tstrata_kernel_query_plan_IndexPlan;
v_192 = __f0;
r_197 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(v_192)) };
}
__nm_Tstrata_types_Result_e4ffcd7d::C1(__f0) => {
let mut v_193: Arc<String>;
let mut t_194: Arc<String>;
let mut t_195: Arc<String>;
let mut t_196: Arc<String>;
v_193 = __f0;
t_194 = k_strata_kernel_query_plan_plan_query_4ad84954_u_kdf115993();
t_195 = __nm_cat(v_190, &*{t_194});
t_196 = __nm_cat(t_195, &*{v_193});
r_197 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(t_196)) };
}
_ => {
__nm_trap();
}
}
}
r_198 = r_197;
}
_ => {
__nm_trap();
}
}
}
r_199 = r_198;
return r_199;
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_o7(mut x_39: Arc<Vec<Tstd_Tuple2_059acdc9>>, mut v_94: Tstrata_types_OrderKey, mut v_98: Tstd_Tuple2_0a298ea2) -> Tstrata_types_Result_e38d6b4c {
let mut t_99: Arc<Vec<Tstrata_kernel_query_plan_Atom>>;
let mut t_100: Arc<Vec<Tstrata_kernel_query_plan_Atom>>;
let mut t_102: u64;
let mut t_103: u64;
let mut x_107: Arc<Vec<Tstrata_kernel_query_plan_Atom>>;
let mut t_108: Tstd_Option_e957be88;
let mut t_109: Tstd_Option_e957be88;
let mut t_111: u64;
let mut t_112: u64;
let mut r_180: Tstrata_types_Result_e38d6b4c;
let mut r_187: Tstrata_types_Result_e38d6b4c;
t_99 = k_strata_kernel_query_plan_plan_query_4ad84954_u_kdc0a66db();
t_100 = t_99;
t_102 = 0u64;
t_103 = (x_39.len() as u64);
'l_L_104: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
let mut t_101: Tstd_Tuple2_059acdc9;
let mut t_105: u8;
let mut r_106: Arc<Vec<Tstrata_kernel_query_plan_Atom>>;
if ((((t_102) >= (t_103)) as u8)) != 0 {
break 'l_L_104;
} else {
}
t_101 = x_39[__nm_ix(t_102)].clone();
t_105 = __nm_seq(&*{t_101.f_0}, &*{v_94.f_0.clone()});
if (t_105) != 0 {
r_106 = { let mut __t = t_100; let __v = t_101.f_1; __nm_push("strata.kernel.query_plan.plan_query", &mut __t, __v); __t };
} else {
r_106 = t_100;
}
t_100 = r_106;
t_102 = (t_102).wrapping_add(1u64);
}
x_107 = t_100;
t_108 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k058d2396();
t_109 = t_108;
t_111 = 0u64;
t_112 = (x_107.len() as u64);
'l_L_113: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
let mut t_110: Tstrata_kernel_query_plan_Atom;
let mut r_120: Tstd_Option_e957be88;
if ((((t_111) >= (t_112)) as u8)) != 0 {
break 'l_L_113;
} else {
}
t_110 = x_107[__nm_ix(t_111)].clone();
{ let __nm_s = t_109.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e957be88::C0 => {
let mut r_118: Tstd_Option_e957be88;
{ let __nm_s = t_110;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
let mut v_114: Tstrata_kernel_query_plan_Operand;
v_114 = __f0;
r_118 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C1(v_114)) };
}
_ => {
r_118 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k058d2396();
}
}
}
r_120 = r_118;
}
__nm_Tstd_Option_e957be88::C1(__f0) => {
r_120 = t_109;
}
_ => {
__nm_trap();
}
}
}
t_109 = r_120;
t_111 = (t_111).wrapping_add(1u64);
}
{ let __nm_s = t_109;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e957be88::C0 => {
let mut t_121: Tstd_Option_d8ae6517;
let mut t_122: Tstd_Option_d8ae6517;
let mut t_124: u64;
let mut t_125: u64;
let mut r_174: Tstrata_types_Result_e38d6b4c;
t_121 = k_strata_kernel_query_plan_plan_query_4ad84954_u_kf510782a();
t_122 = t_121;
t_124 = 0u64;
t_125 = (x_107.len() as u64);
'l_L_126: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
let mut t_123: Tstrata_kernel_query_plan_Atom;
let mut r_133: Tstd_Option_d8ae6517;
if ((((t_124) >= (t_125)) as u8)) != 0 {
break 'l_L_126;
} else {
}
t_123 = x_107[__nm_ix(t_124)].clone();
{ let __nm_s = t_122.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d8ae6517::C0 => {
let mut r_131: Tstd_Option_d8ae6517;
{ let __nm_s = t_123;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
let mut v_128: Tstrata_kernel_query_plan_Probe;
v_128 = __f0;
r_131 = Tstd_Option_d8ae6517 { v: Arc::new(__nm_Tstd_Option_d8ae6517::C1(v_128)) };
}
_ => {
r_131 = k_strata_kernel_query_plan_plan_query_4ad84954_u_kf510782a();
}
}
}
r_133 = r_131;
}
__nm_Tstd_Option_d8ae6517::C1(__f0) => {
r_133 = t_122;
}
_ => {
__nm_trap();
}
}
}
t_122 = r_133;
t_124 = (t_124).wrapping_add(1u64);
}
{ let __nm_s = t_122;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d8ae6517::C0 => {
let mut t_134: Arc<Vec<Tstd_Tuple2_3e60253a>>;
let mut t_135: Arc<Vec<Tstd_Tuple2_3e60253a>>;
let mut t_137: u64;
let mut t_138: u64;
let mut x_146: Arc<Vec<Tstd_Tuple2_3e60253a>>;
let mut t_147: Big;
let mut t_148: Big;
let mut t_149: u8;
let mut r_169: Tstrata_types_Result_e38d6b4c;
t_134 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k12a80f7c();
t_135 = t_134;
t_137 = 0u64;
t_138 = (x_107.len() as u64);
'l_L_139: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
let mut t_136: Tstrata_kernel_query_plan_Atom;
let mut r_145: Arc<Vec<Tstd_Tuple2_3e60253a>>;
if ((((t_137) >= (t_138)) as u8)) != 0 {
break 'l_L_139;
} else {
}
t_136 = x_107[__nm_ix(t_137)].clone();
{ let __nm_s = t_136;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
let mut v_142: Tstrata_types_CmpOp;
let mut v_143: Tstrata_kernel_query_plan_Operand;
let mut t_144: Tstd_Tuple2_3e60253a;
v_142 = __f0;
v_143 = __f1;
t_144 = Tstd_Tuple2_3e60253a { f_0: v_142, f_1: v_143 };
r_145 = { let mut __t = t_135; let __v = t_144; __nm_push("strata.kernel.query_plan.plan_query", &mut __t, __v); __t };
}
_ => {
r_145 = t_135;
}
}
}
t_135 = r_145;
t_137 = (t_137).wrapping_add(1u64);
}
x_146 = t_135;
t_147 = __nm_bofu((((x_146.len() as u64)) as u128));
t_148 = Big::S(0i64);
t_149 = __nm_beq(t_147, t_148);
if (t_149) != 0 {
let mut t_150: Arc<String>;
let mut t_151: Arc<String>;
let mut t_152: Arc<String>;
let mut t_153: Arc<String>;
let mut t_154: Arc<String>;
let mut t_155: Arc<String>;
let mut t_156: Arc<String>;
t_150 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k1e3de556();
t_151 = __nm_cat(t_150, &*{v_94.f_0.clone()});
t_152 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k7f8b1558();
t_153 = __nm_cat(t_151, &*{t_152});
t_154 = __nm_cat(t_153, &*{v_94.f_0});
t_155 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k33973b55();
t_156 = __nm_cat(t_154, &*{t_155});
r_169 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C1(t_156)) };
} else {
let mut t_157: Tstrata_types_FieldType;
let mut t_158: u8;
let mut t_159: u8;
let mut r_168: Tstrata_types_Result_e38d6b4c;
t_157 = v_98.f_1.f_2;
t_158 = k_strata_kernel_query_plan_rangeable_fa804c60(t_157);
t_159 = ((t_158) ^ (1u8));
if (t_159) != 0 {
let mut t_160: Arc<String>;
let mut t_161: Arc<String>;
let mut t_162: Arc<String>;
let mut t_163: Arc<String>;
t_160 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k5568de60();
t_161 = __nm_cat(t_160, &*{v_94.f_0});
t_162 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k33e21a0e();
t_163 = __nm_cat(t_161, &*{t_162});
r_168 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C1(t_163)) };
} else {
let mut t_164: Tstrata_kernel_query_plan_Probe;
let mut t_165: Tstrata_kernel_query_plan_PlanOrder;
let mut t_166: Tstrata_kernel_query_plan_IndexPlan;
let mut t_167: Tstrata_kernel_query_plan_QueryPlan;
t_164 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C3(x_146)) };
t_165 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C1(v_94.f_1)) };
t_166 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_98.f_0, f_1: t_164, f_2: t_165 };
t_167 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_166)) };
r_168 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C0(t_167)) };
}
r_169 = r_168;
}
r_174 = r_169;
}
__nm_Tstd_Option_d8ae6517::C1(__f0) => {
let mut v_170: Tstrata_kernel_query_plan_Probe;
let mut t_171: Tstrata_kernel_query_plan_PlanOrder;
let mut t_172: Tstrata_kernel_query_plan_IndexPlan;
let mut t_173: Tstrata_kernel_query_plan_QueryPlan;
v_170 = __f0;
t_171 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C1(v_94.f_1)) };
t_172 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_98.f_0, f_1: v_170, f_2: t_171 };
t_173 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_172)) };
r_174 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C0(t_173)) };
}
_ => {
__nm_trap();
}
}
}
r_180 = r_174;
}
__nm_Tstd_Option_e957be88::C1(__f0) => {
let mut v_175: Tstrata_kernel_query_plan_Operand;
let mut t_176: Tstrata_kernel_query_plan_Probe;
let mut t_177: Tstrata_kernel_query_plan_PlanOrder;
let mut t_178: Tstrata_kernel_query_plan_IndexPlan;
let mut t_179: Tstrata_kernel_query_plan_QueryPlan;
v_175 = __f0;
t_176 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(v_175)) };
t_177 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C1(v_94.f_1)) };
t_178 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_98.f_0, f_1: t_176, f_2: t_177 };
t_179 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_178)) };
r_180 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C0(t_179)) };
}
_ => {
__nm_trap();
}
}
}
r_187 = r_180;
return r_187;
}

pub fn k_strata_kernel_query_plan_rangeable_fa804c60(mut a0: Tstrata_types_FieldType) -> u8 {
let mut r_6: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C1 => {
r_6 = 1u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_6 = 1u8;
}
_ => {
r_6 = 0u8;
}
}
}
return r_6;
}

pub fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_TenantSchema, mut a2: Arc<Vec<Tstrata_types_SchemaChange>>) -> Arc<Vec<Tstrata_types_Check>> {
let mut t_0: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut t_1: Arc<Vec<Tstrata_types_QueryId>>;
let mut t_2: Arc<Vec<Tstrata_types_QueryId>>;
let mut t_4: u64;
let mut t_5: u64;
let mut x_100: Tstd_Set_c7d60269;
let mut t_101: Arc<Vec<Tstd_Tuple2_81d8a9a3>>;
let mut t_102: Arc<Vec<Tstrata_types_Check>>;
let mut t_103: Arc<Vec<Tstrata_types_Check>>;
let mut t_105: u64;
let mut t_106: u64;
t_0 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k11f54195();
t_2 = t_1;
t_4 = 0u64;
t_5 = (a2.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.query_plan.scan_warnings");
let mut t_3: Tstrata_types_SchemaChange;
let mut r_99: Arc<Vec<Tstrata_types_QueryId>>;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a2[__nm_ix(t_4)].clone();
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
let mut v_30: Tstrata_types_QueryDef;
v_30 = __f0;
r_99 = { let mut __t = t_2; let __v = v_30.f_0; __nm_push("strata.kernel.query_plan.scan_warnings", &mut __t, __v); __t };
}
_ => {
r_99 = t_2;
}
}
}
t_2 = r_99;
t_4 = (t_4).wrapping_add(1u64);
}
x_100 = k_std_set_of_array_10c7edea_u(t_0, t_2);
t_101 = k_std_map_entries_0d6dd72b(a1.f_8.clone());
t_102 = k_strata_kernel_query_plan_scan_warnings_468c5c83_u_kd06432c9();
t_103 = t_102;
t_105 = 0u64;
t_106 = (t_101.len() as u64);
'l_L_107: loop {
__nm_tick("strata.kernel.query_plan.scan_warnings");
let mut t_104: Tstd_Tuple2_81d8a9a3;
let mut x_108: Tstrata_kernel_query_plan_QueryPlan;
let mut r_145: Arc<Vec<Tstrata_types_Check>>;
if ((((t_105) >= (t_106)) as u8)) != 0 {
break 'l_L_107;
} else {
}
t_104 = t_101[__nm_ix(t_105)].clone();
x_108 = k_strata_kernel_query_plan_plan_query_4ad84954_u(a1.clone(), t_104.f_1.clone());
{ let __nm_s = x_108;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
let mut v_110: Arc<String>;
let mut t_111: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut t_112: u8;
let mut t_113: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut t_114: Tstd_Option_deb6976a;
let mut r_117: u8;
let mut t_118: u8;
let mut t_119: u8;
let mut r_144: Arc<Vec<Tstrata_types_Check>>;
v_110 = __f0;
t_111 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_112 = k_std_set_has_75815149_u(t_111, x_100.clone(), t_104.f_0.clone());
t_113 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_114 = k_std_map_get_44a7418e_u(t_113, a0.f_8.clone(), t_104.f_0.clone());
{ let __nm_s = t_114;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_117 = 0u8;
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
let mut v_115: Tstrata_types_QueryDef;
let mut t_116: Tstrata_kernel_query_plan_QueryPlan;
v_115 = __f0;
t_116 = k_strata_kernel_query_plan_plan_query_4ad84954_u(a0.clone(), v_115);
r_117 = k_strata_kernel_query_plan_QueryPlan_is_sc_086c9319(t_116);
}
_ => {
__nm_trap();
}
}
}
t_118 = ((r_117) ^ (1u8));
t_119 = ((t_112) | (t_118));
if (t_119) != 0 {
let mut t_120: Arc<String>;
let mut t_121: Arc<String>;
let mut t_122: Arc<String>;
let mut t_123: Arc<String>;
let mut t_124: Arc<String>;
let mut t_125: Arc<String>;
let mut t_126: Tstrata_types_ObjectTypeId;
let mut t_127: Arc<String>;
let mut t_128: u32;
let mut t_129: Big;
let mut t_130: Arc<String>;
let mut t_131: Arc<String>;
let mut t_132: Arc<String>;
let mut t_133: Arc<String>;
let mut t_134: Arc<String>;
let mut t_135: Arc<String>;
let mut t_136: Arc<String>;
let mut t_137: Arc<String>;
let mut t_138: Arc<String>;
let mut t_139: Arc<String>;
let mut t_140: Arc<String>;
let mut t_141: Arc<String>;
let mut t_142: Arc<String>;
let mut t_143: Tstrata_types_Check;
t_120 = k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k9df0a05e();
t_121 = t_104.f_0.f_0.clone();
t_122 = __nm_cat(t_120, &*{t_121});
t_123 = k_strata_kernel_query_plan_scan_warnings_468c5c83_u_ka404716e();
t_124 = t_104.f_0.f_0;
t_125 = k_strata_kernel_query_plan_scan_warnings_468c5c83_u_kb331be81();
t_126 = t_104.f_1.f_1.clone();
t_127 = k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k997acba2();
t_128 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_129 = __nm_bofu(((t_128) as u128));
t_130 = __nm_bdec(t_129);
t_131 = k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k46d5bc30();
t_132 = k_strata_kernel_query_plan_scan_warnings_468c5c83_u_ke4f3a1e5();
t_133 = k_strata_kernel_query_plan_plan_hint_8300d443_u(a1.clone(), t_104.f_1);
t_134 = __nm_cat(t_132, &*{t_133});
t_135 = __nm_cat(v_110, &*{t_134});
t_136 = __nm_cat(t_131, &*{t_135});
t_137 = __nm_cat(t_130, &*{t_136});
t_138 = __nm_cat(t_127, &*{t_137});
t_139 = __nm_cat(t_126.f_0, &*{t_138});
t_140 = __nm_cat(t_125, &*{t_139});
t_141 = __nm_cat(t_124, &*{t_140});
t_142 = __nm_cat(t_123, &*{t_141});
t_143 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_122, t_142);
r_144 = { let mut __t = t_103; let __v = t_143; __nm_push("strata.kernel.query_plan.scan_warnings", &mut __t, __v); __t };
} else {
r_144 = t_103;
}
r_145 = r_144;
}
_ => {
r_145 = t_103;
}
}
}
t_103 = r_145;
t_105 = (t_105).wrapping_add(1u64);
}
return t_103;
}

fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k11f54195__nm_init() -> Arc<Vec<Tstrata_types_QueryId>> {
return Arc::new(Vec::<Tstrata_types_QueryId>::new());
}

pub fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k11f54195() -> Arc<Vec<Tstrata_types_QueryId>> { __nm_konst(11990501063540694768u64, "k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k11f54195", k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k11f54195__nm_init) }

fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k46d5bc30__nm_init() -> Arc<String> {
return Arc::new(String::from(" records, because "));
}

pub fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k46d5bc30() -> Arc<String> { __nm_konst(5404779533262855574u64, "k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k46d5bc30", k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k46d5bc30__nm_init) }

fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k997acba2__nm_init() -> Arc<String> {
return Arc::new(String::from(", which reads every record of the type and is refused above "));
}

pub fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k997acba2() -> Arc<String> { __nm_konst(8032635407386665559u64, "k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k997acba2", k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k997acba2__nm_init) }

fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k9df0a05e__nm_init() -> Arc<String> {
return Arc::new(String::from("query-plan:"));
}

pub fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k9df0a05e() -> Arc<String> { __nm_konst(15014928911895776485u64, "k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k9df0a05e", k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k9df0a05e__nm_init) }

fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_ka404716e__nm_init() -> Arc<String> {
return Arc::new(String::from("warning: query "));
}

pub fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_ka404716e() -> Arc<String> { __nm_konst(8027208047977638128u64, "k_strata_kernel_query_plan_scan_warnings_468c5c83_u_ka404716e", k_strata_kernel_query_plan_scan_warnings_468c5c83_u_ka404716e__nm_init) }

fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_kb331be81__nm_init() -> Arc<String> {
return Arc::new(String::from(" is served by a scan of "));
}

pub fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_kb331be81() -> Arc<String> { __nm_konst(8222043140168271551u64, "k_strata_kernel_query_plan_scan_warnings_468c5c83_u_kb331be81", k_strata_kernel_query_plan_scan_warnings_468c5c83_u_kb331be81__nm_init) }

fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_kd06432c9__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_kd06432c9() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(1822024876870120793u64, "k_strata_kernel_query_plan_scan_warnings_468c5c83_u_kd06432c9", k_strata_kernel_query_plan_scan_warnings_468c5c83_u_kd06432c9__nm_init) }

fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_ke4f3a1e5__nm_init() -> Arc<String> {
return Arc::new(String::from(". To serve it from an index: "));
}

pub fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_ke4f3a1e5() -> Arc<String> { __nm_konst(6038495217503405410u64, "k_strata_kernel_query_plan_scan_warnings_468c5c83_u_ke4f3a1e5", k_strata_kernel_query_plan_scan_warnings_468c5c83_u_ke4f3a1e5__nm_init) }

pub fn k_strata_kernel_rules_Lookup_all_of_217610a1_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeId) -> Tstrata_types_Result_ead41353 {
let mut x_0: Tstrata_types_StateNeed;
let mut t_1: u8;
let mut r_8: Tstrata_types_Result_ead41353;
x_0 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(a1.clone())) };
t_1 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a0.f_1, x_0.clone());
if (t_1) != 0 {
let mut t_2: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_3: Tstd_Map_4bb70482;
let mut x_4: Tstd_Option_91f6afcc;
let mut r_6: Arc<Vec<Tstrata_types_Record>>;
t_2 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_3 = a0.f_0.f_7;
x_4 = k_std_map_get_c0f25c9a_u(t_2, t_3, a1);
{ let __nm_s = x_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_91f6afcc::C0 => {
r_6 = k_strata_kernel_rules_Lookup_all_of_217610a1_u_k4c4af66c();
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
let mut v_5: Tstd_Map_b6bfd7da;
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
let mut t_7: Tstrata_types_DomainError;
t_7 = k_strata_kernel_rules_insufficient_f1fa08ec(x_0);
r_8 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_7)) };
}
return r_8;
}

fn k_strata_kernel_rules_Lookup_all_of_217610a1_u_k4c4af66c__nm_init() -> Arc<Vec<Tstrata_types_Record>> {
return Arc::new(Vec::<Tstrata_types_Record>::new());
}

pub fn k_strata_kernel_rules_Lookup_all_of_217610a1_u_k4c4af66c() -> Arc<Vec<Tstrata_types_Record>> { __nm_konst(1999632856026168784u64, "k_strata_kernel_rules_Lookup_all_of_217610a1_u_k4c4af66c", k_strata_kernel_rules_Lookup_all_of_217610a1_u_k4c4af66c__nm_init) }

pub fn k_strata_kernel_schema_TenantSchema_all_in_f85f0ee1(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_types_InvitationDef>> {
let mut r_1: Arc<Vec<Tstrata_types_InvitationDef>>;
{ let __nm_s = a0.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e14a480e::C0 => {
r_1 = k_strata_kernel_schema_TenantSchema_all_in_f85f0ee1_kcbee17d4();
}
__nm_Tstd_Option_e14a480e::C1(__f0) => {
let mut v_0: Tstd_Map_ba2d27d0;
v_0 = __f0;
r_1 = k_std_map_values_991a66a1(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_schema_TenantSchema_all_in_f85f0ee1_kcbee17d4__nm_init() -> Arc<Vec<Tstrata_types_InvitationDef>> {
return Arc::new(Vec::<Tstrata_types_InvitationDef>::new());
}

pub fn k_strata_kernel_schema_TenantSchema_all_in_f85f0ee1_kcbee17d4() -> Arc<Vec<Tstrata_types_InvitationDef>> { __nm_konst(15949588947191062528u64, "k_strata_kernel_schema_TenantSchema_all_in_f85f0ee1_kcbee17d4", k_strata_kernel_schema_TenantSchema_all_in_f85f0ee1_kcbee17d4__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k074175df__nm_init() -> Arc<String> {
return Arc::new(String::from(" itself depends on a section"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k074175df() -> Arc<String> { __nm_konst(1608698661366272256u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k074175df", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k074175df__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0a3e7bc2__nm_init() -> Arc<String> {
return Arc::new(String::from(": query has no parameter "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0a3e7bc2() -> Arc<String> { __nm_konst(16448127681076205411u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0a3e7bc2", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0a3e7bc2__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0c13e0f1__nm_init() -> Tstd_Option_2433a560 {
return Tstd_Option_2433a560 { v: Arc::new(__nm_Tstd_Option_2433a560::C0) };
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0c13e0f1() -> Tstd_Option_2433a560 { __nm_konst(587809441545413916u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0c13e0f1", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0c13e0f1__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0ed23db2__nm_init() -> Arc<String> {
return Arc::new(String::from(": constraint is "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0ed23db2() -> Arc<String> { __nm_konst(7181485937682268001u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0ed23db2", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0ed23db2__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k16c33bd9__nm_init() -> Arc<String> {
return Arc::new(String::from(" names "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k16c33bd9() -> Arc<String> { __nm_konst(16125402998519600995u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k16c33bd9", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k16c33bd9__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1a5ac92e__nm_init() -> Arc<String> {
return Arc::new(String::from(": order: "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1a5ac92e() -> Arc<String> { __nm_konst(14618077454766923447u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1a5ac92e", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1a5ac92e__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1b472371__nm_init() -> Arc<String> {
return Arc::new(String::from("workflow "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1b472371() -> Arc<String> { __nm_konst(9454993909562968482u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1b472371", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1b472371__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1c061583__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is not a state of the workflow "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1c061583() -> Arc<String> { __nm_konst(17918657569903609388u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1c061583", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1c061583__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1d62d078__nm_init() -> Arc<String> {
return Arc::new(String::from(" declares a limit outside 1 to "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1d62d078() -> Arc<String> { __nm_konst(1001587405058316707u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1d62d078", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1d62d078__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1dee2205__nm_init() -> Arc<String> {
return Arc::new(String::from(": names no address"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1dee2205() -> Arc<String> { __nm_konst(10362583312696476589u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1dee2205", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1dee2205__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1ee72d7a__nm_init() -> Arc<String> {
return Arc::new(String::from(" has "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1ee72d7a() -> Arc<String> { __nm_konst(14565831198195249654u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1ee72d7a", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1ee72d7a__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2302a153__nm_init() -> Arc<String> {
return Arc::new(String::from("role "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2302a153() -> Arc<String> { __nm_konst(12423693411116243963u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2302a153", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2302a153__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k23974165__nm_init() -> Arc<String> {
return Arc::new(String::from(" orders, limits or aggregates a descendants read, which has its own order and no aggregates"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k23974165() -> Arc<String> { __nm_konst(11744135256450385792u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k23974165", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k23974165__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k24523e67__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown object type "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k24523e67() -> Arc<String> { __nm_konst(2497794491789524203u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k24523e67", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k24523e67__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2609cc15__nm_init() -> Arc<String> {
return Arc::new(String::from(": sets "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2609cc15() -> Arc<String> { __nm_konst(10626855312600251685u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2609cc15", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2609cc15__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2a5adedb__nm_init() -> Arc<String> {
return Arc::new(String::from(".mark "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2a5adedb() -> Arc<String> { __nm_konst(11223736889781395752u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2a5adedb", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2a5adedb__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2c9eb9c7__nm_init() -> Arc<String> {
return Arc::new(String::from("invitation "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2c9eb9c7() -> Arc<String> { __nm_konst(13186900780187461891u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2c9eb9c7", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2c9eb9c7__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k35b42cc4__nm_init() -> Arc<String> {
return Arc::new(String::from(": set "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k35b42cc4() -> Arc<String> { __nm_konst(7683371240892230301u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k35b42cc4", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k35b42cc4__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k37dc8bf1__nm_init() -> Arc<String> {
return Arc::new(String::from(": read: "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k37dc8bf1() -> Arc<String> { __nm_konst(5220665740247390734u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k37dc8bf1", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k37dc8bf1__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k3b0a8df0__nm_init() -> Arc<String> {
return Arc::new(String::from(" queries is more than the maximum of "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k3b0a8df0() -> Arc<String> { __nm_konst(8990994299222710643u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k3b0a8df0", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k3b0a8df0__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k3b6371ea__nm_init() -> Arc<String> {
return Arc::new(String::from("tree: query "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k3b6371ea() -> Arc<String> { __nm_konst(13097095934328473885u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k3b6371ea", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k3b6371ea__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k402c6faf__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a string field"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k402c6faf() -> Arc<String> { __nm_konst(9089639636459732828u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k402c6faf", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k402c6faf__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k42856c0b__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not single"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k42856c0b() -> Arc<String> { __nm_konst(13687669288306692519u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k42856c0b", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k42856c0b__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k45e5422e__nm_init() -> Arc<String> {
return Arc::new(String::from(" object types is more than the maximum of "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k45e5422e() -> Arc<String> { __nm_konst(14569541222508517812u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k45e5422e", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k45e5422e__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k46c8c0d0__nm_init() -> Tstrata_types_Scope {
return Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k46c8c0d0() -> Tstrata_types_Scope { __nm_konst(1013809642476434957u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k46c8c0d0", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k46c8c0d0__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k499930fe__nm_init() -> Arc<String> {
return Arc::new(String::from("/"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k499930fe() -> Arc<String> { __nm_konst(11221936073764727259u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k499930fe", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k499930fe__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ad1de5e__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ad1de5e() -> Arc<String> { __nm_konst(9682526062249550509u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ad1de5e", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ad1de5e__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ce356bf__nm_init() -> Arc<String> {
return Arc::new(String::from(": section "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ce356bf() -> Arc<String> { __nm_konst(18286438292137890708u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ce356bf", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ce356bf__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4fd58ac9__nm_init() -> Arc<String> {
return Arc::new(String::from(": route "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4fd58ac9() -> Arc<String> { __nm_konst(6416316343684502514u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4fd58ac9", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4fd58ac9__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ffef826__nm_init() -> Arc<String> {
return Arc::new(String::from(" declares a depth outside 1 to "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ffef826() -> Arc<String> { __nm_konst(11610858682848876257u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ffef826", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ffef826__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k583db8ef__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown role "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k583db8ef() -> Arc<String> { __nm_konst(799850538179626359u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k583db8ef", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k583db8ef__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k592004d6__nm_init() -> Arc<String> {
return Arc::new(String::from(" to "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k592004d6() -> Arc<String> { __nm_konst(3036112653082524250u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k592004d6", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k592004d6__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k5b0c9a86__nm_init() -> Arc<String> {
return Arc::new(String::from(": a list field cannot be unique"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k5b0c9a86() -> Arc<String> { __nm_konst(5527492632000231277u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k5b0c9a86", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k5b0c9a86__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k5ba3e7fb__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown query "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k5ba3e7fb() -> Arc<String> { __nm_konst(10529969468446870960u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k5ba3e7fb", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k5ba3e7fb__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k732e000b__nm_init() -> Arc<String> {
return Arc::new(String::from(": action "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k732e000b() -> Arc<String> { __nm_konst(14476469090399481586u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k732e000b", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k732e000b__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k781c759c__nm_init() -> Arc<String> {
return Arc::new(String::from("limit: "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k781c759c() -> Arc<String> { __nm_konst(16789184197726799507u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k781c759c", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k781c759c__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k787e0358__nm_init() -> Arc<String> {
return Arc::new(String::from(": no initial state"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k787e0358() -> Arc<String> { __nm_konst(14611213743493997548u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k787e0358", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k787e0358__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k7d8c1d12__nm_init() -> Arc<String> {
return Arc::new(String::from(": sets unknown field "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k7d8c1d12() -> Arc<String> { __nm_konst(7909766138852318953u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k7d8c1d12", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k7d8c1d12__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k80f7007d__nm_init() -> Arc<String> {
return Arc::new(String::from(": a type with a personal field must declare retention (D-6584)"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k80f7007d() -> Arc<String> { __nm_konst(8900884072774708256u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k80f7007d", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k80f7007d__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k8497bf74__nm_init() -> Arc<String> {
return Arc::new(String::from(" as its root, which it does not declare as a parameter"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k8497bf74() -> Arc<String> { __nm_konst(15968965246564610665u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k8497bf74", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k8497bf74__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k874df44c__nm_init() -> Arc<String> {
return Arc::new(String::from(": a policy on every object cannot read fields"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k874df44c() -> Arc<String> { __nm_konst(6656757272534421051u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k874df44c", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k874df44c__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k8b964a78__nm_init() -> Arc<String> {
return Arc::new(String::from(" to a value that is not a string literal: a workflow field takes only a state written as a literal"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k8b964a78() -> Arc<String> { __nm_konst(14204598072325727916u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k8b964a78", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k8b964a78__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k908fb66a__nm_init() -> Arc<String> {
return Arc::new(String::from(": everyone already holds public"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k908fb66a() -> Arc<String> { __nm_konst(8210281426973829233u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k908fb66a", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k908fb66a__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k90d4b0bb__nm_init() -> Tstd_Option_5cf8fb16 {
return Tstd_Option_5cf8fb16 { v: Arc::new(__nm_Tstd_Option_5cf8fb16::C0) };
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k90d4b0bb() -> Tstd_Option_5cf8fb16 { __nm_konst(13680477109775072258u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k90d4b0bb", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k90d4b0bb__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k93431959__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k93431959() -> Arc<Vec<Arc<String>>> { __nm_konst(13685032772696188483u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k93431959", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k93431959__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9356af05__nm_init() -> Arc<String> {
return Arc::new(String::from(": permissions of an unknown role"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9356af05() -> Arc<String> { __nm_konst(3366342187999613919u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9356af05", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9356af05__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k990c0444__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a string"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k990c0444() -> Arc<String> { __nm_konst(4982353963350692736u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k990c0444", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k990c0444__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k99457d7d__nm_init() -> Arc<String> {
return Arc::new(String::from("team "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k99457d7d() -> Arc<String> { __nm_konst(14779958696227988636u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k99457d7d", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k99457d7d__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k99e8e045__nm_init() -> Arc<String> {
return Arc::new(String::from(": route must start with /"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k99e8e045() -> Arc<String> { __nm_konst(7180546359996696049u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k99e8e045", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k99e8e045__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9ac10855__nm_init() -> Arc<String> {
return Arc::new(String::from(": refers to unknown object type "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9ac10855() -> Arc<String> { __nm_konst(6655249264573236175u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9ac10855", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9ac10855__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9c438717__nm_init() -> Arc<String> {
return Arc::new(String::from(": a capability needs a name"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9c438717() -> Arc<String> { __nm_konst(4051176413072928058u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9c438717", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9c438717__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9fdd3ad1__nm_init() -> Arc<String> {
return Arc::new(String::from(" does not fit the resource"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9fdd3ad1() -> Arc<String> { __nm_konst(11554882402172741355u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9fdd3ad1", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9fdd3ad1__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka0ebf5fc__nm_init() -> Arc<String> {
return Arc::new(String::from(": read is "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka0ebf5fc() -> Arc<String> { __nm_konst(8711091822053549111u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka0ebf5fc", k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka0ebf5fc__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka4821fda__nm_init() -> Arc<String> {
return Arc::new(String::from(": the owner role needs no policy"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka4821fda() -> Arc<String> { __nm_konst(6753024820043854370u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka4821fda", k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka4821fda__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka733451c__nm_init() -> Arc<String> {
return Arc::new(String::from(": field "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka733451c() -> Arc<String> { __nm_konst(13162689066715082837u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka733451c", k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka733451c__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka77296d4__nm_init() -> Arc<String> {
return Arc::new(String::from(": guard: "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka77296d4() -> Arc<String> { __nm_konst(10234826869927095766u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka77296d4", k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka77296d4__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka814e58d__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a reference field"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka814e58d() -> Arc<String> { __nm_konst(2233625912738489015u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka814e58d", k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka814e58d__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kaf75dd31__nm_init() -> Arc<String> {
return Arc::new(String::from(" policies is more than the maximum of "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kaf75dd31() -> Arc<String> { __nm_konst(7112813718807418070u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_kaf75dd31", k_strata_kernel_schema_TenantSchema_proble_9329b14f_kaf75dd31__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kbe8ee485__nm_init() -> Arc<String> {
return Arc::new(String::from("policy "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kbe8ee485() -> Arc<String> { __nm_konst(10422288577136091494u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_kbe8ee485", k_strata_kernel_schema_TenantSchema_proble_9329b14f_kbe8ee485__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kc2ef1df1__nm_init() -> Arc<String> {
return Arc::new(String::from(", not a truth value"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kc2ef1df1() -> Arc<String> { __nm_konst(142611405203000134u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_kc2ef1df1", k_strata_kernel_schema_TenantSchema_proble_9329b14f_kc2ef1df1__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kc849f395__nm_init() -> Arc<String> {
return Arc::new(String::from(", the field of another workflow of "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kc849f395() -> Arc<String> { __nm_konst(5193144541100362401u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_kc849f395", k_strata_kernel_schema_TenantSchema_proble_9329b14f_kc849f395__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f() -> Arc<String> { __nm_konst(16323081046073901253u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f", k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcc9862d8__nm_init() -> Arc<String> {
return Arc::new(String::from("limit: query "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcc9862d8() -> Arc<String> { __nm_konst(14988487102597478365u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcc9862d8", k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcc9862d8__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kce8a39dd__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown section "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kce8a39dd() -> Arc<String> { __nm_konst(13812289795620715768u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_kce8a39dd", k_strata_kernel_schema_TenantSchema_proble_9329b14f_kce8a39dd__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kd17c4ff4__nm_init() -> Arc<String> {
return Arc::new(String::from(".join "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kd17c4ff4() -> Arc<String> { __nm_konst(2713345263185084614u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_kd17c4ff4", k_strata_kernel_schema_TenantSchema_proble_9329b14f_kd17c4ff4__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kd7c3c568__nm_init() -> Arc<String> {
return Arc::new(String::from("query "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kd7c3c568() -> Arc<String> { __nm_konst(15566236719411589418u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_kd7c3c568", k_strata_kernel_schema_TenantSchema_proble_9329b14f_kd7c3c568__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke02978fe__nm_init() -> Arc<String> {
return Arc::new(String::from(": a transition may not assign it"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke02978fe() -> Arc<String> { __nm_konst(819706072023804166u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke02978fe", k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke02978fe__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke2f57a02__nm_init() -> Arc<String> {
return Arc::new(String::from(": filter: "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke2f57a02() -> Arc<String> { __nm_konst(398123854630130905u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke2f57a02", k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke2f57a02__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke3532268__nm_init() -> Arc<String> {
return Arc::new(String::from(": default: "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke3532268() -> Arc<String> { __nm_konst(16258152240701654310u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke3532268", k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke3532268__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke542a0ea__nm_init() -> Arc<String> {
return Arc::new(String::from(": nested lists are not supported"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke542a0ea() -> Arc<String> { __nm_konst(4790092677695013837u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke542a0ea", k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke542a0ea__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke590abf3__nm_init() -> Arc<String> {
return Arc::new(String::from(" is already taken"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke590abf3() -> Arc<String> { __nm_konst(4202235917226598839u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke590abf3", k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke590abf3__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke6672254__nm_init() -> Arc<String> {
return Arc::new(String::from(": permission on unknown object type "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke6672254() -> Arc<String> { __nm_konst(15558708452981202854u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke6672254", k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke6672254__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ked354989__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown field "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ked354989() -> Arc<String> { __nm_konst(6113959479409216800u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_ked354989", k_strata_kernel_schema_TenantSchema_proble_9329b14f_ked354989__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_keefcad6b__nm_init() -> Arc<String> {
return Arc::new(String::from(": the owner role holds every permission"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_keefcad6b() -> Arc<String> { __nm_konst(8660409927658809794u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_keefcad6b", k_strata_kernel_schema_TenantSchema_proble_9329b14f_keefcad6b__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf09345c3__nm_init() -> Arc<String> {
return Arc::new(String::from("view "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf09345c3() -> Arc<String> { __nm_konst(15097112971782133282u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf09345c3", k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf09345c3__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf16268d8__nm_init() -> Arc<String> {
return Arc::new(String::from(" fields, more than the maximum of "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf16268d8() -> Arc<String> { __nm_konst(1056939762725470506u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf16268d8", k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf16268d8__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf251ada2__nm_init() -> Arc<String> {
return Arc::new(String::from(" names no action"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf251ada2() -> Arc<String> { __nm_konst(15207850044897553323u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf251ada2", k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf251ada2__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf967e489__nm_init() -> Arc<String> {
return Arc::new(String::from(": permission on "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf967e489() -> Arc<String> { __nm_konst(7032210704024171352u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf967e489", k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf967e489__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kfbbabd5f__nm_init() -> Arc<String> {
return Arc::new(String::from(" as its parent field, which is not a single reference to "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kfbbabd5f() -> Arc<String> { __nm_konst(4199862976329113609u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_kfbbabd5f", k_strata_kernel_schema_TenantSchema_proble_9329b14f_kfbbabd5f__nm_init) }

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_l_1031(mut a0: Tstrata_types_ArgSource) -> u8 {
let mut r_1038: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
r_1038 = 1u8;
}
_ => {
r_1038 = 0u8;
}
}
}
return r_1038;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_l_323(mut a0: Tstrata_types_FieldDef) -> u8 {
let mut r_325: u8;
{ let __nm_s = a0.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d492c3dc::C0 => {
r_325 = 0u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
r_325 = 1u8;
}
_ => {
__nm_trap();
}
}
}
return r_325;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_l_683(mut cp_684: Tstrata_types_WorkflowId, mut cp_687: Tstrata_types_ObjectTypeId, mut cp_689: Tstrata_types_FieldId, mut a0: Tstrata_types_WorkflowDef) -> u8 {
let mut t_685: u8;
let mut t_686: u8;
let mut t_688: u8;
let mut t_690: u8;
let mut t_691: u8;
t_685 = k_strata_types_WorkflowId_eq_48098d37_u(a0.f_0, cp_684);
t_686 = ((t_685) ^ (1u8));
t_688 = k_strata_types_ObjectTypeId_eq_ee014195_u(a0.f_1, cp_687);
t_690 = k_strata_types_FieldId_eq_929a38f5_u(a0.f_2, cp_689);
t_691 = ((t_688) & (t_690));
return ((t_686) & (t_691));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o0(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Arc<String>>> {
let mut t_6: Arc<Vec<Arc<String>>>;
let mut t_7: Arc<String>;
let mut t_8: Big;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Big;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut x_16: Arc<Vec<Arc<String>>>;
let mut r_17: Arc<Vec<Arc<String>>>;
t_6 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k93431959();
t_7 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k781c759c();
t_8 = k_std_map_size_009a48ad(a0.f_1);
t_9 = __nm_bdec(t_8);
t_10 = __nm_cat(t_7, &*{t_9});
t_11 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k45e5422e();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_limits_MAX_OBJECTS_47f36b38(0u8);
t_14 = __nm_bdec(t_13);
t_15 = __nm_cat(t_12, &*{t_14});
x_16 = { let mut __t = t_6; let __v = t_15; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_17 = x_16;
return r_17;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o1(mut v_55: u32, mut t_51: Tstrata_types_QueryDef, mut t_50: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_56: u8;
let mut t_57: u32;
let mut t_58: u8;
let mut t_59: u8;
let mut r_70: Arc<Vec<Arc<String>>>;
let mut x_71: Arc<Vec<Arc<String>>>;
let mut r_72: Arc<Vec<Arc<String>>>;
t_56 = (((v_55) == (0u32)) as u8);
t_57 = k_strata_kernel_limits_MAX_PAGE_SIZE_76b179c8(0u8);
t_58 = (((v_55) > (t_57)) as u8);
t_59 = ((t_56) | (t_58));
if (t_59) != 0 {
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: u32;
let mut t_66: Big;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut x_69: Arc<Vec<Arc<String>>>;
t_60 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcc9862d8();
t_61 = t_51.f_0.f_0;
t_62 = __nm_cat(t_60, &*{t_61});
t_63 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1d62d078();
t_64 = __nm_cat(t_62, &*{t_63});
t_65 = k_strata_kernel_limits_MAX_PAGE_SIZE_76b179c8(0u8);
t_66 = __nm_bofu(((t_65) as u128));
t_67 = __nm_bdec(t_66);
t_68 = __nm_cat(t_64, &*{t_67});
x_69 = { let mut __t = t_50; let __v = t_68; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_70 = x_69;
} else {
r_70 = t_50;
}
x_71 = r_70;
r_72 = x_71;
return r_72;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o10(mut a0: Tstrata_types_TenantSchema, mut v_520: Tstrata_types_ObjectTypeId, mut x_493: Arc<String>, mut x_510: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_521: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_522: Tstd_Option_c840c1c2;
let mut r_524: u8;
let mut r_529: Arc<Vec<Arc<String>>>;
let mut x_530: Arc<Vec<Arc<String>>>;
let mut r_532: Arc<Vec<Arc<String>>>;
t_521 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_522 = k_std_map_get_72d7be2b_u(t_521, a0.f_1, v_520.clone());
{ let __nm_s = t_522;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_524 = 1u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
r_524 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_524) != 0 {
let mut t_525: Arc<String>;
let mut t_526: Arc<String>;
let mut t_527: Arc<String>;
let mut x_528: Arc<Vec<Arc<String>>>;
t_525 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k24523e67();
t_526 = __nm_cat(x_493, &*{t_525});
t_527 = __nm_cat(t_526, &*{v_520.f_0});
x_528 = { let mut __t = x_510; let __v = t_527; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_529 = x_528;
} else {
r_529 = x_510;
}
x_530 = r_529;
r_532 = x_530;
return r_532;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o11(mut x_519: Tstd_Option_2433a560, mut x_2: Tstd_Set_a4e5261e, mut a0: Tstrata_types_TenantSchema, mut t_487: Tstrata_types_PolicyDef, mut v_558: Tstrata_types_Expr, mut x_493: Arc<String>, mut x_557: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_560: Tstd_Map_32c06dab;
let mut t_561: Tstd_Set_284063f7;
let mut x_562: Tstrata_kernel_expr_TypeEnv;
let mut r_565: u8;
let mut t_566: u8;
let mut t_567: u8;
let mut r_581: Arc<Vec<Arc<String>>>;
let mut x_582: Arc<Vec<Arc<String>>>;
let mut r_583: Arc<Vec<Arc<String>>>;
{ let __nm_s = x_519;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2433a560::C0 => {
r_560 = k_std_map_empty_709d5aea();
}
__nm_Tstd_Option_2433a560::C1(__f0) => {
let mut v_559: Tstd_Map_32c06dab;
v_559 = __f0;
r_560 = v_559;
}
_ => {
__nm_trap();
}
}
}
t_561 = k_std_set_empty_f00da84b();
x_562 = Tstrata_kernel_expr_TypeEnv { f_0: r_560, f_1: t_561, f_2: x_2, f_3: a0.f_1 };
{ let __nm_s = t_487.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C1 => {
r_565 = 1u8;
}
_ => {
r_565 = 0u8;
}
}
}
t_566 = k_strata_kernel_schema_mentions_field_f70e150d(v_558.clone());
t_567 = ((r_565) & (t_566));
if (t_567) != 0 {
let mut t_568: Arc<String>;
let mut t_569: Arc<String>;
let mut x_570: Arc<Vec<Arc<String>>>;
t_568 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k874df44c();
t_569 = __nm_cat(x_493, &*{t_568});
x_570 = { let mut __t = x_557; let __v = t_569; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_581 = x_570;
} else {
let mut t_571: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv;
let mut t_572: Tstrata_types_Result_5281cd8e;
let mut r_579: Arc<Vec<Arc<String>>>;
let mut x_580: Arc<Vec<Arc<String>>>;
t_571 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_562);
t_572 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_558, t_571);
{ let __nm_s = t_572;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
r_579 = x_557;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_574: Arc<String>;
let mut t_575: Arc<String>;
let mut t_576: Arc<String>;
let mut t_577: Arc<String>;
let mut x_578: Arc<Vec<Arc<String>>>;
v_574 = __f0;
t_575 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ad1de5e();
t_576 = __nm_cat(x_493, &*{t_575});
t_577 = __nm_cat(t_576, &*{v_574});
x_578 = { let mut __t = x_557; let __v = t_577; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_579 = x_578;
}
_ => {
__nm_trap();
}
}
}
x_580 = r_579;
r_581 = x_580;
}
x_582 = r_581;
r_583 = x_582;
return r_583;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o12(mut v_603: Tstrata_types_ObjectTypeDef, mut t_589: Tstrata_types_WorkflowDef, mut x_595: Arc<String>, mut t_588: Arc<Vec<Arc<String>>>, mut x_2: Tstd_Set_a4e5261e, mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Arc<String>>> {
let mut x_604: Tstd_Map_32c06dab;
let mut t_605: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_606: Tstd_Option_0e9265c3;
let mut r_630: Arc<Vec<Arc<String>>>;
let mut x_631: Arc<Vec<Arc<String>>>;
let mut t_632: Big;
let mut t_633: Big;
let mut t_634: u8;
let mut r_638: Arc<Vec<Arc<String>>>;
let mut x_639: Arc<Vec<Arc<String>>>;
let mut t_640: Tstd_Set_284063f7;
let mut x_641: Tstrata_kernel_expr_TypeEnv;
let mut t_642: Arc<Vec<Arc<String>>>;
let mut t_644: u64;
let mut t_645: u64;
let mut x_872: Arc<Vec<Arc<String>>>;
let mut r_873: Arc<Vec<Arc<String>>>;
x_604 = v_603.f_2;
t_605 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_606 = k_std_map_get_57f6cd71_u(t_605, x_604.clone(), t_589.f_2.clone());
{ let __nm_s = t_606;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut t_607: Arc<String>;
let mut t_608: Arc<String>;
let mut t_609: Arc<String>;
let mut t_610: Arc<String>;
let mut x_611: Arc<Vec<Arc<String>>>;
t_607 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_ked354989();
t_608 = __nm_cat(x_595.clone(), &*{t_607});
t_609 = t_589.f_2.f_0.clone();
t_610 = __nm_cat(t_608, &*{t_609});
x_611 = { let mut __t = t_588; let __v = t_610; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_630 = x_611;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_612: Tstrata_types_FieldDef;
v_612 = __f0;
r_630 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o13(v_612, t_588, x_595.clone(), t_589.clone());
}
_ => {
__nm_trap();
}
}
}
x_631 = r_630;
t_632 = k_std_set_size_09cafd70(t_589.f_3.clone());
t_633 = Big::S(0i64);
t_634 = __nm_beq(t_632, t_633);
if (t_634) != 0 {
let mut t_635: Arc<String>;
let mut t_636: Arc<String>;
let mut x_637: Arc<Vec<Arc<String>>>;
t_635 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k787e0358();
t_636 = __nm_cat(x_595.clone(), &*{t_635});
x_637 = { let mut __t = x_631; let __v = t_636; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_638 = x_637;
} else {
r_638 = x_631;
}
x_639 = r_638;
t_640 = k_std_set_empty_f00da84b();
x_641 = Tstrata_kernel_expr_TypeEnv { f_0: x_604.clone(), f_1: t_640, f_2: x_2, f_3: a0.f_1 };
t_642 = x_639;
t_644 = 0u64;
t_645 = (t_589.f_4.len() as u64);
'l_L_646: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
let mut t_643: Tstrata_types_WorkflowTransition;
let mut r_661: Arc<Vec<Arc<String>>>;
let mut x_662: Arc<Vec<Arc<String>>>;
let mut t_663: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>;
let mut t_664: Arc<Vec<Arc<String>>>;
let mut t_666: u64;
let mut t_667: u64;
let mut x_870: Arc<Vec<Arc<String>>>;
let mut x_871: Arc<Vec<Arc<String>>>;
if ((((t_644) >= (t_645)) as u8)) != 0 {
break 'l_L_646;
} else {
}
t_643 = t_589.f_4[__nm_ix(t_644)].clone();
{ let __nm_s = t_643.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_661 = t_642;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_647: Tstrata_types_Expr;
v_647 = __f0.clone();
r_661 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o14(x_641.clone(), v_647, t_642, x_595.clone(), t_643.clone());
}
_ => {
__nm_trap();
}
}
}
x_662 = r_661;
t_663 = k_std_map_entries_72a575c4(t_643.f_4.clone());
t_664 = x_662;
t_666 = 0u64;
t_667 = (t_663.len() as u64);
'l_L_668: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
let mut t_665: Tstd_Tuple2_a2ca5eaf;
let mut t_669: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_670: u8;
let mut t_671: u8;
let mut r_680: Arc<Vec<Arc<String>>>;
let mut x_681: Arc<Vec<Arc<String>>>;
let mut x_682: u8;
let mut t_692: Arc<dyn Fn(Tstrata_types_WorkflowDef) -> u8>;
let mut t_693: Arc<Vec<Tstrata_types_WorkflowDef>>;
let mut t_694: u8;
let mut r_774: Arc<Vec<Arc<String>>>;
let mut x_775: Arc<Vec<Arc<String>>>;
let mut t_776: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv;
let mut t_777: Tstrata_types_Result_5281cd8e;
let mut r_791: Arc<Vec<Arc<String>>>;
let mut x_792: Arc<Vec<Arc<String>>>;
let mut r_867: Arc<Vec<Arc<String>>>;
let mut x_868: Arc<Vec<Arc<String>>>;
let mut x_869: Arc<Vec<Arc<String>>>;
if ((((t_666) >= (t_667)) as u8)) != 0 {
break 'l_L_668;
} else {
}
t_665 = t_663[__nm_ix(t_666)].clone();
t_669 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_670 = k_std_map_has_e02d1ba1_u(t_669, x_604.clone(), t_665.f_0.clone());
t_671 = ((t_670) ^ (1u8));
if (t_671) != 0 {
let mut t_672: Arc<String>;
let mut t_673: Arc<String>;
let mut t_674: Arc<String>;
let mut t_675: Arc<String>;
let mut t_676: Arc<String>;
let mut t_677: Arc<String>;
let mut t_678: Arc<String>;
let mut x_679: Arc<Vec<Arc<String>>>;
t_672 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f();
t_673 = __nm_cat(x_595.clone(), &*{t_672});
t_674 = __nm_cat(t_673, &*{t_643.f_0.clone()});
t_675 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k7d8c1d12();
t_676 = __nm_cat(t_674, &*{t_675});
t_677 = t_665.f_0.f_0.clone();
t_678 = __nm_cat(t_676, &*{t_677});
x_679 = { let mut __t = t_664; let __v = t_678; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_680 = x_679;
} else {
r_680 = t_664;
}
x_681 = r_680;
x_682 = k_strata_types_FieldId_eq_929a38f5_u(t_665.f_0.clone(), t_589.f_2.clone());
t_692 = { let __c0 = t_589.f_0.clone(); let __c1 = t_589.f_1.clone(); let __c2 = t_665.f_0.clone(); (Arc::new(move |_a0: Tstrata_types_WorkflowDef| -> u8 { k_strata_kernel_schema_TenantSchema_proble_9329b14f_l_683(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowDef) -> u8>) };
t_693 = k_std_map_values_c92b1204(a0.f_7.clone());
t_694 = k_std_array_any_9f370724_u(t_692, t_693);
if (t_694) != 0 {
r_774 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o15(x_595.clone(), t_643.clone(), t_665.clone(), t_589.clone(), x_681);
} else {
r_774 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o16(t_665.clone(), x_682, x_595.clone(), t_643.clone(), x_681);
}
x_775 = r_774;
t_776 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_641.clone());
t_777 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(t_665.f_1.clone(), t_776);
{ let __nm_s = t_777;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
r_791 = x_775;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_779: Arc<String>;
v_779 = __f0;
r_791 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o17(x_595.clone(), t_643.clone(), t_665.clone(), v_779, x_775);
}
_ => {
__nm_trap();
}
}
}
x_792 = r_791;
if (x_682) != 0 {
r_867 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o18(t_665, t_589.clone(), x_595.clone(), t_643.clone(), x_792);
} else {
r_867 = x_792;
}
x_868 = r_867;
x_869 = x_868;
t_664 = x_869;
t_666 = (t_666).wrapping_add(1u64);
}
x_870 = t_664;
x_871 = x_870;
t_642 = x_871;
t_644 = (t_644).wrapping_add(1u64);
}
x_872 = t_642;
r_873 = x_872;
return r_873;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o13(mut v_612: Tstrata_types_FieldDef, mut t_588: Arc<Vec<Arc<String>>>, mut x_595: Arc<String>, mut t_589: Tstrata_types_WorkflowDef) -> Arc<Vec<Arc<String>>> {
let mut r_619: u8;
let mut r_627: Arc<Vec<Arc<String>>>;
let mut x_628: Arc<Vec<Arc<String>>>;
let mut x_629: Arc<Vec<Arc<String>>>;
let mut r_630: Arc<Vec<Arc<String>>>;
{ let __nm_s = v_612.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_619 = 1u8;
}
_ => {
r_619 = 0u8;
}
}
}
if (r_619) != 0 {
r_627 = t_588;
} else {
let mut t_620: Arc<String>;
let mut t_621: Arc<String>;
let mut t_622: Arc<String>;
let mut t_623: Arc<String>;
let mut t_624: Arc<String>;
let mut t_625: Arc<String>;
let mut x_626: Arc<Vec<Arc<String>>>;
t_620 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka733451c();
t_621 = __nm_cat(x_595, &*{t_620});
t_622 = t_589.f_2.f_0;
t_623 = __nm_cat(t_621, &*{t_622});
t_624 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k990c0444();
t_625 = __nm_cat(t_623, &*{t_624});
x_626 = { let mut __t = t_588; let __v = t_625; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_627 = x_626;
}
x_628 = r_627;
x_629 = x_628;
r_630 = x_629;
return r_630;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o14(mut x_641: Tstrata_kernel_expr_TypeEnv, mut v_647: Tstrata_types_Expr, mut t_642: Arc<Vec<Arc<String>>>, mut x_595: Arc<String>, mut t_643: Tstrata_types_WorkflowTransition) -> Arc<Vec<Arc<String>>> {
let mut t_648: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv;
let mut t_649: Tstrata_types_Result_5281cd8e;
let mut r_659: Arc<Vec<Arc<String>>>;
let mut x_660: Arc<Vec<Arc<String>>>;
let mut r_661: Arc<Vec<Arc<String>>>;
t_648 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_641);
t_649 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_647, t_648);
{ let __nm_s = t_649;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
r_659 = t_642;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_651: Arc<String>;
let mut t_652: Arc<String>;
let mut t_653: Arc<String>;
let mut t_654: Arc<String>;
let mut t_655: Arc<String>;
let mut t_656: Arc<String>;
let mut t_657: Arc<String>;
let mut x_658: Arc<Vec<Arc<String>>>;
v_651 = __f0;
t_652 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f();
t_653 = __nm_cat(x_595, &*{t_652});
t_654 = __nm_cat(t_653, &*{t_643.f_0});
t_655 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka77296d4();
t_656 = __nm_cat(t_654, &*{t_655});
t_657 = __nm_cat(t_656, &*{v_651});
x_658 = { let mut __t = t_642; let __v = t_657; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_659 = x_658;
}
_ => {
__nm_trap();
}
}
}
x_660 = r_659;
r_661 = x_660;
return r_661;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o15(mut x_595: Arc<String>, mut t_643: Tstrata_types_WorkflowTransition, mut t_665: Tstd_Tuple2_a2ca5eaf, mut t_589: Tstrata_types_WorkflowDef, mut x_681: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_695: Arc<String>;
let mut t_696: Arc<String>;
let mut t_697: Arc<String>;
let mut t_698: Arc<String>;
let mut t_699: Arc<String>;
let mut t_700: Arc<String>;
let mut t_701: Arc<String>;
let mut t_702: Arc<String>;
let mut t_703: Arc<String>;
let mut t_704: Arc<String>;
let mut t_705: Arc<String>;
let mut t_706: Arc<String>;
let mut t_707: Arc<String>;
let mut x_708: Arc<Vec<Arc<String>>>;
let mut r_774: Arc<Vec<Arc<String>>>;
t_695 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f();
t_696 = __nm_cat(x_595, &*{t_695});
t_697 = __nm_cat(t_696, &*{t_643.f_0});
t_698 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2609cc15();
t_699 = __nm_cat(t_697, &*{t_698});
t_700 = t_665.f_0.f_0;
t_701 = __nm_cat(t_699, &*{t_700});
t_702 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kc849f395();
t_703 = __nm_cat(t_701, &*{t_702});
t_704 = t_589.f_1.f_0;
t_705 = __nm_cat(t_703, &*{t_704});
t_706 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke02978fe();
t_707 = __nm_cat(t_705, &*{t_706});
x_708 = { let mut __t = x_681; let __v = t_707; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_774 = x_708;
return r_774;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o16(mut t_665: Tstd_Tuple2_a2ca5eaf, mut x_682: u8, mut x_595: Arc<String>, mut t_643: Tstrata_types_WorkflowTransition, mut x_681: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_759: u8;
let mut t_760: u8;
let mut t_761: u8;
let mut r_772: Arc<Vec<Arc<String>>>;
let mut x_773: Arc<Vec<Arc<String>>>;
let mut r_774: Arc<Vec<Arc<String>>>;
{ let __nm_s = t_665.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
let mut v_709: Tstrata_types_Value;
let mut r_716: u8;
v_709 = __f0;
{ let __nm_s = v_709;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C3(__f0) => {
r_716 = 1u8;
}
_ => {
r_716 = 0u8;
}
}
}
r_759 = r_716;
}
_ => {
r_759 = 0u8;
}
}
}
t_760 = ((r_759) ^ (1u8));
t_761 = ((x_682) & (t_760));
if (t_761) != 0 {
let mut t_762: Arc<String>;
let mut t_763: Arc<String>;
let mut t_764: Arc<String>;
let mut t_765: Arc<String>;
let mut t_766: Arc<String>;
let mut t_767: Arc<String>;
let mut t_768: Arc<String>;
let mut t_769: Arc<String>;
let mut t_770: Arc<String>;
let mut x_771: Arc<Vec<Arc<String>>>;
t_762 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f();
t_763 = __nm_cat(x_595, &*{t_762});
t_764 = __nm_cat(t_763, &*{t_643.f_0});
t_765 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2609cc15();
t_766 = __nm_cat(t_764, &*{t_765});
t_767 = t_665.f_0.f_0;
t_768 = __nm_cat(t_766, &*{t_767});
t_769 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k8b964a78();
t_770 = __nm_cat(t_768, &*{t_769});
x_771 = { let mut __t = x_681; let __v = t_770; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_772 = x_771;
} else {
r_772 = x_681;
}
x_773 = r_772;
r_774 = x_773;
return r_774;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o17(mut x_595: Arc<String>, mut t_643: Tstrata_types_WorkflowTransition, mut t_665: Tstd_Tuple2_a2ca5eaf, mut v_779: Arc<String>, mut x_775: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_780: Arc<String>;
let mut t_781: Arc<String>;
let mut t_782: Arc<String>;
let mut t_783: Arc<String>;
let mut t_784: Arc<String>;
let mut t_785: Arc<String>;
let mut t_786: Arc<String>;
let mut t_787: Arc<String>;
let mut t_788: Arc<String>;
let mut t_789: Arc<String>;
let mut x_790: Arc<Vec<Arc<String>>>;
let mut r_791: Arc<Vec<Arc<String>>>;
t_780 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f();
t_781 = __nm_cat(x_595, &*{t_780});
t_782 = __nm_cat(t_781, &*{t_643.f_0});
t_783 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k35b42cc4();
t_784 = __nm_cat(t_782, &*{t_783});
t_785 = t_665.f_0.f_0;
t_786 = __nm_cat(t_784, &*{t_785});
t_787 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ad1de5e();
t_788 = __nm_cat(t_786, &*{t_787});
t_789 = __nm_cat(t_788, &*{v_779});
x_790 = { let mut __t = x_775; let __v = t_789; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_791 = x_790;
return r_791;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o18(mut t_665: Tstd_Tuple2_a2ca5eaf, mut t_589: Tstrata_types_WorkflowDef, mut x_595: Arc<String>, mut t_643: Tstrata_types_WorkflowTransition, mut x_792: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_865: Arc<Vec<Arc<String>>>;
let mut x_866: Arc<Vec<Arc<String>>>;
let mut r_867: Arc<Vec<Arc<String>>>;
{ let __nm_s = t_665.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
let mut v_793: Tstrata_types_Value;
let mut r_821: Arc<Vec<Arc<String>>>;
let mut x_822: Arc<Vec<Arc<String>>>;
v_793 = __f0;
{ let __nm_s = v_793;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_796: Arc<String>;
let mut t_797: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_798: Tstd_Set_284063f7;
let mut t_799: u8;
let mut t_800: u8;
let mut r_816: Arc<Vec<Arc<String>>>;
let mut x_817: Arc<Vec<Arc<String>>>;
v_796 = __f0;
t_797 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_798 = k_strata_kernel_schema_WorkflowDef_states_4fe6fe87(t_589.clone());
t_799 = k_std_set_has_d3ea80de_u(t_797, t_798, v_796.clone());
t_800 = ((t_799) ^ (1u8));
if (t_800) != 0 {
let mut t_801: Arc<String>;
let mut t_802: Arc<String>;
let mut t_803: Arc<String>;
let mut t_804: Arc<String>;
let mut t_805: Arc<String>;
let mut t_806: Arc<String>;
let mut t_807: Arc<String>;
let mut t_808: Arc<String>;
let mut t_809: Arc<String>;
let mut t_810: Arc<String>;
let mut t_811: Arc<String>;
let mut t_812: Arc<String>;
let mut t_813: Arc<String>;
let mut t_814: Arc<String>;
let mut x_815: Arc<Vec<Arc<String>>>;
t_801 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f();
t_802 = __nm_cat(x_595, &*{t_801});
t_803 = __nm_cat(t_802, &*{t_643.f_0});
t_804 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2609cc15();
t_805 = __nm_cat(t_803, &*{t_804});
t_806 = t_665.f_0.f_0;
t_807 = __nm_cat(t_805, &*{t_806});
t_808 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k592004d6();
t_809 = __nm_cat(t_807, &*{t_808});
t_810 = __nm_cat(t_809, &*{v_796});
t_811 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1c061583();
t_812 = __nm_cat(t_810, &*{t_811});
t_813 = t_589.f_0.f_0;
t_814 = __nm_cat(t_812, &*{t_813});
x_815 = { let mut __t = x_792; let __v = t_814; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_816 = x_815;
} else {
r_816 = x_792;
}
x_817 = r_816;
r_821 = x_817;
}
_ => {
r_821 = x_792;
}
}
}
x_822 = r_821;
r_865 = x_822;
}
_ => {
r_865 = x_792;
}
}
}
x_866 = r_865;
r_867 = x_866;
return r_867;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o19(mut v_893: Tstrata_types_ObjectTypeDef, mut t_879: Tstrata_types_QueryDef, mut x_2: Tstd_Set_a4e5261e, mut a0: Tstrata_types_TenantSchema, mut t_878: Arc<Vec<Arc<String>>>, mut x_885: Arc<String>) -> Arc<Vec<Arc<String>>> {
let mut x_894: Tstd_Map_32c06dab;
let mut x_895: Tstrata_kernel_expr_TypeEnv;
let mut r_907: Arc<Vec<Arc<String>>>;
let mut x_908: Arc<Vec<Arc<String>>>;
let mut t_909: Arc<Vec<Arc<String>>>;
let mut t_911: u64;
let mut t_912: u64;
let mut x_927: Arc<Vec<Arc<String>>>;
let mut r_928: Arc<Vec<Arc<String>>>;
x_894 = v_893.f_2;
x_895 = Tstrata_kernel_expr_TypeEnv { f_0: x_894, f_1: t_879.f_3, f_2: x_2, f_3: a0.f_1 };
{ let __nm_s = t_879.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_907 = t_878;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_896: Tstrata_types_Expr;
let mut t_897: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv;
let mut t_898: Tstrata_types_Result_5281cd8e;
let mut r_905: Arc<Vec<Arc<String>>>;
let mut x_906: Arc<Vec<Arc<String>>>;
v_896 = __f0;
t_897 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_895.clone());
t_898 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_896, t_897);
{ let __nm_s = t_898;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
r_905 = t_878;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_900: Arc<String>;
let mut t_901: Arc<String>;
let mut t_902: Arc<String>;
let mut t_903: Arc<String>;
let mut x_904: Arc<Vec<Arc<String>>>;
v_900 = __f0;
t_901 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke2f57a02();
t_902 = __nm_cat(x_885.clone(), &*{t_901});
t_903 = __nm_cat(t_902, &*{v_900});
x_904 = { let mut __t = t_878; let __v = t_903; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_905 = x_904;
}
_ => {
__nm_trap();
}
}
}
x_906 = r_905;
r_907 = x_906;
}
_ => {
__nm_trap();
}
}
}
x_908 = r_907;
t_909 = x_908;
t_911 = 0u64;
t_912 = (t_879.f_4.len() as u64);
'l_L_913: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
let mut t_910: Tstrata_types_OrderKey;
let mut t_914: Tstrata_types_Scope;
let mut x_915: Tstrata_types_Expr;
let mut t_916: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv;
let mut t_917: Tstrata_types_Result_5281cd8e;
let mut r_924: Arc<Vec<Arc<String>>>;
let mut x_925: Arc<Vec<Arc<String>>>;
let mut x_926: Arc<Vec<Arc<String>>>;
if ((((t_911) >= (t_912)) as u8)) != 0 {
break 'l_L_913;
} else {
}
t_910 = t_879.f_4[__nm_ix(t_911)].clone();
t_914 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k46c8c0d0();
x_915 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_914, t_910.f_0)) };
t_916 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_895.clone());
t_917 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(x_915, t_916);
{ let __nm_s = t_917;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
r_924 = t_909;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_919: Arc<String>;
let mut t_920: Arc<String>;
let mut t_921: Arc<String>;
let mut t_922: Arc<String>;
let mut x_923: Arc<Vec<Arc<String>>>;
v_919 = __f0;
t_920 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1a5ac92e();
t_921 = __nm_cat(x_885.clone(), &*{t_920});
t_922 = __nm_cat(t_921, &*{v_919});
x_923 = { let mut __t = t_909; let __v = t_922; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_924 = x_923;
}
_ => {
__nm_trap();
}
}
}
x_925 = r_924;
x_926 = x_925;
t_909 = x_926;
t_911 = (t_911).wrapping_add(1u64);
}
x_927 = t_909;
r_928 = x_927;
return r_928;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o2(mut a0: Tstrata_types_TenantSchema, mut t_51: Tstrata_types_QueryDef, mut v_74: Tstrata_types_TreeDef, mut x_73: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_75: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_76: Tstd_Option_c840c1c2;
let mut r_91: Tstd_Option_5cf8fb16;
let mut x_92: Tstd_Option_5cf8fb16;
let mut r_95: u8;
let mut t_96: u8;
let mut r_108: Arc<Vec<Arc<String>>>;
let mut x_109: Arc<Vec<Arc<String>>>;
let mut t_110: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_111: u8;
let mut t_112: u8;
let mut r_122: Arc<Vec<Arc<String>>>;
let mut x_123: Arc<Vec<Arc<String>>>;
let mut t_124: u8;
let mut t_125: u32;
let mut t_126: u8;
let mut t_127: u8;
let mut r_138: Arc<Vec<Arc<String>>>;
let mut x_139: Arc<Vec<Arc<String>>>;
let mut t_140: Big;
let mut t_141: Big;
let mut t_142: u8;
let mut t_143: u8;
let mut r_145: u8;
let mut t_146: u8;
let mut r_148: u8;
let mut t_149: u8;
let mut r_156: Arc<Vec<Arc<String>>>;
let mut x_157: Arc<Vec<Arc<String>>>;
let mut x_158: Arc<Vec<Arc<String>>>;
let mut r_159: Arc<Vec<Arc<String>>>;
t_75 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_76 = k_std_map_get_72d7be2b_u(t_75, a0.f_1, t_51.f_1.clone());
{ let __nm_s = t_76;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_91 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k90d4b0bb();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_77: Tstrata_types_ObjectTypeDef;
let mut t_78: Tstrata_types_Result_b389dc1d;
let mut r_90: Tstd_Option_5cf8fb16;
v_77 = __f0;
t_78 = k_strata_kernel_model_FieldId_new_e8fb91f0(v_74.f_0.clone());
{ let __nm_s = t_78;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
let mut v_79: Tstrata_types_FieldId;
let mut t_80: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_81: Tstd_Option_0e9265c3;
let mut r_88: Tstd_Option_5cf8fb16;
v_79 = __f0;
t_80 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_81 = k_std_map_get_57f6cd71_u(t_80, v_77.f_2, v_79);
{ let __nm_s = t_81;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_88 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k90d4b0bb();
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_82: Tstrata_types_FieldDef;
let mut t_83: Tstd_Option_7c596d00;
let mut r_87: Tstd_Option_5cf8fb16;
v_82 = __f0;
t_83 = k_strata_kernel_types_FieldType_ref_target_01044950(v_82.f_2);
{ let __nm_s = t_83;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_87 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k90d4b0bb();
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_84: Tstd_Tuple3_80823475;
let mut t_85: u8;
let mut t_86: Tstd_Tuple2_63fbd647;
v_84 = __f0;
t_85 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_84.f_0, t_51.f_1.clone());
t_86 = Tstd_Tuple2_63fbd647 { f_0: t_85, f_1: v_84.f_2 };
r_87 = Tstd_Option_5cf8fb16 { v: Arc::new(__nm_Tstd_Option_5cf8fb16::C1(t_86)) };
}
_ => {
__nm_trap();
}
}
}
r_88 = r_87;
}
_ => {
__nm_trap();
}
}
}
r_90 = r_88;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
r_90 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k90d4b0bb();
}
_ => {
__nm_trap();
}
}
}
r_91 = r_90;
}
_ => {
__nm_trap();
}
}
}
x_92 = r_91;
{ let __nm_s = x_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_5cf8fb16::C0 => {
r_95 = 0u8;
}
__nm_Tstd_Option_5cf8fb16::C1(__f0) => {
let mut v_93: Tstd_Tuple2_63fbd647;
let mut t_94: u8;
v_93 = __f0;
t_94 = ((v_93.f_1) ^ (1u8));
r_95 = ((v_93.f_0) & (t_94));
}
_ => {
__nm_trap();
}
}
}
t_96 = ((r_95) ^ (1u8));
if (t_96) != 0 {
let mut t_97: Arc<String>;
let mut t_98: Arc<String>;
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut x_107: Arc<Vec<Arc<String>>>;
t_97 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k3b6371ea();
t_98 = t_51.f_0.f_0.clone();
t_99 = __nm_cat(t_97, &*{t_98});
t_100 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k16c33bd9();
t_101 = __nm_cat(t_99, &*{t_100});
t_102 = __nm_cat(t_101, &*{v_74.f_0});
t_103 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kfbbabd5f();
t_104 = __nm_cat(t_102, &*{t_103});
t_105 = t_51.f_1.f_0;
t_106 = __nm_cat(t_104, &*{t_105});
x_107 = { let mut __t = x_73; let __v = t_106; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_108 = x_107;
} else {
r_108 = x_73;
}
x_109 = r_108;
t_110 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_111 = k_std_set_has_d3ea80de_u(t_110, t_51.f_3, v_74.f_1.clone());
t_112 = ((t_111) ^ (1u8));
if (t_112) != 0 {
let mut t_113: Arc<String>;
let mut t_114: Arc<String>;
let mut t_115: Arc<String>;
let mut t_116: Arc<String>;
let mut t_117: Arc<String>;
let mut t_118: Arc<String>;
let mut t_119: Arc<String>;
let mut t_120: Arc<String>;
let mut x_121: Arc<Vec<Arc<String>>>;
t_113 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k3b6371ea();
t_114 = t_51.f_0.f_0.clone();
t_115 = __nm_cat(t_113, &*{t_114});
t_116 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k16c33bd9();
t_117 = __nm_cat(t_115, &*{t_116});
t_118 = __nm_cat(t_117, &*{v_74.f_1});
t_119 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k8497bf74();
t_120 = __nm_cat(t_118, &*{t_119});
x_121 = { let mut __t = x_109; let __v = t_120; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_122 = x_121;
} else {
r_122 = x_109;
}
x_123 = r_122;
t_124 = (((v_74.f_2.clone()) == (0u32)) as u8);
t_125 = k_strata_kernel_limits_MAX_TREE_DEPTH_dd22196b(0u8);
t_126 = (((v_74.f_2) > (t_125)) as u8);
t_127 = ((t_124) | (t_126));
if (t_127) != 0 {
let mut t_128: Arc<String>;
let mut t_129: Arc<String>;
let mut t_130: Arc<String>;
let mut t_131: Arc<String>;
let mut t_132: Arc<String>;
let mut t_133: u32;
let mut t_134: Big;
let mut t_135: Arc<String>;
let mut t_136: Arc<String>;
let mut x_137: Arc<Vec<Arc<String>>>;
t_128 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k3b6371ea();
t_129 = t_51.f_0.f_0.clone();
t_130 = __nm_cat(t_128, &*{t_129});
t_131 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ffef826();
t_132 = __nm_cat(t_130, &*{t_131});
t_133 = k_strata_kernel_limits_MAX_TREE_DEPTH_dd22196b(0u8);
t_134 = __nm_bofu(((t_133) as u128));
t_135 = __nm_bdec(t_134);
t_136 = __nm_cat(t_132, &*{t_135});
x_137 = { let mut __t = x_123; let __v = t_136; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_138 = x_137;
} else {
r_138 = x_123;
}
x_139 = r_138;
t_140 = __nm_bofu(((({t_51.f_4}.len() as u64)) as u128));
t_141 = Big::S(0i64);
t_142 = __nm_beq(t_140, t_141);
t_143 = ((t_142) ^ (1u8));
{ let __nm_s = t_51.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
r_145 = 0u8;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
r_145 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_146 = ((t_143) | (r_145));
{ let __nm_s = t_51.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b7a94a80::C0 => {
r_148 = 0u8;
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
r_148 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_149 = ((t_146) | (r_148));
if (t_149) != 0 {
let mut t_150: Arc<String>;
let mut t_151: Arc<String>;
let mut t_152: Arc<String>;
let mut t_153: Arc<String>;
let mut t_154: Arc<String>;
let mut x_155: Arc<Vec<Arc<String>>>;
t_150 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k3b6371ea();
t_151 = t_51.f_0.f_0;
t_152 = __nm_cat(t_150, &*{t_151});
t_153 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k23974165();
t_154 = __nm_cat(t_152, &*{t_153});
x_155 = { let mut __t = x_139; let __v = t_154; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_156 = x_155;
} else {
r_156 = x_139;
}
x_157 = r_156;
x_158 = x_157;
r_159 = x_158;
return r_159;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o20(mut v_977: Tstrata_types_QueryDef, mut t_962: Tstd_Tuple2_12d38a66, mut t_961: Arc<Vec<Arc<String>>>, mut x_968: Arc<String>, mut a0: Tstrata_types_TenantSchema, mut t_935: Tstrata_types_ViewDef) -> Arc<Vec<Arc<String>>> {
let mut x_978: Tstd_Set_284063f7;
let mut x_979: Tstrata_types_ObjectTypeId;
let mut t_980: Tstd_Map_be31dcb4;
let mut t_981: Arc<Vec<Tstd_Tuple2_ee79482c>>;
let mut t_982: Arc<Vec<Arc<String>>>;
let mut t_984: u64;
let mut t_985: u64;
let mut x_1059: Arc<Vec<Arc<String>>>;
let mut t_1060: Tstd_Option_cc8dbedf;
let mut r_1080: Arc<Vec<Arc<String>>>;
let mut x_1081: Arc<Vec<Arc<String>>>;
let mut t_1082: Tstd_Option_6e9b9f74;
let mut r_1102: Arc<Vec<Arc<String>>>;
let mut x_1103: Arc<Vec<Arc<String>>>;
let mut t_1104: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_1105: Tstd_Option_c840c1c2;
let mut r_1157: Arc<Vec<Arc<String>>>;
let mut x_1158: Arc<Vec<Arc<String>>>;
let mut r_1159: Arc<Vec<Arc<String>>>;
x_978 = v_977.f_3;
x_979 = v_977.f_1;
t_980 = t_962.f_1.f_1.clone();
t_981 = k_std_map_entries_1d1ceaac(t_980);
t_982 = t_961;
t_984 = 0u64;
t_985 = (t_981.len() as u64);
'l_L_986: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
let mut t_983: Tstd_Tuple2_ee79482c;
let mut t_987: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_988: u8;
let mut t_989: u8;
let mut r_994: Arc<Vec<Arc<String>>>;
let mut x_995: Arc<Vec<Arc<String>>>;
let mut r_1010: Arc<Vec<Arc<String>>>;
let mut x_1011: Arc<Vec<Arc<String>>>;
let mut r_1056: Arc<Vec<Arc<String>>>;
let mut x_1057: Arc<Vec<Arc<String>>>;
let mut x_1058: Arc<Vec<Arc<String>>>;
if ((((t_984) >= (t_985)) as u8)) != 0 {
break 'l_L_986;
} else {
}
t_983 = t_981[__nm_ix(t_984)].clone();
t_987 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_988 = k_std_set_has_d3ea80de_u(t_987, x_978.clone(), t_983.f_0.clone());
t_989 = ((t_988) ^ (1u8));
if (t_989) != 0 {
let mut t_990: Arc<String>;
let mut t_991: Arc<String>;
let mut t_992: Arc<String>;
let mut x_993: Arc<Vec<Arc<String>>>;
t_990 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0a3e7bc2();
t_991 = __nm_cat(x_968.clone(), &*{t_990});
t_992 = __nm_cat(t_991, &*{t_983.f_0});
x_993 = { let mut __t = t_982; let __v = t_992; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_994 = x_993;
} else {
r_994 = t_982;
}
x_995 = r_994;
{ let __nm_s = t_983.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_ArgSource::C4(__f0) => {
let mut v_1001: Tstrata_types_SettingId;
let mut t_1002: Tstd_Option_ac72a09a;
let mut r_1008: Arc<Vec<Arc<String>>>;
let mut x_1009: Arc<Vec<Arc<String>>>;
v_1001 = __f0.clone();
t_1002 = k_strata_kernel_settings_view_argument_pro_ad5724a0_u(a0.clone(), v_1001);
{ let __nm_s = t_1002;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_1008 = x_995;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_1003: Arc<String>;
let mut t_1004: Arc<String>;
let mut t_1005: Arc<String>;
let mut t_1006: Arc<String>;
let mut x_1007: Arc<Vec<Arc<String>>>;
v_1003 = __f0;
t_1004 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ad1de5e();
t_1005 = __nm_cat(x_968.clone(), &*{t_1004});
t_1006 = __nm_cat(t_1005, &*{v_1003});
x_1007 = { let mut __t = x_995; let __v = t_1006; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_1008 = x_1007;
}
_ => {
__nm_trap();
}
}
}
x_1009 = r_1008;
r_1010 = x_1009;
}
_ => {
r_1010 = x_995;
}
}
}
x_1011 = r_1010;
{ let __nm_s = t_983.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
let mut v_1015: Arc<String>;
v_1015 = __f0;
r_1056 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o21(t_935.clone(), v_1015, x_968.clone(), x_1011);
}
_ => {
r_1056 = x_1011;
}
}
}
x_1057 = r_1056;
x_1058 = x_1057;
t_982 = x_1058;
t_984 = (t_984).wrapping_add(1u64);
}
x_1059 = t_982;
t_1060 = t_962.f_1.f_6.clone();
{ let __nm_s = t_1060;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cc8dbedf::C0 => {
r_1080 = x_1059;
}
__nm_Tstd_Option_cc8dbedf::C1(__f0) => {
let mut v_1061: Tstd_Map_cca7c101;
v_1061 = __f0;
r_1080 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o22(v_1061, x_1059, x_968.clone(), a0.clone(), x_979.clone());
}
_ => {
__nm_trap();
}
}
}
x_1081 = r_1080;
t_1082 = t_962.f_1.f_7.clone();
{ let __nm_s = t_1082;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6e9b9f74::C0 => {
r_1102 = x_1081;
}
__nm_Tstd_Option_6e9b9f74::C1(__f0) => {
let mut v_1083: Tstd_Map_55f0dfeb;
v_1083 = __f0;
r_1102 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o23(v_1083, x_1081, x_968.clone(), a0.clone(), x_979.clone());
}
_ => {
__nm_trap();
}
}
}
x_1103 = r_1102;
t_1104 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1105 = k_std_map_get_72d7be2b_u(t_1104, a0.f_1, x_979);
{ let __nm_s = t_1105;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_1157 = x_1103;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_1106: Tstrata_types_ObjectTypeDef;
v_1106 = __f0;
r_1157 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o24(t_962, x_1103, v_1106, x_968);
}
_ => {
__nm_trap();
}
}
}
x_1158 = r_1157;
r_1159 = x_1158;
return r_1159;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o21(mut t_935: Tstrata_types_ViewDef, mut v_1015: Arc<String>, mut x_968: Arc<String>, mut x_1011: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_1017: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1018: Tstd_Option_52fe7aae;
let mut r_1053: Arc<Vec<Arc<String>>>;
let mut x_1054: Arc<Vec<Arc<String>>>;
let mut r_1056: Arc<Vec<Arc<String>>>;
t_1017 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1018 = k_std_map_get_ab55f9eb_u(t_1017, t_935.f_3, v_1015.clone());
{ let __nm_s = t_1018;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_52fe7aae::C0 => {
let mut t_1019: Arc<String>;
let mut t_1020: Arc<String>;
let mut t_1021: Arc<String>;
let mut x_1022: Arc<Vec<Arc<String>>>;
t_1019 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kce8a39dd();
t_1020 = __nm_cat(x_968, &*{t_1019});
t_1021 = __nm_cat(t_1020, &*{v_1015});
x_1022 = { let mut __t = x_1011; let __v = t_1021; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_1053 = x_1022;
}
__nm_Tstd_Option_52fe7aae::C1(__f0) => {
let mut v_1023: Tstrata_types_ViewSection;
let mut t_1024: u8;
let mut r_1050: Arc<Vec<Arc<String>>>;
let mut x_1051: Arc<Vec<Arc<String>>>;
let mut x_1052: Arc<Vec<Arc<String>>>;
v_1023 = __f0;
t_1024 = ((v_1023.f_4) ^ (1u8));
if (t_1024) != 0 {
let mut t_1025: Arc<String>;
let mut t_1026: Arc<String>;
let mut t_1027: Arc<String>;
let mut t_1028: Arc<String>;
let mut t_1029: Arc<String>;
let mut x_1030: Arc<Vec<Arc<String>>>;
t_1025 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ce356bf();
t_1026 = __nm_cat(x_968, &*{t_1025});
t_1027 = __nm_cat(t_1026, &*{v_1015});
t_1028 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k42856c0b();
t_1029 = __nm_cat(t_1027, &*{t_1028});
x_1030 = { let mut __t = x_1011; let __v = t_1029; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_1050 = x_1030;
} else {
let mut t_1039: Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>;
let mut t_1040: Arc<Vec<Tstrata_types_ArgSource>>;
let mut t_1041: u8;
let mut r_1048: Arc<Vec<Arc<String>>>;
let mut x_1049: Arc<Vec<Arc<String>>>;
t_1039 = { (Arc::new(move |_a0: Tstrata_types_ArgSource| -> u8 { k_strata_kernel_schema_TenantSchema_proble_9329b14f_l_1031(_a0) }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>) };
t_1040 = k_std_map_values_9d67bb69(v_1023.f_1);
t_1041 = k_std_array_any_354c1bc1_u(t_1039, t_1040);
if (t_1041) != 0 {
let mut t_1042: Arc<String>;
let mut t_1043: Arc<String>;
let mut t_1044: Arc<String>;
let mut t_1045: Arc<String>;
let mut t_1046: Arc<String>;
let mut x_1047: Arc<Vec<Arc<String>>>;
t_1042 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ce356bf();
t_1043 = __nm_cat(x_968, &*{t_1042});
t_1044 = __nm_cat(t_1043, &*{v_1015});
t_1045 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k074175df();
t_1046 = __nm_cat(t_1044, &*{t_1045});
x_1047 = { let mut __t = x_1011; let __v = t_1046; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_1048 = x_1047;
} else {
r_1048 = x_1011;
}
x_1049 = r_1048;
r_1050 = x_1049;
}
x_1051 = r_1050;
x_1052 = x_1051;
r_1053 = x_1052;
}
_ => {
__nm_trap();
}
}
}
x_1054 = r_1053;
r_1056 = x_1054;
return r_1056;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o22(mut v_1061: Tstd_Map_cca7c101, mut x_1059: Arc<Vec<Arc<String>>>, mut x_968: Arc<String>, mut a0: Tstrata_types_TenantSchema, mut x_979: Tstrata_types_ObjectTypeId) -> Arc<Vec<Arc<String>>> {
let mut t_1062: Arc<Vec<Tstd_Tuple2_5e3756a3>>;
let mut t_1063: Arc<Vec<Arc<String>>>;
let mut t_1065: u64;
let mut t_1066: u64;
let mut x_1079: Arc<Vec<Arc<String>>>;
let mut r_1080: Arc<Vec<Arc<String>>>;
t_1062 = k_std_map_entries_9d6fd27b(v_1061);
t_1063 = x_1059;
t_1065 = 0u64;
t_1066 = (t_1062.len() as u64);
'l_L_1067: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
let mut t_1064: Tstd_Tuple2_5e3756a3;
let mut t_1068: Arc<String>;
let mut t_1069: Arc<String>;
let mut x_1070: Arc<String>;
let mut t_1071: Tstrata_types_QueryId;
let mut t_1072: Tstrata_types_AggregateId;
let mut t_1073: Arc<String>;
let mut t_1074: Tstd_Option_4754939d;
let mut t_1075: Tstd_Tuple4_4e479f68;
let mut x_1076: Arc<Vec<Arc<String>>>;
let mut x_1077: Arc<Vec<Arc<String>>>;
let mut x_1078: Arc<Vec<Arc<String>>>;
if ((((t_1065) >= (t_1066)) as u8)) != 0 {
break 'l_L_1067;
} else {
}
t_1064 = t_1062[__nm_ix(t_1065)].clone();
t_1068 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2a5adedb();
t_1069 = __nm_cat(x_968.clone(), &*{t_1068});
x_1070 = __nm_cat(t_1069, &*{t_1064.f_0});
t_1071 = t_1064.f_1.f_0.clone();
t_1072 = t_1064.f_1.f_1.clone();
t_1073 = t_1064.f_1.f_2.clone();
t_1074 = t_1064.f_1.f_3;
t_1075 = Tstd_Tuple4_4e479f68 { f_0: t_1071, f_1: t_1072, f_2: t_1073, f_3: t_1074 };
x_1076 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u(a0.clone(), x_1070, x_979.clone(), t_1075, 1u8, t_1063);
x_1077 = x_1076;
x_1078 = x_1077;
t_1063 = x_1078;
t_1065 = (t_1065).wrapping_add(1u64);
}
x_1079 = t_1063;
r_1080 = x_1079;
return r_1080;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o23(mut v_1083: Tstd_Map_55f0dfeb, mut x_1081: Arc<Vec<Arc<String>>>, mut x_968: Arc<String>, mut a0: Tstrata_types_TenantSchema, mut x_979: Tstrata_types_ObjectTypeId) -> Arc<Vec<Arc<String>>> {
let mut t_1084: Arc<Vec<Tstd_Tuple2_00fe6f7c>>;
let mut t_1085: Arc<Vec<Arc<String>>>;
let mut t_1087: u64;
let mut t_1088: u64;
let mut x_1101: Arc<Vec<Arc<String>>>;
let mut r_1102: Arc<Vec<Arc<String>>>;
t_1084 = k_std_map_entries_45c2102e(v_1083);
t_1085 = x_1081;
t_1087 = 0u64;
t_1088 = (t_1084.len() as u64);
'l_L_1089: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
let mut t_1086: Tstd_Tuple2_00fe6f7c;
let mut t_1090: Arc<String>;
let mut t_1091: Arc<String>;
let mut x_1092: Arc<String>;
let mut t_1093: Tstrata_types_QueryId;
let mut t_1094: Tstrata_types_AggregateId;
let mut t_1095: Arc<String>;
let mut t_1096: Tstd_Option_4754939d;
let mut t_1097: Tstd_Tuple4_4e479f68;
let mut x_1098: Arc<Vec<Arc<String>>>;
let mut x_1099: Arc<Vec<Arc<String>>>;
let mut x_1100: Arc<Vec<Arc<String>>>;
if ((((t_1087) >= (t_1088)) as u8)) != 0 {
break 'l_L_1089;
} else {
}
t_1086 = t_1084[__nm_ix(t_1087)].clone();
t_1090 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kd17c4ff4();
t_1091 = __nm_cat(x_968.clone(), &*{t_1090});
x_1092 = __nm_cat(t_1091, &*{t_1086.f_0});
t_1093 = t_1086.f_1.f_0.clone();
t_1094 = t_1086.f_1.f_1.clone();
t_1095 = t_1086.f_1.f_2.clone();
t_1096 = t_1086.f_1.f_3;
t_1097 = Tstd_Tuple4_4e479f68 { f_0: t_1093, f_1: t_1094, f_2: t_1095, f_3: t_1096 };
x_1098 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u(a0.clone(), x_1092, x_979.clone(), t_1097, 0u8, t_1085);
x_1099 = x_1098;
x_1100 = x_1099;
t_1085 = x_1100;
t_1087 = (t_1087).wrapping_add(1u64);
}
x_1101 = t_1085;
r_1102 = x_1101;
return r_1102;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o24(mut t_962: Tstd_Tuple2_12d38a66, mut x_1103: Arc<Vec<Arc<String>>>, mut v_1106: Tstrata_types_ObjectTypeDef, mut x_968: Arc<String>) -> Arc<Vec<Arc<String>>> {
let mut t_1107: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_1108: Arc<Vec<Arc<String>>>;
let mut t_1110: u64;
let mut t_1111: u64;
let mut x_1129: Arc<Vec<Arc<String>>>;
let mut t_1130: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_1131: Arc<Vec<Arc<String>>>;
let mut t_1133: u64;
let mut t_1134: u64;
let mut x_1156: Arc<Vec<Arc<String>>>;
let mut r_1157: Arc<Vec<Arc<String>>>;
t_1107 = t_962.f_1.f_2.clone();
t_1108 = x_1103;
t_1110 = 0u64;
t_1111 = (t_1107.len() as u64);
'l_L_1112: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
let mut t_1109: Tstrata_types_FieldId;
let mut t_1113: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_1114: Tstd_Option_0e9265c3;
let mut r_1119: u8;
let mut t_1120: u8;
let mut r_1127: Arc<Vec<Arc<String>>>;
let mut x_1128: Arc<Vec<Arc<String>>>;
if ((((t_1110) >= (t_1111)) as u8)) != 0 {
break 'l_L_1112;
} else {
}
t_1109 = t_1107[__nm_ix(t_1110)].clone();
t_1113 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_1114 = k_std_map_get_57f6cd71_u(t_1113, v_1106.f_2.clone(), t_1109.clone());
{ let __nm_s = t_1114;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_1119 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_1115: Tstrata_types_FieldDef;
let mut t_1116: Tstd_Option_7c596d00;
let mut r_1118: u8;
v_1115 = __f0;
t_1116 = k_strata_kernel_types_FieldType_ref_target_01044950(v_1115.f_2);
{ let __nm_s = t_1116;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_1118 = 0u8;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
r_1118 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_1119 = r_1118;
}
_ => {
__nm_trap();
}
}
}
t_1120 = ((r_1119) ^ (1u8));
if (t_1120) != 0 {
let mut t_1121: Arc<String>;
let mut t_1122: Arc<String>;
let mut t_1123: Arc<String>;
let mut t_1124: Arc<String>;
let mut t_1125: Arc<String>;
let mut x_1126: Arc<Vec<Arc<String>>>;
t_1121 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ad1de5e();
t_1122 = __nm_cat(x_968.clone(), &*{t_1121});
t_1123 = __nm_cat(t_1122, &*{t_1109.f_0});
t_1124 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka814e58d();
t_1125 = __nm_cat(t_1123, &*{t_1124});
x_1126 = { let mut __t = t_1108; let __v = t_1125; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_1127 = x_1126;
} else {
r_1127 = t_1108;
}
x_1128 = r_1127;
t_1108 = x_1128;
t_1110 = (t_1110).wrapping_add(1u64);
}
x_1129 = t_1108;
t_1130 = t_962.f_1.f_3;
t_1131 = x_1129;
t_1133 = 0u64;
t_1134 = (t_1130.len() as u64);
'l_L_1135: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
let mut t_1132: Tstrata_types_FieldId;
let mut t_1136: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_1137: Tstd_Option_0e9265c3;
let mut r_1146: u8;
let mut t_1147: u8;
let mut r_1154: Arc<Vec<Arc<String>>>;
let mut x_1155: Arc<Vec<Arc<String>>>;
if ((((t_1133) >= (t_1134)) as u8)) != 0 {
break 'l_L_1135;
} else {
}
t_1132 = t_1130[__nm_ix(t_1133)].clone();
t_1136 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_1137 = k_std_map_get_57f6cd71_u(t_1136, v_1106.f_2.clone(), t_1132.clone());
{ let __nm_s = t_1137;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_1146 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_1138: Tstrata_types_FieldDef;
let mut r_1145: u8;
v_1138 = __f0;
{ let __nm_s = v_1138.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_1145 = 1u8;
}
_ => {
r_1145 = 0u8;
}
}
}
r_1146 = r_1145;
}
_ => {
__nm_trap();
}
}
}
t_1147 = ((r_1146) ^ (1u8));
if (t_1147) != 0 {
let mut t_1148: Arc<String>;
let mut t_1149: Arc<String>;
let mut t_1150: Arc<String>;
let mut t_1151: Arc<String>;
let mut t_1152: Arc<String>;
let mut x_1153: Arc<Vec<Arc<String>>>;
t_1148 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ad1de5e();
t_1149 = __nm_cat(x_968.clone(), &*{t_1148});
t_1150 = __nm_cat(t_1149, &*{t_1132.f_0});
t_1151 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k402c6faf();
t_1152 = __nm_cat(t_1150, &*{t_1151});
x_1153 = { let mut __t = t_1131; let __v = t_1152; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_1154 = x_1153;
} else {
r_1154 = t_1131;
}
x_1155 = r_1154;
t_1131 = x_1155;
t_1133 = (t_1133).wrapping_add(1u64);
}
x_1156 = t_1131;
r_1157 = x_1156;
return r_1157;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o25(mut a0: Tstrata_types_TenantSchema, mut x_18: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_22: Arc<String>;
let mut t_23: Big;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Big;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut x_31: Arc<Vec<Arc<String>>>;
let mut r_32: Arc<Vec<Arc<String>>>;
t_22 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k781c759c();
t_23 = k_std_map_size_fe54ebdb(a0.f_6);
t_24 = __nm_bdec(t_23);
t_25 = __nm_cat(t_22, &*{t_24});
t_26 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kaf75dd31();
t_27 = __nm_cat(t_25, &*{t_26});
t_28 = k_strata_kernel_limits_MAX_POLICIES_c54c2726(0u8);
t_29 = __nm_bdec(t_28);
t_30 = __nm_cat(t_27, &*{t_29});
x_31 = { let mut __t = x_18; let __v = t_30; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_32 = x_31;
return r_32;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o26(mut a0: Tstrata_types_TenantSchema, mut x_33: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_37: Arc<String>;
let mut t_38: Big;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Big;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut x_46: Arc<Vec<Arc<String>>>;
let mut r_47: Arc<Vec<Arc<String>>>;
t_37 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k781c759c();
t_38 = k_std_map_size_dbaeead2(a0.f_8);
t_39 = __nm_bdec(t_38);
t_40 = __nm_cat(t_37, &*{t_39});
t_41 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k3b0a8df0();
t_42 = __nm_cat(t_40, &*{t_41});
t_43 = k_strata_kernel_limits_MAX_QUERIES_7fcfd84e(0u8);
t_44 = __nm_bdec(t_43);
t_45 = __nm_cat(t_42, &*{t_44});
x_46 = { let mut __t = x_33; let __v = t_45; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_47 = x_46;
return r_47;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o27(mut t_165: Tstrata_types_ObjectTypeDef, mut t_285: Tstrata_types_ConstraintDef, mut v_307: Arc<String>, mut t_284: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_308: Arc<String>;
let mut t_309: Arc<String>;
let mut t_310: Arc<String>;
let mut t_311: Arc<String>;
let mut t_312: Arc<String>;
let mut t_313: Arc<String>;
let mut t_314: Arc<String>;
let mut t_315: Arc<String>;
let mut x_316: Arc<Vec<Arc<String>>>;
let mut r_317: Arc<Vec<Arc<String>>>;
t_308 = t_165.f_0.f_0;
t_309 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f();
t_310 = __nm_cat(t_308, &*{t_309});
t_311 = t_285.f_0.f_0;
t_312 = __nm_cat(t_310, &*{t_311});
t_313 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ad1de5e();
t_314 = __nm_cat(t_312, &*{t_313});
t_315 = __nm_cat(t_314, &*{v_307});
x_316 = { let mut __t = t_284; let __v = t_315; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_317 = x_316;
return r_317;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o28(mut t_165: Tstrata_types_ObjectTypeDef, mut x_320: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_330: Arc<String>;
let mut t_331: Arc<String>;
let mut t_332: Arc<String>;
let mut x_333: Arc<Vec<Arc<String>>>;
let mut r_334: Arc<Vec<Arc<String>>>;
t_330 = t_165.f_0.f_0;
t_331 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k80f7007d();
t_332 = __nm_cat(t_330, &*{t_331});
x_333 = { let mut __t = x_320; let __v = t_332; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_334 = x_333;
return r_334;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o29(mut x_423: Arc<String>, mut t_426: Tstrata_types_RoleId, mut t_425: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_433: Arc<String>;
let mut t_434: Arc<String>;
let mut t_435: Arc<String>;
let mut x_436: Arc<Vec<Arc<String>>>;
let mut r_437: Arc<Vec<Arc<String>>>;
t_433 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k583db8ef();
t_434 = __nm_cat(x_423, &*{t_433});
t_435 = __nm_cat(t_434, &*{t_426.f_0});
x_436 = { let mut __t = t_425; let __v = t_435; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_437 = x_436;
return r_437;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o3(mut t_165: Tstrata_types_ObjectTypeDef, mut t_164: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_172: Arc<String>;
let mut t_173: Arc<String>;
let mut t_174: Arc<String>;
let mut t_175: Arc<String>;
let mut t_176: Arc<String>;
let mut t_177: Big;
let mut t_178: Arc<String>;
let mut t_179: Arc<String>;
let mut t_180: Arc<String>;
let mut t_181: Arc<String>;
let mut t_182: Big;
let mut t_183: Arc<String>;
let mut t_184: Arc<String>;
let mut x_185: Arc<Vec<Arc<String>>>;
let mut r_186: Arc<Vec<Arc<String>>>;
t_172 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k781c759c();
t_173 = t_165.f_0.f_0;
t_174 = __nm_cat(t_172, &*{t_173});
t_175 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1ee72d7a();
t_176 = __nm_cat(t_174, &*{t_175});
t_177 = k_std_map_size_d50f4068(t_165.f_2);
t_178 = __nm_bdec(t_177);
t_179 = __nm_cat(t_176, &*{t_178});
t_180 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf16268d8();
t_181 = __nm_cat(t_179, &*{t_180});
t_182 = k_strata_kernel_limits_MAX_FIELDS_PER_OBJE_ff14ced2(0u8);
t_183 = __nm_bdec(t_182);
t_184 = __nm_cat(t_181, &*{t_183});
x_185 = { let mut __t = t_164; let __v = t_184; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_186 = x_185;
return r_186;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o30(mut x_423: Arc<String>, mut x_438: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_441: Arc<String>;
let mut t_442: Arc<String>;
let mut x_443: Arc<Vec<Arc<String>>>;
let mut r_444: Arc<Vec<Arc<String>>>;
t_441 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k908fb66a();
t_442 = __nm_cat(x_423, &*{t_441});
x_443 = { let mut __t = x_438; let __v = t_442; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_444 = x_443;
return r_444;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o31(mut x_457: Arc<String>, mut t_450: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_461: Arc<String>;
let mut t_462: Arc<String>;
let mut x_463: Arc<Vec<Arc<String>>>;
let mut r_464: Arc<Vec<Arc<String>>>;
t_461 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1dee2205();
t_462 = __nm_cat(x_457, &*{t_461});
x_463 = { let mut __t = t_450; let __v = t_462; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_464 = x_463;
return r_464;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o32(mut x_457: Arc<String>, mut t_468: Tstrata_types_RoleId, mut t_467: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_475: Arc<String>;
let mut t_476: Arc<String>;
let mut t_477: Arc<String>;
let mut x_478: Arc<Vec<Arc<String>>>;
let mut r_479: Arc<Vec<Arc<String>>>;
t_475 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k583db8ef();
t_476 = __nm_cat(x_457, &*{t_475});
t_477 = __nm_cat(t_476, &*{t_468.f_0});
x_478 = { let mut __t = t_467; let __v = t_477; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_479 = x_478;
return r_479;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o33(mut x_493: Arc<String>, mut t_487: Tstrata_types_PolicyDef, mut t_486: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_497: Arc<String>;
let mut t_498: Arc<String>;
let mut t_499: Arc<String>;
let mut t_500: Arc<String>;
let mut x_501: Arc<Vec<Arc<String>>>;
let mut r_502: Arc<Vec<Arc<String>>>;
t_497 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k583db8ef();
t_498 = __nm_cat(x_493, &*{t_497});
t_499 = t_487.f_1.f_0;
t_500 = __nm_cat(t_498, &*{t_499});
x_501 = { let mut __t = t_486; let __v = t_500; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_502 = x_501;
return r_502;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o34(mut x_493: Arc<String>, mut x_503: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_506: Arc<String>;
let mut t_507: Arc<String>;
let mut x_508: Arc<Vec<Arc<String>>>;
let mut r_509: Arc<Vec<Arc<String>>>;
t_506 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka4821fda();
t_507 = __nm_cat(x_493, &*{t_506});
x_508 = { let mut __t = x_503; let __v = t_507; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_509 = x_508;
return r_509;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o35(mut a0: Tstrata_types_TenantSchema, mut v_511: Tstrata_types_ObjectTypeId) -> Tstd_Option_2433a560 {
let mut t_512: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_513: Tstd_Option_c840c1c2;
let mut r_515: Tstd_Option_2433a560;
let mut r_518: Tstd_Option_2433a560;
t_512 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_513 = k_std_map_get_72d7be2b_u(t_512, a0.f_1, v_511);
{ let __nm_s = t_513;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_515 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0c13e0f1();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_514: Tstrata_types_ObjectTypeDef;
v_514 = __f0;
r_515 = Tstd_Option_2433a560 { v: Arc::new(__nm_Tstd_Option_2433a560::C1(v_514.f_2)) };
}
_ => {
__nm_trap();
}
}
}
r_518 = r_515;
return r_518;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o36(mut x_493: Arc<String>, mut t_541: Tstrata_types_Action, mut t_540: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_548: Arc<String>;
let mut t_549: Arc<String>;
let mut t_550: Arc<String>;
let mut t_551: Arc<String>;
let mut t_552: Arc<String>;
let mut t_553: Arc<String>;
let mut x_554: Arc<Vec<Arc<String>>>;
let mut r_555: Arc<Vec<Arc<String>>>;
t_548 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k732e000b();
t_549 = __nm_cat(x_493, &*{t_548});
t_550 = k_strata_kernel_debug_types_Action_c1269c7d(t_541);
t_551 = __nm_cat(t_549, &*{t_550});
t_552 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9fdd3ad1();
t_553 = __nm_cat(t_551, &*{t_552});
x_554 = { let mut __t = t_540; let __v = t_553; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_555 = x_554;
return r_555;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o37(mut x_595: Arc<String>, mut t_589: Tstrata_types_WorkflowDef, mut t_588: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_598: Arc<String>;
let mut t_599: Arc<String>;
let mut t_600: Arc<String>;
let mut t_601: Arc<String>;
let mut x_602: Arc<Vec<Arc<String>>>;
let mut r_873: Arc<Vec<Arc<String>>>;
t_598 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k24523e67();
t_599 = __nm_cat(x_595, &*{t_598});
t_600 = t_589.f_1.f_0;
t_601 = __nm_cat(t_599, &*{t_600});
x_602 = { let mut __t = t_588; let __v = t_601; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_873 = x_602;
return r_873;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o38(mut x_885: Arc<String>, mut t_879: Tstrata_types_QueryDef, mut t_878: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_888: Arc<String>;
let mut t_889: Arc<String>;
let mut t_890: Arc<String>;
let mut t_891: Arc<String>;
let mut x_892: Arc<Vec<Arc<String>>>;
let mut r_928: Arc<Vec<Arc<String>>>;
t_888 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k24523e67();
t_889 = __nm_cat(x_885, &*{t_888});
t_890 = t_879.f_1.f_0;
t_891 = __nm_cat(t_889, &*{t_890});
x_892 = { let mut __t = t_878; let __v = t_891; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_928 = x_892;
return r_928;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o39(mut x_941: Arc<String>, mut t_934: Tstd_Tuple2_ef805bd5) -> Arc<Vec<Arc<String>>> {
let mut t_945: Arc<String>;
let mut t_946: Arc<String>;
let mut x_947: Arc<Vec<Arc<String>>>;
let mut r_948: Arc<Vec<Arc<String>>>;
t_945 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k99e8e045();
t_946 = __nm_cat(x_941, &*{t_945});
x_947 = { let mut __t = t_934.f_0; let __v = t_946; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_948 = x_947;
return r_948;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o4(mut a0: Tstrata_types_TenantSchema, mut v_202: Tstd_Tuple3_80823475, mut x_200: Arc<String>, mut t_191: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_203: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_204: u8;
let mut t_205: u8;
let mut r_211: Arc<Vec<Arc<String>>>;
let mut x_212: Arc<Vec<Arc<String>>>;
let mut x_213: Arc<Vec<Arc<String>>>;
let mut r_214: Arc<Vec<Arc<String>>>;
t_203 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_204 = k_std_map_has_603daa88_u(t_203, a0.f_1, v_202.f_0.clone());
t_205 = ((t_204) ^ (1u8));
if (t_205) != 0 {
let mut t_206: Arc<String>;
let mut t_207: Arc<String>;
let mut t_208: Arc<String>;
let mut t_209: Arc<String>;
let mut x_210: Arc<Vec<Arc<String>>>;
t_206 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9ac10855();
t_207 = __nm_cat(x_200, &*{t_206});
t_208 = v_202.f_0.f_0;
t_209 = __nm_cat(t_207, &*{t_208});
x_210 = { let mut __t = t_191; let __v = t_209; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_211 = x_210;
} else {
r_211 = t_191;
}
x_212 = r_211;
x_213 = x_212;
r_214 = x_213;
return r_214;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o40(mut x_941: Arc<String>, mut t_935: Tstrata_types_ViewDef, mut x_949: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_952: Arc<String>;
let mut t_953: Arc<String>;
let mut t_954: Arc<String>;
let mut t_955: Arc<String>;
let mut t_956: Arc<String>;
let mut x_957: Arc<Vec<Arc<String>>>;
let mut r_958: Arc<Vec<Arc<String>>>;
t_952 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4fd58ac9();
t_953 = __nm_cat(x_941, &*{t_952});
t_954 = __nm_cat(t_953, &*{t_935.f_1});
t_955 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke590abf3();
t_956 = __nm_cat(t_954, &*{t_955});
x_957 = { let mut __t = x_949; let __v = t_956; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_958 = x_957;
return r_958;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o41(mut x_968: Arc<String>, mut t_962: Tstd_Tuple2_12d38a66, mut t_961: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_972: Arc<String>;
let mut t_973: Arc<String>;
let mut t_974: Tstrata_types_QueryId;
let mut t_975: Arc<String>;
let mut x_976: Arc<Vec<Arc<String>>>;
let mut r_1159: Arc<Vec<Arc<String>>>;
t_972 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k5ba3e7fb();
t_973 = __nm_cat(x_968, &*{t_972});
t_974 = t_962.f_1.f_0;
t_975 = __nm_cat(t_973, &*{t_974.f_0});
x_976 = { let mut __t = t_961; let __v = t_975; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_1159 = x_976;
return r_1159;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o5(mut v_218: Tstrata_types_FieldType, mut x_200: Arc<String>, mut x_215: Arc<Vec<Arc<String>>>, mut t_192: Tstrata_types_FieldDef) -> Arc<Vec<Arc<String>>> {
let mut r_225: u8;
let mut r_229: Arc<Vec<Arc<String>>>;
let mut x_230: Arc<Vec<Arc<String>>>;
let mut r_234: Arc<Vec<Arc<String>>>;
let mut x_235: Arc<Vec<Arc<String>>>;
let mut r_239: Arc<Vec<Arc<String>>>;
{ let __nm_s = v_218;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C5(__f0) => {
r_225 = 1u8;
}
_ => {
r_225 = 0u8;
}
}
}
if (r_225) != 0 {
let mut t_226: Arc<String>;
let mut t_227: Arc<String>;
let mut x_228: Arc<Vec<Arc<String>>>;
t_226 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke542a0ea();
t_227 = __nm_cat(x_200.clone(), &*{t_226});
x_228 = { let mut __t = x_215; let __v = t_227; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_229 = x_228;
} else {
r_229 = x_215;
}
x_230 = r_229;
if (t_192.f_4) != 0 {
let mut t_231: Arc<String>;
let mut t_232: Arc<String>;
let mut x_233: Arc<Vec<Arc<String>>>;
t_231 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k5b0c9a86();
t_232 = __nm_cat(x_200, &*{t_231});
x_233 = { let mut __t = x_230; let __v = t_232; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_234 = x_233;
} else {
r_234 = x_230;
}
x_235 = r_234;
r_239 = x_235;
return r_239;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o6(mut x_2: Tstd_Set_a4e5261e, mut a0: Tstrata_types_TenantSchema, mut v_241: Tstrata_types_Expr, mut x_240: Arc<Vec<Arc<String>>>, mut x_200: Arc<String>) -> Arc<Vec<Arc<String>>> {
let mut t_242: Tstd_Map_32c06dab;
let mut t_243: Tstd_Set_284063f7;
let mut x_244: Tstrata_kernel_expr_TypeEnv;
let mut t_245: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv;
let mut t_246: Tstrata_types_Result_5281cd8e;
let mut r_253: Arc<Vec<Arc<String>>>;
let mut x_254: Arc<Vec<Arc<String>>>;
let mut r_255: Arc<Vec<Arc<String>>>;
t_242 = k_std_map_empty_709d5aea();
t_243 = k_std_set_empty_f00da84b();
x_244 = Tstrata_kernel_expr_TypeEnv { f_0: t_242, f_1: t_243, f_2: x_2, f_3: a0.f_1 };
t_245 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_244);
t_246 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_241, t_245);
{ let __nm_s = t_246;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
r_253 = x_240;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_248: Arc<String>;
let mut t_249: Arc<String>;
let mut t_250: Arc<String>;
let mut t_251: Arc<String>;
let mut x_252: Arc<Vec<Arc<String>>>;
v_248 = __f0;
t_249 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke3532268();
t_250 = __nm_cat(x_200, &*{t_249});
t_251 = __nm_cat(t_250, &*{v_248});
x_252 = { let mut __t = x_240; let __v = t_251; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_253 = x_252;
}
_ => {
__nm_trap();
}
}
}
x_254 = r_253;
r_255 = x_254;
return r_255;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o7(mut x_189: Tstrata_kernel_expr_TypeEnv, mut v_257: Tstrata_types_Expr, mut x_256: Arc<Vec<Arc<String>>>, mut x_200: Arc<String>) -> Arc<Vec<Arc<String>>> {
let mut t_258: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv;
let mut t_259: Tstrata_types_Result_5281cd8e;
let mut r_276: Arc<Vec<Arc<String>>>;
let mut x_277: Arc<Vec<Arc<String>>>;
let mut r_278: Arc<Vec<Arc<String>>>;
t_258 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_189);
t_259 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_257, t_258);
{ let __nm_s = t_259;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_260: Tstrata_types_Shape;
let mut r_261: u8;
let mut r_269: Arc<Vec<Arc<String>>>;
let mut x_270: Arc<Vec<Arc<String>>>;
v_260 = __f0;
{ let __nm_s = v_260.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Shape::C0 => {
r_261 = 1u8;
}
__nm_Tstrata_types_Shape::C6 => {
r_261 = 1u8;
}
_ => {
r_261 = 0u8;
}
}
}
if (r_261) != 0 {
r_269 = x_256;
} else {
let mut t_262: Arc<String>;
let mut t_263: Arc<String>;
let mut t_264: Arc<String>;
let mut t_265: Arc<String>;
let mut t_266: Arc<String>;
let mut t_267: Arc<String>;
let mut x_268: Arc<Vec<Arc<String>>>;
t_262 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka0ebf5fc();
t_263 = __nm_cat(x_200, &*{t_262});
t_264 = k_strata_kernel_debug_types_Shape_d236c0b5(v_260);
t_265 = __nm_cat(t_263, &*{t_264});
t_266 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kc2ef1df1();
t_267 = __nm_cat(t_265, &*{t_266});
x_268 = { let mut __t = x_256; let __v = t_267; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_269 = x_268;
}
x_270 = r_269;
r_276 = x_270;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_271: Arc<String>;
let mut t_272: Arc<String>;
let mut t_273: Arc<String>;
let mut t_274: Arc<String>;
let mut x_275: Arc<Vec<Arc<String>>>;
v_271 = __f0;
t_272 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k37dc8bf1();
t_273 = __nm_cat(x_200, &*{t_272});
t_274 = __nm_cat(t_273, &*{v_271});
x_275 = { let mut __t = x_256; let __v = t_274; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_276 = x_275;
}
_ => {
__nm_trap();
}
}
}
x_277 = r_276;
r_278 = x_277;
return r_278;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o8(mut v_291: Tstrata_types_Shape, mut t_284: Arc<Vec<Arc<String>>>, mut t_165: Tstrata_types_ObjectTypeDef, mut t_285: Tstrata_types_ConstraintDef) -> Arc<Vec<Arc<String>>> {
let mut r_292: u8;
let mut r_305: Arc<Vec<Arc<String>>>;
let mut x_306: Arc<Vec<Arc<String>>>;
let mut r_317: Arc<Vec<Arc<String>>>;
{ let __nm_s = v_291.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Shape::C0 => {
r_292 = 1u8;
}
__nm_Tstrata_types_Shape::C6 => {
r_292 = 1u8;
}
_ => {
r_292 = 0u8;
}
}
}
if (r_292) != 0 {
r_305 = t_284;
} else {
let mut t_293: Arc<String>;
let mut t_294: Arc<String>;
let mut t_295: Arc<String>;
let mut t_296: Arc<String>;
let mut t_297: Arc<String>;
let mut t_298: Arc<String>;
let mut t_299: Arc<String>;
let mut t_300: Arc<String>;
let mut t_301: Arc<String>;
let mut t_302: Arc<String>;
let mut t_303: Arc<String>;
let mut x_304: Arc<Vec<Arc<String>>>;
t_293 = t_165.f_0.f_0;
t_294 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f();
t_295 = __nm_cat(t_293, &*{t_294});
t_296 = t_285.f_0.f_0;
t_297 = __nm_cat(t_295, &*{t_296});
t_298 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0ed23db2();
t_299 = __nm_cat(t_297, &*{t_298});
t_300 = k_strata_kernel_debug_types_Shape_d236c0b5(v_291);
t_301 = __nm_cat(t_299, &*{t_300});
t_302 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kc2ef1df1();
t_303 = __nm_cat(t_301, &*{t_302});
x_304 = { let mut __t = t_284; let __v = t_303; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_305 = x_304;
}
x_306 = r_305;
r_317 = x_306;
return r_317;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_o9(mut v_338: Tstd_Map_31574068, mut x_337: Arc<Vec<Arc<String>>>, mut x_2: Tstd_Set_a4e5261e, mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Arc<String>>> {
let mut t_339: Arc<Vec<Tstd_Tuple2_d72919e0>>;
let mut t_340: Arc<Vec<Arc<String>>>;
let mut t_342: u64;
let mut t_343: u64;
let mut x_412: Arc<Vec<Arc<String>>>;
let mut r_413: Arc<Vec<Arc<String>>>;
t_339 = k_std_map_entries_36f3a1b3(v_338);
t_340 = x_337;
t_342 = 0u64;
t_343 = (t_339.len() as u64);
'l_L_344: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
let mut t_341: Tstd_Tuple2_d72919e0;
let mut t_345: Arc<String>;
let mut t_346: Arc<String>;
let mut x_347: Arc<String>;
let mut t_348: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_349: u8;
let mut t_350: u8;
let mut r_354: Arc<Vec<Arc<String>>>;
let mut x_355: Arc<Vec<Arc<String>>>;
let mut t_356: Tstrata_types_RoleId;
let mut t_357: u8;
let mut r_361: Arc<Vec<Arc<String>>>;
let mut x_362: Arc<Vec<Arc<String>>>;
let mut t_363: Arc<Vec<Arc<String>>>;
let mut t_365: u64;
let mut t_366: u64;
let mut x_410: Arc<Vec<Arc<String>>>;
let mut x_411: Arc<Vec<Arc<String>>>;
if ((((t_342) >= (t_343)) as u8)) != 0 {
break 'l_L_344;
} else {
}
t_341 = t_339[__nm_ix(t_342)].clone();
t_345 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2302a153();
t_346 = t_341.f_0.f_0.clone();
x_347 = __nm_cat(t_345, &*{t_346});
t_348 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_349 = k_std_set_has_4580e789_u(t_348, x_2.clone(), t_341.f_0.clone());
t_350 = ((t_349) ^ (1u8));
if (t_350) != 0 {
let mut t_351: Arc<String>;
let mut t_352: Arc<String>;
let mut x_353: Arc<Vec<Arc<String>>>;
t_351 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9356af05();
t_352 = __nm_cat(x_347.clone(), &*{t_351});
x_353 = { let mut __t = t_340; let __v = t_352; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_354 = x_353;
} else {
r_354 = t_340;
}
x_355 = r_354;
t_356 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_357 = k_strata_types_RoleId_eq_72a603d0_u(t_341.f_0.clone(), t_356);
if (t_357) != 0 {
let mut t_358: Arc<String>;
let mut t_359: Arc<String>;
let mut x_360: Arc<Vec<Arc<String>>>;
t_358 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_keefcad6b();
t_359 = __nm_cat(x_347.clone(), &*{t_358});
x_360 = { let mut __t = x_355; let __v = t_359; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_361 = x_360;
} else {
r_361 = x_355;
}
x_362 = r_361;
t_363 = x_362;
t_365 = 0u64;
t_366 = (t_341.f_1.len() as u64);
'l_L_367: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
let mut t_364: Tstrata_types_Permission;
let mut r_408: Arc<Vec<Arc<String>>>;
let mut x_409: Arc<Vec<Arc<String>>>;
if ((((t_365) >= (t_366)) as u8)) != 0 {
break 'l_L_367;
} else {
}
t_364 = t_341.f_1[__nm_ix(t_365)].clone();
{ let __nm_s = t_364;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Permission::C0(__f0) => {
let mut v_368: Arc<String>;
let mut t_369: Arc<String>;
let mut t_370: Big;
let mut t_371: Big;
let mut t_372: u8;
let mut r_384: Arc<Vec<Arc<String>>>;
let mut x_385: Arc<Vec<Arc<String>>>;
v_368 = __f0;
t_369 = k_std_str_trim_f3b21b62(v_368.clone());
t_370 = __nm_bofu(((__nm_slen(&*{t_369})) as u128));
t_371 = Big::S(0i64);
t_372 = __nm_beq(t_370, t_371);
if (t_372) != 0 {
let mut t_373: Arc<String>;
let mut t_374: Arc<String>;
let mut x_375: Arc<Vec<Arc<String>>>;
t_373 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9c438717();
t_374 = __nm_cat(x_347.clone(), &*{t_373});
x_375 = { let mut __t = t_363; let __v = t_374; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_384 = x_375;
} else {
let mut t_376: Tstd_Option_ac72a09a;
let mut r_382: Arc<Vec<Arc<String>>>;
let mut x_383: Arc<Vec<Arc<String>>>;
t_376 = k_strata_kernel_capabilities_grant_problem_33cb81c1_u(a0.clone(), t_341.f_0.clone(), v_368);
{ let __nm_s = t_376;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_382 = t_363;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_377: Arc<String>;
let mut t_378: Arc<String>;
let mut t_379: Arc<String>;
let mut t_380: Arc<String>;
let mut x_381: Arc<Vec<Arc<String>>>;
v_377 = __f0;
t_378 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ad1de5e();
t_379 = __nm_cat(x_347.clone(), &*{t_378});
t_380 = __nm_cat(t_379, &*{v_377});
x_381 = { let mut __t = t_363; let __v = t_380; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_382 = x_381;
}
_ => {
__nm_trap();
}
}
}
x_383 = r_382;
r_384 = x_383;
}
x_385 = r_384;
r_408 = x_385;
}
__nm_Tstrata_types_Permission::C1(__f0, __f1) => {
let mut v_386: Tstrata_types_ObjectTypeId;
let mut v_387: Tstd_Set_ce3f58bf;
let mut t_388: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_389: u8;
let mut t_390: u8;
let mut r_395: Arc<Vec<Arc<String>>>;
let mut x_396: Arc<Vec<Arc<String>>>;
let mut t_397: Big;
let mut t_398: Big;
let mut t_399: u8;
let mut r_406: Arc<Vec<Arc<String>>>;
let mut x_407: Arc<Vec<Arc<String>>>;
v_386 = __f0;
v_387 = __f1;
t_388 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_389 = k_std_map_has_603daa88_u(t_388, a0.f_1.clone(), v_386.clone());
t_390 = ((t_389) ^ (1u8));
if (t_390) != 0 {
let mut t_391: Arc<String>;
let mut t_392: Arc<String>;
let mut t_393: Arc<String>;
let mut x_394: Arc<Vec<Arc<String>>>;
t_391 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke6672254();
t_392 = __nm_cat(x_347.clone(), &*{t_391});
t_393 = __nm_cat(t_392, &*{v_386.f_0.clone()});
x_394 = { let mut __t = t_363; let __v = t_393; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_395 = x_394;
} else {
r_395 = t_363;
}
x_396 = r_395;
t_397 = k_std_set_size_29fe46a7(v_387);
t_398 = Big::S(0i64);
t_399 = __nm_beq(t_397, t_398);
if (t_399) != 0 {
let mut t_400: Arc<String>;
let mut t_401: Arc<String>;
let mut t_402: Arc<String>;
let mut t_403: Arc<String>;
let mut t_404: Arc<String>;
let mut x_405: Arc<Vec<Arc<String>>>;
t_400 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf967e489();
t_401 = __nm_cat(x_347.clone(), &*{t_400});
t_402 = __nm_cat(t_401, &*{v_386.f_0});
t_403 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf251ada2();
t_404 = __nm_cat(t_402, &*{t_403});
x_405 = { let mut __t = x_396; let __v = t_404; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_406 = x_405;
} else {
r_406 = x_396;
}
x_407 = r_406;
r_408 = x_407;
}
_ => {
__nm_trap();
}
}
}
x_409 = r_408;
t_363 = x_409;
t_365 = (t_365).wrapping_add(1u64);
}
x_410 = t_363;
x_411 = x_410;
t_340 = x_411;
t_342 = (t_342).wrapping_add(1u64);
}
x_412 = t_340;
r_413 = x_412;
return r_413;
}

pub fn k_strata_kernel_schema_WorkflowDef_states_4fe6fe87(mut a0: Tstrata_types_WorkflowDef) -> Tstd_Set_284063f7 {
let mut t_0: Tstd_Set_284063f7;
let mut t_2: u64;
let mut t_3: u64;
t_0 = a0.f_3;
t_2 = 0u64;
t_3 = (a0.f_4.len() as u64);
'l_L_4: loop {
__nm_tick("strata.kernel.schema.WorkflowDef.states");
let mut t_1: Tstrata_types_WorkflowTransition;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_7: Tstd_Set_284063f7;
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a0.f_4[__nm_ix(t_2)].clone();
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_7 = k_std_set_insert_9d1a40e7_u(t_6, t_0, t_1.f_1);
t_0 = k_std_set_insert_9d1a40e7_u(t_5, t_7, t_1.f_2);
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_strata_kernel_schema_mentions_field_f70e150d(mut a0: Tstrata_types_Expr) -> u8 {
'l_tail: loop {
__nm_tick("strata.kernel.schema.mentions_field");
let mut r_71: u8;
let mut tcp_a0: Tstrata_types_Expr;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
let mut v_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: u8;
v_2 = __f1;
t_3 = k_strata_kernel_schema_mentions_field_f70e150d_kbb5a0724();
t_4 = k_std_str_starts_with_27c40306_u(v_2, t_3);
r_71 = ((t_4) ^ (1u8));
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
r_71 = 1u8;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
let mut v_10: Tstrata_types_Expr;
v_10 = __f0;
tcp_a0 = v_10;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
let mut v_11: Arc<Vec<Tstrata_types_Expr>>;
let mut t_12: Arc<dyn Fn(Tstrata_types_Expr) -> u8>;
v_11 = __f0;
t_12 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_schema_mentions_field_f70e150d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
r_71 = k_std_array_any_69022441_u(t_12, v_11);
}
__nm_Tstrata_types_Expr::C9(__f0) => {
let mut v_13: Arc<Vec<Tstrata_types_Expr>>;
let mut t_14: Arc<dyn Fn(Tstrata_types_Expr) -> u8>;
v_13 = __f0;
t_14 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_schema_mentions_field_f70e150d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
r_71 = k_std_array_any_69022441_u(t_14, v_13);
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
let mut v_16: Tstrata_types_Expr;
let mut v_17: Tstrata_types_Expr;
let mut t_18: u8;
let mut t_19: u8;
v_16 = __f1;
v_17 = __f2;
t_18 = k_strata_kernel_schema_mentions_field_f70e150d(v_16);
t_19 = k_strata_kernel_schema_mentions_field_f70e150d(v_17);
r_71 = ((t_18) | (t_19));
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
let mut v_20: Tstrata_types_Expr;
let mut v_21: Tstrata_types_Expr;
let mut t_22: u8;
let mut t_23: u8;
v_20 = __f0;
v_21 = __f1;
t_22 = k_strata_kernel_schema_mentions_field_f70e150d(v_20);
t_23 = k_strata_kernel_schema_mentions_field_f70e150d(v_21);
r_71 = ((t_22) | (t_23));
}
__nm_Tstrata_types_Expr::C12(__f0) => {
let mut v_24: Tstrata_types_Expr;
v_24 = __f0;
tcp_a0 = v_24;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
let mut v_25: Tstrata_types_Expr;
v_25 = __f0;
tcp_a0 = v_25;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
let mut v_26: Tstrata_types_Expr;
v_26 = __f0;
tcp_a0 = v_26;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
let mut v_27: Tstrata_types_Expr;
let mut v_28: Tstrata_types_Expr;
let mut t_29: u8;
let mut t_30: u8;
v_27 = __f0;
v_28 = __f1;
t_29 = k_strata_kernel_schema_mentions_field_f70e150d(v_27);
t_30 = k_strata_kernel_schema_mentions_field_f70e150d(v_28);
r_71 = ((t_29) | (t_30));
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
let mut v_31: Tstrata_types_Expr;
let mut v_32: Tstrata_types_Expr;
let mut t_33: u8;
let mut t_34: u8;
v_31 = __f0;
v_32 = __f1;
t_33 = k_strata_kernel_schema_mentions_field_f70e150d(v_31);
t_34 = k_strata_kernel_schema_mentions_field_f70e150d(v_32);
r_71 = ((t_33) | (t_34));
}
__nm_Tstrata_types_Expr::C17(__f0) => {
let mut v_35: Tstrata_types_Expr;
v_35 = __f0;
tcp_a0 = v_35;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
let mut v_36: Tstrata_types_Expr;
v_36 = __f0;
tcp_a0 = v_36;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
let mut v_37: Tstrata_types_Expr;
v_37 = __f0;
tcp_a0 = v_37;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
let mut v_38: Tstrata_types_Expr;
let mut v_39: Tstrata_types_Expr;
let mut v_40: Tstrata_types_Expr;
let mut v_41: Tstrata_types_Expr;
let mut t_42: u8;
let mut t_43: u8;
let mut t_44: u8;
let mut t_45: u8;
let mut t_46: u8;
let mut t_47: u8;
v_38 = __f0;
v_39 = __f1;
v_40 = __f2;
v_41 = __f3;
t_42 = k_strata_kernel_schema_mentions_field_f70e150d(v_38);
t_43 = k_strata_kernel_schema_mentions_field_f70e150d(v_39);
t_44 = k_strata_kernel_schema_mentions_field_f70e150d(v_40);
t_45 = k_strata_kernel_schema_mentions_field_f70e150d(v_41);
t_46 = ((t_44) | (t_45));
t_47 = ((t_43) | (t_46));
r_71 = ((t_42) | (t_47));
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
let mut v_48: Tstrata_types_Expr;
let mut v_49: Tstrata_types_Expr;
let mut v_50: Tstrata_types_Expr;
let mut t_51: u8;
let mut t_52: u8;
let mut t_53: u8;
let mut t_54: u8;
v_48 = __f0;
v_49 = __f1;
v_50 = __f2;
t_51 = k_strata_kernel_schema_mentions_field_f70e150d(v_48);
t_52 = k_strata_kernel_schema_mentions_field_f70e150d(v_49);
t_53 = k_strata_kernel_schema_mentions_field_f70e150d(v_50);
t_54 = ((t_52) | (t_53));
r_71 = ((t_51) | (t_54));
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
let mut v_56: Tstrata_types_Expr;
let mut v_57: Tstrata_types_Expr;
let mut t_58: u8;
let mut t_59: u8;
v_56 = __f1;
v_57 = __f2;
t_58 = k_strata_kernel_schema_mentions_field_f70e150d(v_56);
t_59 = k_strata_kernel_schema_mentions_field_f70e150d(v_57);
r_71 = ((t_58) | (t_59));
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
let mut v_60: Tstrata_types_Expr;
let mut v_61: Tstrata_types_Expr;
let mut t_62: u8;
let mut t_63: u8;
v_60 = __f0;
v_61 = __f1;
t_62 = k_strata_kernel_schema_mentions_field_f70e150d(v_60);
t_63 = k_strata_kernel_schema_mentions_field_f70e150d(v_61);
r_71 = ((t_62) | (t_63));
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
let mut v_65: Tstrata_types_Expr;
v_65 = __f1;
tcp_a0 = v_65;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
let mut v_66: Tstrata_types_Expr;
let mut v_67: Tstrata_types_Expr;
let mut t_68: u8;
let mut t_69: u8;
v_66 = __f0;
v_67 = __f1;
t_68 = k_strata_kernel_schema_mentions_field_f70e150d(v_66);
t_69 = k_strata_kernel_schema_mentions_field_f70e150d(v_67);
r_71 = ((t_68) | (t_69));
}
__nm_Tstrata_types_Expr::C26(__f0) => {
let mut v_70: Tstrata_types_Expr;
v_70 = __f0;
tcp_a0 = v_70;
a0 = tcp_a0;
continue 'l_tail;
}
_ => {
r_71 = 0u8;
}
}
}
return r_71;
}
}

fn k_strata_kernel_schema_mentions_field_f70e150d_kbb5a0724__nm_init() -> Arc<String> {
return Arc::new(String::from("$"));
}

pub fn k_strata_kernel_schema_mentions_field_f70e150d_kbb5a0724() -> Arc<String> { __nm_konst(17258859034742972318u64, "k_strata_kernel_schema_mentions_field_f70e150d_kbb5a0724", k_strata_kernel_schema_mentions_field_f70e150d_kbb5a0724__nm_init) }

pub fn k_strata_kernel_settings_MEMBER_NAMES_b8dc7a3a(mut a0: u8) -> Arc<String> {
return k_strata_kernel_settings_MEMBER_NAMES_b8dc7a3a_ka3d941d6();
}

fn k_strata_kernel_settings_MEMBER_NAMES_b8dc7a3a_ka3d941d6__nm_init() -> Arc<String> {
return Arc::new(String::from("member_names"));
}

pub fn k_strata_kernel_settings_MEMBER_NAMES_b8dc7a3a_ka3d941d6() -> Arc<String> { __nm_konst(7348296301315742753u64, "k_strata_kernel_settings_MEMBER_NAMES_b8dc7a3a_ka3d941d6", k_strata_kernel_settings_MEMBER_NAMES_b8dc7a3a_ka3d941d6__nm_init) }

pub fn k_strata_kernel_settings_PLATFORM_SETTINGS_4a77ca1f(mut a0: u8) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<String>;
t_0 = k_strata_kernel_settings_PLATFORM_SETTINGS_4a77ca1f_kacb42663();
t_1 = k_strata_kernel_settings_MEMBER_NAMES_b8dc7a3a(0u8);
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.settings.PLATFORM_SETTINGS", &mut __t, __v); __t };
}

fn k_strata_kernel_settings_PLATFORM_SETTINGS_4a77ca1f_kacb42663__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_settings_PLATFORM_SETTINGS_4a77ca1f_kacb42663() -> Arc<Vec<Arc<String>>> { __nm_konst(15939319361315318318u64, "k_strata_kernel_settings_PLATFORM_SETTINGS_4a77ca1f_kacb42663", k_strata_kernel_settings_PLATFORM_SETTINGS_4a77ca1f_kacb42663__nm_init) }

pub fn k_strata_kernel_settings_definition_4873b07d_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SettingId) -> Tstd_Option_81423e43 {
let mut x_0: Tstd_Option_d569fa66;
let mut r_3: Tstd_Option_81423e43;
let mut x_4: Tstd_Option_81423e43;
let mut r_17: Tstd_Option_81423e43;
x_0 = a0.f_13;
{ let __nm_s = x_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d569fa66::C0 => {
r_3 = k_strata_kernel_settings_definition_4873b07d_u_k42c17bab();
}
__nm_Tstd_Option_d569fa66::C1(__f0) => {
let mut v_1: Tstd_Map_ca3cda9c;
let mut t_2: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>;
v_1 = __f0;
t_2 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
r_3 = k_std_map_get_074f7c47_u(t_2, v_1, a1.clone());
}
_ => {
__nm_trap();
}
}
}
x_4 = r_3;
{ let __nm_s = x_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_81423e43::C0 => {
let mut t_5: Arc<Vec<Tstrata_types_SettingDef>>;
let mut t_6: Tstd_Option_81423e43;
let mut t_7: Tstd_Option_81423e43;
let mut t_9: u64;
let mut t_10: u64;
t_5 = k_strata_kernel_settings_platform_definiti_0b489131(0u8);
t_6 = k_strata_kernel_settings_definition_4873b07d_u_k42c17bab();
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.settings.definition");
let mut t_8: Tstrata_types_SettingDef;
let mut r_15: Tstd_Option_81423e43;
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
{ let __nm_s = t_7.clone();
match &*__nm_s.v {
__nm_Tstd_Option_81423e43::C0 => {
let mut t_12: u8;
let mut r_13: Tstd_Option_81423e43;
t_12 = k_strata_types_SettingId_eq_2c123bba_u(t_8.f_0.clone(), a1.clone());
if (t_12) != 0 {
r_13 = Tstd_Option_81423e43 { v: Arc::new(__nm_Tstd_Option_81423e43::C1(t_8)) };
} else {
r_13 = k_strata_kernel_settings_definition_4873b07d_u_k42c17bab();
}
r_15 = r_13;
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
r_15 = t_7;
}
_ => {
__nm_trap();
}
}
}
t_7 = r_15;
t_9 = (t_9).wrapping_add(1u64);
}
r_17 = t_7;
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
let mut v_16: Tstrata_types_SettingDef;
v_16 = __f0;
r_17 = Tstd_Option_81423e43 { v: Arc::new(__nm_Tstd_Option_81423e43::C1(v_16)) };
}
_ => {
__nm_trap();
}
}
}
return r_17;
}

fn k_strata_kernel_settings_definition_4873b07d_u_k42c17bab__nm_init() -> Tstd_Option_81423e43 {
return Tstd_Option_81423e43 { v: Arc::new(__nm_Tstd_Option_81423e43::C0) };
}

pub fn k_strata_kernel_settings_definition_4873b07d_u_k42c17bab() -> Tstd_Option_81423e43 { __nm_konst(8298520881665469666u64, "k_strata_kernel_settings_definition_4873b07d_u_k42c17bab", k_strata_kernel_settings_definition_4873b07d_u_k42c17bab__nm_init) }

pub fn k_strata_kernel_settings_overrides_of_40b54414_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_SettingId) -> Arc<Vec<Tstrata_types_SettingOverride>> {
let mut r_5: Arc<Vec<Tstrata_types_SettingOverride>>;
{ let __nm_s = a0.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f1560149::C0 => {
r_5 = k_strata_kernel_settings_overrides_of_40b54414_u_kc4dc1491();
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
let mut v_0: Tstrata_types_SettingValues;
let mut t_3: Arc<dyn Fn(Tstrata_types_SettingOverride) -> u8>;
let mut t_4: Arc<Vec<Tstrata_types_SettingOverride>>;
v_0 = __f0;
t_3 = { let __c0 = a1; (Arc::new(move |_a0: Tstrata_types_SettingOverride| -> u8 { k_strata_kernel_settings_overrides_of_40b54414_u_l_1(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingOverride) -> u8>) };
t_4 = k_std_map_values_b3d83791(v_0.f_0);
r_5 = k_std_array_filter_2c63bb01_u(t_3, t_4);
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_settings_overrides_of_40b54414_u_kc4dc1491__nm_init() -> Arc<Vec<Tstrata_types_SettingOverride>> {
return Arc::new(Vec::<Tstrata_types_SettingOverride>::new());
}

pub fn k_strata_kernel_settings_overrides_of_40b54414_u_kc4dc1491() -> Arc<Vec<Tstrata_types_SettingOverride>> { __nm_konst(8318521129049718167u64, "k_strata_kernel_settings_overrides_of_40b54414_u_kc4dc1491", k_strata_kernel_settings_overrides_of_40b54414_u_kc4dc1491__nm_init) }

pub fn k_strata_kernel_settings_overrides_of_40b54414_u_l_1(mut cp_2: Tstrata_types_SettingId, mut a0: Tstrata_types_SettingOverride) -> u8 {
return k_strata_types_SettingId_eq_2c123bba_u(a0.f_0, cp_2);
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131(mut a0: u8) -> Arc<Vec<Tstrata_types_SettingDef>> {
let mut t_0: Arc<Vec<Tstrata_types_SettingDef>>;
let mut t_1: Tstrata_types_SettingId;
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_SettingType;
let mut t_4: Tstrata_types_Value;
let mut t_5: Tstrata_types_SettingLevel;
let mut t_6: Tstd_Set_be3942e6;
let mut t_7: Tstd_Option_0a901e80;
let mut t_8: Tstd_Option_3c059af0;
let mut t_9: Tstd_Option_ac72a09a;
let mut t_10: Tstd_Option_94b86190;
let mut t_11: Tstrata_types_SettingDef;
t_0 = k_strata_kernel_settings_platform_definiti_0b489131_kead43e20();
t_1 = k_strata_kernel_settings_platform_definiti_0b489131_k9c2dfede();
t_2 = k_strata_kernel_settings_platform_definiti_0b489131_k25f6e263();
t_3 = k_strata_kernel_settings_platform_definiti_0b489131_k83e5d9da();
t_4 = k_strata_kernel_settings_platform_definiti_0b489131_kba8e490d();
t_5 = k_strata_kernel_settings_platform_definiti_0b489131_k60954f21();
t_6 = k_std_set_singleton_787f1cf2(t_5);
t_7 = k_strata_kernel_settings_platform_definiti_0b489131_k237a3d23();
t_8 = k_strata_kernel_settings_platform_definiti_0b489131_k976c9351();
t_9 = k_strata_kernel_settings_platform_definiti_0b489131_k1404855c();
t_10 = k_strata_kernel_settings_platform_definiti_0b489131_k53f07ce3();
t_11 = Tstrata_types_SettingDef { f_0: t_1, f_1: t_2, f_2: t_3, f_3: t_4, f_4: t_6, f_5: t_7, f_6: t_8, f_7: t_9, f_8: t_10 };
return { let mut __t = t_0; let __v = t_11; __nm_push("strata.kernel.settings.platform_definitions", &mut __t, __v); __t };
}

fn k_strata_kernel_settings_platform_definiti_0b489131_k1404855c__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("Who may see the display names of the members a view names: members (signed-in readers, the default), everyone (anonymous readers too) or nobody. A reader always sees their own name.")))) };
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_k1404855c() -> Tstd_Option_ac72a09a { __nm_konst(17682782958468998271u64, "k_strata_kernel_settings_platform_definiti_0b489131_k1404855c", k_strata_kernel_settings_platform_definiti_0b489131_k1404855c__nm_init) }

fn k_strata_kernel_settings_platform_definiti_0b489131_k237a3d23__nm_init() -> Tstd_Option_0a901e80 {
return Tstd_Option_0a901e80 { v: Arc::new(__nm_Tstd_Option_0a901e80::C0) };
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_k237a3d23() -> Tstd_Option_0a901e80 { __nm_konst(18010674818694017256u64, "k_strata_kernel_settings_platform_definiti_0b489131_k237a3d23", k_strata_kernel_settings_platform_definiti_0b489131_k237a3d23__nm_init) }

fn k_strata_kernel_settings_platform_definiti_0b489131_k25f6e263__nm_init() -> Arc<String> {
return Arc::new(String::from("Who sees member names"));
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_k25f6e263() -> Arc<String> { __nm_konst(2303135257036636603u64, "k_strata_kernel_settings_platform_definiti_0b489131_k25f6e263", k_strata_kernel_settings_platform_definiti_0b489131_k25f6e263__nm_init) }

fn k_strata_kernel_settings_platform_definiti_0b489131_k53f07ce3__nm_init() -> Tstd_Option_94b86190 {
let mut t_0: Arc<Vec<Tstrata_types_Value>>;
let mut t_1: Tstrata_types_Value;
let mut t_2: Arc<Vec<Tstrata_types_Value>>;
let mut t_3: Tstrata_types_Value;
let mut t_4: Arc<Vec<Tstrata_types_Value>>;
let mut t_5: Tstrata_types_Value;
let mut t_6: Arc<Vec<Tstrata_types_Value>>;
let mut t_7: Tstrata_types_SettingAllowed;
t_0 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_1 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::from("members")))) };
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.settings.platform_definitions", &mut __t, __v); __t };
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::from("everyone")))) };
t_4 = { let mut __t = t_2; let __v = t_3; __nm_push("strata.kernel.settings.platform_definitions", &mut __t, __v); __t };
t_5 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::from("nobody")))) };
t_6 = { let mut __t = t_4; let __v = t_5; __nm_push("strata.kernel.settings.platform_definitions", &mut __t, __v); __t };
t_7 = Tstrata_types_SettingAllowed { v: Arc::new(__nm_Tstrata_types_SettingAllowed::C0(t_6)) };
return Tstd_Option_94b86190 { v: Arc::new(__nm_Tstd_Option_94b86190::C1(t_7)) };
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_k53f07ce3() -> Tstd_Option_94b86190 { __nm_konst(17101026195846528939u64, "k_strata_kernel_settings_platform_definiti_0b489131_k53f07ce3", k_strata_kernel_settings_platform_definiti_0b489131_k53f07ce3__nm_init) }

fn k_strata_kernel_settings_platform_definiti_0b489131_k60954f21__nm_init() -> Tstrata_types_SettingLevel {
return Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_k60954f21() -> Tstrata_types_SettingLevel { __nm_konst(9695801474320242952u64, "k_strata_kernel_settings_platform_definiti_0b489131_k60954f21", k_strata_kernel_settings_platform_definiti_0b489131_k60954f21__nm_init) }

fn k_strata_kernel_settings_platform_definiti_0b489131_k83e5d9da__nm_init() -> Tstrata_types_SettingType {
return Tstrata_types_SettingType { f_0: Arc::new(String::from("string")) };
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_k83e5d9da() -> Tstrata_types_SettingType { __nm_konst(12172482173137392403u64, "k_strata_kernel_settings_platform_definiti_0b489131_k83e5d9da", k_strata_kernel_settings_platform_definiti_0b489131_k83e5d9da__nm_init) }

fn k_strata_kernel_settings_platform_definiti_0b489131_k976c9351__nm_init() -> Tstd_Option_3c059af0 {
return Tstd_Option_3c059af0 { v: Arc::new(__nm_Tstd_Option_3c059af0::C0) };
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_k976c9351() -> Tstd_Option_3c059af0 { __nm_konst(8784997234235849131u64, "k_strata_kernel_settings_platform_definiti_0b489131_k976c9351", k_strata_kernel_settings_platform_definiti_0b489131_k976c9351__nm_init) }

fn k_strata_kernel_settings_platform_definiti_0b489131_k9c2dfede__nm_init() -> Tstrata_types_SettingId {
return Tstrata_types_SettingId { f_0: Arc::new(String::from("member_names")) };
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_k9c2dfede() -> Tstrata_types_SettingId { __nm_konst(3853123806959685156u64, "k_strata_kernel_settings_platform_definiti_0b489131_k9c2dfede", k_strata_kernel_settings_platform_definiti_0b489131_k9c2dfede__nm_init) }

fn k_strata_kernel_settings_platform_definiti_0b489131_kba8e490d__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::from("members")))) };
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_kba8e490d() -> Tstrata_types_Value { __nm_konst(11003138168597399741u64, "k_strata_kernel_settings_platform_definiti_0b489131_kba8e490d", k_strata_kernel_settings_platform_definiti_0b489131_kba8e490d__nm_init) }

fn k_strata_kernel_settings_platform_definiti_0b489131_kead43e20__nm_init() -> Arc<Vec<Tstrata_types_SettingDef>> {
return Arc::new(Vec::<Tstrata_types_SettingDef>::new());
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_kead43e20() -> Arc<Vec<Tstrata_types_SettingDef>> { __nm_konst(12791437059552088268u64, "k_strata_kernel_settings_platform_definiti_0b489131_kead43e20", k_strata_kernel_settings_platform_definiti_0b489131_kead43e20__nm_init) }

pub fn k_strata_kernel_settings_schema_change_eff_ad8477e8_u(mut a0: Tstrata_types_TenantState, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstrata_types_Result_7e8a13cb {
let mut t_0: Tstrata_types_Result_fc0e846d;
let mut t_1: Tstrata_types_Result_fc0e846d;
let mut t_3: u64;
let mut t_4: u64;
let mut r_254: Tstrata_types_Result_7e8a13cb;
t_0 = k_strata_kernel_settings_schema_change_eff_ad8477e8_u_kf6602664();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.settings.schema_change_effects");
let mut t_2: Tstrata_types_SchemaChange;
let mut r_243: Tstrata_types_Result_fc0e846d;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fc0e846d::C0(__f0) => {
let mut v_6: Tstd_Tuple5_e5fdf935;
v_6 = __f0;
r_243 = k_strata_kernel_settings_schema_change_eff_ad8477e8_u_o0(t_2, v_6, a0.clone());
}
__nm_Tstrata_types_Result_fc0e846d::C1(__f0) => {
let mut v_242: Arc<String>;
v_242 = __f0;
r_243 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C1(v_242)) };
}
_ => {
__nm_trap();
}
}
}
t_1 = r_243;
t_3 = (t_3).wrapping_add(1u64);
}
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fc0e846d::C0(__f0) => {
let mut v_244: Tstd_Tuple5_e5fdf935;
v_244 = __f0;
r_254 = k_strata_kernel_settings_schema_change_eff_ad8477e8_u_o1(v_244);
}
__nm_Tstrata_types_Result_fc0e846d::C1(__f0) => {
let mut v_253: Arc<String>;
v_253 = __f0;
r_254 = Tstrata_types_Result_7e8a13cb { v: Arc::new(__nm_Tstrata_types_Result_7e8a13cb::C1(v_253)) };
}
_ => {
__nm_trap();
}
}
}
return r_254;
}

fn k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k34b04bb5__nm_init() -> Arc<String> {
return Arc::new(String::from(" to "));
}

pub fn k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k34b04bb5() -> Arc<String> { __nm_konst(12554723047969253133u64, "k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k34b04bb5", k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k34b04bb5__nm_init) }

fn k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k52025a8f__nm_init() -> Arc<String> {
return Arc::new(String::from(": the type changes from "));
}

pub fn k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k52025a8f() -> Arc<String> { __nm_konst(10600140153419410449u64, "k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k52025a8f", k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k52025a8f__nm_init) }

fn k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k5dc648d9__nm_init() -> Arc<String> {
return Arc::new(String::from("setting "));
}

pub fn k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k5dc648d9() -> Arc<String> { __nm_konst(7315467051820481624u64, "k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k5dc648d9", k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k5dc648d9__nm_init) }

fn k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k94dd7790__nm_init() -> Tstrata_types_SettingLevel {
return Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
}

pub fn k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k94dd7790() -> Tstrata_types_SettingLevel { __nm_konst(4856425634708776468u64, "k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k94dd7790", k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k94dd7790__nm_init) }

fn k_strata_kernel_settings_schema_change_eff_ad8477e8_u_kc3b6f199__nm_init() -> Arc<String> {
return Arc::new(String::from(" while overrides of it exist (SET-004)"));
}

pub fn k_strata_kernel_settings_schema_change_eff_ad8477e8_u_kc3b6f199() -> Arc<String> { __nm_konst(2633703645592260437u64, "k_strata_kernel_settings_schema_change_eff_ad8477e8_u_kc3b6f199", k_strata_kernel_settings_schema_change_eff_ad8477e8_u_kc3b6f199__nm_init) }

fn k_strata_kernel_settings_schema_change_eff_ad8477e8_u_kdd162fa7__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_settings_schema_change_eff_ad8477e8_u_kdd162fa7() -> Tstd_Option_ac72a09a { __nm_konst(1988798879245599092u64, "k_strata_kernel_settings_schema_change_eff_ad8477e8_u_kdd162fa7", k_strata_kernel_settings_schema_change_eff_ad8477e8_u_kdd162fa7__nm_init) }

fn k_strata_kernel_settings_schema_change_eff_ad8477e8_u_kf6602664__nm_init() -> Tstrata_types_Result_fc0e846d {
let mut t_0: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_1: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_2: Tstd_Map_e27ac76d;
let mut t_3: Tstd_Map_f6a619d7;
let mut t_4: Tstd_Set_d0358b3b;
let mut t_5: Tstd_Tuple5_e5fdf935;
t_0 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_1 = Arc::new(Vec::<Tstrata_types_EventBody>::new());
t_2 = k_std_map_empty_42b325fd();
t_3 = k_std_map_empty_7e58eb1a();
t_4 = k_std_set_empty_fb4c069a();
t_5 = Tstd_Tuple5_e5fdf935 { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: t_4 };
return Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_5)) };
}

pub fn k_strata_kernel_settings_schema_change_eff_ad8477e8_u_kf6602664() -> Tstrata_types_Result_fc0e846d { __nm_konst(12050205488047133528u64, "k_strata_kernel_settings_schema_change_eff_ad8477e8_u_kf6602664", k_strata_kernel_settings_schema_change_eff_ad8477e8_u_kf6602664__nm_init) }

pub fn k_strata_kernel_settings_schema_change_eff_ad8477e8_u_o0(mut t_2: Tstrata_types_SchemaChange, mut v_6: Tstd_Tuple5_e5fdf935, mut a0: Tstrata_types_TenantState) -> Tstrata_types_Result_fc0e846d {
let mut r_241: Tstrata_types_Result_fc0e846d;
let mut r_243: Tstrata_types_Result_fc0e846d;
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
let mut v_68: Tstrata_types_SettingDef;
let mut x_69: Tstrata_types_SettingId;
let mut x_70: Arc<String>;
let mut t_71: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>;
let mut t_72: Tstd_Option_8996bc76;
let mut r_78: Tstd_Option_ac72a09a;
let mut x_79: Tstd_Option_ac72a09a;
let mut t_80: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>;
let mut t_81: u8;
let mut t_82: u8;
let mut t_83: Big;
let mut t_84: Arc<Vec<Tstrata_types_SettingOverride>>;
let mut t_85: Big;
let mut t_86: u8;
let mut t_87: u8;
let mut r_103: Tstd_Option_ac72a09a;
let mut x_104: Tstd_Option_ac72a09a;
let mut r_121: Tstrata_types_Result_fc0e846d;
v_68 = __f0;
x_69 = v_68.f_0;
x_70 = v_68.f_2.f_0;
t_71 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_72 = k_std_map_get_2cc4e412_u(t_71, v_6.f_3.clone(), x_69.clone());
{ let __nm_s = t_72;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8996bc76::C0 => {
let mut t_73: Tstd_Option_81423e43;
let mut r_76: Tstd_Option_ac72a09a;
t_73 = k_strata_kernel_settings_definition_4873b07d_u(a0.f_5.clone(), x_69.clone());
{ let __nm_s = t_73;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_81423e43::C0 => {
r_76 = k_strata_kernel_settings_schema_change_eff_ad8477e8_u_kdd162fa7();
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
let mut v_74: Tstrata_types_SettingDef;
let mut t_75: Arc<String>;
v_74 = __f0;
t_75 = v_74.f_2.f_0;
r_76 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_75)) };
}
_ => {
__nm_trap();
}
}
}
r_78 = r_76;
}
__nm_Tstd_Option_8996bc76::C1(__f0) => {
let mut v_77: Tstd_Option_ac72a09a;
v_77 = __f0;
r_78 = v_77;
}
_ => {
__nm_trap();
}
}
}
x_79 = r_78;
t_80 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_81 = k_std_set_has_518234f8_u(t_80, v_6.f_4.clone(), x_69.clone());
t_82 = ((t_81) ^ (1u8));
t_83 = Big::S(0i64);
t_84 = k_strata_kernel_settings_overrides_of_40b54414_u(a0.clone(), x_69.clone());
t_85 = __nm_bofu(((({t_84}.len() as u64)) as u128));
t_86 = __nm_blt(t_83, t_85);
t_87 = ((t_82) & (t_86));
if (t_87) != 0 {
let mut r_102: Tstd_Option_ac72a09a;
{ let __nm_s = x_79;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_102 = k_strata_kernel_settings_schema_change_eff_ad8477e8_u_kdd162fa7();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_88: Arc<String>;
let mut t_89: u8;
let mut t_90: u8;
let mut r_101: Tstd_Option_ac72a09a;
v_88 = __f0;
t_89 = __nm_seq(&*{v_88.clone()}, &*{x_70.clone()});
t_90 = ((t_89) ^ (1u8));
if (t_90) != 0 {
let mut t_91: Arc<String>;
let mut t_92: Arc<String>;
let mut t_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Arc<String>;
let mut t_98: Arc<String>;
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
t_91 = k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k5dc648d9();
t_92 = k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k52025a8f();
t_93 = k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k34b04bb5();
t_94 = k_strata_kernel_settings_schema_change_eff_ad8477e8_u_kc3b6f199();
t_95 = __nm_cat(x_70.clone(), &*{t_94});
t_96 = __nm_cat(t_93, &*{t_95});
t_97 = __nm_cat(v_88, &*{t_96});
t_98 = __nm_cat(t_92, &*{t_97});
t_99 = __nm_cat(x_69.f_0.clone(), &*{t_98});
t_100 = __nm_cat(t_91, &*{t_99});
r_101 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_100)) };
} else {
r_101 = k_strata_kernel_settings_schema_change_eff_ad8477e8_u_kdd162fa7();
}
r_102 = r_101;
}
_ => {
__nm_trap();
}
}
}
r_103 = r_102;
} else {
r_103 = k_strata_kernel_settings_schema_change_eff_ad8477e8_u_kdd162fa7();
}
x_104 = r_103;
{ let __nm_s = x_104;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_105: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>;
let mut t_106: Tstd_Option_dc91a3d8;
let mut r_108: u64;
let mut x_109: u64;
let mut t_110: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>;
let mut x_111: Tstd_Map_e27ac76d;
let mut t_112: Tstrata_types_SettingLevel;
let mut t_113: Arc<String>;
let mut t_114: Tstrata_types_EventBody;
let mut x_115: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_116: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>;
let mut t_117: Tstd_Option_ac72a09a;
let mut t_118: Tstd_Map_f6a619d7;
let mut t_119: Tstd_Tuple5_e5fdf935;
t_105 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_106 = k_std_map_get_9c42037d_u(t_105, v_6.f_2.clone(), x_69.clone());
{ let __nm_s = t_106;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_108 = k_strata_kernel_settings_tenant_revision_e2978f36_u(a0.clone(), x_69.clone());
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
let mut v_107: u64;
v_107 = __f0;
r_108 = v_107;
}
_ => {
__nm_trap();
}
}
}
x_109 = (r_108).wrapping_add(1u64);
t_110 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
x_111 = k_std_map_insert_29616172_u(t_110, v_6.f_2, x_69.clone(), x_109);
t_112 = k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k94dd7790();
t_113 = a0.f_0.f_0;
t_114 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C7(x_69.clone(), t_112, t_113)) };
x_115 = { let mut __t = v_6.f_1; let __v = t_114; __nm_push("strata.kernel.settings.schema_change_effects", &mut __t, __v); __t };
t_116 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_117 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_70)) };
t_118 = k_std_map_insert_7ede08ac_u(t_116, v_6.f_3, x_69, t_117);
t_119 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: x_115, f_2: x_111, f_3: t_118, f_4: v_6.f_4 };
r_121 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_119)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_120: Arc<String>;
v_120 = __f0;
r_121 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C1(v_120)) };
}
_ => {
__nm_trap();
}
}
}
r_241 = r_121;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
let mut v_122: Tstrata_types_SettingId;
let mut t_123: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>;
let mut t_124: Tstd_Option_dc91a3d8;
let mut r_126: u64;
let mut x_127: u64;
let mut t_128: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>;
let mut x_129: Tstd_Map_e27ac76d;
let mut t_130: Tstrata_types_SettingLevel;
let mut t_131: Arc<String>;
let mut t_132: Tstrata_types_EventBody;
let mut x_133: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_134: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>;
let mut t_135: u8;
let mut r_143: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_144: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>;
let mut t_145: Tstd_Option_ac72a09a;
let mut t_146: Tstd_Map_f6a619d7;
let mut t_147: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>;
let mut t_148: u8;
let mut r_150: Tstd_Set_d0358b3b;
let mut t_151: Tstd_Tuple5_e5fdf935;
v_122 = __f0;
t_123 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_124 = k_std_map_get_9c42037d_u(t_123, v_6.f_2.clone(), v_122.clone());
{ let __nm_s = t_124;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_126 = k_strata_kernel_settings_tenant_revision_e2978f36_u(a0.clone(), v_122.clone());
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
let mut v_125: u64;
v_125 = __f0;
r_126 = v_125;
}
_ => {
__nm_trap();
}
}
}
x_127 = (r_126).wrapping_add(1u64);
t_128 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
x_129 = k_std_map_insert_29616172_u(t_128, v_6.f_2, v_122.clone(), x_127);
t_130 = k_strata_kernel_settings_schema_change_eff_ad8477e8_u_k94dd7790();
t_131 = a0.f_0.f_0.clone();
t_132 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C7(v_122.clone(), t_130, t_131)) };
x_133 = { let mut __t = v_6.f_1; let __v = t_132; __nm_push("strata.kernel.settings.schema_change_effects", &mut __t, __v); __t };
t_134 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_135 = k_std_set_has_518234f8_u(t_134, v_6.f_4.clone(), v_122.clone());
if (t_135) != 0 {
r_143 = v_6.f_0;
} else {
let mut t_136: Arc<Vec<Tstrata_types_SettingOverride>>;
let mut t_137: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_139: u64;
let mut t_140: u64;
t_136 = k_strata_kernel_settings_overrides_of_40b54414_u(a0, v_122.clone());
t_137 = v_6.f_0;
t_139 = 0u64;
t_140 = (t_136.len() as u64);
'l_L_141: loop {
__nm_tick("strata.kernel.settings.schema_change_effects");
let mut t_138: Tstrata_types_SettingOverride;
let mut t_142: Tstrata_types_DeltaOp;
if ((((t_139) >= (t_140)) as u8)) != 0 {
break 'l_L_141;
} else {
}
t_138 = t_136[__nm_ix(t_139)].clone();
t_142 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C6(t_138.f_0, t_138.f_1, t_138.f_2)) };
{ let __v = t_142; __nm_push("strata.kernel.settings.schema_change_effects", &mut t_137, __v); }
t_139 = (t_139).wrapping_add(1u64);
}
r_143 = t_137;
}
t_144 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_145 = k_strata_kernel_settings_schema_change_eff_ad8477e8_u_kdd162fa7();
t_146 = k_std_map_insert_7ede08ac_u(t_144, v_6.f_3, v_122.clone(), t_145);
t_147 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_148 = k_std_set_has_518234f8_u(t_147, v_6.f_4.clone(), v_122.clone());
if (t_148) != 0 {
r_150 = v_6.f_4;
} else {
let mut t_149: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>;
t_149 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
r_150 = k_std_set_insert_b2ba1b2d_u(t_149, v_6.f_4, v_122);
}
t_151 = Tstd_Tuple5_e5fdf935 { f_0: r_143, f_1: x_133, f_2: x_129, f_3: t_146, f_4: r_150 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_151)) };
}
_ => {
let mut t_9: Tstd_Tuple5_e5fdf935;
t_9 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_9)) };
}
}
}
r_243 = r_241;
return r_243;
}

pub fn k_strata_kernel_settings_schema_change_eff_ad8477e8_u_o1(mut v_244: Tstd_Tuple5_e5fdf935) -> Tstrata_types_Result_7e8a13cb {
let mut t_245: Arc<Vec<Tstd_Tuple2_b1f478a3>>;
let mut t_246: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_248: u64;
let mut t_249: u64;
let mut t_252: Tstrata_kernel_settings_SchemaEffects;
let mut r_254: Tstrata_types_Result_7e8a13cb;
t_245 = k_std_map_entries_25629316(v_244.f_2);
t_246 = v_244.f_0;
t_248 = 0u64;
t_249 = (t_245.len() as u64);
'l_L_250: loop {
__nm_tick("strata.kernel.settings.schema_change_effects");
let mut t_247: Tstd_Tuple2_b1f478a3;
let mut t_251: Tstrata_types_DeltaOp;
if ((((t_248) >= (t_249)) as u8)) != 0 {
break 'l_L_250;
} else {
}
t_247 = t_245[__nm_ix(t_248)].clone();
t_251 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C7(t_247.f_0, t_247.f_1)) };
{ let __v = t_251; __nm_push("strata.kernel.settings.schema_change_effects", &mut t_246, __v); }
t_248 = (t_248).wrapping_add(1u64);
}
t_252 = Tstrata_kernel_settings_SchemaEffects { f_0: t_246, f_1: v_244.f_1 };
r_254 = Tstrata_types_Result_7e8a13cb { v: Arc::new(__nm_Tstrata_types_Result_7e8a13cb::C0(t_252)) };
return r_254;
}

pub fn k_strata_kernel_settings_tenant_revision_e2978f36_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_SettingId) -> u64 {
let mut r_5: u64;
{ let __nm_s = a0.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f1560149::C0 => {
r_5 = 0u64;
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
let mut v_0: Tstrata_types_SettingValues;
let mut t_1: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>;
let mut t_2: Tstd_Option_dc91a3d8;
let mut r_4: u64;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_2 = k_std_map_get_9c42037d_u(t_1, v_0.f_1, a1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_4 = 0u64;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
let mut v_3: u64;
v_3 = __f0;
r_4 = v_3;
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
return r_5;
}

pub fn k_strata_kernel_settings_view_argument_pro_ad5724a0_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SettingId) -> Tstd_Option_ac72a09a {
return k_strata_kernel_definitions_setting_refere_52ff3485_u(a0, a1);
}

pub fn k_strata_kernel_transition_Draft_reject_11a534ca_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_ErrorKind, mut a2: Arc<String>) -> Tstrata_types_DomainError {
let mut t_1: Arc<dyn Fn(Tstrata_types_Check) -> u8>;
let mut x_2: u8;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut x_6: Arc<String>;
let mut r_8: Arc<Vec<Tstrata_types_Check>>;
let mut x_9: Arc<Vec<Tstrata_types_Check>>;
let mut t_10: Tstrata_types_DomainError;
t_1 = { (Arc::new(move |_a0: Tstrata_types_Check| -> u8 { k_strata_kernel_transition_Draft_reject_11a534ca_u_l_0(_a0) }) as Arc<dyn Fn(Tstrata_types_Check) -> u8>) };
x_2 = k_std_array_all_18fb828a_u(t_1, a0.f_6.clone());
t_3 = k_strata_kernel_transition_Draft_reject_11a534ca_u_k6cf94d41();
t_4 = k_strata_kernel_debug_types_ErrorKind_76831db8(a1.clone());
t_5 = k_strata_kernel_transition_snake_case_e1b9ced2(t_4);
x_6 = __nm_cat(t_3, &*{t_5});
if (x_2) != 0 {
let mut t_7: Tstrata_types_Check;
t_7 = k_strata_kernel_intent_Check_fail_a37ca752_u(x_6, a2.clone());
r_8 = { let mut __t = a0.f_6; let __v = t_7; __nm_push("strata.kernel.transition.Draft.reject", &mut __t, __v); __t };
} else {
r_8 = a0.f_6;
}
x_9 = r_8;
t_10 = k_strata_kernel_intent_DomainError_new_996df661_u(a1, a2);
return k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_10, x_9);
}

fn k_strata_kernel_transition_Draft_reject_11a534ca_u_k6cf94d41__nm_init() -> Arc<String> {
return Arc::new(String::from("intent:"));
}

pub fn k_strata_kernel_transition_Draft_reject_11a534ca_u_k6cf94d41() -> Arc<String> { __nm_konst(14708495718145934019u64, "k_strata_kernel_transition_Draft_reject_11a534ca_u_k6cf94d41", k_strata_kernel_transition_Draft_reject_11a534ca_u_k6cf94d41__nm_init) }

pub fn k_strata_kernel_transition_Draft_reject_11a534ca_u_l_0(mut a0: Tstrata_types_Check) -> u8 {
return a0.f_1;
}

pub fn k_strata_kernel_transition_assess_changes__4a28f3b6_u(mut a0: Big, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>, mut a2: Tstd_Tuple3_a2a81e51) -> Arc<Vec<Tstd_Tuple5_c2e1e322>> {
'l_tail: loop {
__nm_tick("strata.kernel.transition.assess_changes/loop0");
let mut t_0: u8;
let mut r_26: Arc<Vec<Tstd_Tuple5_c2e1e322>>;
t_0 = __nm_ble(a0.clone(), a2.f_0.clone());
if (t_0) != 0 {
r_26 = a2.f_2;
} else {
let mut t_1: Big;
let mut x_2: Tstrata_types_SchemaChange;
let mut x_3: Tstrata_kernel_dependencies_ChangeClass;
let mut x_4: Tstrata_kernel_dependencies_Footprint;
let mut r_5: u8;
let mut x_6: u8;
let mut r_9: Tstd_Option_feeb1bd6;
let mut x_10: Tstd_Option_feeb1bd6;
let mut r_15: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut x_16: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut x_17: Tstd_Tuple2_19b4253f;
let mut r_25: Arc<Vec<Tstd_Tuple5_c2e1e322>>;
t_1 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(a2.f_0.clone(), Big::S(0i64))) | (__nm_ble(t_1, a2.f_0.clone())))) != 0 {
__nm_fail("strata.kernel.transition.assess_changes/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_2 = a1[__nm_ix(((__nm_btos(a2.f_0.clone())) as u64))].clone();
x_3 = k_strata_kernel_dependencies_classify_e5e4b57f_u(x_2.clone(), a2.f_1.clone());
x_4 = k_strata_kernel_dependencies_footprint_f71459f1_u(x_2.clone(), a2.f_1.clone());
{ let __nm_s = x_3.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_ChangeClass::C1 => {
r_5 = 1u8;
}
_ => {
r_5 = 0u8;
}
}
}
x_6 = r_5;
if (x_6) != 0 {
let mut x_7: Tstrata_kernel_dependencies_DependencyGraph;
let mut t_8: Tstd_Set_af8caed9;
x_7 = k_strata_kernel_dependencies_DependencyGra_2f45dfad(a2.f_1.clone());
t_8 = k_strata_kernel_dependencies_impact_betwee_82a95028_u(x_4.clone(), x_7.clone(), x_7.clone());
r_9 = Tstd_Option_feeb1bd6 { v: Arc::new(__nm_Tstd_Option_feeb1bd6::C1(t_8)) };
} else {
r_9 = k_strata_kernel_transition_assess_changes__4a28f3b6_u_k781525da();
}
x_10 = r_9;
if (x_6) != 0 {
let mut t_11: Tstd_Tuple2_5af82ece;
let mut r_14: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
t_11 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u(x_2.clone(), a2.f_1.clone());
{ let __nm_s = t_11.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af8d8444::C0(__f0) => {
let mut v_12: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
v_12 = __f0;
r_14 = v_12;
}
__nm_Tstrata_types_Result_af8d8444::C1(__f0) => {
r_14 = k_strata_kernel_transition_assess_changes__4a28f3b6_u_k998a151a();
}
_ => {
__nm_trap();
}
}
}
r_15 = r_14;
} else {
r_15 = k_strata_kernel_transition_assess_changes__4a28f3b6_u_k998a151a();
}
x_16 = r_15;
x_17 = k_strata_kernel_transition_apply_change_fec3a354_u(a2.f_1, x_2);
{ let __nm_s = x_17.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_18: Arc<String>;
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: Tstd_Tuple5_c2e1e322;
let mut t_22: Arc<Vec<Tstd_Tuple5_c2e1e322>>;
let mut t_23: Tstd_Tuple3_a2a81e51;
let mut tcp_a0: Big;
let mut tcp_a1: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut tcp_a2: Tstd_Tuple3_a2a81e51;
v_18 = __f0;
t_19 = Big::S(1i64);
t_20 = __nm_badd(a2.f_0, t_19);
t_21 = Tstd_Tuple5_c2e1e322 { f_0: v_18, f_1: x_3, f_2: x_4, f_3: x_10, f_4: x_16 };
t_22 = { let mut __t = a2.f_2; let __v = t_21; __nm_push("strata.kernel.transition.assess_changes/loop0", &mut __t, __v); __t };
t_23 = Tstd_Tuple3_a2a81e51 { f_0: t_20, f_1: x_17.f_1, f_2: t_22 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_23;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
r_25 = a2.f_2;
}
_ => {
__nm_trap();
}
}
}
r_26 = r_25;
}
return r_26;
}
}

fn k_strata_kernel_transition_assess_changes__4a28f3b6_u_k781525da__nm_init() -> Tstd_Option_feeb1bd6 {
return Tstd_Option_feeb1bd6 { v: Arc::new(__nm_Tstd_Option_feeb1bd6::C0) };
}

pub fn k_strata_kernel_transition_assess_changes__4a28f3b6_u_k781525da() -> Tstd_Option_feeb1bd6 { __nm_konst(128810278587741150u64, "k_strata_kernel_transition_assess_changes__4a28f3b6_u_k781525da", k_strata_kernel_transition_assess_changes__4a28f3b6_u_k781525da__nm_init) }

fn k_strata_kernel_transition_assess_changes__4a28f3b6_u_k998a151a__nm_init() -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> {
return Arc::new(Vec::<Tstrata_kernel_dependencies_DependentId>::new());
}

pub fn k_strata_kernel_transition_assess_changes__4a28f3b6_u_k998a151a() -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> { __nm_konst(6685531572720725055u64, "k_strata_kernel_transition_assess_changes__4a28f3b6_u_k998a151a", k_strata_kernel_transition_assess_changes__4a28f3b6_u_k998a151a__nm_init) }

pub fn k_strata_kernel_transition_assess_changes_d7975aed_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>, mut a2: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_kernel_dependencies_Assessment>> {
let mut x_0: Big;
let mut x_1: Tstrata_kernel_dependencies_DependencyGraph;
let mut x_2: Tstrata_kernel_dependencies_DependencyGraph;
let mut x_3: Arc<Vec<Tstd_Tuple4_6e012bfc>>;
let mut t_4: Big;
let mut t_5: Arc<Vec<Tstd_Tuple5_c2e1e322>>;
let mut t_6: Tstd_Tuple3_a2a81e51;
let mut x_7: Arc<Vec<Tstd_Tuple5_c2e1e322>>;
let mut t_12: Arc<dyn Fn(Tstd_Tuple5_c2e1e322) -> Tstrata_kernel_dependencies_Assessment>;
let mut t_13: Arc<Vec<Tstrata_kernel_dependencies_Assessment>>;
let mut t_14: u64;
let mut t_15: u64;
x_0 = __nm_bofu((((a1.len() as u64)) as u128));
x_1 = k_strata_kernel_dependencies_DependencyGra_2f45dfad(a0.clone());
x_2 = k_strata_kernel_dependencies_DependencyGra_2f45dfad(a2);
x_3 = k_strata_kernel_dependencies_bound_between_02c538fa_u(x_1, x_2);
t_4 = Big::S(0i64);
t_5 = k_strata_kernel_transition_assess_changes_d7975aed_u_k0279c9cb();
t_6 = Tstd_Tuple3_a2a81e51 { f_0: t_4, f_1: a0, f_2: t_5 };
x_7 = k_strata_kernel_transition_assess_changes__4a28f3b6_u(x_0, a1, t_6);
t_12 = { let __c0 = x_3; (Arc::new(move |_a0: Tstd_Tuple5_c2e1e322| -> Tstrata_kernel_dependencies_Assessment { k_strata_kernel_transition_assess_changes_d7975aed_u_l_8(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple5_c2e1e322) -> Tstrata_kernel_dependencies_Assessment>) };
t_13 = Arc::new(Vec::<Tstrata_kernel_dependencies_Assessment>::new());
t_14 = 0u64;
t_15 = (x_7.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.transition.assess_changes");
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
{ let __v = (&*(t_12.clone()))(x_7[__nm_ix(t_14)].clone()); __nm_push("strata.kernel.transition.assess_changes", &mut t_13, __v); }
t_14 = (t_14).wrapping_add(1u64);
}
return t_13;
}

fn k_strata_kernel_transition_assess_changes_d7975aed_u_k0279c9cb__nm_init() -> Arc<Vec<Tstd_Tuple5_c2e1e322>> {
return Arc::new(Vec::<Tstd_Tuple5_c2e1e322>::new());
}

pub fn k_strata_kernel_transition_assess_changes_d7975aed_u_k0279c9cb() -> Arc<Vec<Tstd_Tuple5_c2e1e322>> { __nm_konst(12871789368534083485u64, "k_strata_kernel_transition_assess_changes_d7975aed_u_k0279c9cb", k_strata_kernel_transition_assess_changes_d7975aed_u_k0279c9cb__nm_init) }

pub fn k_strata_kernel_transition_assess_changes_d7975aed_u_l_8(mut cp_9: Arc<Vec<Tstd_Tuple4_6e012bfc>>, mut a0: Tstd_Tuple5_c2e1e322) -> Tstrata_kernel_dependencies_Assessment {
let mut r_11: Tstd_Set_af8caed9;
{ let __nm_s = a0.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_feeb1bd6::C0 => {
r_11 = k_strata_kernel_dependencies_impact_over_f4c4006d_u(a0.f_2.clone(), cp_9);
}
__nm_Tstd_Option_feeb1bd6::C1(__f0) => {
let mut v_10: Tstd_Set_af8caed9;
v_10 = __f0;
r_11 = v_10;
}
_ => {
__nm_trap();
}
}
}
return Tstrata_kernel_dependencies_Assessment { f_0: a0.f_2, f_1: a0.f_4, f_2: a0.f_0, f_3: a0.f_1, f_4: r_11 };
}

fn k_strata_kernel_transition_change_schema_546d09e2_u_k04c66f33__nm_init() -> Tstrata_kernel_rules_Subject {
let mut t_0: Tstd_Option_f8e46209;
let mut t_1: Tstd_Option_f8e46209;
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_1 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
return Tstrata_kernel_rules_Subject { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k04c66f33() -> Tstrata_kernel_rules_Subject { __nm_konst(7063619219762192735u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k04c66f33", k_strata_kernel_transition_change_schema_546d09e2_u_k04c66f33__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_k0fce97e9__nm_init() -> Arc<String> {
return Arc::new(String::from(" existing record(s) would not conform to the new schema"));
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k0fce97e9() -> Arc<String> { __nm_konst(1163955232488613769u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k0fce97e9", k_strata_kernel_transition_change_schema_546d09e2_u_k0fce97e9__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_k10390f98__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C17) };
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k10390f98() -> Tstrata_types_ErrorKind { __nm_konst(13954171272965080190u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k10390f98", k_strata_kernel_transition_change_schema_546d09e2_u_k10390f98__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_k109aa0cb__nm_init() -> Arc<String> {
return Arc::new(String::from("existing:"));
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k109aa0cb() -> Arc<String> { __nm_konst(16088275138111016427u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k109aa0cb", k_strata_kernel_transition_change_schema_546d09e2_u_k109aa0cb__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_k1dd8cd8b__nm_init() -> Arc<String> {
return Arc::new(String::from("schema:change"));
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k1dd8cd8b() -> Arc<String> { __nm_konst(7058640623930121179u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k1dd8cd8b", k_strata_kernel_transition_change_schema_546d09e2_u_k1dd8cd8b__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_k22411295__nm_init() -> Arc<String> {
return Arc::new(String::from(" is a breaking change that reaches "));
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k22411295() -> Arc<String> { __nm_konst(7184860728676327225u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k22411295", k_strata_kernel_transition_change_schema_546d09e2_u_k22411295__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_k24b84f7d__nm_init() -> Arc<String> {
return Arc::new(String::from("schema:impact"));
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k24b84f7d() -> Arc<String> { __nm_konst(606348049651744727u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k24b84f7d", k_strata_kernel_transition_change_schema_546d09e2_u_k24b84f7d__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_k2caacd65__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k2caacd65() -> Arc<String> { __nm_konst(1777078359959364925u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k2caacd65", k_strata_kernel_transition_change_schema_546d09e2_u_k2caacd65__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_k2eb9f904__nm_init() -> Arc<String> {
return Arc::new(String::from(" rewritten"));
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k2eb9f904() -> Arc<String> { __nm_konst(6875426725796236165u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k2eb9f904", k_strata_kernel_transition_change_schema_546d09e2_u_k2eb9f904__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_k3a688f71__nm_init() -> Arc<String> {
return Arc::new(String::from(" end (MIG-599)"));
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k3a688f71() -> Arc<String> { __nm_konst(2568511652111191849u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k3a688f71", k_strata_kernel_transition_change_schema_546d09e2_u_k3a688f71__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_k3c24f330__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k3c24f330() -> Arc<String> { __nm_konst(3564998233696277280u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k3c24f330", k_strata_kernel_transition_change_schema_546d09e2_u_k3c24f330__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_k44434619__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k44434619() -> Arc<String> { __nm_konst(13143758882024001776u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k44434619", k_strata_kernel_transition_change_schema_546d09e2_u_k44434619__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_k448edf67__nm_init() -> Tstrata_kernel_dependencies_ChangeClass {
return Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k448edf67() -> Tstrata_kernel_dependencies_ChangeClass { __nm_konst(12119106660450550548u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k448edf67", k_strata_kernel_transition_change_schema_546d09e2_u_k448edf67__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_k4b90ab18__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C19) };
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k4b90ab18() -> Tstrata_types_ErrorKind { __nm_konst(4610954031151875234u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k4b90ab18", k_strata_kernel_transition_change_schema_546d09e2_u_k4b90ab18__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_k52e51145__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C4) };
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k52e51145() -> Tstrata_types_Action { __nm_konst(3681368543267132232u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k52e51145", k_strata_kernel_transition_change_schema_546d09e2_u_k52e51145__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_k59974dd2__nm_init() -> Arc<String> {
return Arc::new(String::from("schema:projection"));
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k59974dd2() -> Arc<String> { __nm_konst(8974297736710279209u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k59974dd2", k_strata_kernel_transition_change_schema_546d09e2_u_k59974dd2__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_k6cab0826__nm_init() -> Arc<String> {
return Arc::new(String::from("/"));
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k6cab0826() -> Arc<String> { __nm_konst(4534913194875513824u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k6cab0826", k_strata_kernel_transition_change_schema_546d09e2_u_k6cab0826__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_k6ec3807f__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k6ec3807f() -> Arc<Vec<Arc<String>>> { __nm_konst(14790690467260304244u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k6ec3807f", k_strata_kernel_transition_change_schema_546d09e2_u_k6ec3807f__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_k79cb8dd3__nm_init() -> Arc<String> {
return Arc::new(String::from("schema:rewrite"));
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k79cb8dd3() -> Arc<String> { __nm_konst(12915204366666685425u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k79cb8dd3", k_strata_kernel_transition_change_schema_546d09e2_u_k79cb8dd3__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_k7f0aca79__nm_init() -> Arc<String> {
return Arc::new(String::from(" is pinned and reads through the projection"));
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k7f0aca79() -> Arc<String> { __nm_konst(16429605282612157870u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k7f0aca79", k_strata_kernel_transition_change_schema_546d09e2_u_k7f0aca79__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_k8a3320c3__nm_init() -> Arc<String> {
return Arc::new(String::from("schema is at version "));
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k8a3320c3() -> Arc<String> { __nm_konst(4734427328836450882u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k8a3320c3", k_strata_kernel_transition_change_schema_546d09e2_u_k8a3320c3__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_k8cf8c652__nm_init() -> Arc<String> {
return Arc::new(String::from("no changes given"));
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k8cf8c652() -> Arc<String> { __nm_konst(12628186231009809933u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k8cf8c652", k_strata_kernel_transition_change_schema_546d09e2_u_k8cf8c652__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_k8e2fc33a__nm_init() -> Arc<String> {
return Arc::new(String::from(" (MIG-597)"));
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k8e2fc33a() -> Arc<String> { __nm_konst(725649688831987863u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k8e2fc33a", k_strata_kernel_transition_change_schema_546d09e2_u_k8e2fc33a__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_k9316ee07__nm_init() -> Arc<String> {
return Arc::new(String::from("schema:pin"));
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k9316ee07() -> Arc<String> { __nm_konst(310713239770203996u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k9316ee07", k_strata_kernel_transition_change_schema_546d09e2_u_k9316ee07__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_k9330554f__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C18) };
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k9330554f() -> Tstrata_types_ErrorKind { __nm_konst(14822931832798707336u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k9330554f", k_strata_kernel_transition_change_schema_546d09e2_u_k9330554f__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_k99728a03__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k99728a03() -> Arc<String> { __nm_konst(14784829478594386373u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k99728a03", k_strata_kernel_transition_change_schema_546d09e2_u_k99728a03__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_k9bb0b03d__nm_init() -> Tstd_Option_ccceeea5 {
return Tstd_Option_ccceeea5 { v: Arc::new(__nm_Tstd_Option_ccceeea5::C0) };
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k9bb0b03d() -> Tstd_Option_ccceeea5 { __nm_konst(4239234367223926510u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k9bb0b03d", k_strata_kernel_transition_change_schema_546d09e2_u_k9bb0b03d__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_ka044cf29__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_ka044cf29() -> Tstd_Option_ac72a09a { __nm_konst(17769670470476431782u64, "k_strata_kernel_transition_change_schema_546d09e2_u_ka044cf29", k_strata_kernel_transition_change_schema_546d09e2_u_ka044cf29__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_ka05330cb__nm_init() -> Arc<String> {
return Arc::new(String::from("; "));
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_ka05330cb() -> Arc<String> { __nm_konst(4638437414320800035u64, "k_strata_kernel_transition_change_schema_546d09e2_u_ka05330cb", k_strata_kernel_transition_change_schema_546d09e2_u_ka05330cb__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_ka64de63e__nm_init() -> Arc<String> {
return Arc::new(String::from(" changes in one schema change is more than the maximum of "));
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_ka64de63e() -> Arc<String> { __nm_konst(15610544943965712319u64, "k_strata_kernel_transition_change_schema_546d09e2_u_ka64de63e", k_strata_kernel_transition_change_schema_546d09e2_u_ka64de63e__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_kb7ab5b43__nm_init() -> Arc<String> {
return Arc::new(String::from(" has no left inverse (MIG-557), so it is not projected and waits until the pins of "));
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_kb7ab5b43() -> Arc<String> { __nm_konst(3191015196006086313u64, "k_strata_kernel_transition_change_schema_546d09e2_u_kb7ab5b43", k_strata_kernel_transition_change_schema_546d09e2_u_kb7ab5b43__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_kb9d1f113__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_kb9d1f113() -> Tstrata_types_ErrorKind { __nm_konst(8311686288218960871u64, "k_strata_kernel_transition_change_schema_546d09e2_u_kb9d1f113", k_strata_kernel_transition_change_schema_546d09e2_u_kb9d1f113__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_kbaa8faa5__nm_init() -> Tstrata_types_ExistingData {
return Tstrata_types_ExistingData { v: Arc::new(__nm_Tstrata_types_ExistingData::C0) };
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_kbaa8faa5() -> Tstrata_types_ExistingData { __nm_konst(7074650952336629776u64, "k_strata_kernel_transition_change_schema_546d09e2_u_kbaa8faa5", k_strata_kernel_transition_change_schema_546d09e2_u_kbaa8faa5__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_kbc2bf57d__nm_init() -> Arc<String> {
return Arc::new(String::from(": decode undoes encode on the stored values"));
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_kbc2bf57d() -> Arc<String> { __nm_konst(16094905865747469467u64, "k_strata_kernel_transition_change_schema_546d09e2_u_kbc2bf57d", k_strata_kernel_transition_change_schema_546d09e2_u_kbc2bf57d__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_kbd3715f2__nm_init() -> Tstrata_types_Resource {
return Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C2) };
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_kbd3715f2() -> Tstrata_types_Resource { __nm_konst(4092366414973851175u64, "k_strata_kernel_transition_change_schema_546d09e2_u_kbd3715f2", k_strata_kernel_transition_change_schema_546d09e2_u_kbd3715f2__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_kc7b3f099__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_kc7b3f099() -> Arc<String> { __nm_konst(11618675690621061247u64, "k_strata_kernel_transition_change_schema_546d09e2_u_kc7b3f099", k_strata_kernel_transition_change_schema_546d09e2_u_kc7b3f099__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_kd6e9b9c6__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_kd6e9b9c6() -> Tstrata_types_ErrorKind { __nm_konst(14166702089727554115u64, "k_strata_kernel_transition_change_schema_546d09e2_u_kd6e9b9c6", k_strata_kernel_transition_change_schema_546d09e2_u_kd6e9b9c6__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_kebc2b400__nm_init() -> Arc<String> {
return Arc::new(String::from(": no projection: "));
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_kebc2b400() -> Arc<String> { __nm_konst(2221618960116323720u64, "k_strata_kernel_transition_change_schema_546d09e2_u_kebc2b400", k_strata_kernel_transition_change_schema_546d09e2_u_kebc2b400__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_kfc5d6611__nm_init() -> Arc<String> {
return Arc::new(String::from(" is still bound to what the change removes or replaces"));
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_kfc5d6611() -> Arc<String> { __nm_konst(7804212510422262978u64, "k_strata_kernel_transition_change_schema_546d09e2_u_kfc5d6611", k_strata_kernel_transition_change_schema_546d09e2_u_kfc5d6611__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_kfd8869ff__nm_init() -> Arc<String> {
return Arc::new(String::from(", reaches "));
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_kfd8869ff() -> Arc<String> { __nm_konst(14941746767340245543u64, "k_strata_kernel_transition_change_schema_546d09e2_u_kfd8869ff", k_strata_kernel_transition_change_schema_546d09e2_u_kfd8869ff__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_kffc89e86__nm_init() -> Arc<String> {
return Arc::new(String::from("schema:class"));
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_kffc89e86() -> Arc<String> { __nm_konst(11739982640682208665u64, "k_strata_kernel_transition_change_schema_546d09e2_u_kffc89e86", k_strata_kernel_transition_change_schema_546d09e2_u_kffc89e86__nm_init) }

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_l_166(mut cp_167: Tstrata_kernel_evolution_PinBook, mut a0: Tstrata_kernel_dependencies_DependentId) -> u8 {
return k_strata_kernel_evolution_PinBook_is_pinne_251ff849_u(cp_167, a0);
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_l_172(mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<String> {
return k_strata_kernel_dependencies_DependentId_d_e324a192(a0);
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_l_186(mut cp_187: Tstrata_kernel_evolution_PinBook, mut a0: Tstrata_kernel_dependencies_DependentId) -> u8 {
return k_strata_kernel_evolution_PinBook_is_pinne_251ff849_u(cp_187, a0);
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_l_192(mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<String> {
return k_strata_kernel_dependencies_DependentId_d_e324a192(a0);
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_l_251(mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<String> {
return k_strata_kernel_dependencies_DependentId_d_e324a192(a0);
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_l_267(mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<String> {
return k_strata_kernel_dependencies_DependentId_d_e324a192(a0);
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_l_414(mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<String> {
return k_strata_kernel_dependencies_DependentId_d_e324a192(a0);
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_l_574(mut cp_575: Tstrata_types_FieldId, mut a0: Tstrata_types_Record) -> Tstrata_types_Value {
return k_strata_kernel_state_Record_get_4ef205d7_u(a0, cp_575);
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_l_624(mut a0: Arc<String>) -> Tstrata_types_Check {
let mut t_625: Arc<String>;
t_625 = k_strata_kernel_transition_change_schema_546d09e2_u_k1dd8cd8b();
return k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_625, a0);
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_l_641(mut a0: Tstrata_kernel_transition_Violation) -> Tstd_Tuple2_da862ef4 {
return Tstd_Tuple2_da862ef4 { f_0: a0.f_0, f_1: a0.f_1 };
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_o1(mut v_9: Tstrata_types_SchemaVersion, mut x_8: Tstrata_types_SchemaVersion) -> Tstd_Option_ac72a09a {
let mut t_10: u8;
let mut t_11: u8;
let mut r_21: Tstd_Option_ac72a09a;
let mut r_22: Tstd_Option_ac72a09a;
t_10 = k_strata_types_SchemaVersion_eq_e65f4111_u(v_9.clone(), x_8.clone());
t_11 = ((t_10) ^ (1u8));
if (t_11) != 0 {
let mut t_12: Arc<String>;
let mut t_13: Big;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Big;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
t_12 = k_strata_kernel_transition_change_schema_546d09e2_u_k8a3320c3();
t_13 = __nm_bofu(((x_8.f_0) as u128));
t_14 = __nm_bdec(t_13);
t_15 = k_strata_kernel_transition_change_schema_546d09e2_u_k2caacd65();
t_16 = __nm_bofu(((v_9.f_0) as u128));
t_17 = __nm_bdec(t_16);
t_18 = __nm_cat(t_15, &*{t_17});
t_19 = __nm_cat(t_14, &*{t_18});
t_20 = __nm_cat(t_12, &*{t_19});
r_21 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_20)) };
} else {
r_21 = k_strata_kernel_transition_change_schema_546d09e2_u_ka044cf29();
}
r_22 = r_21;
return r_22;
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_o11(mut v_238: Tstd_Tuple3_4d7ab815, mut x_6: Arc<Vec<Tstrata_types_SchemaChange>>, mut v_241: Tstrata_kernel_transition_Migration, mut a5: Tstrata_kernel_evolution_PinBook, mut a1: Tstrata_kernel_rules_Lookup, mut a4: Tstrata_types_ExistingData) -> Tstd_Tuple3_181949d9 {
let mut t_242: Tstrata_types_TenantState;
let mut x_243: Arc<Vec<Tstrata_kernel_dependencies_Assessment>>;
let mut t_244: Tstrata_kernel_transition_Draft;
let mut t_246: u64;
let mut t_247: u64;
let mut x_292: Tstrata_kernel_transition_Draft;
let mut t_293: Tstrata_kernel_transition_Draft;
let mut t_295: u64;
let mut t_296: u64;
let mut x_312: Tstrata_kernel_transition_Draft;
let mut t_313: Big;
let mut x_314: Big;
let mut x_315: Big;
let mut t_316: i64;
let mut t_317: i64;
let mut t_318: u8;
let mut r_319: Big;
let mut t_320: Arc<Vec<Big>>;
let mut t_321: Arc<Vec<Arc<String>>>;
let mut t_322: Tstd_Tuple2_676a67dc;
let mut t_323: Tstd_Tuple2_676a67dc;
let mut t_325: u64;
let mut t_326: u64;
let mut t_439: Big;
let mut t_440: Big;
let mut t_441: u8;
let mut t_442: u8;
let mut r_863: Tstd_Tuple3_181949d9;
let mut r_869: Tstd_Tuple3_181949d9;
t_242 = v_238.f_2.f_0.clone();
x_243 = k_strata_kernel_transition_assess_changes_d7975aed_u(t_242.f_5, x_6.clone(), v_241.f_0.clone());
t_244 = v_238.f_2;
t_246 = 0u64;
t_247 = (x_243.len() as u64);
'l_L_248: loop {
__nm_tick("strata.kernel.transition.change_schema");
let mut t_245: Tstrata_kernel_dependencies_Assessment;
let mut t_249: Arc<String>;
let mut t_250: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_252: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>>;
let mut t_253: Arc<Vec<Arc<String>>>;
let mut t_254: u64;
let mut t_255: u64;
let mut t_257: Big;
let mut t_258: Big;
let mut t_259: u8;
let mut r_289: Arc<String>;
let mut t_290: Tstrata_types_Check;
let mut t_291: Arc<Vec<Tstrata_types_Check>>;
if ((((t_246) >= (t_247)) as u8)) != 0 {
break 'l_L_248;
} else {
}
t_245 = x_243[__nm_ix(t_246)].clone();
t_249 = k_strata_kernel_transition_change_schema_546d09e2_u_kffc89e86();
t_250 = k_std_set_elements_1e0e2f82(t_245.f_4.clone());
t_252 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<String> { k_strata_kernel_transition_change_schema_546d09e2_u_l_251(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>>) };
t_253 = Arc::new(Vec::<Arc<String>>::new());
t_254 = 0u64;
t_255 = (t_250.len() as u64);
'l_L_256: loop {
__nm_tick("strata.kernel.transition.change_schema");
if ((((t_254) >= (t_255)) as u8)) != 0 {
break 'l_L_256;
} else {
}
{ let __v = (&*(t_252.clone()))(t_250[__nm_ix(t_254)].clone()); __nm_push("strata.kernel.transition.change_schema", &mut t_253, __v); }
t_254 = (t_254).wrapping_add(1u64);
}
t_257 = __nm_bofu(((({t_253}.len() as u64)) as u128));
t_258 = Big::S(0i64);
t_259 = k_std_eq_int_724c01e3_u(t_257, t_258);
if (t_259) != 0 {
let mut t_260: Arc<String>;
let mut t_261: Arc<String>;
let mut t_262: Arc<String>;
t_260 = k_strata_kernel_transition_change_schema_546d09e2_u_k44434619();
t_261 = k_strata_kernel_dependencies_ChangeClass_n_6e857d2e(t_245.f_3);
t_262 = __nm_cat(t_260, &*{t_261});
r_289 = __nm_cat(t_245.f_2, &*{t_262});
} else {
r_289 = k_strata_kernel_transition_change_schema_546d09e2_u_o12(t_245);
}
t_290 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_249, r_289);
t_291 = { let mut __t = t_244.f_6; let __v = t_290; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_244 = Tstrata_kernel_transition_Draft { f_0: t_244.f_0, f_1: t_244.f_1, f_2: t_244.f_2, f_3: t_244.f_3, f_4: t_244.f_4, f_5: t_244.f_5, f_6: t_291, f_7: t_244.f_7 };
t_246 = (t_246).wrapping_add(1u64);
}
x_292 = t_244;
t_293 = x_292;
t_295 = 0u64;
t_296 = (x_243.len() as u64);
'l_L_297: loop {
__nm_tick("strata.kernel.transition.change_schema");
let mut t_294: Tstrata_kernel_dependencies_Assessment;
let mut t_298: Tstrata_kernel_transition_Draft;
let mut t_300: u64;
let mut t_301: u64;
if ((((t_295) >= (t_296)) as u8)) != 0 {
break 'l_L_297;
} else {
}
t_294 = x_243[__nm_ix(t_295)].clone();
t_298 = t_293;
t_300 = 0u64;
t_301 = (t_294.f_1.len() as u64);
'l_L_302: loop {
__nm_tick("strata.kernel.transition.change_schema");
let mut t_299: Tstrata_kernel_dependencies_DependentId;
let mut t_303: Arc<String>;
let mut t_304: Arc<String>;
let mut t_305: Arc<String>;
let mut t_306: Arc<String>;
let mut t_307: Arc<String>;
let mut t_308: Arc<String>;
let mut t_309: Arc<String>;
let mut t_310: Tstrata_types_Check;
let mut t_311: Arc<Vec<Tstrata_types_Check>>;
if ((((t_300) >= (t_301)) as u8)) != 0 {
break 'l_L_302;
} else {
}
t_299 = t_294.f_1[__nm_ix(t_300)].clone();
t_303 = k_strata_kernel_transition_change_schema_546d09e2_u_k79cb8dd3();
t_304 = k_strata_kernel_transition_change_schema_546d09e2_u_k44434619();
t_305 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_299);
t_306 = k_strata_kernel_transition_change_schema_546d09e2_u_k2eb9f904();
t_307 = __nm_cat(t_305, &*{t_306});
t_308 = __nm_cat(t_304, &*{t_307});
t_309 = __nm_cat(t_294.f_2.clone(), &*{t_308});
t_310 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_303, t_309);
t_311 = { let mut __t = t_298.f_6; let __v = t_310; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_298 = Tstrata_kernel_transition_Draft { f_0: t_298.f_0, f_1: t_298.f_1, f_2: t_298.f_2, f_3: t_298.f_3, f_4: t_298.f_4, f_5: t_298.f_5, f_6: t_311, f_7: t_298.f_7 };
t_300 = (t_300).wrapping_add(1u64);
}
t_293 = t_298;
t_295 = (t_295).wrapping_add(1u64);
}
x_312 = t_293;
t_313 = Big::S(0i64);
x_314 = __nm_bofu((((x_6.len() as u64)) as u128));
x_315 = __nm_bofu((((x_243.len() as u64)) as u128));
if (((__nm_blt(x_314.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_314.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_316 = ((__nm_btos(x_314.clone())) as i64);
if (((__nm_blt(x_315.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_315.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_317 = ((__nm_btos(x_315.clone())) as i64);
t_318 = (((t_316) < (t_317)) as u8);
if (t_318) != 0 {
r_319 = x_314;
} else {
r_319 = x_315;
}
t_320 = k_std_array_range_b5e8a0dd_u(t_313, r_319);
t_321 = k_strata_kernel_transition_change_schema_546d09e2_u_k6ec3807f();
t_322 = Tstd_Tuple2_676a67dc { f_0: x_312, f_1: t_321 };
t_323 = t_322;
t_325 = 0u64;
t_326 = (t_320.len() as u64);
'l_L_327: loop {
__nm_tick("strata.kernel.transition.change_schema");
let mut t_324: Big;
let mut t_328: Big;
let mut t_329: Tstrata_kernel_dependencies_Assessment;
let mut t_330: Tstrata_kernel_dependencies_ChangeClass;
let mut t_331: u8;
let mut t_332: Big;
let mut t_333: Tstrata_kernel_dependencies_Assessment;
let mut t_334: Big;
let mut t_335: Big;
let mut t_336: u8;
let mut t_337: u8;
let mut t_338: u8;
let mut r_438: Tstd_Tuple2_676a67dc;
if ((((t_325) >= (t_326)) as u8)) != 0 {
break 'l_L_327;
} else {
}
t_324 = t_320[__nm_ix(t_325)].clone();
t_328 = __nm_bofu((((x_243.len() as u64)) as u128));
if (((__nm_blt(t_324.clone(), Big::S(0i64))) | (__nm_ble(t_328, t_324.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_329 = x_243[__nm_ix(((__nm_btos(t_324.clone())) as u64))].clone();
t_330 = k_strata_kernel_transition_change_schema_546d09e2_u_k448edf67();
t_331 = k_strata_kernel_dependencies_ChangeClass_e_2838fd95_u(t_329.f_3, t_330);
t_332 = __nm_bofu((((x_243.len() as u64)) as u128));
if (((__nm_blt(t_324.clone(), Big::S(0i64))) | (__nm_ble(t_332, t_324.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_333 = x_243[__nm_ix(((__nm_btos(t_324.clone())) as u64))].clone();
t_334 = k_std_set_size_103f45ab(t_333.f_4);
t_335 = Big::S(0i64);
t_336 = k_std_eq_int_724c01e3_u(t_334, t_335);
t_337 = ((t_336) ^ (1u8));
t_338 = ((t_331) & (t_337));
if (t_338) != 0 {
r_438 = k_strata_kernel_transition_change_schema_546d09e2_u_o13(x_6.clone(), t_324, x_243.clone(), t_323, a5.clone());
} else {
r_438 = Tstd_Tuple2_676a67dc { f_0: t_323.f_0, f_1: t_323.f_1 };
}
t_323 = r_438;
t_325 = (t_325).wrapping_add(1u64);
}
t_439 = __nm_bofu((((t_323.f_1.len() as u64)) as u128));
t_440 = Big::S(0i64);
t_441 = k_std_eq_int_724c01e3_u(t_439, t_440);
t_442 = ((t_441) ^ (1u8));
if (t_442) != 0 {
r_863 = k_strata_kernel_transition_change_schema_546d09e2_u_o16(t_323, a5);
} else {
r_863 = k_strata_kernel_transition_change_schema_546d09e2_u_o17(x_6, x_243, t_323, a1, a5, v_241, a4);
}
r_869 = r_863;
return r_869;
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_o12(mut t_245: Tstrata_kernel_dependencies_Assessment) -> Arc<String> {
let mut t_263: Arc<String>;
let mut t_264: Arc<String>;
let mut t_265: Arc<String>;
let mut t_266: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_268: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>>;
let mut t_269: Arc<Vec<Arc<String>>>;
let mut t_270: u64;
let mut t_271: u64;
let mut t_273: Tstd_Option_ac72a09a;
let mut t_274: Tstd_Option_ac72a09a;
let mut t_276: u64;
let mut t_277: u64;
let mut r_285: Arc<String>;
let mut t_286: Arc<String>;
let mut t_287: Arc<String>;
let mut t_288: Arc<String>;
let mut r_289: Arc<String>;
t_263 = k_strata_kernel_transition_change_schema_546d09e2_u_k44434619();
t_264 = k_strata_kernel_dependencies_ChangeClass_n_6e857d2e(t_245.f_3);
t_265 = k_strata_kernel_transition_change_schema_546d09e2_u_kfd8869ff();
t_266 = k_std_set_elements_1e0e2f82(t_245.f_4);
t_268 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<String> { k_strata_kernel_transition_change_schema_546d09e2_u_l_267(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>>) };
t_269 = Arc::new(Vec::<Arc<String>>::new());
t_270 = 0u64;
t_271 = (t_266.len() as u64);
'l_L_272: loop {
__nm_tick("strata.kernel.transition.change_schema");
if ((((t_270) >= (t_271)) as u8)) != 0 {
break 'l_L_272;
} else {
}
{ let __v = (&*(t_268.clone()))(t_266[__nm_ix(t_270)].clone()); __nm_push("strata.kernel.transition.change_schema", &mut t_269, __v); }
t_270 = (t_270).wrapping_add(1u64);
}
t_273 = k_strata_kernel_transition_change_schema_546d09e2_u_ka044cf29();
t_274 = t_273;
t_276 = 0u64;
t_277 = (t_269.len() as u64);
'l_L_278: loop {
__nm_tick("strata.kernel.transition.change_schema");
let mut t_275: Arc<String>;
let mut r_283: Tstd_Option_ac72a09a;
if ((((t_276) >= (t_277)) as u8)) != 0 {
break 'l_L_278;
} else {
}
t_275 = t_269[__nm_ix(t_276)].clone();
{ let __nm_s = t_274;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_283 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_275)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_279: Arc<String>;
let mut t_280: Arc<String>;
let mut t_281: Arc<String>;
let mut t_282: Arc<String>;
v_279 = __f0;
t_280 = k_strata_kernel_transition_change_schema_546d09e2_u_k3c24f330();
t_281 = __nm_cat(t_280, &*{t_275});
t_282 = __nm_cat(v_279, &*{t_281});
r_283 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_282)) };
}
_ => {
__nm_trap();
}
}
}
t_274 = r_283;
t_276 = (t_276).wrapping_add(1u64);
}
{ let __nm_s = t_274;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_285 = k_strata_kernel_transition_change_schema_546d09e2_u_k99728a03();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_284: Arc<String>;
v_284 = __f0;
r_285 = v_284;
}
_ => {
__nm_trap();
}
}
}
t_286 = __nm_cat(t_265, &*{r_285});
t_287 = __nm_cat(t_264, &*{t_286});
t_288 = __nm_cat(t_263, &*{t_287});
r_289 = __nm_cat(t_245.f_2, &*{t_288});
return r_289;
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_o13(mut x_6: Arc<Vec<Tstrata_types_SchemaChange>>, mut t_324: Big, mut x_243: Arc<Vec<Tstrata_kernel_dependencies_Assessment>>, mut t_323: Tstd_Tuple2_676a67dc, mut a5: Tstrata_kernel_evolution_PinBook) -> Tstd_Tuple2_676a67dc {
let mut t_339: Big;
let mut t_340: Tstrata_types_SchemaChange;
let mut t_341: Big;
let mut t_342: Tstrata_kernel_dependencies_Assessment;
let mut t_343: Tstrata_types_Context;
let mut t_344: Tstrata_kernel_evolution_Verdict;
let mut r_437: Tstd_Tuple2_676a67dc;
let mut r_438: Tstd_Tuple2_676a67dc;
t_339 = __nm_bofu((((x_6.len() as u64)) as u128));
if (((__nm_blt(t_324.clone(), Big::S(0i64))) | (__nm_ble(t_339, t_324.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_340 = {x_6}[__nm_ix(((__nm_btos(t_324.clone())) as u64))].clone();
t_341 = __nm_bofu((((x_243.len() as u64)) as u128));
if (((__nm_blt(t_324.clone(), Big::S(0i64))) | (__nm_ble(t_341, t_324.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_342 = x_243[__nm_ix(((__nm_btos(t_324.clone())) as u64))].clone();
t_343 = t_323.f_0.f_1.clone();
t_344 = k_strata_kernel_evolution_decide_breaking_605bc9a0_u(t_340, t_342, a5.clone(), t_343.f_3);
{ let __nm_s = t_344;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_evolution_Verdict::C0 => {
r_437 = k_strata_kernel_transition_change_schema_546d09e2_u_o14(x_243, t_324, t_323);
}
__nm_Tstrata_kernel_evolution_Verdict::C1(__f0) => {
let mut v_364: Arc<String>;
v_364 = __f0;
r_437 = k_strata_kernel_transition_change_schema_546d09e2_u_o15(a5, x_243, t_324, t_323, v_364);
}
_ => {
__nm_trap();
}
}
}
r_438 = r_437;
return r_438;
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_o14(mut x_243: Arc<Vec<Tstrata_kernel_dependencies_Assessment>>, mut t_324: Big, mut t_323: Tstd_Tuple2_676a67dc) -> Tstd_Tuple2_676a67dc {
let mut t_345: Big;
let mut t_346: Tstrata_kernel_dependencies_Assessment;
let mut t_347: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_348: Tstrata_kernel_transition_Draft;
let mut t_350: u64;
let mut t_351: u64;
let mut r_437: Tstd_Tuple2_676a67dc;
t_345 = __nm_bofu((((x_243.len() as u64)) as u128));
if (((__nm_blt(t_324.clone(), Big::S(0i64))) | (__nm_ble(t_345, t_324.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_346 = x_243[__nm_ix(((__nm_btos(t_324.clone())) as u64))].clone();
t_347 = k_std_set_elements_1e0e2f82(t_346.f_4);
t_348 = t_323.f_0;
t_350 = 0u64;
t_351 = (t_347.len() as u64);
'l_L_352: loop {
__nm_tick("strata.kernel.transition.change_schema");
let mut t_349: Tstrata_kernel_dependencies_DependentId;
let mut t_353: Arc<String>;
let mut t_354: Big;
let mut t_355: Tstrata_kernel_dependencies_Assessment;
let mut t_356: Arc<String>;
let mut t_357: Arc<String>;
let mut t_358: Arc<String>;
let mut t_359: Arc<String>;
let mut t_360: Arc<String>;
let mut t_361: Arc<String>;
let mut t_362: Tstrata_types_Check;
let mut t_363: Arc<Vec<Tstrata_types_Check>>;
if ((((t_350) >= (t_351)) as u8)) != 0 {
break 'l_L_352;
} else {
}
t_349 = t_347[__nm_ix(t_350)].clone();
t_353 = k_strata_kernel_transition_change_schema_546d09e2_u_k9316ee07();
t_354 = __nm_bofu((((x_243.len() as u64)) as u128));
if (((__nm_blt(t_324.clone(), Big::S(0i64))) | (__nm_ble(t_354, t_324.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_355 = x_243[__nm_ix(((__nm_btos(t_324.clone())) as u64))].clone();
t_356 = k_strata_kernel_transition_change_schema_546d09e2_u_k44434619();
t_357 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_349);
t_358 = k_strata_kernel_transition_change_schema_546d09e2_u_k7f0aca79();
t_359 = __nm_cat(t_357, &*{t_358});
t_360 = __nm_cat(t_356, &*{t_359});
t_361 = __nm_cat(t_355.f_2, &*{t_360});
t_362 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_353, t_361);
t_363 = { let mut __t = t_348.f_6; let __v = t_362; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_348 = Tstrata_kernel_transition_Draft { f_0: t_348.f_0, f_1: t_348.f_1, f_2: t_348.f_2, f_3: t_348.f_3, f_4: t_348.f_4, f_5: t_348.f_5, f_6: t_363, f_7: t_348.f_7 };
t_350 = (t_350).wrapping_add(1u64);
}
r_437 = Tstd_Tuple2_676a67dc { f_0: t_348, f_1: t_323.f_1 };
return r_437;
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_o15(mut a5: Tstrata_kernel_evolution_PinBook, mut x_243: Arc<Vec<Tstrata_kernel_dependencies_Assessment>>, mut t_324: Big, mut t_323: Tstd_Tuple2_676a67dc, mut v_364: Arc<String>) -> Tstd_Tuple2_676a67dc {
let mut t_365: Big;
let mut t_366: Big;
let mut t_367: u8;
let mut t_368: u8;
let mut r_436: Tstd_Tuple2_676a67dc;
let mut r_437: Tstd_Tuple2_676a67dc;
t_365 = k_std_map_size_4fa37540(a5.f_1);
t_366 = Big::S(0i64);
t_367 = k_std_eq_int_724c01e3_u(t_365, t_366);
t_368 = ((t_367) ^ (1u8));
if (t_368) != 0 {
let mut t_369: Big;
let mut t_370: Tstrata_kernel_dependencies_Assessment;
let mut t_371: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_372: Tstrata_kernel_transition_Draft;
let mut t_374: u64;
let mut t_375: u64;
let mut t_388: Arc<Vec<Arc<String>>>;
t_369 = __nm_bofu((((x_243.len() as u64)) as u128));
if (((__nm_blt(t_324.clone(), Big::S(0i64))) | (__nm_ble(t_369, t_324.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_370 = x_243[__nm_ix(((__nm_btos(t_324.clone())) as u64))].clone();
t_371 = k_std_set_elements_1e0e2f82(t_370.f_4);
t_372 = t_323.f_0;
t_374 = 0u64;
t_375 = (t_371.len() as u64);
'l_L_376: loop {
__nm_tick("strata.kernel.transition.change_schema");
let mut t_373: Tstrata_kernel_dependencies_DependentId;
let mut t_377: Arc<String>;
let mut t_378: Big;
let mut t_379: Tstrata_kernel_dependencies_Assessment;
let mut t_380: Arc<String>;
let mut t_381: Arc<String>;
let mut t_382: Arc<String>;
let mut t_383: Arc<String>;
let mut t_384: Arc<String>;
let mut t_385: Arc<String>;
let mut t_386: Tstrata_types_Check;
let mut t_387: Arc<Vec<Tstrata_types_Check>>;
if ((((t_374) >= (t_375)) as u8)) != 0 {
break 'l_L_376;
} else {
}
t_373 = t_371[__nm_ix(t_374)].clone();
t_377 = k_strata_kernel_transition_change_schema_546d09e2_u_k24b84f7d();
t_378 = __nm_bofu((((x_243.len() as u64)) as u128));
if (((__nm_blt(t_324.clone(), Big::S(0i64))) | (__nm_ble(t_378, t_324.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_379 = x_243[__nm_ix(((__nm_btos(t_324.clone())) as u64))].clone();
t_380 = k_strata_kernel_transition_change_schema_546d09e2_u_k44434619();
t_381 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_373);
t_382 = k_strata_kernel_transition_change_schema_546d09e2_u_kfc5d6611();
t_383 = __nm_cat(t_381, &*{t_382});
t_384 = __nm_cat(t_380, &*{t_383});
t_385 = __nm_cat(t_379.f_2, &*{t_384});
t_386 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_377, t_385);
t_387 = { let mut __t = t_372.f_6; let __v = t_386; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_372 = Tstrata_kernel_transition_Draft { f_0: t_372.f_0, f_1: t_372.f_1, f_2: t_372.f_2, f_3: t_372.f_3, f_4: t_372.f_4, f_5: t_372.f_5, f_6: t_387, f_7: t_372.f_7 };
t_374 = (t_374).wrapping_add(1u64);
}
t_388 = { let mut __t = t_323.f_1; let __v = v_364; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
r_436 = Tstd_Tuple2_676a67dc { f_0: t_372, f_1: t_388 };
} else {
let mut t_389: Big;
let mut t_390: Tstrata_kernel_dependencies_Assessment;
let mut t_391: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_392: Tstrata_kernel_transition_Draft;
let mut t_394: u64;
let mut t_395: u64;
let mut t_408: Big;
let mut t_409: Tstrata_kernel_dependencies_Assessment;
let mut t_410: Arc<String>;
let mut t_411: Big;
let mut t_412: Tstrata_kernel_dependencies_Assessment;
let mut t_413: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_415: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>>;
let mut t_416: Arc<Vec<Arc<String>>>;
let mut t_417: u64;
let mut t_418: u64;
let mut t_420: Tstd_Option_ac72a09a;
let mut t_421: Tstd_Option_ac72a09a;
let mut t_423: u64;
let mut t_424: u64;
let mut r_432: Arc<String>;
let mut t_433: Arc<String>;
let mut t_434: Arc<String>;
let mut t_435: Arc<Vec<Arc<String>>>;
t_389 = __nm_bofu((((x_243.len() as u64)) as u128));
if (((__nm_blt(t_324.clone(), Big::S(0i64))) | (__nm_ble(t_389, t_324.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_390 = x_243[__nm_ix(((__nm_btos(t_324.clone())) as u64))].clone();
t_391 = k_std_set_elements_1e0e2f82(t_390.f_4);
t_392 = t_323.f_0;
t_394 = 0u64;
t_395 = (t_391.len() as u64);
'l_L_396: loop {
__nm_tick("strata.kernel.transition.change_schema");
let mut t_393: Tstrata_kernel_dependencies_DependentId;
let mut t_397: Arc<String>;
let mut t_398: Big;
let mut t_399: Tstrata_kernel_dependencies_Assessment;
let mut t_400: Arc<String>;
let mut t_401: Arc<String>;
let mut t_402: Arc<String>;
let mut t_403: Arc<String>;
let mut t_404: Arc<String>;
let mut t_405: Arc<String>;
let mut t_406: Tstrata_types_Check;
let mut t_407: Arc<Vec<Tstrata_types_Check>>;
if ((((t_394) >= (t_395)) as u8)) != 0 {
break 'l_L_396;
} else {
}
t_393 = t_391[__nm_ix(t_394)].clone();
t_397 = k_strata_kernel_transition_change_schema_546d09e2_u_k24b84f7d();
t_398 = __nm_bofu((((x_243.len() as u64)) as u128));
if (((__nm_blt(t_324.clone(), Big::S(0i64))) | (__nm_ble(t_398, t_324.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_399 = x_243[__nm_ix(((__nm_btos(t_324.clone())) as u64))].clone();
t_400 = k_strata_kernel_transition_change_schema_546d09e2_u_k44434619();
t_401 = k_strata_kernel_dependencies_DependentId_d_e324a192(t_393);
t_402 = k_strata_kernel_transition_change_schema_546d09e2_u_kfc5d6611();
t_403 = __nm_cat(t_401, &*{t_402});
t_404 = __nm_cat(t_400, &*{t_403});
t_405 = __nm_cat(t_399.f_2, &*{t_404});
t_406 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_397, t_405);
t_407 = { let mut __t = t_392.f_6; let __v = t_406; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_392 = Tstrata_kernel_transition_Draft { f_0: t_392.f_0, f_1: t_392.f_1, f_2: t_392.f_2, f_3: t_392.f_3, f_4: t_392.f_4, f_5: t_392.f_5, f_6: t_407, f_7: t_392.f_7 };
t_394 = (t_394).wrapping_add(1u64);
}
t_408 = __nm_bofu((((x_243.len() as u64)) as u128));
if (((__nm_blt(t_324.clone(), Big::S(0i64))) | (__nm_ble(t_408, t_324.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_409 = x_243[__nm_ix(((__nm_btos(t_324.clone())) as u64))].clone();
t_410 = k_strata_kernel_transition_change_schema_546d09e2_u_k22411295();
t_411 = __nm_bofu((((x_243.len() as u64)) as u128));
if (((__nm_blt(t_324.clone(), Big::S(0i64))) | (__nm_ble(t_411, t_324.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_412 = {x_243}[__nm_ix(((__nm_btos(t_324)) as u64))].clone();
t_413 = k_std_set_elements_1e0e2f82(t_412.f_4);
t_415 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<String> { k_strata_kernel_transition_change_schema_546d09e2_u_l_414(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>>) };
t_416 = Arc::new(Vec::<Arc<String>>::new());
t_417 = 0u64;
t_418 = (t_413.len() as u64);
'l_L_419: loop {
__nm_tick("strata.kernel.transition.change_schema");
if ((((t_417) >= (t_418)) as u8)) != 0 {
break 'l_L_419;
} else {
}
{ let __v = (&*(t_415.clone()))(t_413[__nm_ix(t_417)].clone()); __nm_push("strata.kernel.transition.change_schema", &mut t_416, __v); }
t_417 = (t_417).wrapping_add(1u64);
}
t_420 = k_strata_kernel_transition_change_schema_546d09e2_u_ka044cf29();
t_421 = t_420;
t_423 = 0u64;
t_424 = (t_416.len() as u64);
'l_L_425: loop {
__nm_tick("strata.kernel.transition.change_schema");
let mut t_422: Arc<String>;
let mut r_430: Tstd_Option_ac72a09a;
if ((((t_423) >= (t_424)) as u8)) != 0 {
break 'l_L_425;
} else {
}
t_422 = t_416[__nm_ix(t_423)].clone();
{ let __nm_s = t_421;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_430 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_422)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_426: Arc<String>;
let mut t_427: Arc<String>;
let mut t_428: Arc<String>;
let mut t_429: Arc<String>;
v_426 = __f0;
t_427 = k_strata_kernel_transition_change_schema_546d09e2_u_k3c24f330();
t_428 = __nm_cat(t_427, &*{t_422});
t_429 = __nm_cat(v_426, &*{t_428});
r_430 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_429)) };
}
_ => {
__nm_trap();
}
}
}
t_421 = r_430;
t_423 = (t_423).wrapping_add(1u64);
}
{ let __nm_s = t_421;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_432 = k_strata_kernel_transition_change_schema_546d09e2_u_k99728a03();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_431: Arc<String>;
v_431 = __f0;
r_432 = v_431;
}
_ => {
__nm_trap();
}
}
}
t_433 = __nm_cat(t_410, &*{r_432});
t_434 = __nm_cat(t_409.f_2, &*{t_433});
t_435 = { let mut __t = t_323.f_1; let __v = t_434; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
r_436 = Tstd_Tuple2_676a67dc { f_0: t_392, f_1: t_435 };
}
r_437 = r_436;
return r_437;
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_o16(mut t_323: Tstd_Tuple2_676a67dc, mut a5: Tstrata_kernel_evolution_PinBook) -> Tstd_Tuple3_181949d9 {
let mut t_443: Tstrata_types_ErrorKind;
let mut t_444: Tstd_Option_ac72a09a;
let mut t_445: Tstd_Option_ac72a09a;
let mut t_447: u64;
let mut t_448: u64;
let mut r_456: Arc<String>;
let mut t_457: Tstrata_types_DomainError;
let mut t_458: Tstrata_types_Result_a3dd50c8;
let mut r_863: Tstd_Tuple3_181949d9;
t_443 = k_strata_kernel_transition_change_schema_546d09e2_u_k9330554f();
t_444 = k_strata_kernel_transition_change_schema_546d09e2_u_ka044cf29();
t_445 = t_444;
t_447 = 0u64;
t_448 = (t_323.f_1.len() as u64);
'l_L_449: loop {
__nm_tick("strata.kernel.transition.change_schema");
let mut t_446: Arc<String>;
let mut r_454: Tstd_Option_ac72a09a;
if ((((t_447) >= (t_448)) as u8)) != 0 {
break 'l_L_449;
} else {
}
t_446 = t_323.f_1[__nm_ix(t_447)].clone();
{ let __nm_s = t_445;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_454 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_446)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_450: Arc<String>;
let mut t_451: Arc<String>;
let mut t_452: Arc<String>;
let mut t_453: Arc<String>;
v_450 = __f0;
t_451 = k_strata_kernel_transition_change_schema_546d09e2_u_ka05330cb();
t_452 = __nm_cat(t_451, &*{t_446});
t_453 = __nm_cat(v_450, &*{t_452});
r_454 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_453)) };
}
_ => {
__nm_trap();
}
}
}
t_445 = r_454;
t_447 = (t_447).wrapping_add(1u64);
}
{ let __nm_s = t_445;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_456 = k_strata_kernel_transition_change_schema_546d09e2_u_k99728a03();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_455: Arc<String>;
v_455 = __f0;
r_456 = v_455;
}
_ => {
__nm_trap();
}
}
}
t_457 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_323.f_0.clone(), t_443, r_456);
t_458 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_457)) };
r_863 = Tstd_Tuple3_181949d9 { f_0: t_458, f_1: t_323.f_0, f_2: a5 };
return r_863;
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_o17(mut x_6: Arc<Vec<Tstrata_types_SchemaChange>>, mut x_243: Arc<Vec<Tstrata_kernel_dependencies_Assessment>>, mut t_323: Tstd_Tuple2_676a67dc, mut a1: Tstrata_kernel_rules_Lookup, mut a5: Tstrata_kernel_evolution_PinBook, mut v_241: Tstrata_kernel_transition_Migration, mut a4: Tstrata_types_ExistingData) -> Tstd_Tuple3_181949d9 {
let mut t_459: Big;
let mut x_460: Big;
let mut x_461: Big;
let mut t_462: i64;
let mut t_463: i64;
let mut t_464: u8;
let mut r_465: Big;
let mut t_466: Arc<Vec<Big>>;
let mut t_467: Tstrata_types_Result_d1342142;
let mut t_468: Tstrata_types_Result_d1342142;
let mut t_470: u64;
let mut t_471: u64;
let mut r_862: Tstd_Tuple3_181949d9;
let mut r_863: Tstd_Tuple3_181949d9;
t_459 = Big::S(0i64);
x_460 = __nm_bofu((((x_6.len() as u64)) as u128));
x_461 = __nm_bofu((((x_243.len() as u64)) as u128));
if (((__nm_blt(x_460.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_460.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_462 = ((__nm_btos(x_460.clone())) as i64);
if (((__nm_blt(x_461.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_461.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_463 = ((__nm_btos(x_461.clone())) as i64);
t_464 = (((t_462) < (t_463)) as u8);
if (t_464) != 0 {
r_465 = x_460;
} else {
r_465 = x_461;
}
t_466 = k_std_array_range_b5e8a0dd_u(t_459, r_465);
t_467 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(t_323.f_0.clone())) };
t_468 = t_467;
t_470 = 0u64;
t_471 = (t_466.len() as u64);
'l_L_472: loop {
__nm_tick("strata.kernel.transition.change_schema");
let mut t_469: Big;
let mut r_619: Tstrata_types_Result_d1342142;
if ((((t_470) >= (t_471)) as u8)) != 0 {
break 'l_L_472;
} else {
}
t_469 = t_466[__nm_ix(t_470)].clone();
{ let __nm_s = t_468;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d1342142::C0(__f0) => {
let mut v_473: Tstrata_kernel_transition_Draft;
v_473 = __f0;
r_619 = k_strata_kernel_transition_change_schema_546d09e2_u_o18(x_6.clone(), t_469, x_243.clone(), a1.clone(), v_473);
}
__nm_Tstrata_types_Result_d1342142::C1(__f0) => {
let mut v_618: Tstrata_types_DomainError;
v_618 = __f0;
r_619 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C1(v_618)) };
}
_ => {
__nm_trap();
}
}
}
t_468 = r_619;
t_470 = (t_470).wrapping_add(1u64);
}
{ let __nm_s = t_468;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d1342142::C0(__f0) => {
let mut v_620: Tstrata_kernel_transition_Draft;
v_620 = __f0;
r_862 = k_strata_kernel_transition_change_schema_546d09e2_u_o19(a5, x_6, x_243, v_620, v_241, a4, a1);
}
__nm_Tstrata_types_Result_d1342142::C1(__f0) => {
let mut v_860: Tstrata_types_DomainError;
let mut t_861: Tstrata_types_Result_a3dd50c8;
v_860 = __f0;
t_861 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_860)) };
r_862 = Tstd_Tuple3_181949d9 { f_0: t_861, f_1: t_323.f_0, f_2: a5 };
}
_ => {
__nm_trap();
}
}
}
r_863 = r_862;
return r_863;
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_o18(mut x_6: Arc<Vec<Tstrata_types_SchemaChange>>, mut t_469: Big, mut x_243: Arc<Vec<Tstrata_kernel_dependencies_Assessment>>, mut a1: Tstrata_kernel_rules_Lookup, mut v_473: Tstrata_kernel_transition_Draft) -> Tstrata_types_Result_d1342142 {
let mut t_474: Big;
let mut t_475: Tstrata_types_SchemaChange;
let mut r_617: Tstrata_types_Result_d1342142;
let mut r_619: Tstrata_types_Result_d1342142;
t_474 = __nm_bofu((((x_6.len() as u64)) as u128));
if (((__nm_blt(t_469.clone(), Big::S(0i64))) | (__nm_ble(t_474, t_469.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_475 = {x_6}[__nm_ix(((__nm_btos(t_469.clone())) as u64))].clone();
{ let __nm_s = t_475;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
let mut v_555: Tstrata_types_ObjectTypeId;
let mut v_556: Tstrata_types_FieldId;
let mut v_558: Tstrata_types_Expr;
let mut v_559: Tstrata_types_Expr;
let mut t_561: Big;
let mut t_562: Tstrata_kernel_dependencies_Assessment;
let mut t_563: Tstrata_kernel_dependencies_ChangeClass;
let mut t_564: u8;
let mut t_565: Big;
let mut t_566: Tstrata_kernel_dependencies_Assessment;
let mut t_567: Big;
let mut t_568: Big;
let mut t_569: u8;
let mut t_570: u8;
let mut t_571: u8;
let mut r_609: Tstrata_types_Result_d1342142;
v_555 = __f0;
v_556 = __f1;
v_558 = __f3;
v_559 = __f4;
t_561 = __nm_bofu((((x_243.len() as u64)) as u128));
if (((__nm_blt(t_469.clone(), Big::S(0i64))) | (__nm_ble(t_561, t_469.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_562 = x_243[__nm_ix(((__nm_btos(t_469.clone())) as u64))].clone();
t_563 = k_strata_kernel_transition_change_schema_546d09e2_u_k448edf67();
t_564 = k_strata_kernel_dependencies_ChangeClass_e_2838fd95_u(t_562.f_3, t_563);
t_565 = __nm_bofu((((x_243.len() as u64)) as u128));
if (((__nm_blt(t_469.clone(), Big::S(0i64))) | (__nm_ble(t_565, t_469.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_566 = x_243[__nm_ix(((__nm_btos(t_469.clone())) as u64))].clone();
t_567 = k_std_set_size_103f45ab(t_566.f_4);
t_568 = Big::S(0i64);
t_569 = k_std_eq_int_724c01e3_u(t_567, t_568);
t_570 = ((t_569) ^ (1u8));
t_571 = ((t_564) & (t_570));
if (t_571) != 0 {
let mut t_572: Tstrata_types_Result_ead41353;
let mut r_608: Tstrata_types_Result_d1342142;
t_572 = k_strata_kernel_rules_Lookup_all_of_217610a1_u(a1, v_555);
{ let __nm_s = t_572;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_573: Arc<Vec<Tstrata_types_Record>>;
let mut t_576: Arc<dyn Fn(Tstrata_types_Record) -> Tstrata_types_Value>;
let mut t_577: Arc<Vec<Tstrata_types_Value>>;
let mut t_578: u64;
let mut t_579: u64;
let mut t_581: Tstrata_types_Timestamp;
let mut t_582: Tstrata_types_Result_6525f067;
let mut r_606: Tstrata_types_Result_d1342142;
v_573 = __f0;
t_576 = { let __c0 = v_556; (Arc::new(move |_a0: Tstrata_types_Record| -> Tstrata_types_Value { k_strata_kernel_transition_change_schema_546d09e2_u_l_574(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstrata_types_Value>) };
t_577 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_578 = 0u64;
t_579 = (v_573.len() as u64);
'l_L_580: loop {
__nm_tick("strata.kernel.transition.change_schema");
if ((((t_578) >= (t_579)) as u8)) != 0 {
break 'l_L_580;
} else {
}
{ let __v = (&*(t_576.clone()))(v_573[__nm_ix(t_578)].clone()); __nm_push("strata.kernel.transition.change_schema", &mut t_577, __v); }
t_578 = (t_578).wrapping_add(1u64);
}
t_581 = v_473.f_1.f_3.clone();
t_582 = k_strata_kernel_evolution_check_left_inver_db68cab7_u(v_558, v_559, t_577, t_581);
{ let __nm_s = t_582;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_584: Arc<String>;
let mut t_585: Big;
let mut t_586: Tstrata_kernel_dependencies_Assessment;
let mut t_587: Arc<String>;
let mut t_588: Arc<String>;
let mut t_589: Tstrata_types_Check;
let mut t_590: Arc<Vec<Tstrata_types_Check>>;
let mut t_591: Tstrata_kernel_transition_Draft;
t_584 = k_strata_kernel_transition_change_schema_546d09e2_u_k59974dd2();
t_585 = __nm_bofu((((x_243.len() as u64)) as u128));
if (((__nm_blt(t_469.clone(), Big::S(0i64))) | (__nm_ble(t_585, t_469.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_586 = {x_243}[__nm_ix(((__nm_btos(t_469)) as u64))].clone();
t_587 = k_strata_kernel_transition_change_schema_546d09e2_u_kbc2bf57d();
t_588 = __nm_cat(t_586.f_2, &*{t_587});
t_589 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_584, t_588);
t_590 = { let mut __t = v_473.f_6; let __v = t_589; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_591 = Tstrata_kernel_transition_Draft { f_0: v_473.f_0, f_1: v_473.f_1, f_2: v_473.f_2, f_3: v_473.f_3, f_4: v_473.f_4, f_5: v_473.f_5, f_6: t_590, f_7: v_473.f_7 };
r_606 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(t_591)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_592: Arc<String>;
let mut t_593: Arc<String>;
let mut t_594: Tstrata_types_Check;
let mut t_595: Arc<Vec<Tstrata_types_Check>>;
let mut t_596: Tstrata_kernel_transition_Draft;
let mut t_597: Tstrata_types_ErrorKind;
let mut t_598: Big;
let mut t_599: Tstrata_kernel_dependencies_Assessment;
let mut t_600: Arc<String>;
let mut t_601: Arc<String>;
let mut t_602: Arc<String>;
let mut t_603: Arc<String>;
let mut t_604: Arc<String>;
let mut t_605: Tstrata_types_DomainError;
v_592 = __f0;
t_593 = k_strata_kernel_transition_change_schema_546d09e2_u_k59974dd2();
t_594 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_593, v_592.clone());
t_595 = { let mut __t = v_473.f_6; let __v = t_594; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_596 = Tstrata_kernel_transition_Draft { f_0: v_473.f_0, f_1: v_473.f_1, f_2: v_473.f_2, f_3: v_473.f_3, f_4: v_473.f_4, f_5: v_473.f_5, f_6: t_595, f_7: v_473.f_7 };
t_597 = k_strata_kernel_transition_change_schema_546d09e2_u_k9330554f();
t_598 = __nm_bofu((((x_243.len() as u64)) as u128));
if (((__nm_blt(t_469.clone(), Big::S(0i64))) | (__nm_ble(t_598, t_469.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_599 = {x_243}[__nm_ix(((__nm_btos(t_469)) as u64))].clone();
t_600 = k_strata_kernel_transition_change_schema_546d09e2_u_kebc2b400();
t_601 = k_strata_kernel_transition_change_schema_546d09e2_u_k8e2fc33a();
t_602 = __nm_cat(v_592, &*{t_601});
t_603 = __nm_cat(t_600, &*{t_602});
t_604 = __nm_cat(t_599.f_2, &*{t_603});
t_605 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_596, t_597, t_604);
r_606 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C1(t_605)) };
}
_ => {
__nm_trap();
}
}
}
r_608 = r_606;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_607: Tstrata_types_DomainError;
v_607 = __f0;
r_608 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C1(v_607)) };
}
_ => {
__nm_trap();
}
}
}
r_609 = r_608;
} else {
r_609 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
r_617 = r_609;
}
_ => {
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
}
}
r_619 = r_617;
return r_619;
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_o19(mut a5: Tstrata_kernel_evolution_PinBook, mut x_6: Arc<Vec<Tstrata_types_SchemaChange>>, mut x_243: Arc<Vec<Tstrata_kernel_dependencies_Assessment>>, mut v_620: Tstrata_kernel_transition_Draft, mut v_241: Tstrata_kernel_transition_Migration, mut a4: Tstrata_types_ExistingData, mut a1: Tstrata_kernel_rules_Lookup) -> Tstd_Tuple3_181949d9 {
let mut x_621: Tstrata_kernel_evolution_PinBook;
let mut t_622: Tstrata_types_Result_7e8a13cb;
let mut r_859: Tstd_Tuple3_181949d9;
let mut r_862: Tstd_Tuple3_181949d9;
x_621 = k_strata_kernel_evolution_advance_82b40373_u(a5, x_6.clone(), x_243);
t_622 = k_strata_kernel_settings_schema_change_eff_ad8477e8_u(v_620.f_0.clone(), x_6.clone());
{ let __nm_s = t_622;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7e8a13cb::C0(__f0) => {
let mut v_623: Tstrata_kernel_settings_SchemaEffects;
v_623 = __f0;
r_859 = k_strata_kernel_transition_change_schema_546d09e2_u_o20(v_241, v_620, x_6, a4, x_621, a1, v_623);
}
__nm_Tstrata_types_Result_7e8a13cb::C1(__f0) => {
let mut v_855: Arc<String>;
let mut t_856: Tstrata_types_ErrorKind;
let mut t_857: Tstrata_types_DomainError;
let mut t_858: Tstrata_types_Result_a3dd50c8;
v_855 = __f0;
t_856 = k_strata_kernel_transition_change_schema_546d09e2_u_k9330554f();
t_857 = k_strata_kernel_transition_Draft_reject_11a534ca_u(v_620.clone(), t_856, v_855);
t_858 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_857)) };
r_859 = Tstd_Tuple3_181949d9 { f_0: t_858, f_1: v_620, f_2: x_621 };
}
_ => {
__nm_trap();
}
}
}
r_862 = r_859;
return r_862;
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_o20(mut v_241: Tstrata_kernel_transition_Migration, mut v_620: Tstrata_kernel_transition_Draft, mut x_6: Arc<Vec<Tstrata_types_SchemaChange>>, mut a4: Tstrata_types_ExistingData, mut x_621: Tstrata_kernel_evolution_PinBook, mut a1: Tstrata_kernel_rules_Lookup, mut v_623: Tstrata_kernel_settings_SchemaEffects) -> Tstd_Tuple3_181949d9 {
let mut t_626: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Check>;
let mut t_627: Arc<Vec<Tstrata_types_Check>>;
let mut t_628: u64;
let mut t_629: u64;
let mut t_631: Arc<Vec<Tstrata_types_Check>>;
let mut x_632: Tstrata_kernel_transition_Draft;
let mut t_633: Tstrata_types_TenantSchema;
let mut t_634: Arc<Vec<Tstrata_types_Check>>;
let mut t_635: Arc<Vec<Tstrata_types_Check>>;
let mut x_636: Tstrata_kernel_transition_Draft;
let mut t_637: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_638: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>;
let mut t_639: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_640: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>;
let mut t_642: Arc<dyn Fn(Tstrata_kernel_transition_Violation) -> Tstd_Tuple2_da862ef4>;
let mut t_643: Arc<Vec<Tstd_Tuple2_da862ef4>>;
let mut t_644: u64;
let mut t_645: u64;
let mut x_647: Tstd_Set_b3bc1daf;
let mut x_648: Tstd_Set_b3bc1daf;
let mut t_649: Tstrata_kernel_transition_Draft;
let mut t_651: u64;
let mut t_652: u64;
let mut x_670: Tstrata_kernel_transition_Draft;
let mut t_671: Tstrata_types_ExistingData;
let mut t_672: u8;
let mut t_673: Big;
let mut t_674: Big;
let mut t_675: u8;
let mut t_676: u8;
let mut r_854: Tstd_Tuple3_181949d9;
let mut r_859: Tstd_Tuple3_181949d9;
t_626 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Check { k_strata_kernel_transition_change_schema_546d09e2_u_l_624(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Check>) };
t_627 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_628 = 0u64;
t_629 = (v_241.f_1.len() as u64);
'l_L_630: loop {
__nm_tick("strata.kernel.transition.change_schema");
if ((((t_628) >= (t_629)) as u8)) != 0 {
break 'l_L_630;
} else {
}
{ let __v = (&*(t_626.clone()))(v_241.f_1[__nm_ix(t_628)].clone()); __nm_push("strata.kernel.transition.change_schema", &mut t_627, __v); }
t_628 = (t_628).wrapping_add(1u64);
}
t_631 = k_std_array_concat_a022c4f7_u(v_620.f_6, t_627);
x_632 = Tstrata_kernel_transition_Draft { f_0: v_620.f_0, f_1: v_620.f_1, f_2: v_620.f_2, f_3: v_620.f_3, f_4: v_620.f_4, f_5: v_620.f_5, f_6: t_631, f_7: v_620.f_7 };
t_633 = x_632.f_0.f_5.clone();
t_634 = k_strata_kernel_query_plan_scan_warnings_468c5c83_u(t_633, v_241.f_0.clone(), x_6.clone());
t_635 = k_std_array_concat_a022c4f7_u(x_632.f_6, t_634);
x_636 = Tstrata_kernel_transition_Draft { f_0: x_632.f_0, f_1: x_632.f_1, f_2: x_632.f_2, f_3: x_632.f_3, f_4: x_632.f_4, f_5: x_632.f_5, f_6: t_635, f_7: x_632.f_7 };
t_637 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_638 = k_std_Tuple2_cmp_5f72b2af(t_637);
t_639 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_640 = (&*(t_638))(t_639);
t_642 = { (Arc::new(move |_a0: Tstrata_kernel_transition_Violation| -> Tstd_Tuple2_da862ef4 { k_strata_kernel_transition_change_schema_546d09e2_u_l_641(_a0) }) as Arc<dyn Fn(Tstrata_kernel_transition_Violation) -> Tstd_Tuple2_da862ef4>) };
t_643 = Arc::new(Vec::<Tstd_Tuple2_da862ef4>::new());
t_644 = 0u64;
t_645 = (v_241.f_3.len() as u64);
'l_L_646: loop {
__nm_tick("strata.kernel.transition.change_schema");
if ((((t_644) >= (t_645)) as u8)) != 0 {
break 'l_L_646;
} else {
}
{ let __v = (&*(t_642.clone()))(v_241.f_3[__nm_ix(t_644)].clone()); __nm_push("strata.kernel.transition.change_schema", &mut t_643, __v); }
t_644 = (t_644).wrapping_add(1u64);
}
x_647 = k_std_set_of_array_467b88e3_u(t_640, t_643);
x_648 = x_647;
t_649 = x_636;
t_651 = 0u64;
t_652 = (v_241.f_3.len() as u64);
'l_L_653: loop {
__nm_tick("strata.kernel.transition.change_schema");
let mut t_650: Tstrata_kernel_transition_Violation;
let mut t_654: Arc<String>;
let mut t_655: Arc<String>;
let mut t_656: Arc<String>;
let mut t_657: u64;
let mut t_658: Big;
let mut t_659: Arc<String>;
let mut t_660: Arc<String>;
let mut t_661: Arc<String>;
let mut t_662: Arc<String>;
let mut t_663: Arc<String>;
let mut t_664: Arc<String>;
let mut t_665: Arc<String>;
let mut t_666: Arc<String>;
let mut t_667: Arc<String>;
let mut t_668: Tstrata_types_Check;
let mut t_669: Arc<Vec<Tstrata_types_Check>>;
if ((((t_651) >= (t_652)) as u8)) != 0 {
break 'l_L_653;
} else {
}
t_650 = v_241.f_3[__nm_ix(t_651)].clone();
t_654 = k_strata_kernel_transition_change_schema_546d09e2_u_k109aa0cb();
t_655 = t_650.f_0.f_0;
t_656 = k_strata_kernel_transition_change_schema_546d09e2_u_k6cab0826();
t_657 = t_650.f_1.f_0;
t_658 = __nm_bofu(((t_657) as u128));
t_659 = __nm_bdec(t_658);
t_660 = k_strata_kernel_transition_change_schema_546d09e2_u_kc7b3f099();
t_661 = t_650.f_2.f_0.clone();
t_662 = __nm_cat(t_660, &*{t_661});
t_663 = __nm_cat(t_659, &*{t_662});
t_664 = __nm_cat(t_656, &*{t_663});
t_665 = __nm_cat(t_655, &*{t_664});
t_666 = __nm_cat(t_654, &*{t_665});
t_667 = t_650.f_2.f_2;
t_668 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_666, t_667);
t_669 = { let mut __t = t_649.f_6; let __v = t_668; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_649 = Tstrata_kernel_transition_Draft { f_0: t_649.f_0, f_1: t_649.f_1, f_2: t_649.f_2, f_3: t_649.f_3, f_4: t_649.f_4, f_5: t_649.f_5, f_6: t_669, f_7: t_649.f_7 };
t_651 = (t_651).wrapping_add(1u64);
}
x_670 = t_649;
t_671 = k_strata_kernel_transition_change_schema_546d09e2_u_kbaa8faa5();
t_672 = k_strata_types_ExistingData_eq_006b77ca_u(a4, t_671);
t_673 = Big::S(0i64);
t_674 = k_std_set_size_2cbcf477(x_648.clone());
t_675 = __nm_blt(t_673, t_674);
t_676 = ((t_672) & (t_675));
if (t_676) != 0 {
let mut t_677: Tstrata_types_ErrorKind;
let mut t_678: Big;
let mut t_679: Arc<String>;
let mut t_680: Arc<String>;
let mut t_681: Arc<String>;
let mut t_682: Tstrata_types_DomainError;
let mut t_683: Tstrata_types_Result_a3dd50c8;
t_677 = k_strata_kernel_transition_change_schema_546d09e2_u_k4b90ab18();
t_678 = k_std_set_size_2cbcf477(x_648);
t_679 = __nm_bdec(t_678);
t_680 = k_strata_kernel_transition_change_schema_546d09e2_u_k0fce97e9();
t_681 = __nm_cat(t_679, &*{t_680});
t_682 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_670.clone(), t_677, t_681);
t_683 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_682)) };
r_854 = Tstd_Tuple3_181949d9 { f_0: t_683, f_1: x_670, f_2: x_621 };
} else {
r_854 = k_strata_kernel_transition_change_schema_546d09e2_u_o21(a1, x_6, x_670, v_241, x_648, v_623, x_621);
}
r_859 = r_854;
return r_859;
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_o21(mut a1: Tstrata_kernel_rules_Lookup, mut x_6: Arc<Vec<Tstrata_types_SchemaChange>>, mut x_670: Tstrata_kernel_transition_Draft, mut v_241: Tstrata_kernel_transition_Migration, mut x_648: Tstd_Set_b3bc1daf, mut v_623: Tstrata_kernel_settings_SchemaEffects, mut x_621: Tstrata_kernel_evolution_PinBook) -> Tstd_Tuple3_181949d9 {
let mut t_684: Tstrata_types_Result_761ff79a;
let mut r_853: Tstd_Tuple3_181949d9;
let mut r_854: Tstd_Tuple3_181949d9;
t_684 = k_strata_kernel_object_meta_deleted_record_32b54736_u(a1.clone(), x_6.clone());
{ let __nm_s = t_684;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_761ff79a::C0(__f0) => {
let mut v_685: Tstrata_types_Result_05666df5;
v_685 = __f0;
r_853 = k_strata_kernel_transition_change_schema_546d09e2_u_o22(v_685, a1, x_6, x_670, v_241, x_648, v_623, x_621);
}
__nm_Tstrata_types_Result_761ff79a::C1(__f0) => {
let mut v_851: Tstrata_types_DomainError;
let mut t_852: Tstrata_types_Result_a3dd50c8;
v_851 = __f0;
t_852 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_851)) };
r_853 = Tstd_Tuple3_181949d9 { f_0: t_852, f_1: x_670, f_2: x_621 };
}
_ => {
__nm_trap();
}
}
}
r_854 = r_853;
return r_854;
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_o22(mut v_685: Tstrata_types_Result_05666df5, mut a1: Tstrata_kernel_rules_Lookup, mut x_6: Arc<Vec<Tstrata_types_SchemaChange>>, mut x_670: Tstrata_kernel_transition_Draft, mut v_241: Tstrata_kernel_transition_Migration, mut x_648: Tstd_Set_b3bc1daf, mut v_623: Tstrata_kernel_settings_SchemaEffects, mut x_621: Tstrata_kernel_evolution_PinBook) -> Tstd_Tuple3_181949d9 {
let mut r_850: Tstd_Tuple3_181949d9;
let mut r_853: Tstd_Tuple3_181949d9;
{ let __nm_s = v_685;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_05666df5::C0(__f0) => {
let mut v_686: Arc<Vec<Tstrata_types_Record>>;
v_686 = __f0;
r_850 = k_strata_kernel_transition_change_schema_546d09e2_u_o23(a1, x_6, x_670, v_241, x_648, v_623, v_686, x_621);
}
__nm_Tstrata_types_Result_05666df5::C1(__f0) => {
let mut v_846: Arc<String>;
let mut t_847: Tstrata_types_ErrorKind;
let mut t_848: Tstrata_types_DomainError;
let mut t_849: Tstrata_types_Result_a3dd50c8;
v_846 = __f0;
t_847 = k_strata_kernel_transition_change_schema_546d09e2_u_k4b90ab18();
t_848 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_670.clone(), t_847, v_846);
t_849 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_848)) };
r_850 = Tstd_Tuple3_181949d9 { f_0: t_849, f_1: x_670, f_2: x_621 };
}
_ => {
__nm_trap();
}
}
}
r_853 = r_850;
return r_853;
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_o23(mut a1: Tstrata_kernel_rules_Lookup, mut x_6: Arc<Vec<Tstrata_types_SchemaChange>>, mut x_670: Tstrata_kernel_transition_Draft, mut v_241: Tstrata_kernel_transition_Migration, mut x_648: Tstd_Set_b3bc1daf, mut v_623: Tstrata_kernel_settings_SchemaEffects, mut v_686: Arc<Vec<Tstrata_types_Record>>, mut x_621: Tstrata_kernel_evolution_PinBook) -> Tstd_Tuple3_181949d9 {
let mut t_687: Tstd_Option_ac72a09a;
let mut r_845: Tstd_Tuple3_181949d9;
let mut r_850: Tstd_Tuple3_181949d9;
t_687 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u(a1.f_0, x_6.clone());
{ let __nm_s = t_687;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_845 = k_strata_kernel_transition_change_schema_546d09e2_u_o24(x_670, v_241, x_648, v_623, x_6, v_686, x_621);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_841: Arc<String>;
let mut t_842: Tstrata_types_ErrorKind;
let mut t_843: Tstrata_types_DomainError;
let mut t_844: Tstrata_types_Result_a3dd50c8;
v_841 = __f0;
t_842 = k_strata_kernel_transition_change_schema_546d09e2_u_k9330554f();
t_843 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_670.clone(), t_842, v_841);
t_844 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_843)) };
r_845 = Tstd_Tuple3_181949d9 { f_0: t_844, f_1: x_670, f_2: x_621 };
}
_ => {
__nm_trap();
}
}
}
r_850 = r_845;
return r_850;
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_o24(mut x_670: Tstrata_kernel_transition_Draft, mut v_241: Tstrata_kernel_transition_Migration, mut x_648: Tstd_Set_b3bc1daf, mut v_623: Tstrata_kernel_settings_SchemaEffects, mut x_6: Arc<Vec<Tstrata_types_SchemaChange>>, mut v_686: Arc<Vec<Tstrata_types_Record>>, mut x_621: Tstrata_kernel_evolution_PinBook) -> Tstd_Tuple3_181949d9 {
let mut t_688: Tstd_Map_b4c7e4e8;
let mut t_689: Tstrata_types_Result_bf6b37d9;
let mut r_840: Tstd_Tuple3_181949d9;
let mut r_845: Tstd_Tuple3_181949d9;
t_688 = x_670.f_0.f_6.clone();
t_689 = k_strata_kernel_transition_require_an_owne_0cfe2d36_u(x_670.clone(), t_688, v_241.f_0.clone());
{ let __nm_s = t_689;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_840 = k_strata_kernel_transition_change_schema_546d09e2_u_o25(x_670, v_241, x_648, v_623, x_6, v_686, x_621);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_838: Tstrata_types_DomainError;
let mut t_839: Tstrata_types_Result_a3dd50c8;
v_838 = __f0;
t_839 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_838)) };
r_840 = Tstd_Tuple3_181949d9 { f_0: t_839, f_1: x_670, f_2: x_621 };
}
_ => {
__nm_trap();
}
}
}
r_845 = r_840;
return r_845;
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_o25(mut x_670: Tstrata_kernel_transition_Draft, mut v_241: Tstrata_kernel_transition_Migration, mut x_648: Tstd_Set_b3bc1daf, mut v_623: Tstrata_kernel_settings_SchemaEffects, mut x_6: Arc<Vec<Tstrata_types_SchemaChange>>, mut v_686: Arc<Vec<Tstrata_types_Record>>, mut x_621: Tstrata_kernel_evolution_PinBook) -> Tstd_Tuple3_181949d9 {
let mut t_691: Tstd_Map_b4c7e4e8;
let mut t_692: Tstrata_types_Result_bf6b37d9;
let mut r_837: Tstd_Tuple3_181949d9;
let mut r_840: Tstd_Tuple3_181949d9;
t_691 = x_670.f_0.f_6.clone();
t_692 = k_strata_kernel_transition_require_duties__361bdafa_u(x_670.clone(), t_691, v_241.f_0.clone());
{ let __nm_s = t_692;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_837 = k_strata_kernel_transition_change_schema_546d09e2_u_o26(v_241, x_670, x_648, v_623, x_6, v_686, x_621);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_835: Tstrata_types_DomainError;
let mut t_836: Tstrata_types_Result_a3dd50c8;
v_835 = __f0;
t_836 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_835)) };
r_837 = Tstd_Tuple3_181949d9 { f_0: t_836, f_1: x_670, f_2: x_621 };
}
_ => {
__nm_trap();
}
}
}
r_840 = r_837;
return r_840;
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_o26(mut v_241: Tstrata_kernel_transition_Migration, mut x_670: Tstrata_kernel_transition_Draft, mut x_648: Tstd_Set_b3bc1daf, mut v_623: Tstrata_kernel_settings_SchemaEffects, mut x_6: Arc<Vec<Tstrata_types_SchemaChange>>, mut v_686: Arc<Vec<Tstrata_types_Record>>, mut x_621: Tstrata_kernel_evolution_PinBook) -> Tstd_Tuple3_181949d9 {
let mut t_694: Tstrata_types_SchemaVersion;
let mut t_695: Tstrata_types_Output;
let mut t_696: Tstrata_types_Result_a3dd50c8;
let mut t_697: Tstrata_types_DeltaOp;
let mut t_698: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_699: Tstrata_kernel_transition_Draft;
let mut t_700: Tstrata_types_DeltaOp;
let mut t_701: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_702: Tstrata_kernel_transition_Draft;
let mut t_703: Tstrata_types_SchemaVersion;
let mut t_704: Big;
let mut t_705: u64;
let mut t_706: Tstrata_types_EventBody;
let mut t_707: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_708: Tstrata_kernel_transition_Draft;
let mut t_709: Tstrata_types_DeltaOp;
let mut t_710: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_711: Tstrata_kernel_transition_Draft;
let mut t_712: Tstrata_types_DeltaOp;
let mut t_713: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_714: Tstrata_kernel_transition_Draft;
let mut t_715: Tstrata_types_SchemaVersion;
let mut t_716: Big;
let mut t_717: u64;
let mut t_718: Tstrata_types_EventBody;
let mut t_719: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_720: Tstrata_kernel_transition_Draft;
let mut t_721: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_722: Tstrata_kernel_transition_Draft;
let mut t_723: Tstrata_types_DeltaOp;
let mut t_724: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_725: Tstrata_kernel_transition_Draft;
let mut t_726: Tstrata_types_DeltaOp;
let mut t_727: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_728: Tstrata_kernel_transition_Draft;
let mut t_729: Tstrata_types_SchemaVersion;
let mut t_730: Big;
let mut t_731: u64;
let mut t_732: Tstrata_types_EventBody;
let mut t_733: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_734: Tstrata_kernel_transition_Draft;
let mut t_735: Tstrata_types_DeltaOp;
let mut t_736: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_737: Tstrata_kernel_transition_Draft;
let mut t_738: Tstrata_types_DeltaOp;
let mut t_739: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_740: Tstrata_kernel_transition_Draft;
let mut t_741: Tstrata_types_SchemaVersion;
let mut t_742: Big;
let mut t_743: u64;
let mut t_744: Tstrata_types_EventBody;
let mut t_745: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_746: Tstrata_kernel_transition_Draft;
let mut t_747: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_748: Tstrata_kernel_transition_Draft;
let mut t_749: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_750: Tstrata_kernel_transition_Draft;
let mut t_751: Tstrata_types_DeltaOp;
let mut t_752: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_753: Tstrata_kernel_transition_Draft;
let mut t_754: Tstrata_types_DeltaOp;
let mut t_755: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_756: Tstrata_kernel_transition_Draft;
let mut t_757: Tstrata_types_SchemaVersion;
let mut t_758: Big;
let mut t_759: u64;
let mut t_760: Tstrata_types_EventBody;
let mut t_761: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_762: Tstrata_kernel_transition_Draft;
let mut t_763: Tstrata_types_DeltaOp;
let mut t_764: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_765: Tstrata_kernel_transition_Draft;
let mut t_766: Tstrata_types_DeltaOp;
let mut t_767: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_768: Tstrata_kernel_transition_Draft;
let mut t_769: Tstrata_types_SchemaVersion;
let mut t_770: Big;
let mut t_771: u64;
let mut t_772: Tstrata_types_EventBody;
let mut t_773: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_774: Tstrata_kernel_transition_Draft;
let mut t_775: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_776: Tstrata_kernel_transition_Draft;
let mut t_777: Tstrata_types_DeltaOp;
let mut t_778: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_779: Tstrata_kernel_transition_Draft;
let mut t_780: Tstrata_types_DeltaOp;
let mut t_781: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_782: Tstrata_kernel_transition_Draft;
let mut t_783: Tstrata_types_SchemaVersion;
let mut t_784: Big;
let mut t_785: u64;
let mut t_786: Tstrata_types_EventBody;
let mut t_787: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_788: Tstrata_kernel_transition_Draft;
let mut t_789: Tstrata_types_DeltaOp;
let mut t_790: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_791: Tstrata_kernel_transition_Draft;
let mut t_792: Tstrata_types_DeltaOp;
let mut t_793: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_794: Tstrata_kernel_transition_Draft;
let mut t_795: Tstrata_types_SchemaVersion;
let mut t_796: Big;
let mut t_797: u64;
let mut t_798: Tstrata_types_EventBody;
let mut t_799: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_800: Tstrata_kernel_transition_Draft;
let mut t_801: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_802: Tstrata_kernel_transition_Draft;
let mut t_803: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_804: Tstrata_kernel_transition_Draft;
let mut t_805: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_806: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_807: Tstrata_kernel_transition_Draft;
let mut t_808: Tstrata_kernel_transition_Draft;
let mut t_810: u64;
let mut t_811: u64;
let mut t_822: Tstrata_kernel_transition_Draft;
let mut t_824: u64;
let mut t_825: u64;
let mut r_837: Tstd_Tuple3_181949d9;
t_694 = v_241.f_0.f_0.clone();
t_695 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C1(t_694)) };
t_696 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_695)) };
t_697 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(v_241.f_0.clone())) };
t_698 = { let mut __t = x_670.f_3.clone(); let __v = t_697; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_699 = Tstrata_kernel_transition_Draft { f_0: x_670.f_0.clone(), f_1: x_670.f_1.clone(), f_2: x_670.f_2.clone(), f_3: t_698, f_4: x_670.f_4.clone(), f_5: x_670.f_5.clone(), f_6: x_670.f_6.clone(), f_7: x_670.f_7.clone() };
t_700 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(v_241.f_0.clone())) };
t_701 = { let mut __t = x_670.f_3.clone(); let __v = t_700; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_702 = Tstrata_kernel_transition_Draft { f_0: x_670.f_0.clone(), f_1: x_670.f_1.clone(), f_2: x_670.f_2.clone(), f_3: t_701, f_4: x_670.f_4.clone(), f_5: x_670.f_5.clone(), f_6: x_670.f_6.clone(), f_7: x_670.f_7.clone() };
t_703 = v_241.f_0.f_0.clone();
t_704 = k_std_set_size_2cbcf477(x_648.clone());
if (((__nm_blt(t_704.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_704.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_705 = ((__nm_btos(t_704)) as u64);
t_706 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C1(t_703, v_241.f_1.clone(), t_705)) };
t_707 = { let mut __t = t_702.f_4; let __v = t_706; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_708 = Tstrata_kernel_transition_Draft { f_0: t_699.f_0, f_1: t_699.f_1, f_2: t_699.f_2, f_3: t_699.f_3, f_4: t_707, f_5: t_699.f_5, f_6: t_699.f_6, f_7: t_699.f_7 };
t_709 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(v_241.f_0.clone())) };
t_710 = { let mut __t = x_670.f_3.clone(); let __v = t_709; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_711 = Tstrata_kernel_transition_Draft { f_0: x_670.f_0.clone(), f_1: x_670.f_1.clone(), f_2: x_670.f_2.clone(), f_3: t_710, f_4: x_670.f_4.clone(), f_5: x_670.f_5.clone(), f_6: x_670.f_6.clone(), f_7: x_670.f_7.clone() };
t_712 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(v_241.f_0.clone())) };
t_713 = { let mut __t = x_670.f_3.clone(); let __v = t_712; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_714 = Tstrata_kernel_transition_Draft { f_0: x_670.f_0.clone(), f_1: x_670.f_1.clone(), f_2: x_670.f_2.clone(), f_3: t_713, f_4: x_670.f_4.clone(), f_5: x_670.f_5.clone(), f_6: x_670.f_6.clone(), f_7: x_670.f_7.clone() };
t_715 = v_241.f_0.f_0.clone();
t_716 = k_std_set_size_2cbcf477(x_648.clone());
if (((__nm_blt(t_716.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_716.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_717 = ((__nm_btos(t_716)) as u64);
t_718 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C1(t_715, v_241.f_1.clone(), t_717)) };
t_719 = { let mut __t = t_714.f_4; let __v = t_718; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_720 = Tstrata_kernel_transition_Draft { f_0: t_711.f_0, f_1: t_711.f_1, f_2: t_711.f_2, f_3: t_711.f_3, f_4: t_719, f_5: t_711.f_5, f_6: t_711.f_6, f_7: t_711.f_7 };
t_721 = k_std_array_concat_a6e108f0_u(t_720.f_3, v_623.f_0.clone());
t_722 = Tstrata_kernel_transition_Draft { f_0: t_708.f_0, f_1: t_708.f_1, f_2: t_708.f_2, f_3: t_721, f_4: t_708.f_4, f_5: t_708.f_5, f_6: t_708.f_6, f_7: t_708.f_7 };
t_723 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(v_241.f_0.clone())) };
t_724 = { let mut __t = x_670.f_3.clone(); let __v = t_723; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_725 = Tstrata_kernel_transition_Draft { f_0: x_670.f_0.clone(), f_1: x_670.f_1.clone(), f_2: x_670.f_2.clone(), f_3: t_724, f_4: x_670.f_4.clone(), f_5: x_670.f_5.clone(), f_6: x_670.f_6.clone(), f_7: x_670.f_7.clone() };
t_726 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(v_241.f_0.clone())) };
t_727 = { let mut __t = x_670.f_3.clone(); let __v = t_726; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_728 = Tstrata_kernel_transition_Draft { f_0: x_670.f_0.clone(), f_1: x_670.f_1.clone(), f_2: x_670.f_2.clone(), f_3: t_727, f_4: x_670.f_4.clone(), f_5: x_670.f_5.clone(), f_6: x_670.f_6.clone(), f_7: x_670.f_7.clone() };
t_729 = v_241.f_0.f_0.clone();
t_730 = k_std_set_size_2cbcf477(x_648.clone());
if (((__nm_blt(t_730.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_730.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_731 = ((__nm_btos(t_730)) as u64);
t_732 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C1(t_729, v_241.f_1.clone(), t_731)) };
t_733 = { let mut __t = t_728.f_4; let __v = t_732; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_734 = Tstrata_kernel_transition_Draft { f_0: t_725.f_0, f_1: t_725.f_1, f_2: t_725.f_2, f_3: t_725.f_3, f_4: t_733, f_5: t_725.f_5, f_6: t_725.f_6, f_7: t_725.f_7 };
t_735 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(v_241.f_0.clone())) };
t_736 = { let mut __t = x_670.f_3.clone(); let __v = t_735; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_737 = Tstrata_kernel_transition_Draft { f_0: x_670.f_0.clone(), f_1: x_670.f_1.clone(), f_2: x_670.f_2.clone(), f_3: t_736, f_4: x_670.f_4.clone(), f_5: x_670.f_5.clone(), f_6: x_670.f_6.clone(), f_7: x_670.f_7.clone() };
t_738 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(v_241.f_0.clone())) };
t_739 = { let mut __t = x_670.f_3.clone(); let __v = t_738; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_740 = Tstrata_kernel_transition_Draft { f_0: x_670.f_0.clone(), f_1: x_670.f_1.clone(), f_2: x_670.f_2.clone(), f_3: t_739, f_4: x_670.f_4.clone(), f_5: x_670.f_5.clone(), f_6: x_670.f_6.clone(), f_7: x_670.f_7.clone() };
t_741 = v_241.f_0.f_0.clone();
t_742 = k_std_set_size_2cbcf477(x_648.clone());
if (((__nm_blt(t_742.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_742.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_743 = ((__nm_btos(t_742)) as u64);
t_744 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C1(t_741, v_241.f_1.clone(), t_743)) };
t_745 = { let mut __t = t_740.f_4; let __v = t_744; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_746 = Tstrata_kernel_transition_Draft { f_0: t_737.f_0, f_1: t_737.f_1, f_2: t_737.f_2, f_3: t_737.f_3, f_4: t_745, f_5: t_737.f_5, f_6: t_737.f_6, f_7: t_737.f_7 };
t_747 = k_std_array_concat_a6e108f0_u(t_746.f_3, v_623.f_0.clone());
t_748 = Tstrata_kernel_transition_Draft { f_0: t_734.f_0, f_1: t_734.f_1, f_2: t_734.f_2, f_3: t_747, f_4: t_734.f_4, f_5: t_734.f_5, f_6: t_734.f_6, f_7: t_734.f_7 };
t_749 = k_std_array_concat_9aadabf5_u(t_748.f_4, v_623.f_1.clone());
t_750 = Tstrata_kernel_transition_Draft { f_0: t_722.f_0, f_1: t_722.f_1, f_2: t_722.f_2, f_3: t_722.f_3, f_4: t_749, f_5: t_722.f_5, f_6: t_722.f_6, f_7: t_722.f_7 };
t_751 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(v_241.f_0.clone())) };
t_752 = { let mut __t = x_670.f_3.clone(); let __v = t_751; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_753 = Tstrata_kernel_transition_Draft { f_0: x_670.f_0.clone(), f_1: x_670.f_1.clone(), f_2: x_670.f_2.clone(), f_3: t_752, f_4: x_670.f_4.clone(), f_5: x_670.f_5.clone(), f_6: x_670.f_6.clone(), f_7: x_670.f_7.clone() };
t_754 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(v_241.f_0.clone())) };
t_755 = { let mut __t = x_670.f_3.clone(); let __v = t_754; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_756 = Tstrata_kernel_transition_Draft { f_0: x_670.f_0.clone(), f_1: x_670.f_1.clone(), f_2: x_670.f_2.clone(), f_3: t_755, f_4: x_670.f_4.clone(), f_5: x_670.f_5.clone(), f_6: x_670.f_6.clone(), f_7: x_670.f_7.clone() };
t_757 = v_241.f_0.f_0.clone();
t_758 = k_std_set_size_2cbcf477(x_648.clone());
if (((__nm_blt(t_758.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_758.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_759 = ((__nm_btos(t_758)) as u64);
t_760 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C1(t_757, v_241.f_1.clone(), t_759)) };
t_761 = { let mut __t = t_756.f_4; let __v = t_760; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_762 = Tstrata_kernel_transition_Draft { f_0: t_753.f_0, f_1: t_753.f_1, f_2: t_753.f_2, f_3: t_753.f_3, f_4: t_761, f_5: t_753.f_5, f_6: t_753.f_6, f_7: t_753.f_7 };
t_763 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(v_241.f_0.clone())) };
t_764 = { let mut __t = x_670.f_3.clone(); let __v = t_763; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_765 = Tstrata_kernel_transition_Draft { f_0: x_670.f_0.clone(), f_1: x_670.f_1.clone(), f_2: x_670.f_2.clone(), f_3: t_764, f_4: x_670.f_4.clone(), f_5: x_670.f_5.clone(), f_6: x_670.f_6.clone(), f_7: x_670.f_7.clone() };
t_766 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(v_241.f_0.clone())) };
t_767 = { let mut __t = x_670.f_3.clone(); let __v = t_766; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_768 = Tstrata_kernel_transition_Draft { f_0: x_670.f_0.clone(), f_1: x_670.f_1.clone(), f_2: x_670.f_2.clone(), f_3: t_767, f_4: x_670.f_4.clone(), f_5: x_670.f_5.clone(), f_6: x_670.f_6.clone(), f_7: x_670.f_7.clone() };
t_769 = v_241.f_0.f_0.clone();
t_770 = k_std_set_size_2cbcf477(x_648.clone());
if (((__nm_blt(t_770.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_770.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_771 = ((__nm_btos(t_770)) as u64);
t_772 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C1(t_769, v_241.f_1.clone(), t_771)) };
t_773 = { let mut __t = t_768.f_4; let __v = t_772; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_774 = Tstrata_kernel_transition_Draft { f_0: t_765.f_0, f_1: t_765.f_1, f_2: t_765.f_2, f_3: t_765.f_3, f_4: t_773, f_5: t_765.f_5, f_6: t_765.f_6, f_7: t_765.f_7 };
t_775 = k_std_array_concat_a6e108f0_u(t_774.f_3, v_623.f_0.clone());
t_776 = Tstrata_kernel_transition_Draft { f_0: t_762.f_0, f_1: t_762.f_1, f_2: t_762.f_2, f_3: t_775, f_4: t_762.f_4, f_5: t_762.f_5, f_6: t_762.f_6, f_7: t_762.f_7 };
t_777 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(v_241.f_0.clone())) };
t_778 = { let mut __t = x_670.f_3.clone(); let __v = t_777; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_779 = Tstrata_kernel_transition_Draft { f_0: x_670.f_0.clone(), f_1: x_670.f_1.clone(), f_2: x_670.f_2.clone(), f_3: t_778, f_4: x_670.f_4.clone(), f_5: x_670.f_5.clone(), f_6: x_670.f_6.clone(), f_7: x_670.f_7.clone() };
t_780 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(v_241.f_0.clone())) };
t_781 = { let mut __t = x_670.f_3.clone(); let __v = t_780; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_782 = Tstrata_kernel_transition_Draft { f_0: x_670.f_0.clone(), f_1: x_670.f_1.clone(), f_2: x_670.f_2.clone(), f_3: t_781, f_4: x_670.f_4.clone(), f_5: x_670.f_5.clone(), f_6: x_670.f_6.clone(), f_7: x_670.f_7.clone() };
t_783 = v_241.f_0.f_0.clone();
t_784 = k_std_set_size_2cbcf477(x_648.clone());
if (((__nm_blt(t_784.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_784.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_785 = ((__nm_btos(t_784)) as u64);
t_786 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C1(t_783, v_241.f_1.clone(), t_785)) };
t_787 = { let mut __t = t_782.f_4; let __v = t_786; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_788 = Tstrata_kernel_transition_Draft { f_0: t_779.f_0, f_1: t_779.f_1, f_2: t_779.f_2, f_3: t_779.f_3, f_4: t_787, f_5: t_779.f_5, f_6: t_779.f_6, f_7: t_779.f_7 };
t_789 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(v_241.f_0.clone())) };
t_790 = { let mut __t = x_670.f_3.clone(); let __v = t_789; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_791 = Tstrata_kernel_transition_Draft { f_0: x_670.f_0.clone(), f_1: x_670.f_1.clone(), f_2: x_670.f_2.clone(), f_3: t_790, f_4: x_670.f_4.clone(), f_5: x_670.f_5.clone(), f_6: x_670.f_6.clone(), f_7: x_670.f_7.clone() };
t_792 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(v_241.f_0.clone())) };
t_793 = { let mut __t = x_670.f_3; let __v = t_792; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_794 = Tstrata_kernel_transition_Draft { f_0: x_670.f_0, f_1: x_670.f_1, f_2: x_670.f_2, f_3: t_793, f_4: x_670.f_4, f_5: x_670.f_5, f_6: x_670.f_6, f_7: x_670.f_7 };
t_795 = v_241.f_0.f_0;
t_796 = k_std_set_size_2cbcf477(x_648);
if (((__nm_blt(t_796.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_796.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_797 = ((__nm_btos(t_796)) as u64);
t_798 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C1(t_795, v_241.f_1, t_797)) };
t_799 = { let mut __t = t_794.f_4; let __v = t_798; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_800 = Tstrata_kernel_transition_Draft { f_0: t_791.f_0, f_1: t_791.f_1, f_2: t_791.f_2, f_3: t_791.f_3, f_4: t_799, f_5: t_791.f_5, f_6: t_791.f_6, f_7: t_791.f_7 };
t_801 = k_std_array_concat_a6e108f0_u(t_800.f_3, v_623.f_0);
t_802 = Tstrata_kernel_transition_Draft { f_0: t_788.f_0, f_1: t_788.f_1, f_2: t_788.f_2, f_3: t_801, f_4: t_788.f_4, f_5: t_788.f_5, f_6: t_788.f_6, f_7: t_788.f_7 };
t_803 = k_std_array_concat_9aadabf5_u(t_802.f_4, v_623.f_1);
t_804 = Tstrata_kernel_transition_Draft { f_0: t_776.f_0, f_1: t_776.f_1, f_2: t_776.f_2, f_3: t_776.f_3, f_4: t_803, f_5: t_776.f_5, f_6: t_776.f_6, f_7: t_776.f_7 };
t_805 = k_strata_kernel_ledger_limit_ops_1111b436(x_6);
t_806 = k_std_array_concat_a6e108f0_u(t_804.f_3, t_805);
t_807 = Tstrata_kernel_transition_Draft { f_0: t_750.f_0, f_1: t_750.f_1, f_2: t_750.f_2, f_3: t_806, f_4: t_750.f_4, f_5: t_750.f_5, f_6: t_750.f_6, f_7: t_750.f_7 };
t_808 = t_807;
t_810 = 0u64;
t_811 = (v_241.f_2.len() as u64);
'l_L_812: loop {
__nm_tick("strata.kernel.transition.change_schema");
let mut t_809: Tstd_Tuple2_2095af4f;
let mut t_813: Tstrata_types_DeltaOp;
let mut t_814: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_815: Tstrata_kernel_transition_Draft;
let mut t_816: Tstrata_types_DeltaOp;
let mut t_817: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_818: Tstrata_kernel_transition_Draft;
let mut t_819: Tstd_Option_ccceeea5;
let mut t_820: Tstrata_types_EventBody;
let mut t_821: Arc<Vec<Tstrata_types_EventBody>>;
if ((((t_810) >= (t_811)) as u8)) != 0 {
break 'l_L_812;
} else {
}
t_809 = v_241.f_2[__nm_ix(t_810)].clone();
t_813 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C3(t_809.f_1.clone())) };
t_814 = { let mut __t = t_808.f_3.clone(); let __v = t_813; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_815 = Tstrata_kernel_transition_Draft { f_0: t_808.f_0.clone(), f_1: t_808.f_1.clone(), f_2: t_808.f_2.clone(), f_3: t_814, f_4: t_808.f_4.clone(), f_5: t_808.f_5.clone(), f_6: t_808.f_6.clone(), f_7: t_808.f_7.clone() };
t_816 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C3(t_809.f_1.clone())) };
t_817 = { let mut __t = t_808.f_3; let __v = t_816; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_818 = Tstrata_kernel_transition_Draft { f_0: t_808.f_0, f_1: t_808.f_1, f_2: t_808.f_2, f_3: t_817, f_4: t_808.f_4, f_5: t_808.f_5, f_6: t_808.f_6, f_7: t_808.f_7 };
t_819 = k_strata_kernel_transition_change_schema_546d09e2_u_k9bb0b03d();
t_820 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C4(t_809.f_0, t_809.f_1, t_819)) };
t_821 = { let mut __t = t_818.f_4; let __v = t_820; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_808 = Tstrata_kernel_transition_Draft { f_0: t_815.f_0, f_1: t_815.f_1, f_2: t_815.f_2, f_3: t_815.f_3, f_4: t_821, f_5: t_815.f_5, f_6: t_815.f_6, f_7: t_815.f_7 };
t_810 = (t_810).wrapping_add(1u64);
}
t_822 = t_808;
t_824 = 0u64;
t_825 = (v_686.len() as u64);
'l_L_826: loop {
__nm_tick("strata.kernel.transition.change_schema");
let mut t_823: Tstrata_types_Record;
let mut t_827: Tstrata_types_DeltaOp;
let mut t_828: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_829: Tstrata_kernel_transition_Draft;
let mut t_830: Tstrata_types_DeltaOp;
let mut t_831: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_832: Tstrata_kernel_transition_Draft;
let mut t_833: Tstrata_types_EventBody;
let mut t_834: Arc<Vec<Tstrata_types_EventBody>>;
if ((((t_824) >= (t_825)) as u8)) != 0 {
break 'l_L_826;
} else {
}
t_823 = v_686[__nm_ix(t_824)].clone();
t_827 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C4(t_823.f_1.clone(), t_823.f_0.clone())) };
t_828 = { let mut __t = t_822.f_3.clone(); let __v = t_827; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_829 = Tstrata_kernel_transition_Draft { f_0: t_822.f_0.clone(), f_1: t_822.f_1.clone(), f_2: t_822.f_2.clone(), f_3: t_828, f_4: t_822.f_4.clone(), f_5: t_822.f_5.clone(), f_6: t_822.f_6.clone(), f_7: t_822.f_7.clone() };
t_830 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C4(t_823.f_1.clone(), t_823.f_0.clone())) };
t_831 = { let mut __t = t_822.f_3; let __v = t_830; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_832 = Tstrata_kernel_transition_Draft { f_0: t_822.f_0, f_1: t_822.f_1, f_2: t_822.f_2, f_3: t_831, f_4: t_822.f_4, f_5: t_822.f_5, f_6: t_822.f_6, f_7: t_822.f_7 };
t_833 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C5(t_823)) };
t_834 = { let mut __t = t_832.f_4; let __v = t_833; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_822 = Tstrata_kernel_transition_Draft { f_0: t_829.f_0, f_1: t_829.f_1, f_2: t_829.f_2, f_3: t_829.f_3, f_4: t_834, f_5: t_829.f_5, f_6: t_829.f_6, f_7: t_829.f_7 };
t_824 = (t_824).wrapping_add(1u64);
}
r_837 = Tstd_Tuple3_181949d9 { f_0: t_696, f_1: t_822, f_2: x_621 };
return r_837;
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_o9(mut x_54: Tstrata_kernel_transition_Draft, mut x_6: Arc<Vec<Tstrata_types_SchemaChange>>, mut a5: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_5b590681 {
let mut t_60: Tstrata_types_TenantSchema;
let mut t_61: Tstd_Tuple3_4d7ab815;
let mut t_62: Tstrata_types_Result_5b590681;
let mut t_63: Tstrata_types_Result_5b590681;
let mut t_65: u64;
let mut t_66: u64;
let mut r_236: Tstrata_types_Result_5b590681;
t_60 = x_54.f_0.f_5.clone();
t_61 = Tstd_Tuple3_4d7ab815 { f_0: 0u8, f_1: t_60, f_2: x_54 };
t_62 = Tstrata_types_Result_5b590681 { v: Arc::new(__nm_Tstrata_types_Result_5b590681::C0(t_61)) };
t_63 = t_62;
t_65 = 0u64;
t_66 = (x_6.len() as u64);
'l_L_67: loop {
__nm_tick("strata.kernel.transition.change_schema");
let mut t_64: Tstrata_types_SchemaChange;
let mut r_233: Tstrata_types_Result_5b590681;
if ((((t_65) >= (t_66)) as u8)) != 0 {
break 'l_L_67;
} else {
}
t_64 = x_6[__nm_ix(t_65)].clone();
{ let __nm_s = t_63.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_5b590681::C0(__f0) => {
let mut v_68: Tstd_Tuple3_4d7ab815;
let mut r_231: Tstrata_types_Result_5b590681;
v_68 = __f0.clone();
if (v_68.f_0) != 0 {
r_231 = t_63;
} else {
let mut t_69: Tstrata_kernel_dependencies_ChangeClass;
let mut t_70: Tstrata_kernel_dependencies_ChangeClass;
let mut t_71: u8;
let mut r_164: u8;
let mut t_165: u8;
let mut r_216: Tstd_Option_ac72a09a;
let mut r_230: Tstrata_types_Result_5b590681;
t_69 = k_strata_kernel_dependencies_classify_e5e4b57f_u(t_64.clone(), v_68.f_1.clone());
t_70 = k_strata_kernel_transition_change_schema_546d09e2_u_k448edf67();
t_71 = k_strata_kernel_dependencies_ChangeClass_e_2838fd95_u(t_69, t_70);
{ let __nm_s = t_64.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
r_164 = 0u8;
}
_ => {
r_164 = 1u8;
}
}
}
t_165 = ((t_71) & (r_164));
if (t_165) != 0 {
let mut t_168: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>;
let mut t_169: Tstd_Set_af8caed9;
let mut t_170: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_171: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_173: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>>;
let mut t_174: Arc<Vec<Arc<String>>>;
let mut t_175: u64;
let mut t_176: u64;
let mut t_178: Big;
let mut t_179: Big;
let mut t_180: u8;
let mut r_215: Tstd_Option_ac72a09a;
t_168 = { let __c0 = a5.clone(); (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> u8 { k_strata_kernel_transition_change_schema_546d09e2_u_l_166(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>) };
t_169 = k_strata_kernel_dependencies_impact_d8f7b008_u(t_64.clone(), v_68.f_1.clone());
t_170 = k_std_set_elements_1e0e2f82(t_169);
t_171 = k_std_array_filter_c2822460_u(t_168, t_170);
t_173 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<String> { k_strata_kernel_transition_change_schema_546d09e2_u_l_172(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>>) };
t_174 = Arc::new(Vec::<Arc<String>>::new());
t_175 = 0u64;
t_176 = (t_171.len() as u64);
'l_L_177: loop {
__nm_tick("strata.kernel.transition.change_schema");
if ((((t_175) >= (t_176)) as u8)) != 0 {
break 'l_L_177;
} else {
}
{ let __v = (&*(t_173.clone()))(t_171[__nm_ix(t_175)].clone()); __nm_push("strata.kernel.transition.change_schema", &mut t_174, __v); }
t_175 = (t_175).wrapping_add(1u64);
}
t_178 = __nm_bofu(((({t_174}.len() as u64)) as u128));
t_179 = Big::S(0i64);
t_180 = k_std_eq_int_724c01e3_u(t_178, t_179);
if (t_180) != 0 {
r_215 = k_strata_kernel_transition_change_schema_546d09e2_u_ka044cf29();
} else {
let mut t_181: Tstd_Tuple2_19b4253f;
let mut r_184: Arc<String>;
let mut t_185: Arc<String>;
let mut t_188: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>;
let mut t_189: Tstd_Set_af8caed9;
let mut t_190: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_191: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_193: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>>;
let mut t_194: Arc<Vec<Arc<String>>>;
let mut t_195: u64;
let mut t_196: u64;
let mut t_198: Tstd_Option_ac72a09a;
let mut t_199: Tstd_Option_ac72a09a;
let mut t_201: u64;
let mut t_202: u64;
let mut r_210: Arc<String>;
let mut t_211: Arc<String>;
let mut t_212: Arc<String>;
let mut t_213: Arc<String>;
let mut t_214: Arc<String>;
t_181 = k_strata_kernel_transition_apply_change_fec3a354_u(v_68.f_1.clone(), t_64.clone());
{ let __nm_s = t_181.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_182: Arc<String>;
v_182 = __f0;
r_184 = v_182;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
r_184 = k_strata_kernel_transition_change_schema_546d09e2_u_k99728a03();
}
_ => {
__nm_trap();
}
}
}
t_185 = k_strata_kernel_transition_change_schema_546d09e2_u_kb7ab5b43();
t_188 = { let __c0 = a5.clone(); (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> u8 { k_strata_kernel_transition_change_schema_546d09e2_u_l_186(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>) };
t_189 = k_strata_kernel_dependencies_impact_d8f7b008_u(t_64.clone(), v_68.f_1.clone());
t_190 = k_std_set_elements_1e0e2f82(t_189);
t_191 = k_std_array_filter_c2822460_u(t_188, t_190);
t_193 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<String> { k_strata_kernel_transition_change_schema_546d09e2_u_l_192(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>>) };
t_194 = Arc::new(Vec::<Arc<String>>::new());
t_195 = 0u64;
t_196 = (t_191.len() as u64);
'l_L_197: loop {
__nm_tick("strata.kernel.transition.change_schema");
if ((((t_195) >= (t_196)) as u8)) != 0 {
break 'l_L_197;
} else {
}
{ let __v = (&*(t_193.clone()))(t_191[__nm_ix(t_195)].clone()); __nm_push("strata.kernel.transition.change_schema", &mut t_194, __v); }
t_195 = (t_195).wrapping_add(1u64);
}
t_198 = k_strata_kernel_transition_change_schema_546d09e2_u_ka044cf29();
t_199 = t_198;
t_201 = 0u64;
t_202 = (t_194.len() as u64);
'l_L_203: loop {
__nm_tick("strata.kernel.transition.change_schema");
let mut t_200: Arc<String>;
let mut r_208: Tstd_Option_ac72a09a;
if ((((t_201) >= (t_202)) as u8)) != 0 {
break 'l_L_203;
} else {
}
t_200 = t_194[__nm_ix(t_201)].clone();
{ let __nm_s = t_199;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_208 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_200)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_204: Arc<String>;
let mut t_205: Arc<String>;
let mut t_206: Arc<String>;
let mut t_207: Arc<String>;
v_204 = __f0;
t_205 = k_strata_kernel_transition_change_schema_546d09e2_u_k3c24f330();
t_206 = __nm_cat(t_205, &*{t_200});
t_207 = __nm_cat(v_204, &*{t_206});
r_208 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_207)) };
}
_ => {
__nm_trap();
}
}
}
t_199 = r_208;
t_201 = (t_201).wrapping_add(1u64);
}
{ let __nm_s = t_199;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_210 = k_strata_kernel_transition_change_schema_546d09e2_u_k99728a03();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_209: Arc<String>;
v_209 = __f0;
r_210 = v_209;
}
_ => {
__nm_trap();
}
}
}
t_211 = k_strata_kernel_transition_change_schema_546d09e2_u_k3a688f71();
t_212 = __nm_cat(r_210, &*{t_211});
t_213 = __nm_cat(t_185, &*{t_212});
t_214 = __nm_cat(r_184, &*{t_213});
r_215 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_214)) };
}
r_216 = r_215;
} else {
r_216 = k_strata_kernel_transition_change_schema_546d09e2_u_ka044cf29();
}
{ let __nm_s = r_216;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_217: Tstd_Tuple2_19b4253f;
let mut r_220: u8;
let mut t_221: Tstd_Tuple3_4d7ab815;
t_217 = k_strata_kernel_transition_apply_change_fec3a354_u(v_68.f_1, t_64);
{ let __nm_s = t_217.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_220 = 0u8;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
r_220 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_221 = Tstd_Tuple3_4d7ab815 { f_0: r_220, f_1: t_217.f_1, f_2: v_68.f_2 };
r_230 = Tstrata_types_Result_5b590681 { v: Arc::new(__nm_Tstrata_types_Result_5b590681::C0(t_221)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_222: Arc<String>;
let mut t_223: Arc<Vec<Tstrata_types_Check>>;
let mut t_224: Arc<String>;
let mut t_225: Tstrata_types_Check;
let mut t_226: Arc<Vec<Tstrata_types_Check>>;
let mut t_227: Tstrata_kernel_transition_Draft;
let mut t_228: Tstrata_types_ErrorKind;
let mut t_229: Tstrata_types_DomainError;
v_222 = __f0;
t_223 = v_68.f_2.f_6.clone();
t_224 = k_strata_kernel_transition_change_schema_546d09e2_u_k9316ee07();
t_225 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_224, v_222.clone());
t_226 = { let mut __t = t_223; let __v = t_225; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_227 = Tstrata_kernel_transition_Draft { f_6: t_226, ..v_68.f_2 };
t_228 = k_strata_kernel_transition_change_schema_546d09e2_u_k9330554f();
t_229 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_227, t_228, v_222);
r_230 = Tstrata_types_Result_5b590681 { v: Arc::new(__nm_Tstrata_types_Result_5b590681::C1(t_229)) };
}
_ => {
__nm_trap();
}
}
}
r_231 = r_230;
}
r_233 = r_231;
}
__nm_Tstrata_types_Result_5b590681::C1(__f0) => {
let mut v_232: Tstrata_types_DomainError;
v_232 = __f0.clone();
r_233 = Tstrata_types_Result_5b590681 { v: Arc::new(__nm_Tstrata_types_Result_5b590681::C1(v_232)) };
}
_ => {
__nm_trap();
}
}
}
t_63 = r_233;
t_65 = (t_65).wrapping_add(1u64);
}
r_236 = t_63;
return r_236;
}

pub fn k_strata_kernel_transition_effective_owner_2b882dbe_u(mut a0: Tstd_Map_b4c7e4e8, mut a1: Tstrata_types_TenantSchema) -> Tstd_Set_129b97bf {
let mut t_0: Arc<Vec<Tstrata_types_TeamDef>>;
let mut t_1: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_2: Tstd_Set_129b97bf;
let mut t_3: Tstd_Set_129b97bf;
let mut t_5: u64;
let mut t_6: u64;
let mut t_9: Tstd_Set_129b97bf;
let mut t_11: u64;
let mut t_12: u64;
let mut t_21: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_22: Tstd_Set_129b97bf;
let mut t_23: Tstd_Set_129b97bf;
let mut t_25: u64;
let mut t_26: u64;
t_0 = k_strata_kernel_schema_TenantSchema_all_te_331d645c(a1.clone());
t_1 = k_std_map_keys_3a6562bb(a0.clone());
t_2 = k_std_set_empty_f826041f();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.transition.effective_owners");
let mut t_4: Tstrata_types_PrincipalId;
let mut t_8: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_3 = k_std_set_insert_76d61f50_u(t_8, t_3, t_4);
t_5 = (t_5).wrapping_add(1u64);
}
t_9 = t_3;
t_11 = 0u64;
t_12 = (t_0.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.transition.effective_owners");
let mut t_10: Tstrata_types_TeamDef;
let mut t_14: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_15: Tstd_Set_129b97bf;
let mut t_17: u64;
let mut t_18: u64;
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = t_0[__nm_ix(t_11)].clone();
t_14 = k_std_set_elements_46e3272e(t_10.f_2);
t_15 = t_9;
t_17 = 0u64;
t_18 = (t_14.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.transition.effective_owners");
let mut t_16: Tstrata_types_PrincipalId;
let mut t_20: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
t_16 = t_14[__nm_ix(t_17)].clone();
t_20 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_15 = k_std_set_insert_76d61f50_u(t_20, t_15, t_16);
t_17 = (t_17).wrapping_add(1u64);
}
t_9 = t_15;
t_11 = (t_11).wrapping_add(1u64);
}
t_21 = k_std_set_elements_46e3272e(t_9);
t_22 = k_std_set_empty_f826041f();
t_23 = t_22;
t_25 = 0u64;
t_26 = (t_21.len() as u64);
'l_L_27: loop {
__nm_tick("strata.kernel.transition.effective_owners");
let mut t_24: Tstrata_types_PrincipalId;
let mut t_28: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_29: Tstd_Set_a4e5261e;
let mut t_30: Tstrata_types_RoleId;
let mut t_31: u8;
let mut r_33: Tstd_Set_129b97bf;
if ((((t_25) >= (t_26)) as u8)) != 0 {
break 'l_L_27;
} else {
}
t_24 = t_21[__nm_ix(t_25)].clone();
t_28 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_29 = k_strata_kernel_rules_assigned_roles_a8e09eeb_u(a0.clone(), a1.clone(), t_24.clone());
t_30 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_31 = k_std_set_has_4580e789_u(t_28, t_29, t_30);
if (t_31) != 0 {
let mut t_32: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
t_32 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
r_33 = k_std_set_insert_76d61f50_u(t_32, t_23, t_24);
} else {
r_33 = t_23;
}
t_23 = r_33;
t_25 = (t_25).wrapping_add(1u64);
}
return t_23;
}

pub fn k_strata_kernel_transition_require_an_owne_0cfe2d36_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstd_Map_b4c7e4e8, mut a2: Tstrata_types_TenantSchema) -> Tstrata_types_Result_bf6b37d9 {
let mut t_0: Big;
let mut t_1: Tstd_Map_b4c7e4e8;
let mut t_2: Tstrata_types_TenantSchema;
let mut t_3: Tstd_Set_129b97bf;
let mut t_4: Big;
let mut t_5: u8;
let mut t_6: Tstd_Set_129b97bf;
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: u8;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_bf6b37d9;
t_0 = Big::S(0i64);
t_1 = a0.f_0.f_6.clone();
t_2 = a0.f_0.f_5.clone();
t_3 = k_strata_kernel_transition_effective_owner_2b882dbe_u(t_1, t_2);
t_4 = k_std_set_size_fe7323d7(t_3);
t_5 = __nm_blt(t_0, t_4);
t_6 = k_strata_kernel_transition_effective_owner_2b882dbe_u(a1, a2);
t_7 = k_std_set_size_fe7323d7(t_6);
t_8 = Big::S(0i64);
t_9 = __nm_beq(t_7, t_8);
t_10 = ((t_5) & (t_9));
if (t_10) != 0 {
let mut t_11: Tstrata_types_ErrorKind;
let mut t_12: Arc<String>;
let mut t_13: Tstrata_types_DomainError;
t_11 = k_strata_kernel_transition_require_an_owne_0cfe2d36_u_k224fa408();
t_12 = k_strata_kernel_transition_require_an_owne_0cfe2d36_u_k67e58605();
t_13 = k_strata_kernel_transition_Draft_reject_11a534ca_u(a0, t_11, t_12);
r_14 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_13)) };
} else {
r_14 = k_strata_kernel_transition_require_an_owne_0cfe2d36_u_k3d6823eb();
}
return r_14;
}

fn k_strata_kernel_transition_require_an_owne_0cfe2d36_u_k224fa408__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C26) };
}

pub fn k_strata_kernel_transition_require_an_owne_0cfe2d36_u_k224fa408() -> Tstrata_types_ErrorKind { __nm_konst(4473289663817651834u64, "k_strata_kernel_transition_require_an_owne_0cfe2d36_u_k224fa408", k_strata_kernel_transition_require_an_owne_0cfe2d36_u_k224fa408__nm_init) }

fn k_strata_kernel_transition_require_an_owne_0cfe2d36_u_k3d6823eb__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_transition_require_an_owne_0cfe2d36_u_k3d6823eb() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(10433571652005695805u64, "k_strata_kernel_transition_require_an_owne_0cfe2d36_u_k3d6823eb", k_strata_kernel_transition_require_an_owne_0cfe2d36_u_k3d6823eb__nm_init) }

fn k_strata_kernel_transition_require_an_owne_0cfe2d36_u_k67e58605__nm_init() -> Arc<String> {
return Arc::new(String::from("a tenant keeps at least one owner"));
}

pub fn k_strata_kernel_transition_require_an_owne_0cfe2d36_u_k67e58605() -> Arc<String> { __nm_konst(4731554680220503534u64, "k_strata_kernel_transition_require_an_owne_0cfe2d36_u_k67e58605", k_strata_kernel_transition_require_an_owne_0cfe2d36_u_k67e58605__nm_init) }

pub fn k_strata_kernel_transition_require_duties__361bdafa_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstd_Map_b4c7e4e8, mut a2: Tstrata_types_TenantSchema) -> Tstrata_types_Result_bf6b37d9 {
let mut t_0: Tstd_Map_b4c7e4e8;
let mut t_1: Tstrata_types_TenantSchema;
let mut t_2: Tstd_Tuple2_aa4f8bcf;
let mut t_3: Tstd_Tuple2_aa4f8bcf;
let mut t_4: Tstd_Option_ac72a09a;
let mut r_17: Tstrata_types_Result_bf6b37d9;
t_0 = a0.f_0.f_6.clone();
t_1 = a0.f_0.f_5.clone();
t_2 = Tstd_Tuple2_aa4f8bcf { f_0: t_0, f_1: t_1 };
t_3 = Tstd_Tuple2_aa4f8bcf { f_0: a1.clone(), f_1: a2.clone() };
t_4 = k_strata_kernel_agents_made_by_b9c03b91_u(t_2, t_3);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_5: Tstd_Map_b4c7e4e8;
let mut t_6: Tstrata_types_TenantSchema;
let mut t_7: Tstd_Tuple2_aa4f8bcf;
let mut t_8: Tstd_Tuple2_aa4f8bcf;
let mut t_9: Tstd_Option_ac72a09a;
let mut r_13: Tstrata_types_Result_bf6b37d9;
t_5 = a0.f_0.f_6.clone();
t_6 = a0.f_0.f_5.clone();
t_7 = Tstd_Tuple2_aa4f8bcf { f_0: t_5, f_1: t_6 };
t_8 = Tstd_Tuple2_aa4f8bcf { f_0: a1, f_1: a2 };
t_9 = k_strata_kernel_duties_made_by_87134150_u(t_7, t_8);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_13 = k_strata_kernel_transition_require_duties__361bdafa_u_k1bf6c170();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_10: Arc<String>;
let mut t_11: Tstrata_types_ErrorKind;
let mut t_12: Tstrata_types_DomainError;
v_10 = __f0;
t_11 = k_strata_kernel_transition_require_duties__361bdafa_u_kdbf81f5e();
t_12 = k_strata_kernel_transition_Draft_reject_11a534ca_u(a0, t_11, v_10);
r_13 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_12)) };
}
_ => {
__nm_trap();
}
}
}
r_17 = r_13;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_14: Arc<String>;
let mut t_15: Tstrata_types_ErrorKind;
let mut t_16: Tstrata_types_DomainError;
v_14 = __f0;
t_15 = k_strata_kernel_transition_require_duties__361bdafa_u_k5dd2146f();
t_16 = k_strata_kernel_transition_Draft_reject_11a534ca_u(a0, t_15, v_14);
r_17 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_16)) };
}
_ => {
__nm_trap();
}
}
}
return r_17;
}

fn k_strata_kernel_transition_require_duties__361bdafa_u_k1bf6c170__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_transition_require_duties__361bdafa_u_k1bf6c170() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(12549221519189405760u64, "k_strata_kernel_transition_require_duties__361bdafa_u_k1bf6c170", k_strata_kernel_transition_require_duties__361bdafa_u_k1bf6c170__nm_init) }

fn k_strata_kernel_transition_require_duties__361bdafa_u_k5dd2146f__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C36) };
}

pub fn k_strata_kernel_transition_require_duties__361bdafa_u_k5dd2146f() -> Tstrata_types_ErrorKind { __nm_konst(13002453773405925836u64, "k_strata_kernel_transition_require_duties__361bdafa_u_k5dd2146f", k_strata_kernel_transition_require_duties__361bdafa_u_k5dd2146f__nm_init) }

fn k_strata_kernel_transition_require_duties__361bdafa_u_kdbf81f5e__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C27) };
}

pub fn k_strata_kernel_transition_require_duties__361bdafa_u_kdbf81f5e() -> Tstrata_types_ErrorKind { __nm_konst(13234580653324483703u64, "k_strata_kernel_transition_require_duties__361bdafa_u_kdbf81f5e", k_strata_kernel_transition_require_duties__361bdafa_u_kdbf81f5e__nm_init) }

pub fn k_strata_kernel_transition_snake_case_e1b9ced2(mut a0: Arc<String>) -> Arc<String> {
let mut t_0: Arc<Vec<u32>>;
let mut t_1: Arc<Vec<Big>>;
let mut t_2: Arc<Vec<Big>>;
let mut t_4: u64;
let mut t_5: u64;
t_0 = k_std_str_chars_34ebed42(a0);
t_1 = k_strata_kernel_transition_snake_case_e1b9ced2_k042413af();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.transition.snake_case");
let mut t_3: u32;
let mut x_7: Big;
let mut t_8: u8;
let mut r_17: Arc<Vec<Big>>;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
x_7 = k_std_char_code_b1b749bb(t_3);
t_8 = k_std_char_is_ascii_upper_b365f6bf(t_3);
if (t_8) != 0 {
let mut t_9: Big;
let mut t_10: Big;
let mut t_11: u8;
let mut r_13: Arc<Vec<Big>>;
let mut x_14: Arc<Vec<Big>>;
let mut t_15: Big;
let mut t_16: Big;
t_9 = __nm_bofu((((t_2.len() as u64)) as u128));
t_10 = Big::S(0i64);
t_11 = __nm_beq(t_9, t_10);
if (t_11) != 0 {
r_13 = t_2;
} else {
let mut t_12: Big;
t_12 = Big::S(95i64);
r_13 = { let mut __t = t_2; let __v = t_12; __nm_push("strata.kernel.transition.snake_case", &mut __t, __v); __t };
}
x_14 = r_13;
t_15 = Big::S(32i64);
t_16 = __nm_badd(x_7, t_15);
r_17 = { let mut __t = x_14; let __v = t_16; __nm_push("strata.kernel.transition.snake_case", &mut __t, __v); __t };
} else {
r_17 = { let mut __t = t_2; let __v = x_7; __nm_push("strata.kernel.transition.snake_case", &mut __t, __v); __t };
}
t_2 = r_17;
t_4 = (t_4).wrapping_add(1u64);
}
return k_std_unicode_encode_7dd1ca56(t_2);
}

fn k_strata_kernel_transition_snake_case_e1b9ced2_k042413af__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_strata_kernel_transition_snake_case_e1b9ced2_k042413af() -> Arc<Vec<Big>> { __nm_konst(1116943407644361772u64, "k_strata_kernel_transition_snake_case_e1b9ced2_k042413af", k_strata_kernel_transition_snake_case_e1b9ced2_k042413af__nm_init) }

