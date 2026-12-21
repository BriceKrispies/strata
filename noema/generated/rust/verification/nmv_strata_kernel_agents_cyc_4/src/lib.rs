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
use nmv_strata_kernel_activation::*;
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
use nmv_strata_kernel_declared_types::*;
use nmv_strata_kernel_intent::*;
use nmv_strata_kernel_json::*;
use nmv_strata_kernel_ledger_chain::*;
use nmv_strata_kernel_ledger_policy::*;
use nmv_strata_kernel_limits::*;
use nmv_strata_kernel_model::*;
use nmv_strata_kernel_normalise::*;
use nmv_strata_kernel_products::*;
use nmv_strata_kernel_query_plan::*;
use nmv_strata_kernel_search::*;
use nmv_strata_kernel_segments::*;
use nmv_strata_kernel_state::*;
use nmv_strata_kernel_templates::*;
use nmv_strata_kernel_types::*;
use nmv_strata_kernel_ui::*;
use nmv_strata_types_1::*;
use nmv_strata_types_2::*;

#[derive(Clone)]
pub enum __nm_Tstd_Option_1f42cbea {
C0,
C1(Tstrata_kernel_erasure_Erased),
}
#[derive(Clone)]
pub struct Tstd_Option_1f42cbea { pub v: Arc<__nm_Tstd_Option_1f42cbea> }

impl Tstd_Option_1f42cbea {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_1f42cbea { v: Arc::new(__nm_Tstd_Option_1f42cbea::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_3b8476c3 {
C0,
C1(Tstrata_kernel_ledger_Posted),
}
#[derive(Clone)]
pub struct Tstd_Option_3b8476c3 { pub v: Arc<__nm_Tstd_Option_3b8476c3> }

impl Tstd_Option_3b8476c3 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_3b8476c3 { v: Arc::new(__nm_Tstd_Option_3b8476c3::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_98a2e51a {
C0,
C1(Tstrata_kernel_erasure_Declared),
}
#[derive(Clone)]
pub struct Tstd_Option_98a2e51a { pub v: Arc<__nm_Tstd_Option_98a2e51a> }

impl Tstd_Option_98a2e51a {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_98a2e51a { v: Arc::new(__nm_Tstd_Option_98a2e51a::C0) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_0b3ecc69 {
pub f_0: Tstd_Option_1f42cbea,
pub f_1: Arc<Vec<Arc<String>>>,
}

impl Tstd_Tuple2_0b3ecc69 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_0b3ecc69 { f_0: Tstd_Option_1f42cbea { v: Arc::new(__nm_Tstd_Option_1f42cbea::C0) }, f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_2d7167ec {
pub f_0: Tstrata_kernel_transition_Draft,
pub f_1: Tstd_Map_398dc52b,
}

impl Tstd_Tuple2_2d7167ec {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_2d7167ec { f_0: Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 }, f_1: Tstd_Map_398dc52b { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_3e8245b2 {
pub f_0: Tstrata_types_Result_c0ca0c52,
pub f_1: Tstrata_kernel_transition_Draft,
}

impl Tstd_Tuple2_3e8245b2 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_3e8245b2 { f_0: Tstrata_types_Result_c0ca0c52 { v: Arc::new(__nm_Tstrata_types_Result_c0ca0c52::C0(Tstd_Tuple2_020fa183 { f_0: Tstrata_types_Record { f_0: Tstrata_types_RecordId { f_0: 0u64 }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_2: 0u64, f_3: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Timestamp { f_0: 0i64 }, f_6: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } }, f_1: Tstd_Map_8ccc5199 { f_0: Arc::new(Vec::new()) } })) }, f_1: Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_53075dca {
pub f_0: Tstrata_types_Result_41d419d2,
pub f_1: Tstrata_kernel_transition_Draft,
}

impl Tstd_Tuple2_53075dca {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_53075dca { f_0: Tstrata_types_Result_41d419d2 { v: Arc::new(__nm_Tstrata_types_Result_41d419d2::C0(Tstrata_types_Record { f_0: Tstrata_types_RecordId { f_0: 0u64 }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_2: 0u64, f_3: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Timestamp { f_0: 0i64 }, f_6: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } })) }, f_1: Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_9447b220 {
pub f_0: Tstrata_kernel_transition_Draft,
pub f_1: Tstd_Map_53439446,
}

impl Tstd_Tuple2_9447b220 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_9447b220 { f_0: Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 }, f_1: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_c96303f2 {
pub f_0: Tstrata_types_Result_da398f44,
pub f_1: Tstrata_kernel_transition_Draft,
}

impl Tstd_Tuple2_c96303f2 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_c96303f2 { f_0: Tstrata_types_Result_da398f44 { v: Arc::new(__nm_Tstrata_types_Result_da398f44::C0(Tstrata_types_ObjectTypeDef { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstd_Map_32c06dab { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_59763ed2 { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Option_477ee66a { v: Arc::new(__nm_Tstd_Option_477ee66a::C0) }, f_5: Tstd_Option_e79a6ca2 { v: Arc::new(__nm_Tstd_Option_e79a6ca2::C0) }, f_6: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_7: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_8: Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C0) }, f_9: Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) }, f_10: Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) } })) }, f_1: Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_d1999c5a {
pub f_0: Tstrata_types_DomainError,
pub f_1: Tstrata_kernel_transition_Draft,
}

impl Tstd_Tuple2_d1999c5a {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_d1999c5a { f_0: Tstrata_types_DomainError { f_0: Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) }, f_1: Arc::new(String::new()), f_2: Arc::new(Vec::new()), f_3: Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) } }, f_1: Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_d9448f4b {
pub f_0: Tstrata_types_ObjectTypeId,
pub f_1: Tstrata_kernel_erasure_Erased,
}

impl Tstd_Tuple2_d9448f4b {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_d9448f4b { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_1: Tstrata_kernel_erasure_Erased { f_0: Tstrata_types_Record { f_0: Tstrata_types_RecordId { f_0: 0u64 }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_2: 0u64, f_3: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Timestamp { f_0: 0i64 }, f_6: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } }, f_1: Tstrata_types_Record { f_0: Tstrata_types_RecordId { f_0: 0u64 }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_2: 0u64, f_3: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Timestamp { f_0: 0i64 }, f_6: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } }, f_2: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple4_dd7cf8ef {
pub f_0: Tstd_Set_b3bc1daf,
pub f_1: Arc<Vec<Tstd_Tuple2_d9448f4b>>,
pub f_2: Tstd_Set_284063f7,
pub f_3: Tstd_Option_6699705b,
}

impl Tstd_Tuple4_dd7cf8ef {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple4_dd7cf8ef { f_0: Tstd_Set_b3bc1daf { f_0: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()), f_2: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple4_f68b2802 {
pub f_0: Big,
pub f_1: Tstrata_kernel_transition_Draft,
pub f_2: Tstrata_types_Record,
pub f_3: Tstd_Map_8ccc5199,
}

impl Tstd_Tuple4_f68b2802 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple4_f68b2802 { f_0: Big::default(), f_1: Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 }, f_2: Tstrata_types_Record { f_0: Tstrata_types_RecordId { f_0: 0u64 }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_2: 0u64, f_3: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Timestamp { f_0: 0i64 }, f_6: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } }, f_3: Tstd_Map_8ccc5199 { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple5_d3887029 {
pub f_0: Tstd_Set_b3bc1daf,
pub f_1: Arc<Vec<Tstd_Tuple2_d9448f4b>>,
pub f_2: Tstd_Set_284063f7,
pub f_3: Tstd_Option_6699705b,
pub f_4: Tstd_Option_46839d9d,
}

impl Tstd_Tuple5_d3887029 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple5_d3887029 { f_0: Tstd_Set_b3bc1daf { f_0: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()), f_2: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) }, f_4: Tstd_Option_46839d9d { v: Arc::new(__nm_Tstd_Option_46839d9d::C0) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple6_e4ef4ace {
pub f_0: Tstd_Option_6699705b,
pub f_1: Arc<Vec<Tstd_Tuple2_d9448f4b>>,
pub f_2: Tstd_Set_284063f7,
pub f_3: u8,
pub f_4: Tstd_Option_e247e6e2,
pub f_5: Tstd_Option_9c2dd50d,
}

impl Tstd_Tuple6_e4ef4ace {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple6_e4ef4ace { f_0: Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) }, f_1: Arc::new(Vec::new()), f_2: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_3: 0u8, f_4: Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) }, f_5: Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_computed_Dependent {
pub f_0: Tstrata_types_ObjectTypeId,
pub f_1: Tstrata_types_FieldId,
pub f_2: Tstd_Set_284063f7,
}

impl Tstrata_kernel_computed_Dependent {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_computed_Dependent { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_FieldId { f_0: Arc::new(String::new()) }, f_2: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_erasure_Declared {
pub f_0: Tstrata_types_ObjectTypeDef,
pub f_1: Tstd_Set_9f8c6afd,
pub f_2: Tstd_Set_9f8c6afd,
pub f_3: u8,
}

impl Tstrata_kernel_erasure_Declared {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_erasure_Declared { f_0: Tstrata_types_ObjectTypeDef { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstd_Map_32c06dab { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_59763ed2 { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Option_477ee66a { v: Arc::new(__nm_Tstd_Option_477ee66a::C0) }, f_5: Tstd_Option_e79a6ca2 { v: Arc::new(__nm_Tstd_Option_e79a6ca2::C0) }, f_6: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_7: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_8: Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C0) }, f_9: Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) }, f_10: Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) } }, f_1: Tstd_Set_9f8c6afd { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Set_9f8c6afd { f_0: Arc::new(Vec::new()) }, f_3: 0u8 } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_erasure_Erased {
pub f_0: Tstrata_types_Record,
pub f_1: Tstrata_types_Record,
pub f_2: Arc<Vec<Tstrata_types_FieldId>>,
}

impl Tstrata_kernel_erasure_Erased {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_erasure_Erased { f_0: Tstrata_types_Record { f_0: Tstrata_types_RecordId { f_0: 0u64 }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_2: 0u64, f_3: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Timestamp { f_0: 0i64 }, f_6: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } }, f_1: Tstrata_types_Record { f_0: Tstrata_types_RecordId { f_0: 0u64 }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_2: 0u64, f_3: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Timestamp { f_0: 0i64 }, f_6: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } }, f_2: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_erasure_Erasure {
pub f_0: Arc<Vec<Tstrata_types_DeltaOp>>,
pub f_1: Arc<Vec<Tstrata_types_EventBody>>,
pub f_2: Arc<Vec<Tstrata_types_Effect>>,
pub f_3: Arc<Vec<Tstrata_types_Check>>,
pub f_4: Tstrata_types_Output,
}

impl Tstrata_kernel_erasure_Erasure {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_erasure_Erasure { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Arc::new(Vec::new()), f_4: Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_ledger_Limits {
pub f_0: Tstd_Option_960e8fd3,
pub f_1: Tstd_Option_960e8fd3,
pub f_2: Tstd_Option_f4e579db,
pub f_3: u8,
}

impl Tstrata_kernel_ledger_Limits {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_ledger_Limits { f_0: Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) }, f_1: Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) }, f_2: Tstd_Option_f4e579db { v: Arc::new(__nm_Tstd_Option_f4e579db::C0) }, f_3: 0u8 } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_ledger_Posted {
pub f_0: Arc<Vec<Tstrata_types_DeltaOp>>,
pub f_1: Arc<Vec<Tstrata_types_EventBody>>,
pub f_2: Tstrata_types_LedgerPostingResult,
pub f_3: Arc<Vec<Tstrata_types_Check>>,
}

impl Tstrata_kernel_ledger_Posted {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_ledger_Posted { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()), f_2: Tstrata_types_LedgerPostingResult { f_0: Tstrata_types_LedgerEntry { f_0: Tstrata_types_LedgerAccountId { f_0: Tstrata_types_Uuid { f_0: Arc::new(String::new()) } }, f_1: 0u64, f_2: Tstrata_types_LedgerAmount { f_0: 0i64 }, f_3: Arc::new(String::new()), f_4: Arc::new(String::new()), f_5: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_6: Tstrata_types_Timestamp { f_0: 0i64 }, f_7: Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) }, f_8: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_9: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_10: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) } }, f_1: Tstrata_types_LedgerBalance { f_0: Tstrata_types_LedgerAccountId { f_0: Tstrata_types_Uuid { f_0: Arc::new(String::new()) } }, f_1: Tstrata_types_LedgerUnit { f_0: Arc::new(String::new()) }, f_2: Tstrata_types_LedgerAmount { f_0: 0i64 }, f_3: 0u64, f_4: Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) } }, f_2: 0u8 }, f_3: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_17930b3c {
C0(Tstrata_kernel_computed_Recomputed),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_17930b3c { pub v: Arc<__nm_Tstrata_types_Result_17930b3c> }

impl Tstrata_types_Result_17930b3c {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_17930b3c { v: Arc::new(__nm_Tstrata_types_Result_17930b3c::C0(Tstrata_kernel_computed_Recomputed { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_62de3c8c {
C0(Tstrata_kernel_transition_Draft),
C1(Tstd_Tuple2_d1999c5a),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_62de3c8c { pub v: Arc<__nm_Tstrata_types_Result_62de3c8c> }

impl Tstrata_types_Result_62de3c8c {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_62de3c8c { v: Arc::new(__nm_Tstrata_types_Result_62de3c8c::C0(Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_af80b2a2 {
C0(Tstrata_kernel_erasure_Erasure),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_af80b2a2 { pub v: Arc<__nm_Tstrata_types_Result_af80b2a2> }

impl Tstrata_types_Result_af80b2a2 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_af80b2a2 { v: Arc::new(__nm_Tstrata_types_Result_af80b2a2::C0(Tstrata_kernel_erasure_Erasure { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Arc::new(Vec::new()), f_4: Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C0) } })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_c5f2d6d6 {
C0(Tstd_Tuple2_9447b220),
C1(Tstd_Tuple2_d1999c5a),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_c5f2d6d6 { pub v: Arc<__nm_Tstrata_types_Result_c5f2d6d6> }

impl Tstrata_types_Result_c5f2d6d6 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_c5f2d6d6 { v: Arc::new(__nm_Tstrata_types_Result_c5f2d6d6::C0(Tstd_Tuple2_9447b220 { f_0: Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 }, f_1: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_de912c95 {
C0(Tstd_Tuple2_2d7167ec),
C1(Tstd_Tuple2_d1999c5a),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_de912c95 { pub v: Arc<__nm_Tstrata_types_Result_de912c95> }

impl Tstrata_types_Result_de912c95 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_de912c95 { v: Arc::new(__nm_Tstrata_types_Result_de912c95::C0(Tstd_Tuple2_2d7167ec { f_0: Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 }, f_1: Tstd_Map_398dc52b { f_0: Arc::new(Vec::new()) } })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_e2eba7b7 {
C0(Tstrata_kernel_ledger_Posted),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_e2eba7b7 { pub v: Arc<__nm_Tstrata_types_Result_e2eba7b7> }

impl Tstrata_types_Result_e2eba7b7 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C0(Tstrata_kernel_ledger_Posted { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()), f_2: Tstrata_types_LedgerPostingResult { f_0: Tstrata_types_LedgerEntry { f_0: Tstrata_types_LedgerAccountId { f_0: Tstrata_types_Uuid { f_0: Arc::new(String::new()) } }, f_1: 0u64, f_2: Tstrata_types_LedgerAmount { f_0: 0i64 }, f_3: Arc::new(String::new()), f_4: Arc::new(String::new()), f_5: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_6: Tstrata_types_Timestamp { f_0: 0i64 }, f_7: Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) }, f_8: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_9: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_10: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) } }, f_1: Tstrata_types_LedgerBalance { f_0: Tstrata_types_LedgerAccountId { f_0: Tstrata_types_Uuid { f_0: Arc::new(String::new()) } }, f_1: Tstrata_types_LedgerUnit { f_0: Arc::new(String::new()) }, f_2: Tstrata_types_LedgerAmount { f_0: 0i64 }, f_3: 0u64, f_4: Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) } }, f_2: 0u8 }, f_3: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_edcafb61 {
C0(Tstd_Option_3b8476c3),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_edcafb61 { pub v: Arc<__nm_Tstrata_types_Result_edcafb61> }

impl Tstrata_types_Result_edcafb61 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_edcafb61 { v: Arc::new(__nm_Tstrata_types_Result_edcafb61::C0(Tstd_Option_3b8476c3 { v: Arc::new(__nm_Tstd_Option_3b8476c3::C0) })) } }
}

pub fn k_std_array_filter_47e910cb_u(mut a0: Arc<dyn Fn(Tstrata_kernel_computed_Dependent) -> u8>, mut a1: Arc<Vec<Tstrata_kernel_computed_Dependent>>) -> Arc<Vec<Tstrata_kernel_computed_Dependent>> {
let mut t_0: Arc<Vec<Tstrata_kernel_computed_Dependent>>;
let mut t_1: Arc<Vec<Tstrata_kernel_computed_Dependent>>;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_std_array_filter_47e910cb_u_k26e42637();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("std.array.filter");
let mut t_2: Tstrata_kernel_computed_Dependent;
let mut t_6: u8;
let mut r_7: Arc<Vec<Tstrata_kernel_computed_Dependent>>;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
t_6 = (&*(a0.clone()))(t_2.clone());
if (t_6) != 0 {
r_7 = { let mut __t = t_1; let __v = t_2; __nm_push("std.array.filter", &mut __t, __v); __t };
} else {
r_7 = t_1;
}
t_1 = r_7;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_std_array_filter_47e910cb_u_k26e42637__nm_init() -> Arc<Vec<Tstrata_kernel_computed_Dependent>> {
return Arc::new(Vec::<Tstrata_kernel_computed_Dependent>::new());
}

pub fn k_std_array_filter_47e910cb_u_k26e42637() -> Arc<Vec<Tstrata_kernel_computed_Dependent>> { __nm_konst(12167044450131220772u64, "k_std_array_filter_47e910cb_u_k26e42637", k_std_array_filter_47e910cb_u_k26e42637__nm_init) }

pub fn k_strata_kernel_computed_dependents_75365040_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId) -> Arc<Vec<Tstrata_kernel_computed_Dependent>> {
let mut t_0: Arc<Vec<Tstrata_types_ObjectTypeDef>>;
let mut t_1: Arc<Vec<Tstrata_kernel_computed_Dependent>>;
let mut t_2: Arc<Vec<Tstrata_kernel_computed_Dependent>>;
let mut t_4: u64;
let mut t_5: u64;
t_0 = k_std_map_values_0e7cc881(a0.f_1);
t_1 = k_strata_kernel_computed_dependents_75365040_u_k5366d154();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.computed.dependents");
let mut t_3: Tstrata_types_ObjectTypeDef;
let mut t_7: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_8: Arc<Vec<Tstrata_kernel_computed_Dependent>>;
let mut t_10: u64;
let mut t_11: u64;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = k_std_map_values_e3472a93(t_3.f_2.clone());
t_8 = t_2;
t_10 = 0u64;
t_11 = (t_7.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.computed.dependents");
let mut t_9: Tstrata_types_FieldDef;
let mut t_13: Tstd_Option_7c596d00;
let mut r_36: Arc<Vec<Tstrata_kernel_computed_Dependent>>;
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = t_7[__nm_ix(t_10)].clone();
t_13 = k_strata_kernel_types_FieldType_ref_target_01044950(t_9.f_2);
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_36 = t_8;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_14: Tstd_Tuple3_80823475;
let mut t_15: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_16: Tstd_Set_284063f7;
let mut t_17: Tstd_Set_284063f7;
let mut t_19: u64;
let mut t_20: u64;
let mut x_26: Tstd_Set_284063f7;
let mut t_27: u8;
let mut r_35: Arc<Vec<Tstrata_kernel_computed_Dependent>>;
v_14 = __f0;
t_15 = k_std_map_values_e3472a93(t_3.f_2.clone());
t_16 = k_std_set_empty_f00da84b();
t_17 = t_16;
t_19 = 0u64;
t_20 = (t_15.len() as u64);
'l_L_21: loop {
__nm_tick("strata.kernel.computed.dependents");
let mut t_18: Tstrata_types_FieldDef;
let mut r_25: Tstd_Set_284063f7;
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
t_18 = t_15[__nm_ix(t_19)].clone();
{ let __nm_s = t_18.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_25 = t_17;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_22: Tstrata_types_Expr;
let mut t_23: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_24: Tstd_Set_284063f7;
v_22 = __f0;
t_23 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_24 = k_strata_kernel_computed_through_names_7ccd5451_u(v_22, t_9.f_0.clone());
r_25 = k_std_set_union_d531662b_u(t_23, t_17, t_24);
}
_ => {
__nm_trap();
}
}
}
t_17 = r_25;
t_19 = (t_19).wrapping_add(1u64);
}
x_26 = t_17;
t_27 = ((v_14.f_2) ^ (1u8));
if (t_27) != 0 {
let mut t_28: u8;
let mut r_34: Arc<Vec<Tstrata_kernel_computed_Dependent>>;
t_28 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_14.f_0, a1.clone());
if (t_28) != 0 {
let mut t_29: Big;
let mut t_30: Big;
let mut t_31: u8;
let mut r_33: Arc<Vec<Tstrata_kernel_computed_Dependent>>;
t_29 = Big::S(0i64);
t_30 = k_std_set_size_09cafd70(x_26.clone());
t_31 = __nm_blt(t_29, t_30);
if (t_31) != 0 {
let mut t_32: Tstrata_kernel_computed_Dependent;
t_32 = Tstrata_kernel_computed_Dependent { f_0: t_3.f_0.clone(), f_1: t_9.f_0, f_2: x_26 };
r_33 = { let mut __t = t_8; let __v = t_32; __nm_push("strata.kernel.computed.dependents", &mut __t, __v); __t };
} else {
r_33 = t_8;
}
r_34 = r_33;
} else {
r_34 = t_8;
}
r_35 = r_34;
} else {
r_35 = t_8;
}
r_36 = r_35;
}
_ => {
__nm_trap();
}
}
}
t_8 = r_36;
t_10 = (t_10).wrapping_add(1u64);
}
t_2 = t_8;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

fn k_strata_kernel_computed_dependents_75365040_u_k5366d154__nm_init() -> Arc<Vec<Tstrata_kernel_computed_Dependent>> {
return Arc::new(Vec::<Tstrata_kernel_computed_Dependent>::new());
}

pub fn k_strata_kernel_computed_dependents_75365040_u_k5366d154() -> Arc<Vec<Tstrata_kernel_computed_Dependent>> { __nm_konst(293005947489100753u64, "k_strata_kernel_computed_dependents_75365040_u_k5366d154", k_strata_kernel_computed_dependents_75365040_u_k5366d154__nm_init) }

pub fn k_strata_kernel_computed_refer_9b2d4aeb_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_Record, mut a4: Tstrata_types_Record, mut a5: Tstrata_types_Principal, mut a6: Tstd_Set_a4e5261e, mut a7: Tstrata_types_Timestamp) -> Tstrata_types_Result_17930b3c {
let mut t_3: Arc<dyn Fn(Tstrata_kernel_computed_Dependent) -> u8>;
let mut t_4: Arc<Vec<Tstrata_kernel_computed_Dependent>>;
let mut x_5: Arc<Vec<Tstrata_kernel_computed_Dependent>>;
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: u8;
let mut r_124: Tstrata_types_Result_17930b3c;
t_3 = { let __c0 = a3; let __c1 = a4.clone(); (Arc::new(move |_a0: Tstrata_kernel_computed_Dependent| -> u8 { k_strata_kernel_computed_refer_9b2d4aeb_u_l_0(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_computed_Dependent) -> u8>) };
t_4 = k_strata_kernel_computed_dependents_75365040_u(a0.clone(), a2.clone());
x_5 = k_std_array_filter_47e910cb_u(t_3, t_4);
t_6 = __nm_bofu((((x_5.len() as u64)) as u128));
t_7 = Big::S(0i64);
t_8 = __nm_beq(t_6, t_7);
if (t_8) != 0 {
r_124 = k_strata_kernel_computed_refer_9b2d4aeb_u_k7031b70d();
} else {
r_124 = k_strata_kernel_computed_refer_9b2d4aeb_u_o0(x_5, a4, a1, a2, a0, a5, a6, a7);
}
return r_124;
}

fn k_strata_kernel_computed_refer_9b2d4aeb_u_k58d421b2__nm_init() -> Arc<String> {
return Arc::new(String::from(" referring records through computed fields, more than the maximum of "));
}

pub fn k_strata_kernel_computed_refer_9b2d4aeb_u_k58d421b2() -> Arc<String> { __nm_konst(9762989101846334893u64, "k_strata_kernel_computed_refer_9b2d4aeb_u_k58d421b2", k_strata_kernel_computed_refer_9b2d4aeb_u_k58d421b2__nm_init) }

fn k_strata_kernel_computed_refer_9b2d4aeb_u_k7031b70d__nm_init() -> Tstrata_types_Result_17930b3c {
let mut t_0: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_1: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_2: Arc<Vec<Tstrata_types_Check>>;
let mut t_3: Tstrata_kernel_computed_Recomputed;
t_0 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_1 = Arc::new(Vec::<Tstrata_types_EventBody>::new());
t_2 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_3 = Tstrata_kernel_computed_Recomputed { f_0: t_0, f_1: t_1, f_2: t_2 };
return Tstrata_types_Result_17930b3c { v: Arc::new(__nm_Tstrata_types_Result_17930b3c::C0(t_3)) };
}

pub fn k_strata_kernel_computed_refer_9b2d4aeb_u_k7031b70d() -> Tstrata_types_Result_17930b3c { __nm_konst(16717445292758529697u64, "k_strata_kernel_computed_refer_9b2d4aeb_u_k7031b70d", k_strata_kernel_computed_refer_9b2d4aeb_u_k7031b70d__nm_init) }

fn k_strata_kernel_computed_refer_9b2d4aeb_u_k7e668a85__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_computed_refer_9b2d4aeb_u_k7e668a85() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(8279193033385630136u64, "k_strata_kernel_computed_refer_9b2d4aeb_u_k7e668a85", k_strata_kernel_computed_refer_9b2d4aeb_u_k7e668a85__nm_init) }

fn k_strata_kernel_computed_refer_9b2d4aeb_u_k9d10b781__nm_init() -> Arc<String> {
return Arc::new(String::from(" referring records, at most "));
}

pub fn k_strata_kernel_computed_refer_9b2d4aeb_u_k9d10b781() -> Arc<String> { __nm_konst(7758247880773720454u64, "k_strata_kernel_computed_refer_9b2d4aeb_u_k9d10b781", k_strata_kernel_computed_refer_9b2d4aeb_u_k9d10b781__nm_init) }

fn k_strata_kernel_computed_refer_9b2d4aeb_u_kccca2c90__nm_init() -> Tstrata_types_Result_770d466f {
let mut t_0: Tstd_Set_b3bc1daf;
t_0 = k_std_set_empty_550011d9();
return Tstrata_types_Result_770d466f { v: Arc::new(__nm_Tstrata_types_Result_770d466f::C0(t_0)) };
}

pub fn k_strata_kernel_computed_refer_9b2d4aeb_u_kccca2c90() -> Tstrata_types_Result_770d466f { __nm_konst(1558423503883588863u64, "k_strata_kernel_computed_refer_9b2d4aeb_u_kccca2c90", k_strata_kernel_computed_refer_9b2d4aeb_u_kccca2c90__nm_init) }

fn k_strata_kernel_computed_refer_9b2d4aeb_u_kdc732d74__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_computed_refer_9b2d4aeb_u_kdc732d74() -> Tstrata_types_ErrorKind { __nm_konst(7104149620290669962u64, "k_strata_kernel_computed_refer_9b2d4aeb_u_kdc732d74", k_strata_kernel_computed_refer_9b2d4aeb_u_kdc732d74__nm_init) }

fn k_strata_kernel_computed_refer_9b2d4aeb_u_kdddbc92d__nm_init() -> Arc<String> {
return Arc::new(String::from("the write would recompute "));
}

pub fn k_strata_kernel_computed_refer_9b2d4aeb_u_kdddbc92d() -> Arc<String> { __nm_konst(3421075612289884375u64, "k_strata_kernel_computed_refer_9b2d4aeb_u_kdddbc92d", k_strata_kernel_computed_refer_9b2d4aeb_u_kdddbc92d__nm_init) }

fn k_strata_kernel_computed_refer_9b2d4aeb_u_kea2b900e__nm_init() -> Tstd_Option_ccceeea5 {
return Tstd_Option_ccceeea5 { v: Arc::new(__nm_Tstd_Option_ccceeea5::C0) };
}

pub fn k_strata_kernel_computed_refer_9b2d4aeb_u_kea2b900e() -> Tstd_Option_ccceeea5 { __nm_konst(5590242668205265835u64, "k_strata_kernel_computed_refer_9b2d4aeb_u_kea2b900e", k_strata_kernel_computed_refer_9b2d4aeb_u_kea2b900e__nm_init) }

fn k_strata_kernel_computed_refer_9b2d4aeb_u_kea87b91f__nm_init() -> Arc<String> {
return Arc::new(String::from("computed:fanout"));
}

pub fn k_strata_kernel_computed_refer_9b2d4aeb_u_kea87b91f() -> Arc<String> { __nm_konst(12070044465103986397u64, "k_strata_kernel_computed_refer_9b2d4aeb_u_kea87b91f", k_strata_kernel_computed_refer_9b2d4aeb_u_kea87b91f__nm_init) }

pub fn k_strata_kernel_computed_refer_9b2d4aeb_u_l_0(mut cp_1: Tstrata_types_Record, mut cp_2: Tstrata_types_Record, mut a0: Tstrata_kernel_computed_Dependent) -> u8 {
return k_strata_kernel_computed_triggered_c0c899d6_u(a0, cp_1, cp_2);
}

pub fn k_strata_kernel_computed_refer_9b2d4aeb_u_l_90(mut cp_91: Tstrata_types_Record, mut a0: Tstd_Tuple2_dbd99d95) -> u8 {
let mut t_92: Tstrata_types_Value;
t_92 = k_strata_kernel_state_Record_get_4ef205d7_u(cp_91, a0.f_0);
return k_strata_types_Value_eq_f48447d0_u(t_92, a0.f_1);
}

pub fn k_strata_kernel_computed_refer_9b2d4aeb_u_o0(mut x_5: Arc<Vec<Tstrata_kernel_computed_Dependent>>, mut a4: Tstrata_types_Record, mut a1: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_TenantSchema, mut a5: Tstrata_types_Principal, mut a6: Tstd_Set_a4e5261e, mut a7: Tstrata_types_Timestamp) -> Tstrata_types_Result_17930b3c {
let mut t_9: Tstrata_types_Result_770d466f;
let mut t_10: Tstrata_types_Result_770d466f;
let mut t_12: u64;
let mut t_13: u64;
let mut r_123: Tstrata_types_Result_17930b3c;
let mut r_124: Tstrata_types_Result_17930b3c;
t_9 = k_strata_kernel_computed_refer_9b2d4aeb_u_kccca2c90();
t_10 = t_9;
t_12 = 0u64;
t_13 = (x_5.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.computed.refer");
let mut t_11: Tstrata_kernel_computed_Dependent;
let mut r_36: Tstrata_types_Result_770d466f;
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = x_5[__nm_ix(t_12)].clone();
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_770d466f::C0(__f0) => {
let mut v_15: Tstd_Set_b3bc1daf;
v_15 = __f0;
r_36 = k_strata_kernel_computed_refer_9b2d4aeb_u_o1(a4.clone(), a1.clone(), t_11, v_15, a2.clone());
}
__nm_Tstrata_types_Result_770d466f::C1(__f0) => {
let mut v_35: Tstrata_types_DomainError;
v_35 = __f0;
r_36 = Tstrata_types_Result_770d466f { v: Arc::new(__nm_Tstrata_types_Result_770d466f::C1(v_35)) };
}
_ => {
__nm_trap();
}
}
}
t_10 = r_36;
t_12 = (t_12).wrapping_add(1u64);
}
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_770d466f::C0(__f0) => {
let mut v_37: Tstd_Set_b3bc1daf;
v_37 = __f0;
r_123 = k_strata_kernel_computed_refer_9b2d4aeb_u_o2(v_37, a1, a2, a4, a0, a5, a6, a7);
}
__nm_Tstrata_types_Result_770d466f::C1(__f0) => {
let mut v_122: Tstrata_types_DomainError;
v_122 = __f0;
r_123 = Tstrata_types_Result_17930b3c { v: Arc::new(__nm_Tstrata_types_Result_17930b3c::C1(v_122)) };
}
_ => {
__nm_trap();
}
}
}
r_124 = r_123;
return r_124;
}

pub fn k_strata_kernel_computed_refer_9b2d4aeb_u_o1(mut a4: Tstrata_types_Record, mut a1: Tstrata_kernel_rules_Lookup, mut t_11: Tstrata_kernel_computed_Dependent, mut v_15: Tstd_Set_b3bc1daf, mut a2: Tstrata_types_ObjectTypeId) -> Tstrata_types_Result_770d466f {
let mut t_16: Tstrata_types_Value;
let mut t_17: Tstrata_types_Result_ead41353;
let mut r_34: Tstrata_types_Result_770d466f;
let mut r_36: Tstrata_types_Result_770d466f;
t_16 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(a4.f_0.clone())) };
t_17 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u(a1, t_11.f_0.clone(), t_11.f_1, t_16);
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_18: Arc<Vec<Tstrata_types_Record>>;
let mut t_19: Tstd_Set_b3bc1daf;
let mut t_21: u64;
let mut t_22: u64;
v_18 = __f0;
t_19 = v_15;
t_21 = 0u64;
t_22 = (v_18.len() as u64);
'l_L_23: loop {
__nm_tick("strata.kernel.computed.refer");
let mut t_20: Tstrata_types_Record;
let mut t_24: u8;
let mut t_25: u8;
let mut t_26: u8;
let mut r_32: Tstd_Set_b3bc1daf;
if ((((t_21) >= (t_22)) as u8)) != 0 {
break 'l_L_23;
} else {
}
t_20 = v_18[__nm_ix(t_21)].clone();
t_24 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_11.f_0.clone(), a2.clone());
t_25 = k_strata_types_RecordId_eq_5262f089_u(t_20.f_0.clone(), a4.f_0.clone());
t_26 = ((t_24) & (t_25));
if (t_26) != 0 {
r_32 = t_19;
} else {
let mut t_27: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_28: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>;
let mut t_29: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_30: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>;
let mut t_31: Tstd_Tuple2_da862ef4;
t_27 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_28 = k_std_Tuple2_cmp_5f72b2af(t_27);
t_29 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_30 = (&*(t_28))(t_29);
t_31 = Tstd_Tuple2_da862ef4 { f_0: t_11.f_0.clone(), f_1: t_20.f_0 };
r_32 = k_std_set_insert_98c9aa16_u(t_30, t_19, t_31);
}
t_19 = r_32;
t_21 = (t_21).wrapping_add(1u64);
}
r_34 = Tstrata_types_Result_770d466f { v: Arc::new(__nm_Tstrata_types_Result_770d466f::C0(t_19)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_33: Tstrata_types_DomainError;
v_33 = __f0;
r_34 = Tstrata_types_Result_770d466f { v: Arc::new(__nm_Tstrata_types_Result_770d466f::C1(v_33)) };
}
_ => {
__nm_trap();
}
}
}
r_36 = r_34;
return r_36;
}

pub fn k_strata_kernel_computed_refer_9b2d4aeb_u_o2(mut v_37: Tstd_Set_b3bc1daf, mut a1: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_ObjectTypeId, mut a4: Tstrata_types_Record, mut a0: Tstrata_types_TenantSchema, mut a5: Tstrata_types_Principal, mut a6: Tstd_Set_a4e5261e, mut a7: Tstrata_types_Timestamp) -> Tstrata_types_Result_17930b3c {
let mut t_38: Big;
let mut t_39: Big;
let mut t_40: u8;
let mut r_121: Tstrata_types_Result_17930b3c;
let mut r_123: Tstrata_types_Result_17930b3c;
t_38 = k_strata_kernel_limits_MAX_COMPUTED_FANOUT_73bb1daa(0u8);
t_39 = k_std_set_size_2cbcf477(v_37.clone());
t_40 = __nm_blt(t_38, t_39);
if (t_40) != 0 {
let mut t_41: Tstrata_types_ErrorKind;
let mut t_42: Arc<String>;
let mut t_43: Big;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut t_46: Big;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Tstrata_types_DomainError;
let mut t_52: Arc<Vec<Tstrata_types_Check>>;
let mut t_53: Arc<String>;
let mut t_54: Big;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Big;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Tstrata_types_Check;
let mut t_62: Arc<Vec<Tstrata_types_Check>>;
let mut t_63: Tstrata_types_DomainError;
t_41 = k_strata_kernel_computed_refer_9b2d4aeb_u_kdc732d74();
t_42 = k_strata_kernel_computed_refer_9b2d4aeb_u_kdddbc92d();
t_43 = k_std_set_size_2cbcf477(v_37.clone());
t_44 = __nm_bdec(t_43);
t_45 = k_strata_kernel_computed_refer_9b2d4aeb_u_k58d421b2();
t_46 = k_strata_kernel_limits_MAX_COMPUTED_FANOUT_73bb1daa(0u8);
t_47 = __nm_bdec(t_46);
t_48 = __nm_cat(t_45, &*{t_47});
t_49 = __nm_cat(t_44, &*{t_48});
t_50 = __nm_cat(t_42, &*{t_49});
t_51 = k_strata_kernel_intent_DomainError_new_996df661_u(t_41, t_50);
t_52 = k_strata_kernel_computed_refer_9b2d4aeb_u_k7e668a85();
t_53 = k_strata_kernel_computed_refer_9b2d4aeb_u_kea87b91f();
t_54 = k_std_set_size_2cbcf477(v_37);
t_55 = __nm_bdec(t_54);
t_56 = k_strata_kernel_computed_refer_9b2d4aeb_u_k9d10b781();
t_57 = k_strata_kernel_limits_MAX_COMPUTED_FANOUT_73bb1daa(0u8);
t_58 = __nm_bdec(t_57);
t_59 = __nm_cat(t_56, &*{t_58});
t_60 = __nm_cat(t_55, &*{t_59});
t_61 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_53, t_60);
t_62 = { let mut __t = t_52; let __v = t_61; __nm_push("strata.kernel.computed.refer", &mut __t, __v); __t };
t_63 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_51, t_62);
r_121 = Tstrata_types_Result_17930b3c { v: Arc::new(__nm_Tstrata_types_Result_17930b3c::C1(t_63)) };
} else {
let mut t_64: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_65: Tstd_Map_4bb70482;
let mut t_66: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_67: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_68: Tstd_Map_4bb70482;
let mut t_69: Tstd_Map_b6bfd7da;
let mut t_70: Tstd_Map_b6bfd7da;
let mut t_71: Tstd_Map_b6bfd7da;
let mut t_72: Tstd_Map_4bb70482;
let mut t_73: Tstrata_types_TenantState;
let mut x_74: Tstrata_kernel_rules_Lookup;
let mut t_75: Arc<Vec<Tstd_Tuple2_da862ef4>>;
let mut t_76: Tstrata_types_Result_17930b3c;
let mut t_77: Tstrata_types_Result_17930b3c;
let mut t_79: u64;
let mut t_80: u64;
t_64 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_65 = a1.f_0.f_7.clone();
t_66 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_67 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_68 = a1.f_0.f_7.clone();
t_69 = k_std_map_empty_cca1c725();
t_70 = k_std_map_get_or_e41e729c_u(t_67, t_68, a2.clone(), t_69);
t_71 = k_std_map_insert_7a9d6b06_u(t_66, t_70, a4.f_0.clone(), a4.clone());
t_72 = k_std_map_insert_f262bfb6_u(t_64, t_65, a2, t_71);
t_73 = Tstrata_types_TenantState { f_7: t_72, ..a1.f_0.clone() };
x_74 = Tstrata_kernel_rules_Lookup { f_0: t_73, f_1: a1.f_1 };
t_75 = k_std_set_elements_13839851(v_37);
t_76 = k_strata_kernel_computed_refer_9b2d4aeb_u_k7031b70d();
t_77 = t_76;
t_79 = 0u64;
t_80 = (t_75.len() as u64);
'l_L_81: loop {
__nm_tick("strata.kernel.computed.refer");
let mut t_78: Tstd_Tuple2_da862ef4;
let mut r_120: Tstrata_types_Result_17930b3c;
if ((((t_79) >= (t_80)) as u8)) != 0 {
break 'l_L_81;
} else {
}
t_78 = t_75[__nm_ix(t_79)].clone();
{ let __nm_s = t_77;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_17930b3c::C0(__f0) => {
let mut v_82: Tstrata_kernel_computed_Recomputed;
let mut t_83: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_84: Tstd_Option_c840c1c2;
let mut r_118: Tstrata_types_Result_17930b3c;
v_82 = __f0;
t_83 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_84 = k_std_map_get_72d7be2b_u(t_83, a0.f_1.clone(), t_78.f_0.clone());
{ let __nm_s = t_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_118 = Tstrata_types_Result_17930b3c { v: Arc::new(__nm_Tstrata_types_Result_17930b3c::C0(v_82)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_85: Tstrata_types_ObjectTypeDef;
let mut t_86: Tstd_Option_f8e46209;
let mut r_117: Tstrata_types_Result_17930b3c;
v_85 = __f0;
t_86 = k_strata_kernel_state_TenantState_record_0f3416b9_u(a1.f_0.clone(), t_78.f_0, t_78.f_1);
{ let __nm_s = t_86;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_117 = Tstrata_types_Result_17930b3c { v: Arc::new(__nm_Tstrata_types_Result_17930b3c::C0(v_82)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_87: Tstrata_types_Record;
let mut t_88: Tstrata_types_Result_9baf6166;
let mut r_116: Tstrata_types_Result_17930b3c;
v_87 = __f0;
t_88 = k_strata_kernel_computed_values_d7eb0ede_u(x_74.clone(), v_85.clone(), v_87.clone(), a5.clone(), a6.clone(), a7.clone());
{ let __nm_s = t_88;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9baf6166::C0(__f0) => {
let mut v_89: Tstd_Map_53439446;
let mut t_93: Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>;
let mut t_94: Arc<Vec<Tstd_Tuple2_dbd99d95>>;
let mut t_95: u8;
let mut r_114: Tstrata_types_Result_17930b3c;
v_89 = __f0;
t_93 = { let __c0 = v_87.clone(); (Arc::new(move |_a0: Tstd_Tuple2_dbd99d95| -> u8 { k_strata_kernel_computed_refer_9b2d4aeb_u_l_90(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>) };
t_94 = k_std_map_entries_53c3aff2(v_89.clone());
t_95 = k_std_array_all_ed145705_u(t_93, t_94);
if (t_95) != 0 {
r_114 = Tstrata_types_Result_17930b3c { v: Arc::new(__nm_Tstrata_types_Result_17930b3c::C0(v_82)) };
} else {
let mut x_96: Tstrata_types_Record;
let mut t_97: u64;
let mut x_98: Tstrata_types_Record;
let mut t_99: Tstd_Option_f8e46209;
let mut t_100: Tstrata_types_Result_bdeb424f;
let mut r_113: Tstrata_types_Result_17930b3c;
x_96 = k_strata_kernel_computed_store_9b29c6db_u(v_87.clone(), v_89);
t_97 = (v_87.f_2.clone()).wrapping_add(1u64);
x_98 = Tstrata_types_Record { f_0: x_96.f_0, f_1: x_96.f_1, f_2: t_97, f_3: x_96.f_3, f_4: x_96.f_4, f_5: a7.clone(), f_6: x_96.f_6 };
t_99 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_87.clone())) };
t_100 = k_strata_kernel_rules_validate_record_0aafab07_u(x_74.clone(), a0.clone(), v_85, x_98.clone(), t_99, a5.clone(), a7.clone());
{ let __nm_s = t_100;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
let mut v_101: Tstrata_kernel_rules_Validation;
let mut t_102: Tstd_Tuple2_4e3a805f;
let mut r_111: Tstrata_types_Result_17930b3c;
v_101 = __f0;
t_102 = k_strata_kernel_rules_Validation_into_resu_bdd715b0_u(v_101, v_82.f_2);
{ let __nm_s = t_102.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_104: Tstrata_types_DeltaOp;
let mut t_105: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_106: Tstd_Option_ccceeea5;
let mut t_107: Tstrata_types_EventBody;
let mut t_108: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_109: Tstrata_kernel_computed_Recomputed;
t_104 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C3(x_98.clone())) };
t_105 = { let mut __t = v_82.f_0; let __v = t_104; __nm_push("strata.kernel.computed.refer", &mut __t, __v); __t };
t_106 = k_strata_kernel_computed_refer_9b2d4aeb_u_kea2b900e();
t_107 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C4(v_87, x_98, t_106)) };
t_108 = { let mut __t = v_82.f_1; let __v = t_107; __nm_push("strata.kernel.computed.refer", &mut __t, __v); __t };
t_109 = Tstrata_kernel_computed_Recomputed { f_0: t_105, f_1: t_108, f_2: t_102.f_1 };
r_111 = Tstrata_types_Result_17930b3c { v: Arc::new(__nm_Tstrata_types_Result_17930b3c::C0(t_109)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_110: Tstrata_types_DomainError;
v_110 = __f0;
r_111 = Tstrata_types_Result_17930b3c { v: Arc::new(__nm_Tstrata_types_Result_17930b3c::C1(v_110)) };
}
_ => {
__nm_trap();
}
}
}
r_113 = r_111;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
let mut v_112: Tstrata_types_DomainError;
v_112 = __f0;
r_113 = Tstrata_types_Result_17930b3c { v: Arc::new(__nm_Tstrata_types_Result_17930b3c::C1(v_112)) };
}
_ => {
__nm_trap();
}
}
}
r_114 = r_113;
}
r_116 = r_114;
}
__nm_Tstrata_types_Result_9baf6166::C1(__f0) => {
let mut v_115: Tstrata_types_DomainError;
v_115 = __f0;
r_116 = Tstrata_types_Result_17930b3c { v: Arc::new(__nm_Tstrata_types_Result_17930b3c::C1(v_115)) };
}
_ => {
__nm_trap();
}
}
}
r_117 = r_116;
}
_ => {
__nm_trap();
}
}
}
r_118 = r_117;
}
_ => {
__nm_trap();
}
}
}
r_120 = r_118;
}
__nm_Tstrata_types_Result_17930b3c::C1(__f0) => {
let mut v_119: Tstrata_types_DomainError;
v_119 = __f0;
r_120 = Tstrata_types_Result_17930b3c { v: Arc::new(__nm_Tstrata_types_Result_17930b3c::C1(v_119)) };
}
_ => {
__nm_trap();
}
}
}
t_77 = r_120;
t_79 = (t_79).wrapping_add(1u64);
}
r_121 = t_77;
}
r_123 = r_121;
return r_123;
}

pub fn k_strata_kernel_computed_through_names_7ccd5451_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_types_FieldId) -> Tstd_Set_284063f7 {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1: Arc<Vec<Tstrata_types_Expr>>;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_3: Arc<Vec<Arc<String>>>;
let mut t_5: u64;
let mut t_6: u64;
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_computed_nodes_bcc8bc0d(a0);
t_2 = k_strata_kernel_computed_through_names_7ccd5451_u_kddcbfb44();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.computed.through_names");
let mut t_4: Tstrata_types_Expr;
let mut r_56: Arc<Vec<Arc<String>>>;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
let mut v_11: Tstrata_types_Scope;
let mut v_12: Arc<String>;
let mut v_13: Arc<String>;
let mut t_14: Tstrata_types_Scope;
let mut t_15: u8;
let mut t_16: u8;
let mut t_17: u8;
let mut r_18: Arc<Vec<Arc<String>>>;
v_11 = __f0;
v_12 = __f1;
v_13 = __f2;
t_14 = k_strata_kernel_computed_through_names_7ccd5451_u_kbdf8400c();
t_15 = k_strata_types_Scope_eq_5d023ac2_u(v_11, t_14);
t_16 = __nm_seq(&*{v_12}, &*{a1.f_0.clone()});
t_17 = ((t_15) & (t_16));
if (t_17) != 0 {
r_18 = { let mut __t = t_3; let __v = v_13; __nm_push("strata.kernel.computed.through_names", &mut __t, __v); __t };
} else {
r_18 = t_3;
}
r_56 = r_18;
}
_ => {
r_56 = t_3;
}
}
}
t_3 = r_56;
t_5 = (t_5).wrapping_add(1u64);
}
return k_std_set_of_array_7ceb5b19_u(t_0, t_3);
}

fn k_strata_kernel_computed_through_names_7ccd5451_u_kbdf8400c__nm_init() -> Tstrata_types_Scope {
return Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
}

pub fn k_strata_kernel_computed_through_names_7ccd5451_u_kbdf8400c() -> Tstrata_types_Scope { __nm_konst(1381333215995123789u64, "k_strata_kernel_computed_through_names_7ccd5451_u_kbdf8400c", k_strata_kernel_computed_through_names_7ccd5451_u_kbdf8400c__nm_init) }

fn k_strata_kernel_computed_through_names_7ccd5451_u_kddcbfb44__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_computed_through_names_7ccd5451_u_kddcbfb44() -> Arc<Vec<Arc<String>>> { __nm_konst(14495751847107230223u64, "k_strata_kernel_computed_through_names_7ccd5451_u_kddcbfb44", k_strata_kernel_computed_through_names_7ccd5451_u_kddcbfb44__nm_init) }

pub fn k_strata_kernel_computed_triggered_c0c899d6_u(mut a0: Tstrata_kernel_computed_Dependent, mut a1: Tstrata_types_Record, mut a2: Tstrata_types_Record) -> u8 {
let mut t_32: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_33: Arc<Vec<Arc<String>>>;
t_32 = { let __c0 = a1; let __c1 = a2; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_computed_triggered_c0c899d6_u_l_0(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_33 = k_std_set_elements_d9bfcab4(a0.f_2);
return k_std_array_any_2cbde623_u(t_32, t_33);
}

fn k_strata_kernel_computed_triggered_c0c899d6_u_k85007557__nm_init() -> Arc<String> {
return Arc::new(String::from("$"));
}

pub fn k_strata_kernel_computed_triggered_c0c899d6_u_k85007557() -> Arc<String> { __nm_konst(872246215626985880u64, "k_strata_kernel_computed_triggered_c0c899d6_u_k85007557", k_strata_kernel_computed_triggered_c0c899d6_u_k85007557__nm_init) }

pub fn k_strata_kernel_computed_triggered_c0c899d6_u_l_0(mut cp_23: Tstrata_types_Record, mut cp_26: Tstrata_types_Record, mut a0: Arc<String>) -> u8 {
let mut t_1: Arc<String>;
let mut t_2: u8;
let mut r_31: u8;
t_1 = k_strata_kernel_computed_triggered_c0c899d6_u_k85007557();
t_2 = k_std_str_starts_with_27c40306_u(a0.clone(), t_1);
if (t_2) != 0 {
r_31 = 1u8;
} else {
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: u8;
let mut r_22: u8;
let mut r_30: u8;
t_3 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_4 = Big::S(64i64);
t_5 = __nm_ble(t_3, t_4);
if (t_5) != 0 {
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: u8;
let mut r_21: u8;
t_6 = Big::S(0i64);
t_7 = k_std_str_char_len_96e96389(a0.clone());
t_8 = __nm_blt(t_6, t_7);
if (t_8) != 0 {
let mut t_9: Big;
let mut t_10: u32;
let mut t_11: u8;
let mut r_20: u8;
t_9 = Big::S(0i64);
t_10 = k_std_str_char_at_1cb2f1fd_u(a0.clone(), t_9);
t_11 = k_std_char_is_ascii_lower_bf9a6c9e(t_10);
if (t_11) != 0 {
let mut t_19: Arc<dyn Fn(u32) -> u8>;
t_19 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_computed_triggered_c0c899d6_u_l_12(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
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
let mut t_24: Tstrata_types_FieldId;
let mut t_25: Tstrata_types_Value;
let mut t_27: Tstrata_types_FieldId;
let mut t_28: Tstrata_types_Value;
let mut t_29: u8;
t_24 = Tstrata_types_FieldId { f_0: a0.clone() };
t_25 = k_strata_kernel_state_Record_get_4ef205d7_u(cp_23, t_24);
t_27 = Tstrata_types_FieldId { f_0: a0 };
t_28 = k_strata_kernel_state_Record_get_4ef205d7_u(cp_26, t_27);
t_29 = k_strata_types_Value_eq_f48447d0_u(t_25, t_28);
r_30 = ((t_29) ^ (1u8));
} else {
r_30 = 1u8;
}
r_31 = r_30;
}
return r_31;
}

pub fn k_strata_kernel_computed_triggered_c0c899d6_u_l_12(mut a0: u32) -> u8 {
let mut t_13: u8;
let mut r_18: u8;
t_13 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_13) != 0 {
r_18 = 1u8;
} else {
let mut t_14: u8;
let mut r_17: u8;
t_14 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_14) != 0 {
r_17 = 1u8;
} else {
let mut t_15: Big;
let mut t_16: Big;
t_15 = k_std_char_code_b1b749bb(a0);
t_16 = Big::S(95i64);
r_17 = __nm_beq(t_15, t_16);
}
r_18 = r_17;
}
return r_18;
}

pub fn k_strata_kernel_computed_written_4b12226a_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstd_Map_53439446) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<Vec<Tstd_Tuple2_dbd99d95>>;
let mut t_1: Tstd_Option_ac72a09a;
let mut t_2: Tstd_Option_ac72a09a;
let mut t_4: u64;
let mut t_5: u64;
t_0 = k_std_map_entries_53c3aff2(a1);
t_1 = k_strata_kernel_computed_written_4b12226a_u_k4697438d();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.computed.written");
let mut t_3: Tstd_Tuple2_dbd99d95;
let mut r_22: Tstd_Option_ac72a09a;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_7: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_8: Tstd_Option_0e9265c3;
let mut r_12: u8;
let mut r_20: Tstd_Option_ac72a09a;
t_7 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_8 = k_std_map_get_57f6cd71_u(t_7, a0.f_2.clone(), t_3.f_0.clone());
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_12 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_9: Tstrata_types_FieldDef;
let mut r_11: u8;
v_9 = __f0;
{ let __nm_s = v_9.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_11 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
r_11 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
}
_ => {
__nm_trap();
}
}
}
if (r_12) != 0 {
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
t_13 = a0.f_0.f_0.clone();
t_14 = k_strata_kernel_computed_written_4b12226a_u_kcfcddd05();
t_15 = __nm_cat(t_13, &*{t_14});
t_16 = t_3.f_0.f_0;
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = k_strata_kernel_computed_written_4b12226a_u_k5b3334b4();
t_19 = __nm_cat(t_17, &*{t_18});
r_20 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_19)) };
} else {
r_20 = k_strata_kernel_computed_written_4b12226a_u_k4697438d();
}
r_22 = r_20;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_22 = t_2;
}
_ => {
__nm_trap();
}
}
}
t_2 = r_22;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

fn k_strata_kernel_computed_written_4b12226a_u_k4697438d__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_computed_written_4b12226a_u_k4697438d() -> Tstd_Option_ac72a09a { __nm_konst(16474258590590893834u64, "k_strata_kernel_computed_written_4b12226a_u_k4697438d", k_strata_kernel_computed_written_4b12226a_u_k4697438d__nm_init) }

fn k_strata_kernel_computed_written_4b12226a_u_k5b3334b4__nm_init() -> Arc<String> {
return Arc::new(String::from(" is computed by the kernel and cannot be written (D-8307)"));
}

pub fn k_strata_kernel_computed_written_4b12226a_u_k5b3334b4() -> Arc<String> { __nm_konst(5767095975607376907u64, "k_strata_kernel_computed_written_4b12226a_u_k5b3334b4", k_strata_kernel_computed_written_4b12226a_u_k5b3334b4__nm_init) }

fn k_strata_kernel_computed_written_4b12226a_u_kcfcddd05__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_computed_written_4b12226a_u_kcfcddd05() -> Arc<String> { __nm_konst(9819823518206267427u64, "k_strata_kernel_computed_written_4b12226a_u_kcfcddd05", k_strata_kernel_computed_written_4b12226a_u_kcfcddd05__nm_init) }

pub fn k_strata_kernel_erasure_BATCH_746b2774(mut a0: u8) -> Big {
return Big::S(100i64);
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_PrincipalId, mut a3: Tstd_Option_e247e6e2, mut a4: Tstd_Option_9c2dd50d, mut a5: Arc<Vec<Tstrata_types_ObjectTypeId>>, mut a6: Arc<Vec<Tstrata_types_InvitationId>>) -> Tstrata_types_Result_af80b2a2 {
let mut r_586: Tstrata_types_Result_af80b2a2;
{ let __nm_s = a1.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_8: Tstrata_types_PrincipalId;
v_8 = __f0.clone();
r_586 = k_strata_kernel_erasure_decide_9c35ae9c_u_o0(a0, a1, a2, a6, v_8, a5, a3, a4);
}
_ => {
let mut t_0: Tstrata_types_ErrorKind;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_DomainError;
t_0 = k_strata_kernel_erasure_decide_9c35ae9c_u_ka0db172a();
t_1 = k_strata_kernel_erasure_decide_9c35ae9c_u_kdd074c38();
t_2 = k_strata_kernel_erasure_decide_9c35ae9c_u_k7ad14fc4();
t_3 = k_strata_kernel_erasure_refuse_f5ea6442_u(t_0, t_1, t_2);
r_586 = Tstrata_types_Result_af80b2a2 { v: Arc::new(__nm_Tstrata_types_Result_af80b2a2::C1(t_3)) };
}
}
}
return r_586;
}

fn k_strata_kernel_erasure_decide_9c35ae9c_u_k131dbcf5__nm_init() -> Arc<String> {
return Arc::new(String::from("false"));
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_k131dbcf5() -> Arc<String> { __nm_konst(18350356584347220942u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_k131dbcf5", k_strata_kernel_erasure_decide_9c35ae9c_u_k131dbcf5__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_k1b491299__nm_init() -> Tstd_Option_8d0e0e39 {
return Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) };
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_k1b491299() -> Tstd_Option_8d0e0e39 { __nm_konst(7219339615678167582u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_k1b491299", k_strata_kernel_erasure_decide_9c35ae9c_u_k1b491299__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_k1f0917e6__nm_init() -> Arc<Vec<Tstrata_types_Effect>> {
return Arc::new(Vec::<Tstrata_types_Effect>::new());
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_k1f0917e6() -> Arc<Vec<Tstrata_types_Effect>> { __nm_konst(10405590679995956183u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_k1f0917e6", k_strata_kernel_erasure_decide_9c35ae9c_u_k1f0917e6__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_k271d8d8d__nm_init() -> Arc<String> {
return Arc::new(String::from("a tenant keeps at least one owner: hand the ownership on before erasing the last owner"));
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_k271d8d8d() -> Arc<String> { __nm_konst(2568684979507326443u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_k271d8d8d", k_strata_kernel_erasure_decide_9c35ae9c_u_k271d8d8d__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_k300bc32e__nm_init() -> Arc<String> {
return Arc::new(String::from("team:"));
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_k300bc32e() -> Arc<String> { __nm_konst(15746119211859797471u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_k300bc32e", k_strata_kernel_erasure_decide_9c35ae9c_u_k300bc32e__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_k3e838ff1__nm_init() -> Tstd_Tuple4_dd7cf8ef {
let mut t_0: Tstd_Set_b3bc1daf;
let mut t_1: Arc<Vec<Tstd_Tuple2_d9448f4b>>;
let mut t_2: Tstd_Set_284063f7;
let mut t_3: Tstd_Option_6699705b;
t_0 = k_std_set_empty_550011d9();
t_1 = Arc::new(Vec::<Tstd_Tuple2_d9448f4b>::new());
t_2 = k_std_set_empty_f00da84b();
t_3 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
return Tstd_Tuple4_dd7cf8ef { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3 };
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_k3e838ff1() -> Tstd_Tuple4_dd7cf8ef { __nm_konst(9239657861565993948u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_k3e838ff1", k_strata_kernel_erasure_decide_9c35ae9c_u_k3e838ff1__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_k481e3d64__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_k481e3d64() -> Arc<Vec<Arc<String>>> { __nm_konst(6783919096881251505u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_k481e3d64", k_strata_kernel_erasure_decide_9c35ae9c_u_k481e3d64__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_k4cf60263__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_k4cf60263() -> Arc<String> { __nm_konst(7810792032530073064u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_k4cf60263", k_strata_kernel_erasure_decide_9c35ae9c_u_k4cf60263__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_k4eea1cf2__nm_init() -> Arc<Vec<Tstrata_types_DeltaOp>> {
return Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_k4eea1cf2() -> Arc<Vec<Tstrata_types_DeltaOp>> { __nm_konst(5281367701135982613u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_k4eea1cf2", k_strata_kernel_erasure_decide_9c35ae9c_u_k4eea1cf2__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_k54d04846__nm_init() -> Arc<String> {
return Arc::new(String::from("erasure:batch"));
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_k54d04846() -> Arc<String> { __nm_konst(15752802632467656401u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_k54d04846", k_strata_kernel_erasure_decide_9c35ae9c_u_k54d04846__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_k5504cf2c__nm_init() -> Arc<Vec<Tstrata_types_TeamDef>> {
return Arc::new(Vec::<Tstrata_types_TeamDef>::new());
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_k5504cf2c() -> Arc<Vec<Tstrata_types_TeamDef>> { __nm_konst(3937484674827439731u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_k5504cf2c", k_strata_kernel_erasure_decide_9c35ae9c_u_k5504cf2c__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_k5ac8117e__nm_init() -> Arc<String> {
return Arc::new(String::from("only an owner of the tenant erases a subject"));
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_k5ac8117e() -> Arc<String> { __nm_konst(2570180979733202990u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_k5ac8117e", k_strata_kernel_erasure_decide_9c35ae9c_u_k5ac8117e__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_k6414d920__nm_init() -> Tstd_Option_5ecd551b {
return Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) };
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_k6414d920() -> Tstd_Option_5ecd551b { __nm_konst(15041647151243043728u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_k6414d920", k_strata_kernel_erasure_decide_9c35ae9c_u_k6414d920__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_k6f086898__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C26) };
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_k6f086898() -> Tstrata_types_ErrorKind { __nm_konst(6574560326215867562u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_k6f086898", k_strata_kernel_erasure_decide_9c35ae9c_u_k6f086898__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_k75607462__nm_init() -> Arc<String> {
return Arc::new(String::from(" records changed, at most "));
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_k75607462() -> Arc<String> { __nm_konst(2967389558476065258u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_k75607462", k_strata_kernel_erasure_decide_9c35ae9c_u_k75607462__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_k7894a391__nm_init() -> Tstd_Option_46839d9d {
let mut t_0: Tstd_Option_e247e6e2;
let mut t_1: Tstd_Option_9c2dd50d;
let mut t_2: Tstd_Tuple3_a9dd18f2;
t_0 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
t_1 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_2 = Tstd_Tuple3_a9dd18f2 { f_0: 0u8, f_1: t_0, f_2: t_1 };
return Tstd_Option_46839d9d { v: Arc::new(__nm_Tstd_Option_46839d9d::C1(t_2)) };
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_k7894a391() -> Tstd_Option_46839d9d { __nm_konst(15104539289887988311u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_k7894a391", k_strata_kernel_erasure_decide_9c35ae9c_u_k7894a391__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_k7a0503d2__nm_init() -> Tstd_Option_e247e6e2 {
return Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_k7a0503d2() -> Tstd_Option_e247e6e2 { __nm_konst(14854253315857319256u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_k7a0503d2", k_strata_kernel_erasure_decide_9c35ae9c_u_k7a0503d2__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_k7ad14fc4__nm_init() -> Arc<String> {
return Arc::new(String::from("a person who owns the tenant erases a subject"));
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_k7ad14fc4() -> Arc<String> { __nm_konst(11859624157305778459u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_k7ad14fc4", k_strata_kernel_erasure_decide_9c35ae9c_u_k7ad14fc4__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_k7b38a122__nm_init() -> Arc<Vec<Tstrata_types_EventBody>> {
return Arc::new(Vec::<Tstrata_types_EventBody>::new());
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_k7b38a122() -> Arc<Vec<Tstrata_types_EventBody>> { __nm_konst(11377149880291223901u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_k7b38a122", k_strata_kernel_erasure_decide_9c35ae9c_u_k7b38a122__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_k860de96c__nm_init() -> Tstrata_types_Check {
return Tstrata_types_Check { f_0: Arc::new(String::from("erasure:an_owner_remains")), f_1: 1u8, f_2: Arc::new(String::from("an owner of the tenant remains")) };
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_k860de96c() -> Tstrata_types_Check { __nm_konst(14905668140697288688u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_k860de96c", k_strata_kernel_erasure_decide_9c35ae9c_u_k860de96c__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_k87b294e3__nm_init() -> Arc<String> {
return Arc::new(String::from(" in one decision; more to do: "));
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_k87b294e3() -> Arc<String> { __nm_konst(15568854715744977093u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_k87b294e3", k_strata_kernel_erasure_decide_9c35ae9c_u_k87b294e3__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_k89a4aff6__nm_init() -> Tstd_Option_6699705b {
return Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_k89a4aff6() -> Tstd_Option_6699705b { __nm_konst(9836172732405601578u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_k89a4aff6", k_strata_kernel_erasure_decide_9c35ae9c_u_k89a4aff6__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_k907390a3__nm_init() -> Arc<String> {
return Arc::new(String::from("true"));
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_k907390a3() -> Arc<String> { __nm_konst(6665016630347186429u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_k907390a3", k_strata_kernel_erasure_decide_9c35ae9c_u_k907390a3__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_k92295e5c__nm_init() -> Arc<String> {
return Arc::new(String::from("held "));
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_k92295e5c() -> Arc<String> { __nm_konst(8206754739551734862u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_k92295e5c", k_strata_kernel_erasure_decide_9c35ae9c_u_k92295e5c__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_k9e1b2622__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
let mut t_0: Arc<Vec<Tstrata_types_Check>>;
let mut t_1: Tstrata_types_Check;
t_0 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_1 = Tstrata_types_Check { f_0: Arc::new(String::from("erasure:owner_only")), f_1: 1u8, f_2: Arc::new(String::from("the actor owns the tenant")) };
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.erasure.decide", &mut __t, __v); __t };
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_k9e1b2622() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(6314171801837224272u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_k9e1b2622", k_strata_kernel_erasure_decide_9c35ae9c_u_k9e1b2622__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_ka0db172a__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_ka0db172a() -> Tstrata_types_ErrorKind { __nm_konst(13812833378943586453u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_ka0db172a", k_strata_kernel_erasure_decide_9c35ae9c_u_ka0db172a__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_ka8a16812__nm_init() -> Arc<String> {
return Arc::new(String::from("erasure:an_owner_remains"));
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_ka8a16812() -> Arc<String> { __nm_konst(10024530299491956872u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_ka8a16812", k_strata_kernel_erasure_decide_9c35ae9c_u_ka8a16812__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_kaa248315__nm_init() -> Tstd_Option_98a2e51a {
return Tstd_Option_98a2e51a { v: Arc::new(__nm_Tstd_Option_98a2e51a::C0) };
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_kaa248315() -> Tstd_Option_98a2e51a { __nm_konst(12114457524424704637u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_kaa248315", k_strata_kernel_erasure_decide_9c35ae9c_u_kaa248315__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_kaade5cc2__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_kaade5cc2() -> Arc<String> { __nm_konst(4197772123573353316u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_kaade5cc2", k_strata_kernel_erasure_decide_9c35ae9c_u_kaade5cc2__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_kadc144cb__nm_init() -> Arc<String> {
return Arc::new(String::from(": a legal hold on the record type suspends its erasure (PRV-355)"));
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_kadc144cb() -> Arc<String> { __nm_konst(14024052315607755860u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_kadc144cb", k_strata_kernel_erasure_decide_9c35ae9c_u_kadc144cb__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_kaf5686dd__nm_init() -> Arc<String> {
return Arc::new(String::from(": the field that names the subject is not text, so the principal cannot be matched to it"));
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_kaf5686dd() -> Arc<String> { __nm_konst(7743568205105083020u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_kaf5686dd", k_strata_kernel_erasure_decide_9c35ae9c_u_kaf5686dd__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_kb586b0b2__nm_init() -> Arc<Vec<Tstd_Tuple2_d9448f4b>> {
return Arc::new(Vec::<Tstd_Tuple2_d9448f4b>::new());
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_kb586b0b2() -> Arc<Vec<Tstd_Tuple2_d9448f4b>> { __nm_konst(16234727852160542910u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_kb586b0b2", k_strata_kernel_erasure_decide_9c35ae9c_u_kb586b0b2__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_kc2542375__nm_init() -> Arc<Vec<Tstrata_types_ScopedRole>> {
return Arc::new(Vec::<Tstrata_types_ScopedRole>::new());
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_kc2542375() -> Arc<Vec<Tstrata_types_ScopedRole>> { __nm_konst(17063625317694265743u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_kc2542375", k_strata_kernel_erasure_decide_9c35ae9c_u_kc2542375__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_kcd0df802__nm_init() -> Arc<String> {
return Arc::new(String::from("unresolved "));
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_kcd0df802() -> Arc<String> { __nm_konst(10312353898385213699u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_kcd0df802", k_strata_kernel_erasure_decide_9c35ae9c_u_kcd0df802__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_kd00b0503__nm_init() -> Arc<Vec<Tstrata_types_InvitationId>> {
return Arc::new(Vec::<Tstrata_types_InvitationId>::new());
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_kd00b0503() -> Arc<Vec<Tstrata_types_InvitationId>> { __nm_konst(5313586759079344263u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_kd00b0503", k_strata_kernel_erasure_decide_9c35ae9c_u_kd00b0503__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_kd8b0df4b__nm_init() -> Tstd_Option_9c2dd50d {
return Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_kd8b0df4b() -> Tstd_Option_9c2dd50d { __nm_konst(16086702463219142784u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_kd8b0df4b", k_strata_kernel_erasure_decide_9c35ae9c_u_kd8b0df4b__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_kdd074c38__nm_init() -> Arc<String> {
return Arc::new(String::from("erasure:owner_only"));
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_kdd074c38() -> Arc<String> { __nm_konst(2329716819012220033u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_kdd074c38", k_strata_kernel_erasure_decide_9c35ae9c_u_kdd074c38__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_kdfa38bfb__nm_init() -> Tstd_Option_1e1b3699 {
return Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_kdfa38bfb() -> Tstd_Option_1e1b3699 { __nm_konst(17905112568330075887u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_kdfa38bfb", k_strata_kernel_erasure_decide_9c35ae9c_u_kdfa38bfb__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_kef382b56__nm_init() -> Tstd_Option_ccceeea5 {
return Tstd_Option_ccceeea5 { v: Arc::new(__nm_Tstd_Option_ccceeea5::C0) };
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_kef382b56() -> Tstd_Option_ccceeea5 { __nm_konst(14148665504911847663u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_kef382b56", k_strata_kernel_erasure_decide_9c35ae9c_u_kef382b56__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_kf995642b__nm_init() -> Arc<String> {
return Arc::new(String::from(" record "));
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_kf995642b() -> Arc<String> { __nm_konst(12429191962913632935u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_kf995642b", k_strata_kernel_erasure_decide_9c35ae9c_u_kf995642b__nm_init) }

fn k_strata_kernel_erasure_decide_9c35ae9c_u_kfd18e9e9__nm_init() -> Tstd_Option_46839d9d {
return Tstd_Option_46839d9d { v: Arc::new(__nm_Tstd_Option_46839d9d::C0) };
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_kfd18e9e9() -> Tstd_Option_46839d9d { __nm_konst(2244999901638070104u64, "k_strata_kernel_erasure_decide_9c35ae9c_u_kfd18e9e9", k_strata_kernel_erasure_decide_9c35ae9c_u_kfd18e9e9__nm_init) }

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_l_108(mut cp_109: Tstrata_types_InvitationId, mut a0: Tstrata_types_InvitationId) -> u8 {
return k_strata_types_InvitationId_eq_7ae1e186_u(a0, cp_109);
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_l_127(mut cp_128: Tstrata_types_InvitationId, mut a0: Tstrata_types_InvitationId) -> u8 {
return k_strata_types_InvitationId_eq_7ae1e186_u(a0, cp_128);
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_l_148(mut cp_150: Tstrata_types_PrincipalId, mut a0: Tstd_Tuple2_e6fda874) -> u8 {
let mut t_149: Tstrata_types_PrincipalId;
let mut t_151: u8;
let mut t_152: u8;
let mut t_153: Tstd_Option_1e1b3699;
let mut r_155: u8;
let mut t_156: u8;
t_149 = a0.f_1.f_4.clone();
t_151 = k_strata_types_PrincipalId_eq_f32e258b_u(t_149, cp_150.clone());
t_152 = ((t_151) ^ (1u8));
t_153 = a0.f_1.f_5;
{ let __nm_s = t_153;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_155 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_154: Tstrata_types_PrincipalId;
v_154 = __f0;
r_155 = k_strata_types_PrincipalId_eq_f32e258b_u(v_154, cp_150);
}
_ => {
__nm_trap();
}
}
}
t_156 = ((r_155) ^ (1u8));
return ((t_152) & (t_156));
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_l_160(mut cp_163: Tstrata_types_PrincipalId, mut a0: Tstd_Tuple2_e6fda874) -> Tstd_Tuple2_e6fda874 {
let mut t_161: Tstd_Option_1e1b3699;
let mut r_164: u8;
let mut r_165: Tstd_Option_1e1b3699;
let mut t_166: Tstrata_types_HeldOperation;
t_161 = a0.f_1.f_11.clone();
{ let __nm_s = t_161;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_164 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_162: Tstrata_types_PrincipalId;
v_162 = __f0;
r_164 = k_strata_types_PrincipalId_eq_f32e258b_u(v_162, cp_163);
}
_ => {
__nm_trap();
}
}
}
if (r_164) != 0 {
r_165 = k_strata_kernel_erasure_decide_9c35ae9c_u_kdfa38bfb();
} else {
r_165 = a0.f_1.f_11.clone();
}
t_166 = Tstrata_types_HeldOperation { f_11: r_165, ..a0.f_1 };
return Tstd_Tuple2_e6fda874 { f_0: a0.f_0, f_1: t_166 };
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_l_269(mut a0: Tstrata_types_TeamDef) -> Tstrata_types_TeamId {
return a0.f_0;
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_l_312(mut cp_313: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_ObjectTypeId) -> u8 {
return k_strata_types_ObjectTypeId_eq_ee014195_u(a0, cp_313);
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_l_316(mut cp_317: Tstrata_types_Record, mut cp_318: Tstrata_types_PrincipalId, mut a0: Tstrata_types_FieldDef) -> u8 {
return k_strata_kernel_erasure_is_subject_of_b461e7b8_u(a0, cp_317, cp_318);
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_l_402(mut cp_403: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_ObjectTypeId) -> u8 {
return k_strata_types_ObjectTypeId_eq_ee014195_u(a0, cp_403);
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_l_406(mut cp_407: Tstrata_types_Record, mut cp_408: Tstrata_types_PrincipalId, mut a0: Tstrata_types_FieldDef) -> u8 {
return k_strata_kernel_erasure_is_subject_of_b461e7b8_u(a0, cp_407, cp_408);
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_l_44(mut cp_45: Tstrata_types_PrincipalId, mut a0: Tstrata_types_ScopedRole) -> u8 {
let mut t_46: u8;
t_46 = k_strata_types_PrincipalId_eq_f32e258b_u(a0.f_0, cp_45);
return ((t_46) ^ (1u8));
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_l_523(mut a0: Tstd_Tuple2_d9448f4b) -> Tstrata_types_DeltaOp {
let mut t_524: Tstrata_types_Record;
t_524 = a0.f_1.f_0;
return Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C3(t_524)) };
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_l_531(mut a0: Tstd_Tuple2_d9448f4b) -> Tstrata_types_EventBody {
let mut t_532: Tstrata_types_Record;
let mut t_533: Tstrata_types_Record;
let mut t_534: Tstd_Option_ccceeea5;
t_532 = a0.f_1.f_1.clone();
t_533 = a0.f_1.f_0;
t_534 = k_strata_kernel_erasure_decide_9c35ae9c_u_kef382b56();
return Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C4(t_532, t_533, t_534)) };
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_l_545(mut a0: Tstd_Tuple2_d9448f4b) -> Tstrata_types_ErasedRecord {
let mut t_546: Tstrata_types_Record;
let mut t_547: Arc<Vec<Tstrata_types_FieldId>>;
t_546 = a0.f_1.f_0.clone();
t_547 = a0.f_1.f_2;
return Tstrata_types_ErasedRecord { f_0: a0.f_0, f_1: t_546.f_0, f_2: t_547 };
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_l_566(mut a0: Tstd_Tuple2_d9448f4b) -> Tstrata_types_ErasedRecord {
let mut t_567: Tstrata_types_Record;
let mut t_568: Arc<Vec<Tstrata_types_FieldId>>;
t_567 = a0.f_1.f_0.clone();
t_568 = a0.f_1.f_2;
return Tstrata_types_ErasedRecord { f_0: a0.f_0, f_1: t_567.f_0, f_2: t_568 };
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_l_88(mut cp_89: Tstrata_types_InvitationId, mut a0: Tstrata_types_InvitationId) -> u8 {
return k_strata_types_InvitationId_eq_7ae1e186_u(a0, cp_89);
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_o0(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_PrincipalId, mut a6: Arc<Vec<Tstrata_types_InvitationId>>, mut v_8: Tstrata_types_PrincipalId, mut a5: Arc<Vec<Tstrata_types_ObjectTypeId>>, mut a3: Tstd_Option_e247e6e2, mut a4: Tstd_Option_9c2dd50d) -> Tstrata_types_Result_af80b2a2 {
let mut t_9: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_10: Tstd_Set_a4e5261e;
let mut t_11: Tstrata_types_RoleId;
let mut t_12: u8;
let mut r_585: Tstrata_types_Result_af80b2a2;
let mut r_586: Tstrata_types_Result_af80b2a2;
t_9 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.f_0.clone(), a1.f_1.clone());
t_11 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_12 = k_std_set_has_4580e789_u(t_9, t_10, t_11);
if (t_12) != 0 {
r_585 = k_strata_kernel_erasure_decide_9c35ae9c_u_o1(a0, a2, a1, a6, v_8, a5, a3, a4);
} else {
let mut t_581: Tstrata_types_ErrorKind;
let mut t_582: Arc<String>;
let mut t_583: Arc<String>;
let mut t_584: Tstrata_types_DomainError;
t_581 = k_strata_kernel_erasure_decide_9c35ae9c_u_ka0db172a();
t_582 = k_strata_kernel_erasure_decide_9c35ae9c_u_kdd074c38();
t_583 = k_strata_kernel_erasure_decide_9c35ae9c_u_k5ac8117e();
t_584 = k_strata_kernel_erasure_refuse_f5ea6442_u(t_581, t_582, t_583);
r_585 = Tstrata_types_Result_af80b2a2 { v: Arc::new(__nm_Tstrata_types_Result_af80b2a2::C1(t_584)) };
}
r_586 = r_585;
return r_586;
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_o1(mut a0: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_PrincipalId, mut a1: Tstrata_types_Context, mut a6: Arc<Vec<Tstrata_types_InvitationId>>, mut v_8: Tstrata_types_PrincipalId, mut a5: Arc<Vec<Tstrata_types_ObjectTypeId>>, mut a3: Tstd_Option_e247e6e2, mut a4: Tstd_Option_9c2dd50d) -> Tstrata_types_Result_af80b2a2 {
let mut x_13: Tstrata_types_TenantSchema;
let mut x_14: Tstd_Map_b4c7e4e8;
let mut t_15: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut x_16: u8;
let mut t_17: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut x_18: Tstd_Map_b4c7e4e8;
let mut x_19: Tstrata_types_Timestamp;
let mut t_20: Arc<Vec<Tstrata_types_TeamDef>>;
let mut t_21: Arc<Vec<Tstrata_types_TeamDef>>;
let mut t_22: Tstd_Tuple2_56403605;
let mut t_23: Tstd_Tuple2_56403605;
let mut t_25: u64;
let mut t_26: u64;
let mut x_36: Tstd_Tuple2_56403605;
let mut x_37: Tstrata_types_TenantSchema;
let mut x_38: Arc<Vec<Tstrata_types_TeamDef>>;
let mut x_39: Tstd_Option_5ecd551b;
let mut r_41: Big;
let mut x_42: Big;
let mut r_48: Arc<Vec<Tstrata_types_ScopedRole>>;
let mut x_49: Arc<Vec<Tstrata_types_ScopedRole>>;
let mut x_50: Big;
let mut t_51: u8;
let mut x_52: u8;
let mut r_58: Tstrata_types_TenantSchema;
let mut x_59: Tstrata_types_TenantSchema;
let mut t_60: Arc<Vec<Tstrata_types_InvitationDef>>;
let mut t_61: Arc<Vec<Tstrata_types_InvitationId>>;
let mut t_62: Tstd_Tuple2_6eeffdaf;
let mut t_63: Tstd_Tuple2_6eeffdaf;
let mut t_65: u64;
let mut t_66: u64;
let mut x_143: Tstd_Tuple2_6eeffdaf;
let mut x_144: Tstrata_types_TenantSchema;
let mut x_145: Arc<Vec<Tstrata_types_InvitationId>>;
let mut r_182: Tstd_Tuple2_0e8f2c87;
let mut x_183: Tstd_Tuple2_0e8f2c87;
let mut x_184: Tstrata_types_TenantSchema;
let mut x_185: u8;
let mut t_186: Big;
let mut t_187: Big;
let mut t_188: u8;
let mut t_189: Big;
let mut t_190: Big;
let mut t_191: u8;
let mut t_192: u8;
let mut t_193: u8;
let mut t_194: u8;
let mut x_195: u8;
let mut x_196: Arc<Vec<Tstrata_types_Check>>;
let mut r_198: Arc<Vec<Tstrata_types_Check>>;
let mut x_199: Arc<Vec<Tstrata_types_Check>>;
let mut t_200: Big;
let mut t_201: Tstd_Set_129b97bf;
let mut t_202: Big;
let mut t_203: u8;
let mut t_204: Tstd_Set_129b97bf;
let mut t_205: Big;
let mut t_206: Big;
let mut t_207: u8;
let mut t_208: u8;
let mut x_209: u8;
let mut x_210: Arc<Vec<Tstrata_kernel_erasure_Declared>>;
let mut t_211: Arc<Vec<Arc<String>>>;
let mut t_212: Arc<Vec<Arc<String>>>;
let mut t_214: u64;
let mut t_215: u64;
let mut x_231: Arc<Vec<Arc<String>>>;
let mut r_235: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut x_236: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_237: Big;
let mut t_238: Big;
let mut t_239: u8;
let mut t_240: Big;
let mut t_241: Big;
let mut t_242: u8;
let mut t_243: u8;
let mut t_244: u8;
let mut t_245: u8;
let mut r_247: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut x_248: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_249: Big;
let mut t_250: Big;
let mut t_251: u8;
let mut t_252: u8;
let mut r_256: Arc<Vec<Tstrata_types_EventBody>>;
let mut x_257: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_258: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_260: u64;
let mut t_261: u64;
let mut x_268: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_270: Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_TeamId>;
let mut t_271: Arc<Vec<Tstrata_types_TeamId>>;
let mut t_272: u64;
let mut t_273: u64;
let mut x_275: Arc<Vec<Tstrata_types_TeamId>>;
let mut t_276: Tstd_Tuple4_dd7cf8ef;
let mut t_277: Tstd_Tuple4_dd7cf8ef;
let mut t_279: u64;
let mut t_280: u64;
let mut x_349: Tstd_Tuple4_dd7cf8ef;
let mut t_350: Arc<Vec<Tstd_Tuple2_d9448f4b>>;
let mut t_351: Tstd_Option_6699705b;
let mut t_352: Tstd_Option_46839d9d;
let mut t_353: Tstd_Tuple5_d3887029;
let mut t_354: Tstd_Tuple5_d3887029;
let mut t_356: u64;
let mut t_357: u64;
let mut x_478: Tstd_Tuple5_d3887029;
let mut r_480: u8;
let mut r_517: Tstd_Tuple6_e4ef4ace;
let mut x_518: Tstd_Tuple6_e4ef4ace;
let mut r_580: Tstrata_types_Result_af80b2a2;
let mut r_585: Tstrata_types_Result_af80b2a2;
x_13 = a0.f_0.f_5.clone();
x_14 = a0.f_0.f_6.clone();
t_15 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
x_16 = k_std_map_has_364f4ccb_u(t_15, x_14.clone(), a2.clone());
t_17 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
x_18 = k_std_map_remove_65b1cf9c_u(t_17, x_14.clone(), a2.clone());
x_19 = a1.f_3;
t_20 = k_strata_kernel_schema_TenantSchema_all_te_331d645c(x_13.clone());
t_21 = k_strata_kernel_erasure_decide_9c35ae9c_u_k5504cf2c();
t_22 = Tstd_Tuple2_56403605 { f_0: x_13.clone(), f_1: t_21 };
t_23 = t_22;
t_25 = 0u64;
t_26 = (t_20.len() as u64);
'l_L_27: loop {
__nm_tick("strata.kernel.erasure.decide");
let mut t_24: Tstrata_types_TeamDef;
let mut t_28: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_29: Tstd_Set_129b97bf;
let mut x_30: Tstrata_types_TeamDef;
let mut t_31: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_32: u8;
let mut r_35: Tstd_Tuple2_56403605;
if ((((t_25) >= (t_26)) as u8)) != 0 {
break 'l_L_27;
} else {
}
t_24 = t_20[__nm_ix(t_25)].clone();
t_28 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_29 = k_std_set_remove_f37f5f55_u(t_28, t_24.f_2.clone(), a2.clone());
x_30 = Tstrata_types_TeamDef { f_0: t_24.f_0, f_1: t_24.f_1, f_2: t_29, f_3: t_24.f_3 };
t_31 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_32 = k_std_set_has_f7dc0dff_u(t_31, t_24.f_2, a2.clone());
if (t_32) != 0 {
r_35 = k_strata_kernel_erasure_decide_9c35ae9c_u_o12(t_23, x_30);
} else {
r_35 = t_23;
}
t_23 = r_35;
t_25 = (t_25).wrapping_add(1u64);
}
x_36 = t_23;
x_37 = x_36.f_0;
x_38 = x_36.f_1;
x_39 = x_37.f_21.clone();
{ let __nm_s = x_39.clone();
match &*__nm_s.v {
__nm_Tstd_Option_5ecd551b::C0 => {
r_41 = Big::S(0i64);
}
__nm_Tstd_Option_5ecd551b::C1(__f0) => {
let mut v_40: Arc<Vec<Tstrata_types_ScopedRole>>;
v_40 = __f0.clone();
r_41 = __nm_bofu(((({v_40}.len() as u64)) as u128));
}
_ => {
__nm_trap();
}
}
}
x_42 = r_41;
{ let __nm_s = x_39.clone();
match &*__nm_s.v {
__nm_Tstd_Option_5ecd551b::C0 => {
r_48 = k_strata_kernel_erasure_decide_9c35ae9c_u_kc2542375();
}
__nm_Tstd_Option_5ecd551b::C1(__f0) => {
let mut v_43: Arc<Vec<Tstrata_types_ScopedRole>>;
let mut t_47: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>;
v_43 = __f0.clone();
t_47 = { let __c0 = a2.clone(); (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_erasure_decide_9c35ae9c_u_l_44(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
r_48 = k_std_array_filter_718768e5_u(t_47, v_43);
}
_ => {
__nm_trap();
}
}
}
x_49 = r_48;
x_50 = __nm_bofu((((x_49.len() as u64)) as u128));
t_51 = __nm_beq(x_42, x_50);
x_52 = ((t_51) ^ (1u8));
{ let __nm_s = x_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_5ecd551b::C0 => {
r_58 = x_37;
}
__nm_Tstd_Option_5ecd551b::C1(__f0) => {
r_58 = k_strata_kernel_erasure_decide_9c35ae9c_u_o13(x_49, x_37);
}
_ => {
__nm_trap();
}
}
}
x_59 = r_58;
t_60 = k_strata_kernel_schema_TenantSchema_all_in_f85f0ee1(x_13.clone());
t_61 = k_strata_kernel_erasure_decide_9c35ae9c_u_kd00b0503();
t_62 = Tstd_Tuple2_6eeffdaf { f_0: x_59, f_1: t_61 };
t_63 = t_62;
t_65 = 0u64;
t_66 = (t_60.len() as u64);
'l_L_67: loop {
__nm_tick("strata.kernel.erasure.decide");
let mut t_64: Tstrata_types_InvitationDef;
let mut x_68: Tstrata_types_InvitationId;
let mut x_69: Arc<String>;
let mut x_70: Tstd_Set_a4e5261e;
let mut x_71: Tstrata_types_PrincipalId;
let mut x_72: Tstd_Option_1e1b3699;
let mut x_73: Tstd_Option_b2614e51;
let mut x_74: Tstd_Option_1e1b3699;
let mut t_75: u8;
let mut r_77: u8;
let mut r_79: u8;
let mut t_80: u8;
let mut t_81: u8;
let mut r_83: u8;
let mut t_84: Big;
let mut t_85: Big;
let mut t_86: u8;
let mut t_87: u8;
let mut t_90: Arc<dyn Fn(Tstrata_types_InvitationId) -> u8>;
let mut t_91: u8;
let mut r_93: u8;
let mut r_95: u8;
let mut t_96: u8;
let mut t_97: u8;
let mut t_98: u8;
let mut t_99: u8;
let mut r_142: Tstd_Tuple2_6eeffdaf;
if ((((t_65) >= (t_66)) as u8)) != 0 {
break 'l_L_67;
} else {
}
t_64 = t_60[__nm_ix(t_65)].clone();
x_68 = t_64.f_0;
x_69 = t_64.f_1;
x_70 = t_64.f_2;
x_71 = t_64.f_3;
x_72 = t_64.f_4;
x_73 = t_64.f_5;
x_74 = t_64.f_6;
t_75 = k_strata_types_PrincipalId_eq_f32e258b_u(x_71.clone(), a2.clone());
{ let __nm_s = x_72.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_77 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
r_77 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_74.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_79 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
r_79 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_80 = ((r_77) & (r_79));
t_81 = ((t_75) & (t_80));
{ let __nm_s = x_72.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_83 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_82: Tstrata_types_PrincipalId;
v_82 = __f0.clone();
r_83 = k_strata_types_PrincipalId_eq_f32e258b_u(v_82, a2.clone());
}
_ => {
__nm_trap();
}
}
}
t_84 = Big::S(0i64);
t_85 = __nm_bofu(((__nm_sblen(&*{x_69.clone()})) as u128));
t_86 = __nm_blt(t_84, t_85);
t_87 = ((r_83) & (t_86));
t_90 = { let __c0 = x_68.clone(); (Arc::new(move |_a0: Tstrata_types_InvitationId| -> u8 { k_strata_kernel_erasure_decide_9c35ae9c_u_l_88(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> u8>) };
t_91 = k_std_array_any_5fcf36f1_u(t_90, a6.clone());
{ let __nm_s = x_72.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_93 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
r_93 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_74.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_95 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
r_95 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_96 = ((r_93) & (r_95));
t_97 = ((t_91) & (t_96));
t_98 = ((t_87) | (t_97));
t_99 = ((t_81) | (t_98));
if (t_99) != 0 {
r_142 = k_strata_kernel_erasure_decide_9c35ae9c_u_o2(t_63, x_68, x_72, a2.clone(), x_69, a6.clone(), x_74, x_71, v_8.clone());
} else {
r_142 = t_63;
}
t_63 = r_142;
t_65 = (t_65).wrapping_add(1u64);
}
x_143 = t_63;
x_144 = x_143.f_0;
x_145 = x_143.f_1;
{ let __nm_s = x_144.f_23.clone();
match &*__nm_s.v {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_182 = Tstd_Tuple2_0e8f2c87 { f_0: x_144, f_1: 0u8 };
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
let mut v_146: Tstd_Map_1df81b76;
v_146 = __f0.clone();
r_182 = k_strata_kernel_erasure_decide_9c35ae9c_u_o3(a2.clone(), v_146, x_144);
}
_ => {
__nm_trap();
}
}
}
x_183 = r_182;
x_184 = x_183.f_0;
x_185 = x_183.f_1;
t_186 = Big::S(0i64);
t_187 = __nm_bofu((((x_38.len() as u64)) as u128));
t_188 = __nm_blt(t_186, t_187);
t_189 = Big::S(0i64);
t_190 = __nm_bofu((((x_145.len() as u64)) as u128));
t_191 = __nm_blt(t_189, t_190);
t_192 = ((t_191) | (x_185));
t_193 = ((t_188) | (t_192));
t_194 = ((x_52) | (t_193));
x_195 = ((x_16) | (t_194));
x_196 = k_strata_kernel_erasure_decide_9c35ae9c_u_k9e1b2622();
if (x_195) != 0 {
let mut t_197: Tstrata_types_Check;
t_197 = k_strata_kernel_erasure_decide_9c35ae9c_u_k860de96c();
r_198 = { let mut __t = x_196; let __v = t_197; __nm_push("strata.kernel.erasure.decide", &mut __t, __v); __t };
} else {
r_198 = x_196;
}
x_199 = r_198;
t_200 = Big::S(0i64);
t_201 = k_strata_kernel_erasure_owners_0f7681e6_u(x_14, x_13.clone());
t_202 = k_std_set_size_fe7323d7(t_201);
t_203 = __nm_blt(t_200, t_202);
t_204 = k_strata_kernel_erasure_owners_0f7681e6_u(x_18, x_184.clone());
t_205 = k_std_set_size_fe7323d7(t_204);
t_206 = Big::S(0i64);
t_207 = __nm_beq(t_205, t_206);
t_208 = ((t_203) & (t_207));
x_209 = ((x_195) & (t_208));
x_210 = k_strata_kernel_erasure_declared_c3d6dc98(x_13);
t_211 = k_strata_kernel_erasure_decide_9c35ae9c_u_k481e3d64();
t_212 = t_211;
t_214 = 0u64;
t_215 = (x_210.len() as u64);
'l_L_216: loop {
__nm_tick("strata.kernel.erasure.decide");
let mut t_213: Tstrata_kernel_erasure_Declared;
let mut t_217: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_218: Arc<Vec<Arc<String>>>;
let mut t_220: u64;
let mut t_221: u64;
if ((((t_214) >= (t_215)) as u8)) != 0 {
break 'l_L_216;
} else {
}
t_213 = x_210[__nm_ix(t_214)].clone();
t_217 = k_std_set_elements_78e553b6(t_213.f_2);
t_218 = t_212;
t_220 = 0u64;
t_221 = (t_217.len() as u64);
'l_L_222: loop {
__nm_tick("strata.kernel.erasure.decide");
let mut t_219: Tstrata_types_FieldId;
let mut t_223: Arc<String>;
let mut t_224: Tstrata_types_ObjectTypeId;
let mut t_225: Arc<String>;
let mut t_226: Arc<String>;
let mut t_227: Arc<String>;
let mut t_228: Arc<String>;
let mut t_229: Arc<String>;
let mut t_230: Arc<String>;
if ((((t_220) >= (t_221)) as u8)) != 0 {
break 'l_L_222;
} else {
}
t_219 = t_217[__nm_ix(t_220)].clone();
t_223 = k_strata_kernel_erasure_decide_9c35ae9c_u_kcd0df802();
t_224 = t_213.f_0.f_0.clone();
t_225 = k_strata_kernel_erasure_decide_9c35ae9c_u_kaade5cc2();
t_226 = k_strata_kernel_erasure_decide_9c35ae9c_u_kaf5686dd();
t_227 = __nm_cat(t_219.f_0, &*{t_226});
t_228 = __nm_cat(t_225, &*{t_227});
t_229 = __nm_cat(t_224.f_0, &*{t_228});
t_230 = __nm_cat(t_223, &*{t_229});
{ let __v = t_230; __nm_push("strata.kernel.erasure.decide", &mut t_218, __v); }
t_220 = (t_220).wrapping_add(1u64);
}
t_212 = t_218;
t_214 = (t_214).wrapping_add(1u64);
}
x_231 = t_212;
if (x_16) != 0 {
r_235 = k_strata_kernel_erasure_decide_9c35ae9c_u_o14(a2.clone());
} else {
r_235 = k_strata_kernel_erasure_decide_9c35ae9c_u_k4eea1cf2();
}
x_236 = r_235;
t_237 = Big::S(0i64);
t_238 = __nm_bofu((((x_38.len() as u64)) as u128));
t_239 = __nm_blt(t_237, t_238);
t_240 = Big::S(0i64);
t_241 = __nm_bofu((((x_145.len() as u64)) as u128));
t_242 = __nm_blt(t_240, t_241);
t_243 = ((x_52) | (x_185));
t_244 = ((t_242) | (t_243));
t_245 = ((t_239) | (t_244));
if (t_245) != 0 {
let mut t_246: Tstrata_types_DeltaOp;
t_246 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(x_184)) };
r_247 = { let mut __t = x_236; let __v = t_246; __nm_push("strata.kernel.erasure.decide", &mut __t, __v); __t };
} else {
r_247 = x_236;
}
x_248 = r_247;
t_249 = Big::S(0i64);
t_250 = __nm_bofu((((x_38.len() as u64)) as u128));
t_251 = __nm_blt(t_249, t_250);
t_252 = ((x_16) | (t_251));
if (t_252) != 0 {
r_256 = k_strata_kernel_erasure_decide_9c35ae9c_u_o15(a2.clone());
} else {
r_256 = k_strata_kernel_erasure_decide_9c35ae9c_u_k7b38a122();
}
x_257 = r_256;
t_258 = x_257;
t_260 = 0u64;
t_261 = (x_38.len() as u64);
'l_L_262: loop {
__nm_tick("strata.kernel.erasure.decide");
let mut t_259: Tstrata_types_TeamDef;
let mut t_263: Arc<String>;
let mut t_264: Arc<String>;
let mut t_265: Arc<String>;
let mut t_266: Tstrata_types_PrincipalId;
let mut t_267: Tstrata_types_EventBody;
if ((((t_260) >= (t_261)) as u8)) != 0 {
break 'l_L_262;
} else {
}
t_259 = x_38[__nm_ix(t_260)].clone();
t_263 = k_strata_kernel_erasure_decide_9c35ae9c_u_k300bc32e();
t_264 = t_259.f_0.f_0;
t_265 = __nm_cat(t_263, &*{t_264});
t_266 = Tstrata_types_PrincipalId { f_0: t_265 };
t_267 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C2(t_266, t_259.f_3)) };
{ let __v = t_267; __nm_push("strata.kernel.erasure.decide", &mut t_258, __v); }
t_260 = (t_260).wrapping_add(1u64);
}
x_268 = t_258;
t_270 = { (Arc::new(move |_a0: Tstrata_types_TeamDef| -> Tstrata_types_TeamId { k_strata_kernel_erasure_decide_9c35ae9c_u_l_269(_a0) }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_TeamId>) };
t_271 = Arc::new(Vec::<Tstrata_types_TeamId>::new());
t_272 = 0u64;
t_273 = (x_38.len() as u64);
'l_L_274: loop {
__nm_tick("strata.kernel.erasure.decide");
if ((((t_272) >= (t_273)) as u8)) != 0 {
break 'l_L_274;
} else {
}
{ let __v = (&*(t_270.clone()))(x_38[__nm_ix(t_272)].clone()); __nm_push("strata.kernel.erasure.decide", &mut t_271, __v); }
t_272 = (t_272).wrapping_add(1u64);
}
x_275 = t_271;
t_276 = k_strata_kernel_erasure_decide_9c35ae9c_u_k3e838ff1();
t_277 = t_276;
t_279 = 0u64;
t_280 = (x_210.len() as u64);
'l_L_281: loop {
__nm_tick("strata.kernel.erasure.decide");
let mut t_278: Tstrata_kernel_erasure_Declared;
let mut t_282: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_283: Tstd_Tuple4_dd7cf8ef;
let mut t_285: u64;
let mut t_286: u64;
if ((((t_279) >= (t_280)) as u8)) != 0 {
break 'l_L_281;
} else {
}
t_278 = x_210[__nm_ix(t_279)].clone();
t_282 = k_std_set_elements_78e553b6(t_278.f_1.clone());
t_283 = t_277;
t_285 = 0u64;
t_286 = (t_282.len() as u64);
'l_L_287: loop {
__nm_tick("strata.kernel.erasure.decide");
let mut t_284: Tstrata_types_FieldId;
let mut r_289: u8;
let mut r_348: Tstd_Tuple4_dd7cf8ef;
if ((((t_285) >= (t_286)) as u8)) != 0 {
break 'l_L_287;
} else {
}
t_284 = t_282[__nm_ix(t_285)].clone();
{ let __nm_s = t_283.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
r_289 = 0u8;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
r_289 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_289) != 0 {
r_348 = t_283;
} else {
r_348 = k_strata_kernel_erasure_decide_9c35ae9c_u_o4(t_278.clone(), a2.clone(), a0.clone(), t_284, t_283, a5.clone(), x_19.clone());
}
t_283 = r_348;
t_285 = (t_285).wrapping_add(1u64);
}
t_277 = t_283;
t_279 = (t_279).wrapping_add(1u64);
}
x_349 = t_277;
t_350 = k_strata_kernel_erasure_decide_9c35ae9c_u_kb586b0b2();
t_351 = k_strata_kernel_erasure_decide_9c35ae9c_u_k89a4aff6();
t_352 = k_strata_kernel_erasure_decide_9c35ae9c_u_kfd18e9e9();
t_353 = Tstd_Tuple5_d3887029 { f_0: x_349.f_0.clone(), f_1: t_350, f_2: x_349.f_2.clone(), f_3: t_351, f_4: t_352 };
t_354 = t_353;
t_356 = 0u64;
t_357 = (x_210.len() as u64);
'l_L_358: loop {
__nm_tick("strata.kernel.erasure.decide");
let mut t_355: Tstrata_kernel_erasure_Declared;
let mut r_363: u8;
let mut r_365: u8;
let mut r_367: u8;
let mut t_368: u8;
let mut t_369: u8;
let mut t_370: u8;
let mut r_477: Tstd_Tuple5_d3887029;
if ((((t_356) >= (t_357)) as u8)) != 0 {
break 'l_L_358;
} else {
}
t_355 = x_210[__nm_ix(t_356)].clone();
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_363 = 1u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
let mut v_359: Tstrata_types_ObjectTypeId;
v_359 = __f0.clone();
r_363 = k_strata_kernel_erasure_decide_9c35ae9c_u_o16(t_355.clone(), v_359);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = t_354.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_46839d9d::C0 => {
r_365 = 1u8;
}
__nm_Tstd_Option_46839d9d::C1(__f0) => {
r_365 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = t_354.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
r_367 = 1u8;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
r_367 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_368 = ((r_365) & (r_367));
t_369 = ((r_363) & (t_368));
t_370 = ((t_355.f_3.clone()) & (t_369));
if (t_370) != 0 {
r_477 = k_strata_kernel_erasure_decide_9c35ae9c_u_o5(t_355, a3.clone(), a4.clone(), a0.clone(), t_354, a2.clone(), a5.clone(), x_19.clone(), x_210.clone());
} else {
r_477 = t_354;
}
t_354 = r_477;
t_356 = (t_356).wrapping_add(1u64);
}
x_478 = t_354;
{ let __nm_s = x_349.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
r_480 = 0u8;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
r_480 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_480) != 0 {
r_517 = k_strata_kernel_erasure_decide_9c35ae9c_u_o17(x_349);
} else {
r_517 = k_strata_kernel_erasure_decide_9c35ae9c_u_o10(x_349, a3, a4, x_210, x_478);
}
x_518 = r_517;
if (x_209) != 0 {
let mut t_519: Tstrata_types_ErrorKind;
let mut t_520: Arc<String>;
let mut t_521: Arc<String>;
let mut t_522: Tstrata_types_DomainError;
t_519 = k_strata_kernel_erasure_decide_9c35ae9c_u_k6f086898();
t_520 = k_strata_kernel_erasure_decide_9c35ae9c_u_ka8a16812();
t_521 = k_strata_kernel_erasure_decide_9c35ae9c_u_k271d8d8d();
t_522 = k_strata_kernel_erasure_refuse_f5ea6442_u(t_519, t_520, t_521);
r_580 = Tstrata_types_Result_af80b2a2 { v: Arc::new(__nm_Tstrata_types_Result_af80b2a2::C1(t_522)) };
} else {
r_580 = k_strata_kernel_erasure_decide_9c35ae9c_u_o11(x_518, x_248, x_268, a2, x_199, x_231, x_16, x_275, x_145);
}
r_585 = r_580;
return r_585;
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_o10(mut x_349: Tstd_Tuple4_dd7cf8ef, mut a3: Tstd_Option_e247e6e2, mut a4: Tstd_Option_9c2dd50d, mut x_210: Arc<Vec<Tstrata_kernel_erasure_Declared>>, mut x_478: Tstd_Tuple5_d3887029) -> Tstd_Tuple6_e4ef4ace {
let mut t_485: Big;
let mut t_486: Big;
let mut t_487: u8;
let mut r_516: Tstd_Tuple6_e4ef4ace;
let mut r_517: Tstd_Tuple6_e4ef4ace;
t_485 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
t_486 = __nm_bofu((((x_349.f_1.len() as u64)) as u128));
t_487 = __nm_blt(t_485, t_486);
if (t_487) != 0 {
let mut t_488: Tstd_Option_6699705b;
let mut t_489: Big;
let mut t_490: Big;
let mut t_491: Big;
let mut t_492: Arc<Vec<Tstd_Tuple2_d9448f4b>>;
t_488 = k_strata_kernel_erasure_decide_9c35ae9c_u_k89a4aff6();
t_489 = Big::S(0i64);
t_490 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
t_491 = __nm_bofu((((x_349.f_1.len() as u64)) as u128));
if (((__nm_blt(t_489.clone(), Big::S(0i64))) | (((__nm_blt(t_490.clone(), Big::S(0i64))) | (((__nm_blt(t_491.clone(), t_489.clone())) | (__nm_blt(__nm_bsub(t_491.clone(), t_489.clone()), t_490.clone())))))))) != 0 {
__nm_fail("strata.kernel.erasure.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_492 = __nm_arr_slice("strata.kernel.erasure.decide", x_349.f_1, ((__nm_btos(t_489)) as u64), ((__nm_btos(t_490)) as u64));
r_516 = Tstd_Tuple6_e4ef4ace { f_0: t_488, f_1: t_492, f_2: x_349.f_2, f_3: 1u8, f_4: a3, f_5: a4 };
} else {
let mut t_493: Big;
let mut t_494: Big;
let mut t_495: u8;
let mut r_515: Tstd_Tuple6_e4ef4ace;
t_493 = Big::S(0i64);
t_494 = __nm_bofu((((x_349.f_1.len() as u64)) as u128));
t_495 = __nm_blt(t_493, t_494);
if (t_495) != 0 {
let mut t_496: Tstd_Option_98a2e51a;
let mut r_508: Tstd_Tuple6_e4ef4ace;
t_496 = k_strata_kernel_erasure_scan_from_40f6aad5_u(x_210, a3.clone());
{ let __nm_s = t_496;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_98a2e51a::C0 => {
let mut t_497: Tstd_Option_6699705b;
let mut t_498: Tstd_Option_e247e6e2;
let mut t_499: Tstd_Option_9c2dd50d;
t_497 = k_strata_kernel_erasure_decide_9c35ae9c_u_k89a4aff6();
t_498 = k_strata_kernel_erasure_decide_9c35ae9c_u_k7a0503d2();
t_499 = k_strata_kernel_erasure_decide_9c35ae9c_u_kd8b0df4b();
r_508 = Tstd_Tuple6_e4ef4ace { f_0: t_497, f_1: x_349.f_1, f_2: x_349.f_2, f_3: 0u8, f_4: t_498, f_5: t_499 };
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
let mut v_500: Tstrata_kernel_erasure_Declared;
let mut t_501: Tstd_Option_6699705b;
let mut t_502: Tstrata_types_ObjectTypeId;
let mut t_503: Tstd_Option_e247e6e2;
let mut r_506: u8;
let mut r_507: Tstd_Option_9c2dd50d;
v_500 = __f0;
t_501 = k_strata_kernel_erasure_decide_9c35ae9c_u_k89a4aff6();
t_502 = v_500.f_0.f_0.clone();
t_503 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_502)) };
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_506 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
let mut v_504: Tstrata_types_ObjectTypeId;
let mut t_505: Tstrata_types_ObjectTypeId;
v_504 = __f0;
t_505 = v_500.f_0.f_0;
r_506 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_504, t_505);
}
_ => {
__nm_trap();
}
}
}
if (r_506) != 0 {
r_507 = a4;
} else {
r_507 = k_strata_kernel_erasure_decide_9c35ae9c_u_kd8b0df4b();
}
r_508 = Tstd_Tuple6_e4ef4ace { f_0: t_501, f_1: x_349.f_1, f_2: x_349.f_2, f_3: 1u8, f_4: t_503, f_5: r_507 };
}
_ => {
__nm_trap();
}
}
}
r_515 = r_508;
} else {
let mut r_510: u8;
let mut r_512: Tstd_Option_e247e6e2;
let mut r_514: Tstd_Option_9c2dd50d;
{ let __nm_s = x_478.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_46839d9d::C0 => {
r_510 = 0u8;
}
__nm_Tstd_Option_46839d9d::C1(__f0) => {
let mut v_509: Tstd_Tuple3_a9dd18f2;
v_509 = __f0.clone();
r_510 = v_509.f_0;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_478.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_46839d9d::C0 => {
r_512 = k_strata_kernel_erasure_decide_9c35ae9c_u_k7a0503d2();
}
__nm_Tstd_Option_46839d9d::C1(__f0) => {
let mut v_511: Tstd_Tuple3_a9dd18f2;
v_511 = __f0.clone();
r_512 = v_511.f_1;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_478.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_46839d9d::C0 => {
r_514 = k_strata_kernel_erasure_decide_9c35ae9c_u_kd8b0df4b();
}
__nm_Tstd_Option_46839d9d::C1(__f0) => {
let mut v_513: Tstd_Tuple3_a9dd18f2;
v_513 = __f0;
r_514 = v_513.f_2;
}
_ => {
__nm_trap();
}
}
}
r_515 = Tstd_Tuple6_e4ef4ace { f_0: x_478.f_3, f_1: x_478.f_1, f_2: x_478.f_2, f_3: r_510, f_4: r_512, f_5: r_514 };
}
r_516 = r_515;
}
r_517 = r_516;
return r_517;
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_o11(mut x_518: Tstd_Tuple6_e4ef4ace, mut x_248: Arc<Vec<Tstrata_types_DeltaOp>>, mut x_268: Arc<Vec<Tstrata_types_EventBody>>, mut a2: Tstrata_types_PrincipalId, mut x_199: Arc<Vec<Tstrata_types_Check>>, mut x_231: Arc<Vec<Arc<String>>>, mut x_16: u8, mut x_275: Arc<Vec<Tstrata_types_TeamId>>, mut x_145: Arc<Vec<Tstrata_types_InvitationId>>) -> Tstrata_types_Result_af80b2a2 {
let mut r_579: Tstrata_types_Result_af80b2a2;
let mut r_580: Tstrata_types_Result_af80b2a2;
{ let __nm_s = x_518.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
let mut t_525: Arc<dyn Fn(Tstd_Tuple2_d9448f4b) -> Tstrata_types_DeltaOp>;
let mut t_526: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_527: u64;
let mut t_528: u64;
let mut t_530: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_535: Arc<dyn Fn(Tstd_Tuple2_d9448f4b) -> Tstrata_types_EventBody>;
let mut t_536: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_537: u64;
let mut t_538: u64;
let mut t_540: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_541: Arc<Vec<Tstrata_types_Effect>>;
let mut t_542: Tstrata_types_Effect;
let mut t_543: Arc<Vec<Tstrata_types_Effect>>;
let mut t_544: Arc<String>;
let mut t_548: Arc<dyn Fn(Tstd_Tuple2_d9448f4b) -> Tstrata_types_ErasedRecord>;
let mut t_549: Arc<Vec<Tstrata_types_ErasedRecord>>;
let mut t_550: u64;
let mut t_551: u64;
let mut t_553: Big;
let mut t_554: Arc<String>;
let mut t_555: Arc<String>;
let mut t_556: Big;
let mut t_557: Arc<String>;
let mut t_558: Arc<String>;
let mut r_559: Arc<String>;
let mut t_560: Arc<String>;
let mut t_561: Arc<String>;
let mut t_562: Arc<String>;
let mut t_563: Arc<String>;
let mut t_564: Tstrata_types_Check;
let mut t_565: Arc<Vec<Tstrata_types_Check>>;
let mut t_569: Arc<dyn Fn(Tstd_Tuple2_d9448f4b) -> Tstrata_types_ErasedRecord>;
let mut t_570: Arc<Vec<Tstrata_types_ErasedRecord>>;
let mut t_571: u64;
let mut t_572: u64;
let mut t_574: Arc<Vec<Arc<String>>>;
let mut t_575: Arc<Vec<Arc<String>>>;
let mut t_576: Tstrata_types_Output;
let mut t_577: Tstrata_kernel_erasure_Erasure;
t_525 = { (Arc::new(move |_a0: Tstd_Tuple2_d9448f4b| -> Tstrata_types_DeltaOp { k_strata_kernel_erasure_decide_9c35ae9c_u_l_523(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_d9448f4b) -> Tstrata_types_DeltaOp>) };
t_526 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_527 = 0u64;
t_528 = (x_518.f_1.len() as u64);
'l_L_529: loop {
__nm_tick("strata.kernel.erasure.decide");
if ((((t_527) >= (t_528)) as u8)) != 0 {
break 'l_L_529;
} else {
}
{ let __v = (&*(t_525.clone()))(x_518.f_1[__nm_ix(t_527)].clone()); __nm_push("strata.kernel.erasure.decide", &mut t_526, __v); }
t_527 = (t_527).wrapping_add(1u64);
}
t_530 = k_std_array_concat_a6e108f0_u(x_248, t_526);
t_535 = { (Arc::new(move |_a0: Tstd_Tuple2_d9448f4b| -> Tstrata_types_EventBody { k_strata_kernel_erasure_decide_9c35ae9c_u_l_531(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_d9448f4b) -> Tstrata_types_EventBody>) };
t_536 = Arc::new(Vec::<Tstrata_types_EventBody>::new());
t_537 = 0u64;
t_538 = (x_518.f_1.len() as u64);
'l_L_539: loop {
__nm_tick("strata.kernel.erasure.decide");
if ((((t_537) >= (t_538)) as u8)) != 0 {
break 'l_L_539;
} else {
}
{ let __v = (&*(t_535.clone()))(x_518.f_1[__nm_ix(t_537)].clone()); __nm_push("strata.kernel.erasure.decide", &mut t_536, __v); }
t_537 = (t_537).wrapping_add(1u64);
}
t_540 = k_std_array_concat_9aadabf5_u(x_268, t_536);
t_541 = k_strata_kernel_erasure_decide_9c35ae9c_u_k1f0917e6();
t_542 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C1(a2)) };
t_543 = { let mut __t = t_541; let __v = t_542; __nm_push("strata.kernel.erasure.decide", &mut __t, __v); __t };
t_544 = k_strata_kernel_erasure_decide_9c35ae9c_u_k54d04846();
t_548 = { (Arc::new(move |_a0: Tstd_Tuple2_d9448f4b| -> Tstrata_types_ErasedRecord { k_strata_kernel_erasure_decide_9c35ae9c_u_l_545(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_d9448f4b) -> Tstrata_types_ErasedRecord>) };
t_549 = Arc::new(Vec::<Tstrata_types_ErasedRecord>::new());
t_550 = 0u64;
t_551 = (x_518.f_1.len() as u64);
'l_L_552: loop {
__nm_tick("strata.kernel.erasure.decide");
if ((((t_550) >= (t_551)) as u8)) != 0 {
break 'l_L_552;
} else {
}
{ let __v = (&*(t_548.clone()))(x_518.f_1[__nm_ix(t_550)].clone()); __nm_push("strata.kernel.erasure.decide", &mut t_549, __v); }
t_550 = (t_550).wrapping_add(1u64);
}
t_553 = __nm_bofu(((({t_549}.len() as u64)) as u128));
t_554 = __nm_bdec(t_553);
t_555 = k_strata_kernel_erasure_decide_9c35ae9c_u_k75607462();
t_556 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
t_557 = __nm_bdec(t_556);
t_558 = k_strata_kernel_erasure_decide_9c35ae9c_u_k87b294e3();
if (x_518.f_3.clone()) != 0 {
r_559 = k_strata_kernel_erasure_decide_9c35ae9c_u_k907390a3();
} else {
r_559 = k_strata_kernel_erasure_decide_9c35ae9c_u_k131dbcf5();
}
t_560 = __nm_cat(t_558, &*{r_559});
t_561 = __nm_cat(t_557, &*{t_560});
t_562 = __nm_cat(t_555, &*{t_561});
t_563 = __nm_cat(t_554, &*{t_562});
t_564 = Tstrata_types_Check { f_0: t_544, f_1: 1u8, f_2: t_563 };
t_565 = { let mut __t = x_199; let __v = t_564; __nm_push("strata.kernel.erasure.decide", &mut __t, __v); __t };
t_569 = { (Arc::new(move |_a0: Tstd_Tuple2_d9448f4b| -> Tstrata_types_ErasedRecord { k_strata_kernel_erasure_decide_9c35ae9c_u_l_566(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_d9448f4b) -> Tstrata_types_ErasedRecord>) };
t_570 = Arc::new(Vec::<Tstrata_types_ErasedRecord>::new());
t_571 = 0u64;
t_572 = (x_518.f_1.len() as u64);
'l_L_573: loop {
__nm_tick("strata.kernel.erasure.decide");
if ((((t_571) >= (t_572)) as u8)) != 0 {
break 'l_L_573;
} else {
}
{ let __v = (&*(t_569.clone()))(x_518.f_1[__nm_ix(t_571)].clone()); __nm_push("strata.kernel.erasure.decide", &mut t_570, __v); }
t_571 = (t_571).wrapping_add(1u64);
}
t_574 = k_std_set_elements_d9bfcab4(x_518.f_2);
t_575 = k_std_array_concat_2da9cacc_u(x_231, t_574);
t_576 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C5(t_570, x_16, x_275, x_145, t_575, x_518.f_3, x_518.f_4, x_518.f_5)) };
t_577 = Tstrata_kernel_erasure_Erasure { f_0: t_530, f_1: t_540, f_2: t_543, f_3: t_565, f_4: t_576 };
r_579 = Tstrata_types_Result_af80b2a2 { v: Arc::new(__nm_Tstrata_types_Result_af80b2a2::C0(t_577)) };
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
let mut v_578: Tstrata_types_DomainError;
v_578 = __f0;
r_579 = Tstrata_types_Result_af80b2a2 { v: Arc::new(__nm_Tstrata_types_Result_af80b2a2::C1(v_578)) };
}
_ => {
__nm_trap();
}
}
}
r_580 = r_579;
return r_580;
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_o12(mut t_23: Tstd_Tuple2_56403605, mut x_30: Tstrata_types_TeamDef) -> Tstd_Tuple2_56403605 {
let mut t_33: Tstrata_types_TenantSchema;
let mut t_34: Arc<Vec<Tstrata_types_TeamDef>>;
let mut r_35: Tstd_Tuple2_56403605;
t_33 = k_strata_kernel_schema_TenantSchema_put_te_b4ec7810_u(t_23.f_0, x_30.clone());
t_34 = { let mut __t = t_23.f_1; let __v = x_30; __nm_push("strata.kernel.erasure.decide", &mut __t, __v); __t };
r_35 = Tstd_Tuple2_56403605 { f_0: t_33, f_1: t_34 };
return r_35;
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_o13(mut x_49: Arc<Vec<Tstrata_types_ScopedRole>>, mut x_37: Tstrata_types_TenantSchema) -> Tstrata_types_TenantSchema {
let mut t_54: Big;
let mut t_55: Big;
let mut t_56: u8;
let mut r_57: Tstd_Option_5ecd551b;
let mut r_58: Tstrata_types_TenantSchema;
t_54 = __nm_bofu((((x_49.len() as u64)) as u128));
t_55 = Big::S(0i64);
t_56 = __nm_beq(t_54, t_55);
if (t_56) != 0 {
r_57 = k_strata_kernel_erasure_decide_9c35ae9c_u_k6414d920();
} else {
r_57 = Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C1(x_49)) };
}
r_58 = Tstrata_types_TenantSchema { f_0: x_37.f_0, f_1: x_37.f_1, f_2: x_37.f_2, f_3: x_37.f_3, f_4: x_37.f_4, f_5: x_37.f_5, f_6: x_37.f_6, f_7: x_37.f_7, f_8: x_37.f_8, f_9: x_37.f_9, f_10: x_37.f_10, f_11: x_37.f_11, f_12: x_37.f_12, f_13: x_37.f_13, f_14: x_37.f_14, f_15: x_37.f_15, f_16: x_37.f_16, f_17: x_37.f_17, f_18: x_37.f_18, f_19: x_37.f_19, f_20: x_37.f_20, f_21: r_57, f_22: x_37.f_22, f_23: x_37.f_23, f_24: x_37.f_24 };
return r_58;
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_o14(mut a2: Tstrata_types_PrincipalId) -> Arc<Vec<Tstrata_types_DeltaOp>> {
let mut t_232: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_233: Tstd_Set_a4e5261e;
let mut t_234: Tstrata_types_DeltaOp;
let mut r_235: Arc<Vec<Tstrata_types_DeltaOp>>;
t_232 = k_strata_kernel_erasure_decide_9c35ae9c_u_k4eea1cf2();
t_233 = k_std_set_empty_1c7e9b02();
t_234 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C2(a2, t_233)) };
r_235 = { let mut __t = t_232; let __v = t_234; __nm_push("strata.kernel.erasure.decide", &mut __t, __v); __t };
return r_235;
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_o15(mut a2: Tstrata_types_PrincipalId) -> Arc<Vec<Tstrata_types_EventBody>> {
let mut t_253: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_254: Tstd_Set_a4e5261e;
let mut t_255: Tstrata_types_EventBody;
let mut r_256: Arc<Vec<Tstrata_types_EventBody>>;
t_253 = k_strata_kernel_erasure_decide_9c35ae9c_u_k7b38a122();
t_254 = k_std_set_empty_1c7e9b02();
t_255 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C2(a2, t_254)) };
r_256 = { let mut __t = t_253; let __v = t_255; __nm_push("strata.kernel.erasure.decide", &mut __t, __v); __t };
return r_256;
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_o16(mut t_355: Tstrata_kernel_erasure_Declared, mut v_359: Tstrata_types_ObjectTypeId) -> u8 {
let mut t_360: Tstrata_types_ObjectTypeId;
let mut t_361: Tstd_Ordering;
let mut r_362: u8;
let mut r_363: u8;
t_360 = t_355.f_0.f_0;
t_361 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(t_360, v_359);
{ let __nm_s = t_361;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_362 = 0u8;
}
_ => {
r_362 = 1u8;
}
}
}
r_363 = r_362;
return r_363;
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_o17(mut x_349: Tstd_Tuple4_dd7cf8ef) -> Tstd_Tuple6_e4ef4ace {
let mut t_481: Arc<Vec<Tstd_Tuple2_d9448f4b>>;
let mut t_482: Tstd_Set_284063f7;
let mut t_483: Tstd_Option_e247e6e2;
let mut t_484: Tstd_Option_9c2dd50d;
let mut r_517: Tstd_Tuple6_e4ef4ace;
t_481 = k_strata_kernel_erasure_decide_9c35ae9c_u_kb586b0b2();
t_482 = k_std_set_empty_f00da84b();
t_483 = k_strata_kernel_erasure_decide_9c35ae9c_u_k7a0503d2();
t_484 = k_strata_kernel_erasure_decide_9c35ae9c_u_kd8b0df4b();
r_517 = Tstd_Tuple6_e4ef4ace { f_0: x_349.f_3, f_1: t_481, f_2: t_482, f_3: 0u8, f_4: t_483, f_5: t_484 };
return r_517;
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_o2(mut t_63: Tstd_Tuple2_6eeffdaf, mut x_68: Tstrata_types_InvitationId, mut x_72: Tstd_Option_1e1b3699, mut a2: Tstrata_types_PrincipalId, mut x_69: Arc<String>, mut a6: Arc<Vec<Tstrata_types_InvitationId>>, mut x_74: Tstd_Option_1e1b3699, mut x_71: Tstrata_types_PrincipalId, mut v_8: Tstrata_types_PrincipalId) -> Tstd_Tuple2_6eeffdaf {
let mut t_100: Tstd_Option_03224bf2;
let mut r_140: Tstrata_types_TenantSchema;
let mut t_141: Arc<Vec<Tstrata_types_InvitationId>>;
let mut r_142: Tstd_Tuple2_6eeffdaf;
t_100 = k_strata_kernel_schema_TenantSchema_invita_d937a4e4_u(t_63.f_0.clone(), x_68.clone());
{ let __nm_s = t_100;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_03224bf2::C0 => {
r_140 = t_63.f_0;
}
__nm_Tstd_Option_03224bf2::C1(__f0) => {
let mut v_101: Tstrata_types_InvitationDef;
let mut r_103: u8;
let mut t_104: Big;
let mut t_105: Big;
let mut t_106: u8;
let mut t_107: u8;
let mut t_110: Arc<dyn Fn(Tstrata_types_InvitationId) -> u8>;
let mut t_111: u8;
let mut r_113: u8;
let mut r_115: u8;
let mut t_116: u8;
let mut t_117: u8;
let mut t_118: u8;
let mut r_119: Arc<String>;
let mut t_120: u8;
let mut r_122: u8;
let mut r_124: u8;
let mut t_125: u8;
let mut t_126: u8;
let mut t_129: Arc<dyn Fn(Tstrata_types_InvitationId) -> u8>;
let mut t_130: u8;
let mut r_132: u8;
let mut r_134: u8;
let mut t_135: u8;
let mut t_136: u8;
let mut t_137: u8;
let mut r_138: Tstd_Option_1e1b3699;
let mut t_139: Tstrata_types_InvitationDef;
v_101 = __f0;
{ let __nm_s = x_72.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_103 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_102: Tstrata_types_PrincipalId;
v_102 = __f0.clone();
r_103 = k_strata_types_PrincipalId_eq_f32e258b_u(v_102, a2.clone());
}
_ => {
__nm_trap();
}
}
}
t_104 = Big::S(0i64);
t_105 = __nm_bofu(((__nm_sblen(&*{x_69})) as u128));
t_106 = __nm_blt(t_104, t_105);
t_107 = ((r_103) & (t_106));
t_110 = { let __c0 = x_68.clone(); (Arc::new(move |_a0: Tstrata_types_InvitationId| -> u8 { k_strata_kernel_erasure_decide_9c35ae9c_u_l_108(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> u8>) };
t_111 = k_std_array_any_5fcf36f1_u(t_110, a6.clone());
{ let __nm_s = x_72.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_113 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
r_113 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_74.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_115 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
r_115 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_116 = ((r_113) & (r_115));
t_117 = ((t_111) & (t_116));
t_118 = ((t_107) | (t_117));
if (t_118) != 0 {
r_119 = k_strata_kernel_erasure_decide_9c35ae9c_u_k4cf60263();
} else {
r_119 = v_101.f_1;
}
t_120 = k_strata_types_PrincipalId_eq_f32e258b_u(x_71, a2);
{ let __nm_s = x_72.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_122 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
r_122 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_74.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_124 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
r_124 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_125 = ((r_122) & (r_124));
t_126 = ((t_120) & (t_125));
t_129 = { let __c0 = x_68.clone(); (Arc::new(move |_a0: Tstrata_types_InvitationId| -> u8 { k_strata_kernel_erasure_decide_9c35ae9c_u_l_127(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> u8>) };
t_130 = k_std_array_any_5fcf36f1_u(t_129, a6);
{ let __nm_s = x_72;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_132 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
r_132 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_74;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_134 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
r_134 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_135 = ((r_132) & (r_134));
t_136 = ((t_130) & (t_135));
t_137 = ((t_126) | (t_136));
if (t_137) != 0 {
r_138 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_8)) };
} else {
r_138 = v_101.f_6;
}
t_139 = Tstrata_types_InvitationDef { f_0: v_101.f_0, f_1: r_119, f_2: v_101.f_2, f_3: v_101.f_3, f_4: v_101.f_4, f_5: v_101.f_5, f_6: r_138 };
r_140 = k_strata_kernel_schema_TenantSchema_invita_241ceb39_u(t_63.f_0, x_68.clone(), t_139);
}
_ => {
__nm_trap();
}
}
}
t_141 = { let mut __t = t_63.f_1; let __v = x_68; __nm_push("strata.kernel.erasure.decide", &mut __t, __v); __t };
r_142 = Tstd_Tuple2_6eeffdaf { f_0: r_140, f_1: t_141 };
return r_142;
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_o3(mut a2: Tstrata_types_PrincipalId, mut v_146: Tstd_Map_1df81b76, mut x_144: Tstrata_types_TenantSchema) -> Tstd_Tuple2_0e8f2c87 {
let mut t_147: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>;
let mut t_157: Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> u8>;
let mut t_158: Arc<Vec<Tstd_Tuple2_e6fda874>>;
let mut t_159: Arc<Vec<Tstd_Tuple2_e6fda874>>;
let mut t_167: Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> Tstd_Tuple2_e6fda874>;
let mut t_168: Arc<Vec<Tstd_Tuple2_e6fda874>>;
let mut t_169: u64;
let mut t_170: u64;
let mut x_172: Tstd_Map_1df81b76;
let mut t_173: Big;
let mut t_174: Big;
let mut t_175: u8;
let mut r_176: Tstd_Option_8d0e0e39;
let mut t_177: Tstrata_types_TenantSchema;
let mut t_178: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> u8>>;
let mut t_179: Arc<dyn Fn(Tstrata_types_HeldOperation) -> Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8>>;
let mut t_180: u8;
let mut t_181: u8;
let mut r_182: Tstd_Tuple2_0e8f2c87;
t_147 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
t_157 = { let __c0 = a2.clone(); (Arc::new(move |_a0: Tstd_Tuple2_e6fda874| -> u8 { k_strata_kernel_erasure_decide_9c35ae9c_u_l_148(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> u8>) };
t_158 = k_std_map_entries_8e3646ce(v_146.clone());
t_159 = k_std_array_filter_3eb33eb5_u(t_157, t_158);
t_167 = { let __c0 = a2; (Arc::new(move |_a0: Tstd_Tuple2_e6fda874| -> Tstd_Tuple2_e6fda874 { k_strata_kernel_erasure_decide_9c35ae9c_u_l_160(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> Tstd_Tuple2_e6fda874>) };
t_168 = Arc::new(Vec::<Tstd_Tuple2_e6fda874>::new());
t_169 = 0u64;
t_170 = (t_159.len() as u64);
'l_L_171: loop {
__nm_tick("strata.kernel.erasure.decide");
if ((((t_169) >= (t_170)) as u8)) != 0 {
break 'l_L_171;
} else {
}
{ let __v = (&*(t_167.clone()))(t_159[__nm_ix(t_169)].clone()); __nm_push("strata.kernel.erasure.decide", &mut t_168, __v); }
t_169 = (t_169).wrapping_add(1u64);
}
x_172 = k_std_map_of_entries_752415e7_u(t_147, t_168);
t_173 = k_std_map_size_77c59f97(x_172.clone());
t_174 = Big::S(0i64);
t_175 = __nm_beq(t_173, t_174);
if (t_175) != 0 {
r_176 = k_strata_kernel_erasure_decide_9c35ae9c_u_k1b491299();
} else {
r_176 = Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C1(x_172.clone())) };
}
t_177 = Tstrata_types_TenantSchema { f_0: x_144.f_0, f_1: x_144.f_1, f_2: x_144.f_2, f_3: x_144.f_3, f_4: x_144.f_4, f_5: x_144.f_5, f_6: x_144.f_6, f_7: x_144.f_7, f_8: x_144.f_8, f_9: x_144.f_9, f_10: x_144.f_10, f_11: x_144.f_11, f_12: x_144.f_12, f_13: x_144.f_13, f_14: x_144.f_14, f_15: x_144.f_15, f_16: x_144.f_16, f_17: x_144.f_17, f_18: x_144.f_18, f_19: x_144.f_19, f_20: x_144.f_20, f_21: x_144.f_21, f_22: x_144.f_22, f_23: r_176, f_24: x_144.f_24 };
t_178 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> u8> { k_strata_types_HeldOperationId_eq_e7351320(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> u8>>) };
t_179 = { (Arc::new(move |_a0: Tstrata_types_HeldOperation| -> Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8> { k_strata_types_HeldOperation_eq_4f2e6755(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperation) -> Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8>>) };
t_180 = k_std_Map_eq_147c63fa_u(t_178, t_179, v_146, x_172);
t_181 = ((t_180) ^ (1u8));
r_182 = Tstd_Tuple2_0e8f2c87 { f_0: t_177, f_1: t_181 };
return r_182;
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_o4(mut t_278: Tstrata_kernel_erasure_Declared, mut a2: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_rules_Lookup, mut t_284: Tstrata_types_FieldId, mut t_283: Tstd_Tuple4_dd7cf8ef, mut a5: Arc<Vec<Tstrata_types_ObjectTypeId>>, mut x_19: Tstrata_types_Timestamp) -> Tstd_Tuple4_dd7cf8ef {
let mut t_290: Tstrata_types_ObjectTypeId;
let mut t_291: Tstrata_types_Value;
let mut t_292: Tstrata_types_Result_ead41353;
let mut r_347: Tstd_Tuple4_dd7cf8ef;
let mut r_348: Tstd_Tuple4_dd7cf8ef;
t_290 = t_278.f_0.f_0.clone();
t_291 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(a2.f_0.clone())) };
t_292 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u(a0, t_290, t_284, t_291);
{ let __nm_s = t_292;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_293: Arc<Vec<Tstrata_types_Record>>;
let mut t_294: Tstd_Tuple4_dd7cf8ef;
let mut t_296: u64;
let mut t_297: u64;
v_293 = __f0;
t_294 = t_283;
t_296 = 0u64;
t_297 = (v_293.len() as u64);
'l_L_298: loop {
__nm_tick("strata.kernel.erasure.decide");
let mut t_295: Tstrata_types_Record;
let mut x_299: Tstrata_types_ObjectTypeDef;
let mut x_300: Tstrata_types_ObjectTypeId;
let mut x_301: Tstd_Tuple2_da862ef4;
let mut t_302: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_303: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>;
let mut t_304: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_305: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>;
let mut t_306: u8;
let mut r_344: Tstd_Tuple4_dd7cf8ef;
if ((((t_296) >= (t_297)) as u8)) != 0 {
break 'l_L_298;
} else {
}
t_295 = v_293[__nm_ix(t_296)].clone();
x_299 = t_278.f_0.clone();
x_300 = x_299.f_0.clone();
x_301 = Tstd_Tuple2_da862ef4 { f_0: x_300.clone(), f_1: t_295.f_0.clone() };
t_302 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_303 = k_std_Tuple2_cmp_5f72b2af(t_302);
t_304 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_305 = (&*(t_303))(t_304);
t_306 = k_std_set_has_812d5871_u(t_305, t_294.f_0.clone(), x_301.clone());
if (t_306) != 0 {
r_344 = Tstd_Tuple4_dd7cf8ef { f_0: t_294.f_0, f_1: t_294.f_1, f_2: t_294.f_2, f_3: t_294.f_3 };
} else {
let mut t_307: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_308: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>;
let mut t_309: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_310: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>;
let mut x_311: Tstd_Set_b3bc1daf;
let mut t_314: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>;
let mut x_315: u8;
let mut t_319: Arc<dyn Fn(Tstrata_types_FieldDef) -> u8>;
let mut t_320: Arc<Vec<Tstrata_types_FieldDef>>;
let mut x_321: u8;
let mut t_322: Arc<String>;
let mut t_323: Arc<String>;
let mut t_324: u64;
let mut t_325: Big;
let mut t_326: Arc<String>;
let mut t_327: Arc<String>;
let mut t_328: Arc<String>;
let mut t_329: Arc<String>;
let mut t_330: Arc<String>;
let mut x_331: Arc<String>;
let mut r_343: Tstd_Tuple4_dd7cf8ef;
t_307 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_308 = k_std_Tuple2_cmp_5f72b2af(t_307);
t_309 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_310 = (&*(t_308))(t_309);
x_311 = k_std_set_insert_98c9aa16_u(t_310, t_294.f_0, x_301);
t_314 = { let __c0 = x_300.clone(); (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> u8 { k_strata_kernel_erasure_decide_9c35ae9c_u_l_312(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>) };
x_315 = k_std_array_any_77ece951_u(t_314, a5.clone());
t_319 = { let __c0 = t_295.clone(); let __c1 = a2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldDef| -> u8 { k_strata_kernel_erasure_decide_9c35ae9c_u_l_316(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldDef) -> u8>) };
t_320 = k_std_map_values_e3472a93(x_299.f_2.clone());
x_321 = k_std_array_any_8517e7e8_u(t_319, t_320);
t_322 = k_strata_kernel_erasure_decide_9c35ae9c_u_k92295e5c();
t_323 = k_strata_kernel_erasure_decide_9c35ae9c_u_kf995642b();
t_324 = t_295.f_0.f_0.clone();
t_325 = __nm_bofu(((t_324) as u128));
t_326 = __nm_bdec(t_325);
t_327 = k_strata_kernel_erasure_decide_9c35ae9c_u_kadc144cb();
t_328 = __nm_cat(t_326, &*{t_327});
t_329 = __nm_cat(t_323, &*{t_328});
t_330 = __nm_cat(x_300.f_0.clone(), &*{t_329});
x_331 = __nm_cat(t_322, &*{t_330});
if (x_315) != 0 {
let mut r_334: Tstd_Tuple4_dd7cf8ef;
if (x_321) != 0 {
let mut t_332: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_333: Tstd_Set_284063f7;
t_332 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_333 = k_std_set_insert_9d1a40e7_u(t_332, t_294.f_2, x_331);
r_334 = Tstd_Tuple4_dd7cf8ef { f_0: x_311, f_1: t_294.f_1, f_2: t_333, f_3: t_294.f_3 };
} else {
r_334 = Tstd_Tuple4_dd7cf8ef { f_0: x_311, f_1: t_294.f_1, f_2: t_294.f_2, f_3: t_294.f_3 };
}
r_343 = r_334;
} else {
let mut x_335: Tstd_Tuple2_0b3ecc69;
let mut r_338: Arc<Vec<Tstd_Tuple2_d9448f4b>>;
let mut t_339: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_340: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_341: Tstd_Set_284063f7;
let mut t_342: Tstd_Set_284063f7;
x_335 = k_strata_kernel_erasure_erase_record_8cf12002_u(x_299, t_295, a2.clone(), x_19.clone());
{ let __nm_s = x_335.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1f42cbea::C0 => {
r_338 = t_294.f_1;
}
__nm_Tstd_Option_1f42cbea::C1(__f0) => {
let mut v_336: Tstrata_kernel_erasure_Erased;
let mut t_337: Tstd_Tuple2_d9448f4b;
v_336 = __f0;
t_337 = Tstd_Tuple2_d9448f4b { f_0: x_300, f_1: v_336 };
r_338 = { let mut __t = t_294.f_1; let __v = t_337; __nm_push("strata.kernel.erasure.decide", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_339 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_340 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_341 = k_std_set_of_array_7ceb5b19_u(t_340, x_335.f_1);
t_342 = k_std_set_union_d531662b_u(t_339, t_294.f_2, t_341);
r_343 = Tstd_Tuple4_dd7cf8ef { f_0: x_311, f_1: r_338, f_2: t_342, f_3: t_294.f_3 };
}
r_344 = r_343;
}
t_294 = r_344;
t_296 = (t_296).wrapping_add(1u64);
}
r_347 = t_294;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_345: Tstrata_types_DomainError;
let mut t_346: Tstd_Option_6699705b;
v_345 = __f0;
t_346 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(v_345)) };
r_347 = Tstd_Tuple4_dd7cf8ef { f_0: t_283.f_0, f_1: t_283.f_1, f_2: t_283.f_2, f_3: t_346 };
}
_ => {
__nm_trap();
}
}
}
r_348 = r_347;
return r_348;
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_o5(mut t_355: Tstrata_kernel_erasure_Declared, mut a3: Tstd_Option_e247e6e2, mut a4: Tstd_Option_9c2dd50d, mut a0: Tstrata_kernel_rules_Lookup, mut t_354: Tstd_Tuple5_d3887029, mut a2: Tstrata_types_PrincipalId, mut a5: Arc<Vec<Tstrata_types_ObjectTypeId>>, mut x_19: Tstrata_types_Timestamp, mut x_210: Arc<Vec<Tstrata_kernel_erasure_Declared>>) -> Tstd_Tuple5_d3887029 {
let mut t_371: Tstrata_types_ObjectTypeId;
let mut r_374: u8;
let mut r_375: Tstd_Option_9c2dd50d;
let mut t_376: Big;
let mut t_377: u32;
let mut x_378: Tstrata_types_Result_ead41353;
let mut r_476: Tstd_Tuple5_d3887029;
let mut r_477: Tstd_Tuple5_d3887029;
t_371 = t_355.f_0.f_0.clone();
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_374 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
let mut v_372: Tstrata_types_ObjectTypeId;
let mut t_373: Tstrata_types_ObjectTypeId;
v_372 = __f0;
t_373 = t_355.f_0.f_0.clone();
r_374 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_372, t_373);
}
_ => {
__nm_trap();
}
}
}
if (r_374) != 0 {
r_375 = a4;
} else {
r_375 = k_strata_kernel_erasure_decide_9c35ae9c_u_kd8b0df4b();
}
t_376 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
if (((__nm_blt(t_376.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_376.clone())))) != 0 {
__nm_fail("strata.kernel.erasure.decide", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_377 = ((__nm_btos(t_376)) as u32);
x_378 = k_strata_kernel_rules_Lookup_page_of_7f74adf0_u(a0, t_371, r_375, t_377);
{ let __nm_s = x_378;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_379: Arc<Vec<Tstrata_types_Record>>;
v_379 = __f0;
r_476 = k_strata_kernel_erasure_decide_9c35ae9c_u_o6(t_354, v_379, a2, t_355, a5, x_19, x_210);
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_474: Tstrata_types_DomainError;
let mut t_475: Tstd_Option_6699705b;
v_474 = __f0;
t_475 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(v_474)) };
r_476 = Tstd_Tuple5_d3887029 { f_0: t_354.f_0, f_1: t_354.f_1, f_2: t_354.f_2, f_3: t_475, f_4: t_354.f_4 };
}
_ => {
__nm_trap();
}
}
}
r_477 = r_476;
return r_477;
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_o6(mut t_354: Tstd_Tuple5_d3887029, mut v_379: Arc<Vec<Tstrata_types_Record>>, mut a2: Tstrata_types_PrincipalId, mut t_355: Tstrata_kernel_erasure_Declared, mut a5: Arc<Vec<Tstrata_types_ObjectTypeId>>, mut x_19: Tstrata_types_Timestamp, mut x_210: Arc<Vec<Tstrata_kernel_erasure_Declared>>) -> Tstd_Tuple5_d3887029 {
let mut t_380: Tstd_Option_6699705b;
let mut t_381: Tstd_Tuple4_dd7cf8ef;
let mut t_382: Tstd_Tuple4_dd7cf8ef;
let mut t_384: u64;
let mut t_385: u64;
let mut x_436: Tstd_Tuple4_dd7cf8ef;
let mut t_437: Big;
let mut t_438: Big;
let mut t_439: u8;
let mut r_473: Tstd_Option_46839d9d;
let mut r_476: Tstd_Tuple5_d3887029;
t_380 = k_strata_kernel_erasure_decide_9c35ae9c_u_k89a4aff6();
t_381 = Tstd_Tuple4_dd7cf8ef { f_0: t_354.f_0, f_1: t_354.f_1, f_2: t_354.f_2, f_3: t_380 };
t_382 = t_381;
t_384 = 0u64;
t_385 = (v_379.len() as u64);
'l_L_386: loop {
__nm_tick("strata.kernel.erasure.decide");
let mut t_383: Tstrata_types_Record;
let mut r_388: u8;
let mut r_435: Tstd_Tuple4_dd7cf8ef;
if ((((t_384) >= (t_385)) as u8)) != 0 {
break 'l_L_386;
} else {
}
t_383 = v_379[__nm_ix(t_384)].clone();
{ let __nm_s = t_383.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_388 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_387: Tstrata_types_PrincipalId;
v_387 = __f0.clone();
r_388 = k_strata_types_PrincipalId_eq_f32e258b_u(v_387, a2.clone());
}
_ => {
__nm_trap();
}
}
}
if (r_388) != 0 {
r_435 = k_strata_kernel_erasure_decide_9c35ae9c_u_o7(t_355.clone(), t_383, t_382, a5.clone(), a2.clone(), x_19.clone());
} else {
r_435 = t_382;
}
t_382 = r_435;
t_384 = (t_384).wrapping_add(1u64);
}
x_436 = t_382;
t_437 = __nm_bofu((((v_379.len() as u64)) as u128));
t_438 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
t_439 = __nm_beq(t_437, t_438);
if (t_439) != 0 {
r_473 = k_strata_kernel_erasure_decide_9c35ae9c_u_o8(t_355, v_379);
} else {
r_473 = k_strata_kernel_erasure_decide_9c35ae9c_u_o9(x_210, t_355, x_436.clone());
}
r_476 = Tstd_Tuple5_d3887029 { f_0: x_436.f_0, f_1: x_436.f_1, f_2: x_436.f_2, f_3: x_436.f_3, f_4: r_473 };
return r_476;
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_o7(mut t_355: Tstrata_kernel_erasure_Declared, mut t_383: Tstrata_types_Record, mut t_382: Tstd_Tuple4_dd7cf8ef, mut a5: Arc<Vec<Tstrata_types_ObjectTypeId>>, mut a2: Tstrata_types_PrincipalId, mut x_19: Tstrata_types_Timestamp) -> Tstd_Tuple4_dd7cf8ef {
let mut x_389: Tstrata_types_ObjectTypeDef;
let mut x_390: Tstrata_types_ObjectTypeId;
let mut x_391: Tstd_Tuple2_da862ef4;
let mut t_392: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_393: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>;
let mut t_394: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_395: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>;
let mut t_396: u8;
let mut r_434: Tstd_Tuple4_dd7cf8ef;
let mut r_435: Tstd_Tuple4_dd7cf8ef;
x_389 = t_355.f_0;
x_390 = x_389.f_0.clone();
x_391 = Tstd_Tuple2_da862ef4 { f_0: x_390.clone(), f_1: t_383.f_0.clone() };
t_392 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_393 = k_std_Tuple2_cmp_5f72b2af(t_392);
t_394 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_395 = (&*(t_393))(t_394);
t_396 = k_std_set_has_812d5871_u(t_395, t_382.f_0.clone(), x_391.clone());
if (t_396) != 0 {
r_434 = Tstd_Tuple4_dd7cf8ef { f_0: t_382.f_0, f_1: t_382.f_1, f_2: t_382.f_2, f_3: t_382.f_3 };
} else {
let mut t_397: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_398: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>;
let mut t_399: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_400: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>;
let mut x_401: Tstd_Set_b3bc1daf;
let mut t_404: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>;
let mut x_405: u8;
let mut t_409: Arc<dyn Fn(Tstrata_types_FieldDef) -> u8>;
let mut t_410: Arc<Vec<Tstrata_types_FieldDef>>;
let mut x_411: u8;
let mut t_412: Arc<String>;
let mut t_413: Arc<String>;
let mut t_414: u64;
let mut t_415: Big;
let mut t_416: Arc<String>;
let mut t_417: Arc<String>;
let mut t_418: Arc<String>;
let mut t_419: Arc<String>;
let mut t_420: Arc<String>;
let mut x_421: Arc<String>;
let mut r_433: Tstd_Tuple4_dd7cf8ef;
t_397 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_398 = k_std_Tuple2_cmp_5f72b2af(t_397);
t_399 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_400 = (&*(t_398))(t_399);
x_401 = k_std_set_insert_98c9aa16_u(t_400, t_382.f_0, x_391);
t_404 = { let __c0 = x_390.clone(); (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> u8 { k_strata_kernel_erasure_decide_9c35ae9c_u_l_402(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>) };
x_405 = k_std_array_any_77ece951_u(t_404, a5);
t_409 = { let __c0 = t_383.clone(); let __c1 = a2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldDef| -> u8 { k_strata_kernel_erasure_decide_9c35ae9c_u_l_406(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldDef) -> u8>) };
t_410 = k_std_map_values_e3472a93(x_389.f_2.clone());
x_411 = k_std_array_any_8517e7e8_u(t_409, t_410);
t_412 = k_strata_kernel_erasure_decide_9c35ae9c_u_k92295e5c();
t_413 = k_strata_kernel_erasure_decide_9c35ae9c_u_kf995642b();
t_414 = t_383.f_0.f_0.clone();
t_415 = __nm_bofu(((t_414) as u128));
t_416 = __nm_bdec(t_415);
t_417 = k_strata_kernel_erasure_decide_9c35ae9c_u_kadc144cb();
t_418 = __nm_cat(t_416, &*{t_417});
t_419 = __nm_cat(t_413, &*{t_418});
t_420 = __nm_cat(x_390.f_0.clone(), &*{t_419});
x_421 = __nm_cat(t_412, &*{t_420});
if (x_405) != 0 {
let mut r_424: Tstd_Tuple4_dd7cf8ef;
if (x_411) != 0 {
let mut t_422: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_423: Tstd_Set_284063f7;
t_422 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_423 = k_std_set_insert_9d1a40e7_u(t_422, t_382.f_2, x_421);
r_424 = Tstd_Tuple4_dd7cf8ef { f_0: x_401, f_1: t_382.f_1, f_2: t_423, f_3: t_382.f_3 };
} else {
r_424 = Tstd_Tuple4_dd7cf8ef { f_0: x_401, f_1: t_382.f_1, f_2: t_382.f_2, f_3: t_382.f_3 };
}
r_433 = r_424;
} else {
let mut x_425: Tstd_Tuple2_0b3ecc69;
let mut r_428: Arc<Vec<Tstd_Tuple2_d9448f4b>>;
let mut t_429: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_430: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_431: Tstd_Set_284063f7;
let mut t_432: Tstd_Set_284063f7;
x_425 = k_strata_kernel_erasure_erase_record_8cf12002_u(x_389, t_383, a2, x_19);
{ let __nm_s = x_425.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1f42cbea::C0 => {
r_428 = t_382.f_1;
}
__nm_Tstd_Option_1f42cbea::C1(__f0) => {
let mut v_426: Tstrata_kernel_erasure_Erased;
let mut t_427: Tstd_Tuple2_d9448f4b;
v_426 = __f0;
t_427 = Tstd_Tuple2_d9448f4b { f_0: x_390, f_1: v_426 };
r_428 = { let mut __t = t_382.f_1; let __v = t_427; __nm_push("strata.kernel.erasure.decide", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_429 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_430 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_431 = k_std_set_of_array_7ceb5b19_u(t_430, x_425.f_1);
t_432 = k_std_set_union_d531662b_u(t_429, t_382.f_2, t_431);
r_433 = Tstd_Tuple4_dd7cf8ef { f_0: x_401, f_1: r_428, f_2: t_432, f_3: t_382.f_3 };
}
r_434 = r_433;
}
r_435 = r_434;
return r_435;
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_o8(mut t_355: Tstrata_kernel_erasure_Declared, mut v_379: Arc<Vec<Tstrata_types_Record>>) -> Tstd_Option_46839d9d {
let mut t_440: Tstrata_types_ObjectTypeId;
let mut t_441: Tstd_Option_e247e6e2;
let mut t_442: Big;
let mut t_443: Big;
let mut t_444: Big;
let mut t_445: Big;
let mut t_446: Tstrata_types_Record;
let mut t_447: Tstd_Option_9c2dd50d;
let mut t_448: Tstd_Tuple3_a9dd18f2;
let mut r_473: Tstd_Option_46839d9d;
t_440 = t_355.f_0.f_0;
t_441 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_440)) };
t_442 = __nm_bofu((((v_379.len() as u64)) as u128));
t_443 = Big::S(1i64);
t_444 = __nm_bsub(t_442, t_443);
t_445 = __nm_bofu((((v_379.len() as u64)) as u128));
if (((__nm_blt(t_444.clone(), Big::S(0i64))) | (__nm_ble(t_445, t_444.clone())))) != 0 {
__nm_fail("strata.kernel.erasure.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_446 = {v_379}[__nm_ix(((__nm_btos(t_444)) as u64))].clone();
t_447 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_446.f_0)) };
t_448 = Tstd_Tuple3_a9dd18f2 { f_0: 1u8, f_1: t_441, f_2: t_447 };
r_473 = Tstd_Option_46839d9d { v: Arc::new(__nm_Tstd_Option_46839d9d::C1(t_448)) };
return r_473;
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_o9(mut x_210: Arc<Vec<Tstrata_kernel_erasure_Declared>>, mut t_355: Tstrata_kernel_erasure_Declared, mut x_436: Tstd_Tuple4_dd7cf8ef) -> Tstd_Option_46839d9d {
let mut t_449: Tstd_Option_98a2e51a;
let mut t_450: Tstd_Option_98a2e51a;
let mut t_452: u64;
let mut t_453: u64;
let mut r_472: Tstd_Option_46839d9d;
let mut r_473: Tstd_Option_46839d9d;
t_449 = k_strata_kernel_erasure_decide_9c35ae9c_u_kaa248315();
t_450 = t_449;
t_452 = 0u64;
t_453 = (x_210.len() as u64);
'l_L_454: loop {
__nm_tick("strata.kernel.erasure.decide");
let mut t_451: Tstrata_kernel_erasure_Declared;
let mut r_462: Tstd_Option_98a2e51a;
if ((((t_452) >= (t_453)) as u8)) != 0 {
break 'l_L_454;
} else {
}
t_451 = x_210[__nm_ix(t_452)].clone();
{ let __nm_s = t_450.clone();
match &*__nm_s.v {
__nm_Tstd_Option_98a2e51a::C0 => {
let mut t_455: Tstrata_types_ObjectTypeId;
let mut t_456: Tstrata_types_ObjectTypeId;
let mut t_457: Tstd_Ordering;
let mut r_458: u8;
let mut t_459: u8;
let mut r_460: Tstd_Option_98a2e51a;
t_455 = t_451.f_0.f_0.clone();
t_456 = t_355.f_0.f_0.clone();
t_457 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(t_455, t_456);
{ let __nm_s = t_457;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C2 => {
r_458 = 1u8;
}
_ => {
r_458 = 0u8;
}
}
}
t_459 = ((t_451.f_3.clone()) & (r_458));
if (t_459) != 0 {
r_460 = Tstd_Option_98a2e51a { v: Arc::new(__nm_Tstd_Option_98a2e51a::C1(t_451)) };
} else {
r_460 = k_strata_kernel_erasure_decide_9c35ae9c_u_kaa248315();
}
r_462 = r_460;
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
r_462 = t_450;
}
_ => {
__nm_trap();
}
}
}
t_450 = r_462;
t_452 = (t_452).wrapping_add(1u64);
}
{ let __nm_s = t_450;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_98a2e51a::C0 => {
r_472 = k_strata_kernel_erasure_decide_9c35ae9c_u_k7894a391();
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
let mut v_463: Tstrata_kernel_erasure_Declared;
let mut t_464: Big;
let mut t_465: Big;
let mut t_466: u8;
let mut r_471: Tstd_Option_46839d9d;
v_463 = __f0;
t_464 = __nm_bofu(((({x_436.f_1}.len() as u64)) as u128));
t_465 = Big::S(0i64);
t_466 = __nm_beq(t_464, t_465);
if (t_466) != 0 {
r_471 = k_strata_kernel_erasure_decide_9c35ae9c_u_kfd18e9e9();
} else {
let mut t_467: Tstrata_types_ObjectTypeId;
let mut t_468: Tstd_Option_e247e6e2;
let mut t_469: Tstd_Option_9c2dd50d;
let mut t_470: Tstd_Tuple3_a9dd18f2;
t_467 = v_463.f_0.f_0;
t_468 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_467)) };
t_469 = k_strata_kernel_erasure_decide_9c35ae9c_u_kd8b0df4b();
t_470 = Tstd_Tuple3_a9dd18f2 { f_0: 1u8, f_1: t_468, f_2: t_469 };
r_471 = Tstd_Option_46839d9d { v: Arc::new(__nm_Tstd_Option_46839d9d::C1(t_470)) };
}
r_472 = r_471;
}
_ => {
__nm_trap();
}
}
}
r_473 = r_472;
return r_473;
}

pub fn k_strata_kernel_erasure_declared_c3d6dc98(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_kernel_erasure_Declared>> {
let mut t_0: Arc<Vec<Tstrata_types_ObjectTypeDef>>;
let mut t_1: Arc<Vec<Tstrata_kernel_erasure_Declared>>;
let mut t_2: Arc<Vec<Tstrata_kernel_erasure_Declared>>;
let mut t_4: u64;
let mut t_5: u64;
t_0 = k_std_map_values_0e7cc881(a0.f_1);
t_1 = k_strata_kernel_erasure_declared_c3d6dc98_k10ba0b80();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.erasure.declared");
let mut t_3: Tstrata_types_ObjectTypeDef;
let mut t_7: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_8: Tstd_Set_9f8c6afd;
let mut t_9: Tstd_Set_9f8c6afd;
let mut t_10: Tstd_Tuple3_bf0e2766;
let mut t_11: Tstd_Tuple3_bf0e2766;
let mut t_13: u64;
let mut t_14: u64;
let mut x_32: Tstd_Tuple3_bf0e2766;
let mut t_33: Big;
let mut t_34: Big;
let mut t_35: u8;
let mut t_36: Big;
let mut t_37: Big;
let mut t_38: u8;
let mut t_39: u8;
let mut t_40: u8;
let mut r_42: Arc<Vec<Tstrata_kernel_erasure_Declared>>;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = k_std_map_values_e3472a93(t_3.f_2.clone());
t_8 = k_std_set_empty_2e508217();
t_9 = k_std_set_empty_2e508217();
t_10 = Tstd_Tuple3_bf0e2766 { f_0: t_8, f_1: t_9, f_2: 0u8 };
t_11 = t_10;
t_13 = 0u64;
t_14 = (t_7.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.erasure.declared");
let mut t_12: Tstrata_types_FieldDef;
let mut r_31: Tstd_Tuple3_bf0e2766;
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = t_7[__nm_ix(t_13)].clone();
{ let __nm_s = t_12.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d492c3dc::C0 => {
r_31 = t_11;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
let mut v_16: Tstrata_types_PersonalDeclaration;
let mut r_30: Tstd_Tuple3_bf0e2766;
v_16 = __f0;
{ let __nm_s = v_16.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DataSubject::C0 => {
r_30 = Tstd_Tuple3_bf0e2766 { f_0: t_11.f_0, f_1: t_11.f_1, f_2: 1u8 };
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
let mut v_17: Tstrata_types_FieldId;
let mut t_18: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_19: Tstd_Option_0e9265c3;
let mut r_29: Tstd_Tuple3_bf0e2766;
v_17 = __f0;
t_18 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_19 = k_std_map_get_57f6cd71_u(t_18, t_3.f_2.clone(), v_17.clone());
{ let __nm_s = t_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut t_20: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_21: Tstd_Set_9f8c6afd;
t_20 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_21 = k_std_set_insert_7629e770_u(t_20, t_11.f_1, v_17);
r_29 = Tstd_Tuple3_bf0e2766 { f_0: t_11.f_0, f_1: t_21, f_2: t_11.f_2 };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_22: Tstrata_types_FieldDef;
let mut t_23: u8;
let mut r_28: Tstd_Tuple3_bf0e2766;
v_22 = __f0;
t_23 = k_strata_kernel_erasure_holds_text_e9830d6b(v_22.f_2);
if (t_23) != 0 {
let mut t_24: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_25: Tstd_Set_9f8c6afd;
t_24 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_25 = k_std_set_insert_7629e770_u(t_24, t_11.f_0, v_17);
r_28 = Tstd_Tuple3_bf0e2766 { f_0: t_25, f_1: t_11.f_1, f_2: t_11.f_2 };
} else {
let mut t_26: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_27: Tstd_Set_9f8c6afd;
t_26 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_27 = k_std_set_insert_7629e770_u(t_26, t_11.f_1, v_17);
r_28 = Tstd_Tuple3_bf0e2766 { f_0: t_11.f_0, f_1: t_27, f_2: t_11.f_2 };
}
r_29 = r_28;
}
_ => {
__nm_trap();
}
}
}
r_30 = r_29;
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
t_11 = r_31;
t_13 = (t_13).wrapping_add(1u64);
}
x_32 = t_11;
t_33 = Big::S(0i64);
t_34 = k_std_set_size_ba4be943(x_32.f_0.clone());
t_35 = __nm_blt(t_33, t_34);
t_36 = Big::S(0i64);
t_37 = k_std_set_size_ba4be943(x_32.f_1.clone());
t_38 = __nm_blt(t_36, t_37);
t_39 = ((t_35) | (t_38));
t_40 = ((x_32.f_2.clone()) | (t_39));
if (t_40) != 0 {
let mut t_41: Tstrata_kernel_erasure_Declared;
t_41 = Tstrata_kernel_erasure_Declared { f_0: t_3, f_1: x_32.f_0, f_2: x_32.f_1, f_3: x_32.f_2 };
r_42 = { let mut __t = t_2; let __v = t_41; __nm_push("strata.kernel.erasure.declared", &mut __t, __v); __t };
} else {
r_42 = t_2;
}
t_2 = r_42;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

fn k_strata_kernel_erasure_declared_c3d6dc98_k10ba0b80__nm_init() -> Arc<Vec<Tstrata_kernel_erasure_Declared>> {
return Arc::new(Vec::<Tstrata_kernel_erasure_Declared>::new());
}

pub fn k_strata_kernel_erasure_declared_c3d6dc98_k10ba0b80() -> Arc<Vec<Tstrata_kernel_erasure_Declared>> { __nm_konst(16690811455094126385u64, "k_strata_kernel_erasure_declared_c3d6dc98_k10ba0b80", k_strata_kernel_erasure_declared_c3d6dc98_k10ba0b80__nm_init) }

pub fn k_strata_kernel_erasure_empty_of_24871891(mut a0: Tstrata_types_FieldType) -> Tstd_Option_c822ccc5 {
let mut r_6: Tstd_Option_c822ccc5;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C1 => {
r_6 = k_strata_kernel_erasure_empty_of_24871891_k4e8f506a();
}
__nm_Tstrata_types_FieldType::C2 => {
r_6 = k_strata_kernel_erasure_empty_of_24871891_k4e7c4d32();
}
__nm_Tstrata_types_FieldType::C3 => {
r_6 = k_strata_kernel_erasure_empty_of_24871891_k3b67c092();
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
r_6 = k_strata_kernel_erasure_empty_of_24871891_k5e95699a();
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
r_6 = k_strata_kernel_erasure_empty_of_24871891_kad185cbe();
}
__nm_Tstrata_types_FieldType::C7 => {
r_6 = k_strata_kernel_erasure_empty_of_24871891_k5e95699a();
}
_ => {
r_6 = k_strata_kernel_erasure_empty_of_24871891_k6756e6f6();
}
}
}
return r_6;
}

fn k_strata_kernel_erasure_empty_of_24871891_k3b67c092__nm_init() -> Tstd_Option_c822ccc5 {
let mut t_0: Tstrata_types_Value;
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4((0u64 as i64))) };
return Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_0)) };
}

pub fn k_strata_kernel_erasure_empty_of_24871891_k3b67c092() -> Tstd_Option_c822ccc5 { __nm_konst(3570216226616983083u64, "k_strata_kernel_erasure_empty_of_24871891_k3b67c092", k_strata_kernel_erasure_empty_of_24871891_k3b67c092__nm_init) }

fn k_strata_kernel_erasure_empty_of_24871891_k4e7c4d32__nm_init() -> Tstd_Option_c822ccc5 {
let mut t_0: Tstrata_types_Value;
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(0u8)) };
return Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_0)) };
}

pub fn k_strata_kernel_erasure_empty_of_24871891_k4e7c4d32() -> Tstd_Option_c822ccc5 { __nm_konst(11894713166734516282u64, "k_strata_kernel_erasure_empty_of_24871891_k4e7c4d32", k_strata_kernel_erasure_empty_of_24871891_k4e7c4d32__nm_init) }

fn k_strata_kernel_erasure_empty_of_24871891_k4e8f506a__nm_init() -> Tstd_Option_c822ccc5 {
let mut t_0: Tstrata_types_Value;
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2((0u64 as i64))) };
return Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_0)) };
}

pub fn k_strata_kernel_erasure_empty_of_24871891_k4e8f506a() -> Tstd_Option_c822ccc5 { __nm_konst(13659864334904982467u64, "k_strata_kernel_erasure_empty_of_24871891_k4e8f506a", k_strata_kernel_erasure_empty_of_24871891_k4e8f506a__nm_init) }

fn k_strata_kernel_erasure_empty_of_24871891_k5e95699a__nm_init() -> Tstd_Option_c822ccc5 {
return Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}

pub fn k_strata_kernel_erasure_empty_of_24871891_k5e95699a() -> Tstd_Option_c822ccc5 { __nm_konst(16460795653235165534u64, "k_strata_kernel_erasure_empty_of_24871891_k5e95699a", k_strata_kernel_erasure_empty_of_24871891_k5e95699a__nm_init) }

fn k_strata_kernel_erasure_empty_of_24871891_k6756e6f6__nm_init() -> Tstd_Option_c822ccc5 {
let mut t_0: Tstrata_types_Value;
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::new()))) };
return Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_0)) };
}

pub fn k_strata_kernel_erasure_empty_of_24871891_k6756e6f6() -> Tstd_Option_c822ccc5 { __nm_konst(658211648958539719u64, "k_strata_kernel_erasure_empty_of_24871891_k6756e6f6", k_strata_kernel_erasure_empty_of_24871891_k6756e6f6__nm_init) }

fn k_strata_kernel_erasure_empty_of_24871891_kad185cbe__nm_init() -> Tstd_Option_c822ccc5 {
let mut t_0: Arc<Vec<Tstrata_types_Value>>;
let mut t_1: Tstrata_types_Value;
t_0 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_1 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C6(t_0)) };
return Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_1)) };
}

pub fn k_strata_kernel_erasure_empty_of_24871891_kad185cbe() -> Tstd_Option_c822ccc5 { __nm_konst(4573887538307141248u64, "k_strata_kernel_erasure_empty_of_24871891_kad185cbe", k_strata_kernel_erasure_empty_of_24871891_kad185cbe__nm_init) }

pub fn k_strata_kernel_erasure_erase_record_8cf12002_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_types_Record, mut a2: Tstrata_types_PrincipalId, mut a3: Tstrata_types_Timestamp) -> Tstd_Tuple2_0b3ecc69 {
let mut t_0: Arc<Vec<Tstd_Tuple2_0a298ea2>>;
let mut t_1: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_3: Tstd_Tuple5_3a1b7eb0;
let mut t_4: Tstd_Tuple5_3a1b7eb0;
let mut t_6: u64;
let mut t_7: u64;
let mut t_104: Big;
let mut t_105: Big;
let mut t_106: u8;
let mut r_108: u8;
let mut t_109: u8;
let mut x_110: u8;
let mut r_112: Tstrata_types_Record;
let mut x_113: Tstrata_types_Record;
let mut r_115: Tstrata_types_Record;
let mut x_116: Tstrata_types_Record;
let mut t_117: Big;
let mut t_118: Big;
let mut t_119: u8;
let mut t_120: u8;
let mut x_121: u8;
let mut r_130: Tstd_Tuple2_0b3ecc69;
t_0 = k_std_map_entries_c5154c12(a0.f_2.clone());
t_1 = k_strata_kernel_erasure_erase_record_8cf12002_u_k9e2cbcd5();
t_2 = k_strata_kernel_erasure_erase_record_8cf12002_u_kc6f33dc0();
t_3 = Tstd_Tuple5_3a1b7eb0 { f_0: a1.clone(), f_1: a1.clone(), f_2: t_1, f_3: t_2, f_4: 0u8 };
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_0.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.erasure.erase_record");
let mut t_5: Tstd_Tuple2_0a298ea2;
let mut t_9: u8;
let mut r_103: Tstd_Tuple5_3a1b7eb0;
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_0[__nm_ix(t_6)].clone();
t_9 = k_strata_kernel_erasure_is_subject_of_b461e7b8_u(t_5.f_1.clone(), a1.clone(), a2.clone());
if (t_9) != 0 {
r_103 = k_strata_kernel_erasure_erase_record_8cf12002_u_o0(t_5, a1.clone(), a0.clone(), t_4);
} else {
r_103 = t_4;
}
t_4 = r_103;
t_6 = (t_6).wrapping_add(1u64);
}
t_104 = __nm_bofu((((t_4.f_3.len() as u64)) as u128));
t_105 = Big::S(0i64);
t_106 = __nm_beq(t_104, t_105);
{ let __nm_s = a1.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_108 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
r_108 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_109 = ((t_106) & (r_108));
x_110 = ((t_4.f_4) & (t_109));
if (x_110) != 0 {
let mut t_111: Tstd_Option_1e1b3699;
t_111 = k_strata_kernel_erasure_erase_record_8cf12002_u_kadcd63c0();
r_112 = Tstrata_types_Record { f_3: t_111, ..t_4.f_0 };
} else {
r_112 = t_4.f_0;
}
x_113 = r_112;
if (x_110) != 0 {
let mut t_114: Tstd_Option_1e1b3699;
t_114 = k_strata_kernel_erasure_erase_record_8cf12002_u_kadcd63c0();
r_115 = Tstrata_types_Record { f_3: t_114, ..t_4.f_1 };
} else {
r_115 = t_4.f_1;
}
x_116 = r_115;
t_117 = __nm_bofu((((t_4.f_2.len() as u64)) as u128));
t_118 = Big::S(0i64);
t_119 = __nm_beq(t_117, t_118);
t_120 = ((x_110) ^ (1u8));
x_121 = ((t_119) & (t_120));
if (x_121) != 0 {
let mut t_122: Tstd_Option_1f42cbea;
t_122 = k_strata_kernel_erasure_erase_record_8cf12002_u_k35c9f37c();
r_130 = Tstd_Tuple2_0b3ecc69 { f_0: t_122, f_1: t_4.f_3 };
} else {
let mut t_123: Big;
let mut t_124: u64;
let mut t_125: u64;
let mut t_126: Tstrata_types_Record;
let mut t_127: Tstrata_types_Record;
let mut t_128: Tstrata_kernel_erasure_Erased;
let mut t_129: Tstd_Option_1f42cbea;
t_123 = Big::S(1i64);
if (((__nm_blt(t_123.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_123.clone())))) != 0 {
__nm_fail("strata.kernel.erasure.erase_record", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_124 = ((__nm_btos(t_123)) as u64);
t_125 = (x_113.f_2).wrapping_add(t_124);
t_126 = Tstrata_types_Record { f_0: x_113.f_0, f_1: x_113.f_1, f_2: t_125, f_3: x_113.f_3, f_4: x_113.f_4, f_5: x_113.f_5, f_6: x_113.f_6 };
t_127 = Tstrata_types_Record { f_0: t_126.f_0, f_1: t_126.f_1, f_2: t_126.f_2, f_3: t_126.f_3, f_4: t_126.f_4, f_5: a3, f_6: t_126.f_6 };
t_128 = Tstrata_kernel_erasure_Erased { f_0: t_127, f_1: x_116, f_2: t_4.f_2 };
t_129 = Tstd_Option_1f42cbea { v: Arc::new(__nm_Tstd_Option_1f42cbea::C1(t_128)) };
r_130 = Tstd_Tuple2_0b3ecc69 { f_0: t_129, f_1: t_4.f_3 };
}
return r_130;
}

fn k_strata_kernel_erasure_erase_record_8cf12002_u_k04a75581__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_erasure_erase_record_8cf12002_u_k04a75581() -> Arc<String> { __nm_konst(9771053955476067738u64, "k_strata_kernel_erasure_erase_record_8cf12002_u_k04a75581", k_strata_kernel_erasure_erase_record_8cf12002_u_k04a75581__nm_init) }

fn k_strata_kernel_erasure_erase_record_8cf12002_u_k35c9f37c__nm_init() -> Tstd_Option_1f42cbea {
return Tstd_Option_1f42cbea { v: Arc::new(__nm_Tstd_Option_1f42cbea::C0) };
}

pub fn k_strata_kernel_erasure_erase_record_8cf12002_u_k35c9f37c() -> Tstd_Option_1f42cbea { __nm_konst(11473716969918673775u64, "k_strata_kernel_erasure_erase_record_8cf12002_u_k35c9f37c", k_strata_kernel_erasure_erase_record_8cf12002_u_k35c9f37c__nm_init) }

fn k_strata_kernel_erasure_erase_record_8cf12002_u_k3de60777__nm_init() -> Arc<String> {
return Arc::new(String::from(": a required "));
}

pub fn k_strata_kernel_erasure_erase_record_8cf12002_u_k3de60777() -> Arc<String> { __nm_konst(10434637188155488442u64, "k_strata_kernel_erasure_erase_record_8cf12002_u_k3de60777", k_strata_kernel_erasure_erase_record_8cf12002_u_k3de60777__nm_init) }

fn k_strata_kernel_erasure_erase_record_8cf12002_u_k95a48757__nm_init() -> Arc<String> {
return Arc::new(String::from("held "));
}

pub fn k_strata_kernel_erasure_erase_record_8cf12002_u_k95a48757() -> Arc<String> { __nm_konst(6936883155757469061u64, "k_strata_kernel_erasure_erase_record_8cf12002_u_k95a48757", k_strata_kernel_erasure_erase_record_8cf12002_u_k95a48757__nm_init) }

fn k_strata_kernel_erasure_erase_record_8cf12002_u_k9e2cbcd5__nm_init() -> Arc<Vec<Tstrata_types_FieldId>> {
return Arc::new(Vec::<Tstrata_types_FieldId>::new());
}

pub fn k_strata_kernel_erasure_erase_record_8cf12002_u_k9e2cbcd5() -> Arc<Vec<Tstrata_types_FieldId>> { __nm_konst(3752089539735515098u64, "k_strata_kernel_erasure_erase_record_8cf12002_u_k9e2cbcd5", k_strata_kernel_erasure_erase_record_8cf12002_u_k9e2cbcd5__nm_init) }

fn k_strata_kernel_erasure_erase_record_8cf12002_u_ka608c158__nm_init() -> Arc<String> {
return Arc::new(String::from(" of record "));
}

pub fn k_strata_kernel_erasure_erase_record_8cf12002_u_ka608c158() -> Arc<String> { __nm_konst(7073332342562357482u64, "k_strata_kernel_erasure_erase_record_8cf12002_u_ka608c158", k_strata_kernel_erasure_erase_record_8cf12002_u_ka608c158__nm_init) }

fn k_strata_kernel_erasure_erase_record_8cf12002_u_kadcd63c0__nm_init() -> Tstd_Option_1e1b3699 {
return Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}

pub fn k_strata_kernel_erasure_erase_record_8cf12002_u_kadcd63c0() -> Tstd_Option_1e1b3699 { __nm_konst(12536880991843932536u64, "k_strata_kernel_erasure_erase_record_8cf12002_u_kadcd63c0", k_strata_kernel_erasure_erase_record_8cf12002_u_kadcd63c0__nm_init) }

fn k_strata_kernel_erasure_erase_record_8cf12002_u_kc6f33dc0__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_erasure_erase_record_8cf12002_u_kc6f33dc0() -> Arc<Vec<Arc<String>>> { __nm_konst(7003737054399342479u64, "k_strata_kernel_erasure_erase_record_8cf12002_u_kc6f33dc0", k_strata_kernel_erasure_erase_record_8cf12002_u_kc6f33dc0__nm_init) }

fn k_strata_kernel_erasure_erase_record_8cf12002_u_kc7417265__nm_init() -> Arc<String> {
return Arc::new(String::from(" has no empty value"));
}

pub fn k_strata_kernel_erasure_erase_record_8cf12002_u_kc7417265() -> Arc<String> { __nm_konst(7616062730550860396u64, "k_strata_kernel_erasure_erase_record_8cf12002_u_kc7417265", k_strata_kernel_erasure_erase_record_8cf12002_u_kc7417265__nm_init) }

pub fn k_strata_kernel_erasure_erase_record_8cf12002_u_o0(mut t_5: Tstd_Tuple2_0a298ea2, mut a1: Tstrata_types_Record, mut a0: Tstrata_types_ObjectTypeDef, mut t_4: Tstd_Tuple5_3a1b7eb0) -> Tstd_Tuple5_3a1b7eb0 {
let mut t_10: u8;
let mut r_102: Tstd_Tuple5_3a1b7eb0;
let mut r_103: Tstd_Tuple5_3a1b7eb0;
t_10 = t_5.f_1.f_3.clone();
if (t_10) != 0 {
r_102 = k_strata_kernel_erasure_erase_record_8cf12002_u_o1(t_5, a1, a0, t_4);
} else {
r_102 = k_strata_kernel_erasure_erase_record_8cf12002_u_o2(t_4, t_5);
}
r_103 = r_102;
return r_103;
}

pub fn k_strata_kernel_erasure_erase_record_8cf12002_u_o1(mut t_5: Tstd_Tuple2_0a298ea2, mut a1: Tstrata_types_Record, mut a0: Tstrata_types_ObjectTypeDef, mut t_4: Tstd_Tuple5_3a1b7eb0) -> Tstd_Tuple5_3a1b7eb0 {
let mut t_11: Tstrata_types_FieldType;
let mut t_12: Tstd_Option_c822ccc5;
let mut r_76: Tstd_Tuple5_3a1b7eb0;
let mut r_102: Tstd_Tuple5_3a1b7eb0;
t_11 = t_5.f_1.f_2.clone();
t_12 = k_strata_kernel_erasure_empty_of_24871891(t_11);
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
let mut t_13: Tstrata_types_Value;
let mut t_14: u8;
let mut t_15: u8;
let mut r_49: Tstd_Tuple5_3a1b7eb0;
t_13 = k_strata_kernel_state_Record_get_4ef205d7_u(a1.clone(), t_5.f_0.clone());
t_14 = k_strata_kernel_types_Value_is_null_1f043704(t_13);
t_15 = ((t_14) ^ (1u8));
if (t_15) != 0 {
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: u64;
let mut t_22: Big;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Tstrata_types_FieldType;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<Vec<Arc<String>>>;
let mut t_37: Tstd_Option_d492c3dc;
let mut r_41: u8;
let mut t_42: u8;
t_16 = k_strata_kernel_erasure_erase_record_8cf12002_u_k95a48757();
t_17 = a0.f_0.f_0;
t_18 = k_strata_kernel_erasure_erase_record_8cf12002_u_k04a75581();
t_19 = t_5.f_0.f_0;
t_20 = k_strata_kernel_erasure_erase_record_8cf12002_u_ka608c158();
t_21 = a1.f_0.f_0;
t_22 = __nm_bofu(((t_21) as u128));
t_23 = __nm_bdec(t_22);
t_24 = k_strata_kernel_erasure_erase_record_8cf12002_u_k3de60777();
t_25 = t_5.f_1.f_2.clone();
t_26 = k_strata_kernel_types_FieldType_name_f8696b0f(t_25);
t_27 = k_strata_kernel_erasure_erase_record_8cf12002_u_kc7417265();
t_28 = __nm_cat(t_26, &*{t_27});
t_29 = __nm_cat(t_24, &*{t_28});
t_30 = __nm_cat(t_23, &*{t_29});
t_31 = __nm_cat(t_20, &*{t_30});
t_32 = __nm_cat(t_19, &*{t_31});
t_33 = __nm_cat(t_18, &*{t_32});
t_34 = __nm_cat(t_17, &*{t_33});
t_35 = __nm_cat(t_16, &*{t_34});
t_36 = { let mut __t = t_4.f_3; let __v = t_35; __nm_push("strata.kernel.erasure.erase_record", &mut __t, __v); __t };
t_37 = t_5.f_1.f_7;
{ let __nm_s = t_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d492c3dc::C0 => {
r_41 = 0u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
let mut v_38: Tstrata_types_PersonalDeclaration;
let mut r_40: u8;
v_38 = __f0;
{ let __nm_s = v_38.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DataSubject::C0 => {
r_40 = 1u8;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
r_40 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_41 = r_40;
}
_ => {
__nm_trap();
}
}
}
t_42 = ((t_4.f_4) | (r_41));
r_49 = Tstd_Tuple5_3a1b7eb0 { f_0: t_4.f_0, f_1: t_4.f_1, f_2: t_4.f_2, f_3: t_36, f_4: t_42 };
} else {
let mut t_43: Tstd_Option_d492c3dc;
let mut r_47: u8;
let mut t_48: u8;
t_43 = t_5.f_1.f_7;
{ let __nm_s = t_43;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d492c3dc::C0 => {
r_47 = 0u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
let mut v_44: Tstrata_types_PersonalDeclaration;
let mut r_46: u8;
v_44 = __f0;
{ let __nm_s = v_44.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DataSubject::C0 => {
r_46 = 1u8;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
r_46 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_47 = r_46;
}
_ => {
__nm_trap();
}
}
}
t_48 = ((t_4.f_4) | (r_47));
r_49 = Tstd_Tuple5_3a1b7eb0 { f_0: t_4.f_0, f_1: t_4.f_1, f_2: t_4.f_2, f_3: t_4.f_3, f_4: t_48 };
}
r_76 = r_49;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_50: Tstrata_types_Value;
let mut t_51: Tstrata_types_Value;
let mut t_52: u8;
let mut t_53: u8;
let mut r_75: Tstd_Tuple5_3a1b7eb0;
v_50 = __f0;
t_51 = k_strata_kernel_state_Record_get_4ef205d7_u(a1, t_5.f_0.clone());
t_52 = k_strata_types_Value_eq_f48447d0_u(t_51, v_50.clone());
t_53 = ((t_52) ^ (1u8));
if (t_53) != 0 {
let mut t_54: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_55: Tstd_Map_53439446;
let mut t_56: Tstd_Map_53439446;
let mut t_57: Tstrata_types_Record;
let mut t_58: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_59: Tstd_Map_53439446;
let mut t_60: Tstd_Map_53439446;
let mut t_61: Tstrata_types_Record;
let mut t_62: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_63: Tstd_Option_d492c3dc;
let mut r_67: u8;
let mut t_68: u8;
t_54 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_55 = t_4.f_0.f_6.clone();
t_56 = k_std_map_insert_a112722b_u(t_54, t_55, t_5.f_0.clone(), v_50);
t_57 = Tstrata_types_Record { f_6: t_56, ..t_4.f_0 };
t_58 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_59 = t_4.f_1.f_6.clone();
t_60 = k_std_map_remove_2e3a8cee_u(t_58, t_59, t_5.f_0.clone());
t_61 = Tstrata_types_Record { f_6: t_60, ..t_4.f_1 };
t_62 = { let mut __t = t_4.f_2; let __v = t_5.f_0; __nm_push("strata.kernel.erasure.erase_record", &mut __t, __v); __t };
t_63 = t_5.f_1.f_7;
{ let __nm_s = t_63;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d492c3dc::C0 => {
r_67 = 0u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
let mut v_64: Tstrata_types_PersonalDeclaration;
let mut r_66: u8;
v_64 = __f0;
{ let __nm_s = v_64.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DataSubject::C0 => {
r_66 = 1u8;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
r_66 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_67 = r_66;
}
_ => {
__nm_trap();
}
}
}
t_68 = ((t_4.f_4) | (r_67));
r_75 = Tstd_Tuple5_3a1b7eb0 { f_0: t_57, f_1: t_61, f_2: t_62, f_3: t_4.f_3, f_4: t_68 };
} else {
let mut t_69: Tstd_Option_d492c3dc;
let mut r_73: u8;
let mut t_74: u8;
t_69 = t_5.f_1.f_7;
{ let __nm_s = t_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d492c3dc::C0 => {
r_73 = 0u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
let mut v_70: Tstrata_types_PersonalDeclaration;
let mut r_72: u8;
v_70 = __f0;
{ let __nm_s = v_70.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DataSubject::C0 => {
r_72 = 1u8;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
r_72 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_73 = r_72;
}
_ => {
__nm_trap();
}
}
}
t_74 = ((t_4.f_4) | (r_73));
r_75 = Tstd_Tuple5_3a1b7eb0 { f_0: t_4.f_0, f_1: t_4.f_1, f_2: t_4.f_2, f_3: t_4.f_3, f_4: t_74 };
}
r_76 = r_75;
}
_ => {
__nm_trap();
}
}
}
r_102 = r_76;
return r_102;
}

pub fn k_strata_kernel_erasure_erase_record_8cf12002_u_o2(mut t_4: Tstd_Tuple5_3a1b7eb0, mut t_5: Tstd_Tuple2_0a298ea2) -> Tstd_Tuple5_3a1b7eb0 {
let mut t_77: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_78: Tstd_Map_53439446;
let mut t_79: u8;
let mut r_101: Tstd_Tuple5_3a1b7eb0;
let mut r_102: Tstd_Tuple5_3a1b7eb0;
t_77 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_78 = t_4.f_0.f_6.clone();
t_79 = k_std_map_has_2134c802_u(t_77, t_78, t_5.f_0.clone());
if (t_79) != 0 {
let mut t_80: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_81: Tstd_Map_53439446;
let mut t_82: Tstd_Map_53439446;
let mut t_83: Tstrata_types_Record;
let mut t_84: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_85: Tstd_Map_53439446;
let mut t_86: Tstd_Map_53439446;
let mut t_87: Tstrata_types_Record;
let mut t_88: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_89: Tstd_Option_d492c3dc;
let mut r_93: u8;
let mut t_94: u8;
t_80 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_81 = t_4.f_0.f_6.clone();
t_82 = k_std_map_remove_2e3a8cee_u(t_80, t_81, t_5.f_0.clone());
t_83 = Tstrata_types_Record { f_6: t_82, ..t_4.f_0 };
t_84 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_85 = t_4.f_1.f_6.clone();
t_86 = k_std_map_remove_2e3a8cee_u(t_84, t_85, t_5.f_0.clone());
t_87 = Tstrata_types_Record { f_6: t_86, ..t_4.f_1 };
t_88 = { let mut __t = t_4.f_2; let __v = t_5.f_0; __nm_push("strata.kernel.erasure.erase_record", &mut __t, __v); __t };
t_89 = t_5.f_1.f_7;
{ let __nm_s = t_89;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d492c3dc::C0 => {
r_93 = 0u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
let mut v_90: Tstrata_types_PersonalDeclaration;
let mut r_92: u8;
v_90 = __f0;
{ let __nm_s = v_90.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DataSubject::C0 => {
r_92 = 1u8;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
r_92 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_93 = r_92;
}
_ => {
__nm_trap();
}
}
}
t_94 = ((t_4.f_4) | (r_93));
r_101 = Tstd_Tuple5_3a1b7eb0 { f_0: t_83, f_1: t_87, f_2: t_88, f_3: t_4.f_3, f_4: t_94 };
} else {
let mut t_95: Tstd_Option_d492c3dc;
let mut r_99: u8;
let mut t_100: u8;
t_95 = t_5.f_1.f_7;
{ let __nm_s = t_95;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d492c3dc::C0 => {
r_99 = 0u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
let mut v_96: Tstrata_types_PersonalDeclaration;
let mut r_98: u8;
v_96 = __f0;
{ let __nm_s = v_96.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DataSubject::C0 => {
r_98 = 1u8;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
r_98 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_99 = r_98;
}
_ => {
__nm_trap();
}
}
}
t_100 = ((t_4.f_4) | (r_99));
r_101 = Tstd_Tuple5_3a1b7eb0 { f_0: t_4.f_0, f_1: t_4.f_1, f_2: t_4.f_2, f_3: t_4.f_3, f_4: t_100 };
}
r_102 = r_101;
return r_102;
}

pub fn k_strata_kernel_erasure_holds_d279b662_u(mut a0: Tstrata_types_Value, mut a1: Tstrata_types_PrincipalId) -> u8 {
let mut r_9: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_2: Arc<String>;
v_2 = __f0;
r_9 = __nm_seq(&*{v_2}, &*{a1.f_0});
}
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_5: Arc<Vec<Tstrata_types_Value>>;
let mut t_8: Arc<dyn Fn(Tstrata_types_Value) -> u8>;
v_5 = __f0;
t_8 = { let __c0 = a1; (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_erasure_holds_d279b662_u_l_6(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
r_9 = k_std_array_any_8ead2542_u(t_8, v_5);
}
_ => {
r_9 = 0u8;
}
}
}
return r_9;
}

pub fn k_strata_kernel_erasure_holds_d279b662_u_l_6(mut cp_7: Tstrata_types_PrincipalId, mut a0: Tstrata_types_Value) -> u8 {
return k_strata_kernel_erasure_holds_d279b662_u(a0, cp_7);
}

pub fn k_strata_kernel_erasure_holds_text_e9830d6b(mut a0: Tstrata_types_FieldType) -> u8 {
let mut r_13: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_13 = 1u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
let mut v_2: Tstrata_types_FieldType;
let mut r_9: u8;
v_2 = __f0;
{ let __nm_s = v_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_9 = 1u8;
}
_ => {
r_9 = 0u8;
}
}
}
r_13 = r_9;
}
_ => {
r_13 = 0u8;
}
}
}
return r_13;
}

pub fn k_strata_kernel_erasure_is_subject_of_b461e7b8_u(mut a0: Tstrata_types_FieldDef, mut a1: Tstrata_types_Record, mut a2: Tstrata_types_PrincipalId) -> u8 {
let mut r_6: u8;
{ let __nm_s = a0.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d492c3dc::C0 => {
r_6 = 0u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
let mut v_0: Tstrata_types_PersonalDeclaration;
let mut r_5: u8;
v_0 = __f0;
{ let __nm_s = v_0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DataSubject::C0 => {
let mut r_2: u8;
{ let __nm_s = a1.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_2 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_1: Tstrata_types_PrincipalId;
v_1 = __f0;
r_2 = k_strata_types_PrincipalId_eq_f32e258b_u(v_1, a2);
}
_ => {
__nm_trap();
}
}
}
r_5 = r_2;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
let mut v_3: Tstrata_types_FieldId;
let mut t_4: Tstrata_types_Value;
v_3 = __f0;
t_4 = k_strata_kernel_state_Record_get_4ef205d7_u(a1, v_3);
r_5 = k_strata_kernel_erasure_holds_d279b662_u(t_4, a2);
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

pub fn k_strata_kernel_erasure_owners_0f7681e6_u(mut a0: Tstd_Map_b4c7e4e8, mut a1: Tstrata_types_TenantSchema) -> Tstd_Set_129b97bf {
let mut t_0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_7: Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>;
let mut t_8: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_9: Arc<Vec<Tstrata_types_TeamDef>>;
let mut t_10: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_11: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_13: u64;
let mut t_14: u64;
let mut t_17: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_18: Arc<Vec<Tstrata_types_PrincipalId>>;
t_0 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_7 = { let __c0 = a0.clone(); let __c1 = a1.clone(); (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> u8 { k_strata_kernel_erasure_owners_0f7681e6_u_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>) };
t_8 = k_std_map_keys_3a6562bb(a0);
t_9 = k_strata_kernel_schema_TenantSchema_all_te_331d645c(a1);
t_10 = k_strata_kernel_erasure_owners_0f7681e6_u_k8e39ad26();
t_11 = t_10;
t_13 = 0u64;
t_14 = (t_9.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.erasure.owners");
let mut t_12: Tstrata_types_TeamDef;
let mut t_16: Arc<Vec<Tstrata_types_PrincipalId>>;
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = t_9[__nm_ix(t_13)].clone();
t_16 = k_std_set_elements_46e3272e(t_12.f_2);
t_11 = k_std_array_concat_14a561e9_u(t_11, t_16);
t_13 = (t_13).wrapping_add(1u64);
}
t_17 = k_std_array_concat_14a561e9_u(t_8, t_11);
t_18 = k_std_array_filter_6dbe1226_u(t_7, t_17);
return k_std_set_of_array_c128c3e2_u(t_0, t_18);
}

fn k_strata_kernel_erasure_owners_0f7681e6_u_k8e39ad26__nm_init() -> Arc<Vec<Tstrata_types_PrincipalId>> {
return Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
}

pub fn k_strata_kernel_erasure_owners_0f7681e6_u_k8e39ad26() -> Arc<Vec<Tstrata_types_PrincipalId>> { __nm_konst(15603692518846783844u64, "k_strata_kernel_erasure_owners_0f7681e6_u_k8e39ad26", k_strata_kernel_erasure_owners_0f7681e6_u_k8e39ad26__nm_init) }

pub fn k_strata_kernel_erasure_owners_0f7681e6_u_l_1(mut cp_3: Tstd_Map_b4c7e4e8, mut cp_4: Tstrata_types_TenantSchema, mut a0: Tstrata_types_PrincipalId) -> u8 {
let mut t_2: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_5: Tstd_Set_a4e5261e;
let mut t_6: Tstrata_types_RoleId;
t_2 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_rules_assigned_roles_a8e09eeb_u(cp_3, cp_4, a0);
t_6 = k_strata_kernel_types_owner_role_01c29659(0u8);
return k_std_set_has_4580e789_u(t_2, t_5, t_6);
}

pub fn k_strata_kernel_erasure_refuse_f5ea6442_u(mut a0: Tstrata_types_ErrorKind, mut a1: Arc<String>, mut a2: Arc<String>) -> Tstrata_types_DomainError {
let mut t_0: Arc<Vec<Tstrata_types_Check>>;
let mut t_1: Tstrata_types_Check;
let mut t_2: Arc<Vec<Tstrata_types_Check>>;
let mut t_3: Tstd_Option_d7d56b19;
t_0 = k_strata_kernel_erasure_refuse_f5ea6442_u_kceb64e62();
t_1 = Tstrata_types_Check { f_0: a1, f_1: 0u8, f_2: a2.clone() };
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.erasure.refuse", &mut __t, __v); __t };
t_3 = k_strata_kernel_erasure_refuse_f5ea6442_u_k19d32efd();
return Tstrata_types_DomainError { f_0: a0, f_1: a2, f_2: t_2, f_3: t_3 };
}

fn k_strata_kernel_erasure_refuse_f5ea6442_u_k19d32efd__nm_init() -> Tstd_Option_d7d56b19 {
return Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}

pub fn k_strata_kernel_erasure_refuse_f5ea6442_u_k19d32efd() -> Tstd_Option_d7d56b19 { __nm_konst(11813990342814402273u64, "k_strata_kernel_erasure_refuse_f5ea6442_u_k19d32efd", k_strata_kernel_erasure_refuse_f5ea6442_u_k19d32efd__nm_init) }

fn k_strata_kernel_erasure_refuse_f5ea6442_u_kceb64e62__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_erasure_refuse_f5ea6442_u_kceb64e62() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(9658777802586789636u64, "k_strata_kernel_erasure_refuse_f5ea6442_u_kceb64e62", k_strata_kernel_erasure_refuse_f5ea6442_u_kceb64e62__nm_init) }

pub fn k_strata_kernel_erasure_scan_from_40f6aad5_u(mut a0: Arc<Vec<Tstrata_kernel_erasure_Declared>>, mut a1: Tstd_Option_e247e6e2) -> Tstd_Option_98a2e51a {
let mut t_0: Tstd_Option_98a2e51a;
let mut t_1: Tstd_Option_98a2e51a;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_strata_kernel_erasure_scan_from_40f6aad5_u_k47dd0b4a();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.erasure.scan_from");
let mut t_2: Tstrata_kernel_erasure_Declared;
let mut r_14: Tstd_Option_98a2e51a;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
{ let __nm_s = t_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_98a2e51a::C0 => {
let mut r_10: u8;
let mut t_11: u8;
let mut r_12: Tstd_Option_98a2e51a;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_10 = 1u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
let mut v_6: Tstrata_types_ObjectTypeId;
let mut t_7: Tstrata_types_ObjectTypeId;
let mut t_8: Tstd_Ordering;
let mut r_9: u8;
v_6 = __f0.clone();
t_7 = t_2.f_0.f_0.clone();
t_8 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(t_7, v_6);
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_9 = 0u8;
}
_ => {
r_9 = 1u8;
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
t_11 = ((t_2.f_3.clone()) & (r_10));
if (t_11) != 0 {
r_12 = Tstd_Option_98a2e51a { v: Arc::new(__nm_Tstd_Option_98a2e51a::C1(t_2)) };
} else {
r_12 = k_strata_kernel_erasure_scan_from_40f6aad5_u_k47dd0b4a();
}
r_14 = r_12;
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
r_14 = t_1;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_14;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_kernel_erasure_scan_from_40f6aad5_u_k47dd0b4a__nm_init() -> Tstd_Option_98a2e51a {
return Tstd_Option_98a2e51a { v: Arc::new(__nm_Tstd_Option_98a2e51a::C0) };
}

pub fn k_strata_kernel_erasure_scan_from_40f6aad5_u_k47dd0b4a() -> Tstd_Option_98a2e51a { __nm_konst(10137200896220576971u64, "k_strata_kernel_erasure_scan_from_40f6aad5_u_k47dd0b4a", k_strata_kernel_erasure_scan_from_40f6aad5_u_k47dd0b4a__nm_init) }

pub fn k_strata_kernel_ledger_DAY_MS_ae0986df(mut a0: u8) -> i64 {
return (86400000u64 as i64);
}

pub fn k_strata_kernel_ledger_HOUR_MS_ed349da0(mut a0: u8) -> i64 {
return (3600000u64 as i64);
}

pub fn k_strata_kernel_ledger_PERIODS_00c6ec1a(mut a0: u8) -> Arc<Vec<Tstrata_types_LedgerPeriod>> {
return k_strata_kernel_ledger_PERIODS_00c6ec1a_k0fe4bb50();
}

fn k_strata_kernel_ledger_PERIODS_00c6ec1a_k0fe4bb50__nm_init() -> Arc<Vec<Tstrata_types_LedgerPeriod>> {
let mut t_0: Arc<Vec<Tstrata_types_LedgerPeriod>>;
let mut t_1: Tstrata_types_LedgerPeriod;
let mut t_2: Arc<Vec<Tstrata_types_LedgerPeriod>>;
let mut t_3: Tstrata_types_LedgerPeriod;
let mut t_4: Arc<Vec<Tstrata_types_LedgerPeriod>>;
let mut t_5: Tstrata_types_LedgerPeriod;
let mut t_6: Arc<Vec<Tstrata_types_LedgerPeriod>>;
let mut t_7: Tstrata_types_LedgerPeriod;
t_0 = Arc::new(Vec::<Tstrata_types_LedgerPeriod>::new());
t_1 = Tstrata_types_LedgerPeriod { v: Arc::new(__nm_Tstrata_types_LedgerPeriod::C0) };
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.ledger.PERIODS", &mut __t, __v); __t };
t_3 = Tstrata_types_LedgerPeriod { v: Arc::new(__nm_Tstrata_types_LedgerPeriod::C1) };
t_4 = { let mut __t = t_2; let __v = t_3; __nm_push("strata.kernel.ledger.PERIODS", &mut __t, __v); __t };
t_5 = Tstrata_types_LedgerPeriod { v: Arc::new(__nm_Tstrata_types_LedgerPeriod::C2) };
t_6 = { let mut __t = t_4; let __v = t_5; __nm_push("strata.kernel.ledger.PERIODS", &mut __t, __v); __t };
t_7 = Tstrata_types_LedgerPeriod { v: Arc::new(__nm_Tstrata_types_LedgerPeriod::C3) };
return { let mut __t = t_6; let __v = t_7; __nm_push("strata.kernel.ledger.PERIODS", &mut __t, __v); __t };
}

pub fn k_strata_kernel_ledger_PERIODS_00c6ec1a_k0fe4bb50() -> Arc<Vec<Tstrata_types_LedgerPeriod>> { __nm_konst(8377417345631928086u64, "k_strata_kernel_ledger_PERIODS_00c6ec1a_k0fe4bb50", k_strata_kernel_ledger_PERIODS_00c6ec1a_k0fe4bb50__nm_init) }

pub fn k_strata_kernel_ledger_account_id_baae09fe_u(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_LedgerOwner, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<String>) -> Tstrata_types_LedgerAccountId {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_1: Arc<dyn Fn(Tstrata_types_TenantId) -> Tstrata_types_Json>;
let mut t_2: Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstrata_types_Json>;
let mut t_3: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstrata_types_Json>;
let mut t_4: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_5: Arc<String>;
let mut t_6: Tstd_Tuple5_5f6c2af9;
let mut t_7: Tstrata_types_Json;
let mut x_8: Arc<String>;
let mut t_9: Big;
let mut x_10: Arc<String>;
let mut t_11: Big;
let mut t_12: Big;
let mut x_13: u8;
let mut x_14: Big;
let mut t_15: Big;
let mut t_16: u8;
let mut r_19: Big;
let mut x_20: Big;
let mut t_21: Big;
let mut x_22: Big;
let mut t_23: Big;
let mut t_24: u8;
let mut r_31: Arc<String>;
let mut x_32: Arc<String>;
let mut t_33: Big;
let mut t_34: Big;
let mut t_35: Big;
let mut t_36: u64;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Big;
let mut t_41: Big;
let mut t_42: Big;
let mut t_43: u64;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Big;
let mut t_51: Big;
let mut t_52: Big;
let mut t_53: u64;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Big;
let mut t_60: Big;
let mut t_61: Big;
let mut t_62: u64;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Big;
let mut t_68: Big;
let mut t_69: Big;
let mut t_70: u64;
let mut t_71: Arc<String>;
let mut x_72: Arc<String>;
let mut t_73: Tstrata_types_Uuid;
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_1 = { (Arc::new(move |_a0: Tstrata_types_TenantId| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantId_1c4d85bb(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Tstrata_types_Json>) };
t_2 = { (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Tstrata_types_Json { k_strata_kernel_json_types_LedgerOwner_9fcaea3f(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstrata_types_Json>) };
t_3 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Tstrata_types_Json { k_strata_kernel_json_types_LedgerUnit_249374ef(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstrata_types_Json>) };
t_4 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_5 = k_strata_kernel_ledger_account_id_baae09fe_u_k49ab4104();
t_6 = Tstd_Tuple5_5f6c2af9 { f_0: t_5, f_1: a0, f_2: a1, f_3: a2, f_4: a3 };
t_7 = k_strata_kernel_json_tuple5_781b5de1_u(t_0, t_1, t_2, t_3, t_4, t_6);
x_8 = k_strata_kernel_canon_hash_of_d98d0076(t_7);
t_9 = Big::S(32i64);
x_10 = k_std_str_prefix_chars_8554a0ae_u(x_8, t_9);
t_11 = Big::S(16i64);
t_12 = __nm_bofu(((__nm_sblen(&*{x_10.clone()})) as u128));
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_11.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
x_13 = __nm_sbat(&*{x_10.clone()}, ((__nm_btos(t_11)) as u64));
x_14 = __nm_bofu(((x_13) as u128));
t_15 = Big::S(57i64);
t_16 = __nm_ble(x_14.clone(), t_15);
if (t_16) != 0 {
let mut t_17: Big;
t_17 = Big::S(48i64);
r_19 = __nm_bsub(x_14, t_17);
} else {
let mut t_18: Big;
t_18 = Big::S(87i64);
r_19 = __nm_bsub(x_14, t_18);
}
x_20 = r_19;
t_21 = Big::S(4i64);
x_22 = k_std_int_rem_euclid_cb15806e_u(x_20, t_21);
t_23 = Big::S(0i64);
t_24 = __nm_beq(x_22.clone(), t_23);
if (t_24) != 0 {
r_31 = k_strata_kernel_ledger_account_id_baae09fe_u_k52c3986d();
} else {
let mut t_25: Big;
let mut t_26: u8;
let mut r_30: Arc<String>;
t_25 = Big::S(1i64);
t_26 = __nm_beq(x_22.clone(), t_25);
if (t_26) != 0 {
r_30 = k_strata_kernel_ledger_account_id_baae09fe_u_k4c662018();
} else {
let mut t_27: Big;
let mut t_28: u8;
let mut r_29: Arc<String>;
t_27 = Big::S(2i64);
t_28 = __nm_beq(x_22, t_27);
if (t_28) != 0 {
r_29 = k_strata_kernel_ledger_account_id_baae09fe_u_kafcf0ae9();
} else {
r_29 = k_strata_kernel_ledger_account_id_baae09fe_u_k2ecdb204();
}
r_30 = r_29;
}
r_31 = r_30;
}
x_32 = r_31;
t_33 = Big::S(0i64);
t_34 = Big::S(8i64);
t_35 = __nm_bofu(((__nm_sblen(&*{x_10.clone()})) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (((__nm_blt(t_34.clone(), Big::S(0i64))) | (((__nm_blt(t_35.clone(), t_33.clone())) | (__nm_blt(__nm_bsub(t_35.clone(), t_33.clone()), t_34.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_36 = (((__nm_btos(t_33.clone())) as u64)).wrapping_add(((__nm_btos(t_34.clone())) as u64));
if ((((((__nm_sbound(&*{x_10.clone()}, ((__nm_btos(t_33.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_10.clone()}, t_36)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_37 = __nm_sslice(&*{x_10.clone()}, ((__nm_btos(t_33)) as u64), ((__nm_btos(t_34)) as u64));
t_38 = k_strata_kernel_ledger_account_id_baae09fe_u_k030f0c6a();
t_39 = __nm_cat(t_37, &*{t_38});
t_40 = Big::S(8i64);
t_41 = Big::S(4i64);
t_42 = __nm_bofu(((__nm_sblen(&*{x_10.clone()})) as u128));
if (((__nm_blt(t_40.clone(), Big::S(0i64))) | (((__nm_blt(t_41.clone(), Big::S(0i64))) | (((__nm_blt(t_42.clone(), t_40.clone())) | (__nm_blt(__nm_bsub(t_42.clone(), t_40.clone()), t_41.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_43 = (((__nm_btos(t_40.clone())) as u64)).wrapping_add(((__nm_btos(t_41.clone())) as u64));
if ((((((__nm_sbound(&*{x_10.clone()}, ((__nm_btos(t_40.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_10.clone()}, t_43)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_44 = __nm_sslice(&*{x_10.clone()}, ((__nm_btos(t_40)) as u64), ((__nm_btos(t_41)) as u64));
t_45 = __nm_cat(t_39, &*{t_44});
t_46 = k_strata_kernel_ledger_account_id_baae09fe_u_k030f0c6a();
t_47 = __nm_cat(t_45, &*{t_46});
t_48 = k_strata_kernel_ledger_account_id_baae09fe_u_k52c3986d();
t_49 = __nm_cat(t_47, &*{t_48});
t_50 = Big::S(13i64);
t_51 = Big::S(3i64);
t_52 = __nm_bofu(((__nm_sblen(&*{x_10.clone()})) as u128));
if (((__nm_blt(t_50.clone(), Big::S(0i64))) | (((__nm_blt(t_51.clone(), Big::S(0i64))) | (((__nm_blt(t_52.clone(), t_50.clone())) | (__nm_blt(__nm_bsub(t_52.clone(), t_50.clone()), t_51.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_53 = (((__nm_btos(t_50.clone())) as u64)).wrapping_add(((__nm_btos(t_51.clone())) as u64));
if ((((((__nm_sbound(&*{x_10.clone()}, ((__nm_btos(t_50.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_10.clone()}, t_53)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_54 = __nm_sslice(&*{x_10.clone()}, ((__nm_btos(t_50)) as u64), ((__nm_btos(t_51)) as u64));
t_55 = __nm_cat(t_49, &*{t_54});
t_56 = k_strata_kernel_ledger_account_id_baae09fe_u_k030f0c6a();
t_57 = __nm_cat(t_55, &*{t_56});
t_58 = __nm_cat(t_57, &*{x_32});
t_59 = Big::S(17i64);
t_60 = Big::S(3i64);
t_61 = __nm_bofu(((__nm_sblen(&*{x_10.clone()})) as u128));
if (((__nm_blt(t_59.clone(), Big::S(0i64))) | (((__nm_blt(t_60.clone(), Big::S(0i64))) | (((__nm_blt(t_61.clone(), t_59.clone())) | (__nm_blt(__nm_bsub(t_61.clone(), t_59.clone()), t_60.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_62 = (((__nm_btos(t_59.clone())) as u64)).wrapping_add(((__nm_btos(t_60.clone())) as u64));
if ((((((__nm_sbound(&*{x_10.clone()}, ((__nm_btos(t_59.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_10.clone()}, t_62)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_63 = __nm_sslice(&*{x_10.clone()}, ((__nm_btos(t_59)) as u64), ((__nm_btos(t_60)) as u64));
t_64 = __nm_cat(t_58, &*{t_63});
t_65 = k_strata_kernel_ledger_account_id_baae09fe_u_k030f0c6a();
t_66 = __nm_cat(t_64, &*{t_65});
t_67 = Big::S(20i64);
t_68 = Big::S(12i64);
t_69 = __nm_bofu(((__nm_sblen(&*{x_10.clone()})) as u128));
if (((__nm_blt(t_67.clone(), Big::S(0i64))) | (((__nm_blt(t_68.clone(), Big::S(0i64))) | (((__nm_blt(t_69.clone(), t_67.clone())) | (__nm_blt(__nm_bsub(t_69.clone(), t_67.clone()), t_68.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_70 = (((__nm_btos(t_67.clone())) as u64)).wrapping_add(((__nm_btos(t_68.clone())) as u64));
if ((((((__nm_sbound(&*{x_10.clone()}, ((__nm_btos(t_67.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_10.clone()}, t_70)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_71 = __nm_sslice(&*{x_10}, ((__nm_btos(t_67)) as u64), ((__nm_btos(t_68)) as u64));
x_72 = __nm_cat(t_66, &*{t_71});
t_73 = Tstrata_types_Uuid { f_0: x_72 };
return Tstrata_types_LedgerAccountId { f_0: t_73 };
}

fn k_strata_kernel_ledger_account_id_baae09fe_u_k030f0c6a__nm_init() -> Arc<String> {
return Arc::new(String::from("-"));
}

pub fn k_strata_kernel_ledger_account_id_baae09fe_u_k030f0c6a() -> Arc<String> { __nm_konst(15320625359202745254u64, "k_strata_kernel_ledger_account_id_baae09fe_u_k030f0c6a", k_strata_kernel_ledger_account_id_baae09fe_u_k030f0c6a__nm_init) }

fn k_strata_kernel_ledger_account_id_baae09fe_u_k2ecdb204__nm_init() -> Arc<String> {
return Arc::new(String::from("b"));
}

pub fn k_strata_kernel_ledger_account_id_baae09fe_u_k2ecdb204() -> Arc<String> { __nm_konst(15866882421287162621u64, "k_strata_kernel_ledger_account_id_baae09fe_u_k2ecdb204", k_strata_kernel_ledger_account_id_baae09fe_u_k2ecdb204__nm_init) }

fn k_strata_kernel_ledger_account_id_baae09fe_u_k49ab4104__nm_init() -> Arc<String> {
return Arc::new(String::from("strata-ledger-account"));
}

pub fn k_strata_kernel_ledger_account_id_baae09fe_u_k49ab4104() -> Arc<String> { __nm_konst(17264777580978080707u64, "k_strata_kernel_ledger_account_id_baae09fe_u_k49ab4104", k_strata_kernel_ledger_account_id_baae09fe_u_k49ab4104__nm_init) }

fn k_strata_kernel_ledger_account_id_baae09fe_u_k4c662018__nm_init() -> Arc<String> {
return Arc::new(String::from("9"));
}

pub fn k_strata_kernel_ledger_account_id_baae09fe_u_k4c662018() -> Arc<String> { __nm_konst(10147605756536815511u64, "k_strata_kernel_ledger_account_id_baae09fe_u_k4c662018", k_strata_kernel_ledger_account_id_baae09fe_u_k4c662018__nm_init) }

fn k_strata_kernel_ledger_account_id_baae09fe_u_k52c3986d__nm_init() -> Arc<String> {
return Arc::new(String::from("8"));
}

pub fn k_strata_kernel_ledger_account_id_baae09fe_u_k52c3986d() -> Arc<String> { __nm_konst(16000469063227524713u64, "k_strata_kernel_ledger_account_id_baae09fe_u_k52c3986d", k_strata_kernel_ledger_account_id_baae09fe_u_k52c3986d__nm_init) }

fn k_strata_kernel_ledger_account_id_baae09fe_u_kafcf0ae9__nm_init() -> Arc<String> {
return Arc::new(String::from("a"));
}

pub fn k_strata_kernel_ledger_account_id_baae09fe_u_kafcf0ae9() -> Arc<String> { __nm_konst(18078350702511583213u64, "k_strata_kernel_ledger_account_id_baae09fe_u_kafcf0ae9", k_strata_kernel_ledger_account_id_baae09fe_u_kafcf0ae9__nm_init) }

pub fn k_strata_kernel_ledger_balance_of_39f03729(mut a0: Tstrata_types_LedgerAccount) -> Tstrata_types_LedgerBalance {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: u8;
let mut r_3: Tstd_Option_19a690c6;
t_0 = a0.f_3.f_0.clone();
t_1 = k_strata_kernel_ledger_balance_of_39f03729_k49b50ba0();
t_2 = __nm_seq(&*{t_0}, &*{t_1});
if (t_2) != 0 {
r_3 = k_strata_kernel_ledger_balance_of_39f03729_k25d776f9();
} else {
r_3 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C1(a0.f_3)) };
}
return Tstrata_types_LedgerBalance { f_0: a0.f_0, f_1: a0.f_2, f_2: a0.f_4, f_3: a0.f_5, f_4: r_3 };
}

fn k_strata_kernel_ledger_balance_of_39f03729_k25d776f9__nm_init() -> Tstd_Option_19a690c6 {
return Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) };
}

pub fn k_strata_kernel_ledger_balance_of_39f03729_k25d776f9() -> Tstd_Option_19a690c6 { __nm_konst(15816729045226389489u64, "k_strata_kernel_ledger_balance_of_39f03729_k25d776f9", k_strata_kernel_ledger_balance_of_39f03729_k25d776f9__nm_init) }

fn k_strata_kernel_ledger_balance_of_39f03729_k49b50ba0__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_ledger_balance_of_39f03729_k49b50ba0() -> Arc<String> { __nm_konst(4303427346707599331u64, "k_strata_kernel_ledger_balance_of_39f03729_k49b50ba0", k_strata_kernel_ledger_balance_of_39f03729_k49b50ba0__nm_init) }

pub fn k_strata_kernel_ledger_civil_month_40a95737(mut a0: i64) -> Tstd_Tuple2_ebe226a8 {
let mut x_0: i64;
let mut t_1: Big;
let mut t_2: Big;
let mut t_3: Big;
let mut x_4: i64;
let mut t_5: i64;
let mut x_6: i64;
let mut t_7: i64;
let mut t_8: i64;
let mut t_9: i64;
let mut t_10: i64;
let mut t_11: i64;
let mut t_12: i64;
let mut x_13: i64;
let mut t_14: i64;
let mut t_15: i64;
let mut t_16: i64;
let mut t_17: i64;
let mut t_18: i64;
let mut x_19: i64;
let mut t_20: i64;
let mut t_21: i64;
let mut x_22: i64;
let mut t_23: u8;
let mut r_24: i64;
let mut x_25: i64;
let mut t_26: i64;
let mut t_27: i64;
let mut t_28: u8;
let mut r_29: i64;
let mut x_30: i64;
x_0 = (a0).wrapping_add((719468u64 as i64));
t_1 = __nm_bofs(((x_0) as i128));
t_2 = Big::S(146097i64);
t_3 = k_std_int_div_euclid_e279a2e8_u(t_1, t_2);
if (((__nm_blt(t_3.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_3.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
x_4 = ((__nm_btos(t_3)) as i64);
t_5 = (x_4).wrapping_mul((146097u64 as i64));
x_6 = (x_0).wrapping_sub(t_5);
if (((((1460u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*{Arc::new(String::from("division by zero"))});
} else {
}
if ((((((x_6) == ((9223372036854775808u64 as i64))) as u8)) & (((((1460u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*{Arc::new(String::from("signed division overflow"))});
} else {
}
t_7 = ((x_6) / ((1460u64 as i64)));
t_8 = (x_6).wrapping_sub(t_7);
if (((((36524u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*{Arc::new(String::from("division by zero"))});
} else {
}
if ((((((x_6) == ((9223372036854775808u64 as i64))) as u8)) & (((((36524u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*{Arc::new(String::from("signed division overflow"))});
} else {
}
t_9 = ((x_6) / ((36524u64 as i64)));
t_10 = (t_8).wrapping_add(t_9);
if (((((146096u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*{Arc::new(String::from("division by zero"))});
} else {
}
if ((((((x_6) == ((9223372036854775808u64 as i64))) as u8)) & (((((146096u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*{Arc::new(String::from("signed division overflow"))});
} else {
}
t_11 = ((x_6) / ((146096u64 as i64)));
t_12 = (t_10).wrapping_sub(t_11);
if (((((365u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*{Arc::new(String::from("division by zero"))});
} else {
}
if ((((((t_12) == ((9223372036854775808u64 as i64))) as u8)) & (((((365u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*{Arc::new(String::from("signed division overflow"))});
} else {
}
x_13 = ((t_12) / ((365u64 as i64)));
t_14 = ((365u64 as i64)).wrapping_mul(x_13);
if (((((4u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*{Arc::new(String::from("division by zero"))});
} else {
}
if ((((((x_13) == ((9223372036854775808u64 as i64))) as u8)) & (((((4u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*{Arc::new(String::from("signed division overflow"))});
} else {
}
t_15 = ((x_13) / ((4u64 as i64)));
t_16 = (t_14).wrapping_add(t_15);
if (((((100u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*{Arc::new(String::from("division by zero"))});
} else {
}
if ((((((x_13) == ((9223372036854775808u64 as i64))) as u8)) & (((((100u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*{Arc::new(String::from("signed division overflow"))});
} else {
}
t_17 = ((x_13) / ((100u64 as i64)));
t_18 = (t_16).wrapping_sub(t_17);
x_19 = (x_6).wrapping_sub(t_18);
t_20 = ((5u64 as i64)).wrapping_mul(x_19);
t_21 = (t_20).wrapping_add((2u64 as i64));
if (((((153u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*{Arc::new(String::from("division by zero"))});
} else {
}
if ((((((t_21) == ((9223372036854775808u64 as i64))) as u8)) & (((((153u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*{Arc::new(String::from("signed division overflow"))});
} else {
}
x_22 = ((t_21) / ((153u64 as i64)));
t_23 = (((x_22) < ((10u64 as i64))) as u8);
if (t_23) != 0 {
r_24 = (x_22).wrapping_add((3u64 as i64));
} else {
r_24 = (x_22).wrapping_sub((9u64 as i64));
}
x_25 = r_24;
t_26 = (x_4).wrapping_mul((400u64 as i64));
t_27 = (x_13).wrapping_add(t_26);
t_28 = (((x_25) <= ((2u64 as i64))) as u8);
if (t_28) != 0 {
r_29 = (1u64 as i64);
} else {
r_29 = (0u64 as i64);
}
x_30 = (t_27).wrapping_add(r_29);
return Tstd_Tuple2_ebe226a8 { f_0: x_30, f_1: x_25 };
}

pub fn k_strata_kernel_ledger_credits_in_7f81ee2b_u(mut a0: Tstrata_types_LedgerAccount, mut a1: Tstrata_types_LedgerPeriod, mut a2: Tstrata_types_Timestamp) -> u64 {
let mut x_0: Tstrata_types_Timestamp;
let mut t_1: Tstd_Option_3589c90e;
let mut t_2: Tstd_Option_3589c90e;
let mut t_4: u64;
let mut t_5: u64;
let mut x_13: Tstd_Option_3589c90e;
let mut r_15: u64;
x_0 = k_strata_kernel_ledger_period_start_7e1c52fb_u(a1.clone(), a2);
t_1 = k_strata_kernel_ledger_credits_in_7f81ee2b_u_k38af12d3();
t_2 = t_1;
t_4 = 0u64;
t_5 = (a0.f_7.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.ledger.credits_in");
let mut t_3: Tstrata_types_LedgerPeriodTotal;
let mut r_12: Tstd_Option_3589c90e;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a0.f_7[__nm_ix(t_4)].clone();
{ let __nm_s = t_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3589c90e::C0 => {
let mut t_7: u8;
let mut t_8: u8;
let mut t_9: u8;
let mut r_10: Tstd_Option_3589c90e;
t_7 = k_strata_types_LedgerPeriod_eq_0b0b606c_u(t_3.f_0.clone(), a1.clone());
t_8 = k_strata_types_Timestamp_eq_9e38908b_u(t_3.f_1.clone(), x_0.clone());
t_9 = ((t_7) & (t_8));
if (t_9) != 0 {
r_10 = Tstd_Option_3589c90e { v: Arc::new(__nm_Tstd_Option_3589c90e::C1(t_3)) };
} else {
r_10 = k_strata_kernel_ledger_credits_in_7f81ee2b_u_k38af12d3();
}
r_12 = r_10;
}
__nm_Tstd_Option_3589c90e::C1(__f0) => {
r_12 = t_2;
}
_ => {
__nm_trap();
}
}
}
t_2 = r_12;
t_4 = (t_4).wrapping_add(1u64);
}
x_13 = t_2;
{ let __nm_s = x_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3589c90e::C0 => {
r_15 = 0u64;
}
__nm_Tstd_Option_3589c90e::C1(__f0) => {
let mut v_14: Tstrata_types_LedgerPeriodTotal;
v_14 = __f0;
r_15 = v_14.f_2;
}
_ => {
__nm_trap();
}
}
}
return r_15;
}

fn k_strata_kernel_ledger_credits_in_7f81ee2b_u_k38af12d3__nm_init() -> Tstd_Option_3589c90e {
return Tstd_Option_3589c90e { v: Arc::new(__nm_Tstd_Option_3589c90e::C0) };
}

pub fn k_strata_kernel_ledger_credits_in_7f81ee2b_u_k38af12d3() -> Tstd_Option_3589c90e { __nm_konst(3398107581065574235u64, "k_strata_kernel_ledger_credits_in_7f81ee2b_u_k38af12d3", k_strata_kernel_ledger_credits_in_7f81ee2b_u_k38af12d3__nm_init) }

pub fn k_strata_kernel_ledger_days_from_civil_6236a38d_u(mut a0: i64, mut a1: i64, mut a2: i64) -> i64 {
let mut t_0: u8;
let mut r_1: i64;
let mut x_2: i64;
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: Big;
let mut x_6: i64;
let mut t_7: i64;
let mut x_8: i64;
let mut t_9: i64;
let mut x_10: i64;
let mut t_11: i64;
let mut t_12: i64;
let mut t_13: i64;
let mut t_14: i64;
let mut x_15: i64;
let mut t_16: i64;
let mut t_17: i64;
let mut t_18: i64;
let mut t_19: i64;
let mut t_20: i64;
let mut x_21: i64;
let mut t_22: i64;
let mut t_23: i64;
t_0 = (((a1) <= ((2u64 as i64))) as u8);
if (t_0) != 0 {
r_1 = (a0).wrapping_sub((1u64 as i64));
} else {
r_1 = a0;
}
x_2 = r_1;
t_3 = __nm_bofs(((x_2) as i128));
t_4 = Big::S(400i64);
t_5 = k_std_int_div_euclid_e279a2e8_u(t_3, t_4);
if (((__nm_blt(t_5.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_5.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.days_from_civil", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
x_6 = ((__nm_btos(t_5)) as i64);
t_7 = (x_6).wrapping_mul((400u64 as i64));
x_8 = (x_2).wrapping_sub(t_7);
t_9 = (a1).wrapping_add((9u64 as i64));
if (((((12u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.ledger.days_from_civil", &*{Arc::new(String::from("division by zero"))});
} else {
}
if ((((((t_9) == ((9223372036854775808u64 as i64))) as u8)) & (((((12u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.days_from_civil", &*{Arc::new(String::from("signed division overflow"))});
} else {
}
x_10 = ((t_9) % ((12u64 as i64)));
t_11 = ((153u64 as i64)).wrapping_mul(x_10);
t_12 = (t_11).wrapping_add((2u64 as i64));
if (((((5u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.ledger.days_from_civil", &*{Arc::new(String::from("division by zero"))});
} else {
}
if ((((((t_12) == ((9223372036854775808u64 as i64))) as u8)) & (((((5u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.days_from_civil", &*{Arc::new(String::from("signed division overflow"))});
} else {
}
t_13 = ((t_12) / ((5u64 as i64)));
t_14 = (t_13).wrapping_add(a2);
x_15 = (t_14).wrapping_sub((1u64 as i64));
t_16 = (x_8).wrapping_mul((365u64 as i64));
if (((((4u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.ledger.days_from_civil", &*{Arc::new(String::from("division by zero"))});
} else {
}
if ((((((x_8) == ((9223372036854775808u64 as i64))) as u8)) & (((((4u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.days_from_civil", &*{Arc::new(String::from("signed division overflow"))});
} else {
}
t_17 = ((x_8) / ((4u64 as i64)));
t_18 = (t_16).wrapping_add(t_17);
if (((((100u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.ledger.days_from_civil", &*{Arc::new(String::from("division by zero"))});
} else {
}
if ((((((x_8) == ((9223372036854775808u64 as i64))) as u8)) & (((((100u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.days_from_civil", &*{Arc::new(String::from("signed division overflow"))});
} else {
}
t_19 = ((x_8) / ((100u64 as i64)));
t_20 = (t_18).wrapping_sub(t_19);
x_21 = (t_20).wrapping_add(x_15);
t_22 = (x_6).wrapping_mul((146097u64 as i64));
t_23 = (t_22).wrapping_add(x_21);
return (t_23).wrapping_sub((719468u64 as i64));
}

fn k_strata_kernel_ledger_decide_intent_5ed19a96_u_k0516d074__nm_init() -> Arc<String> {
return Arc::new(String::from("holds "));
}

pub fn k_strata_kernel_ledger_decide_intent_5ed19a96_u_k0516d074() -> Arc<String> { __nm_konst(7246759682202486676u64, "k_strata_kernel_ledger_decide_intent_5ed19a96_u_k0516d074", k_strata_kernel_ledger_decide_intent_5ed19a96_u_k0516d074__nm_init) }

fn k_strata_kernel_ledger_decide_intent_5ed19a96_u_k22a6500f__nm_init() -> Arc<String> {
return Arc::new(String::from("does not hold "));
}

pub fn k_strata_kernel_ledger_decide_intent_5ed19a96_u_k22a6500f() -> Arc<String> { __nm_konst(14565529779216859304u64, "k_strata_kernel_ledger_decide_intent_5ed19a96_u_k22a6500f", k_strata_kernel_ledger_decide_intent_5ed19a96_u_k22a6500f__nm_init) }

fn k_strata_kernel_ledger_decide_intent_5ed19a96_u_k3fdccc02__nm_init() -> Tstd_Option_d7d56b19 {
return Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}

pub fn k_strata_kernel_ledger_decide_intent_5ed19a96_u_k3fdccc02() -> Tstd_Option_d7d56b19 { __nm_konst(17636536901830758598u64, "k_strata_kernel_ledger_decide_intent_5ed19a96_u_k3fdccc02", k_strata_kernel_ledger_decide_intent_5ed19a96_u_k3fdccc02__nm_init) }

fn k_strata_kernel_ledger_decide_intent_5ed19a96_u_k4eb29876__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
}

pub fn k_strata_kernel_ledger_decide_intent_5ed19a96_u_k4eb29876() -> Tstrata_types_ErrorKind { __nm_konst(12329738535565240283u64, "k_strata_kernel_ledger_decide_intent_5ed19a96_u_k4eb29876", k_strata_kernel_ledger_decide_intent_5ed19a96_u_k4eb29876__nm_init) }

fn k_strata_kernel_ledger_decide_intent_5ed19a96_u_k68110684__nm_init() -> Arc<String> {
return Arc::new(String::from("no such tenant"));
}

pub fn k_strata_kernel_ledger_decide_intent_5ed19a96_u_k68110684() -> Arc<String> { __nm_konst(274394157779439121u64, "k_strata_kernel_ledger_decide_intent_5ed19a96_u_k68110684", k_strata_kernel_ledger_decide_intent_5ed19a96_u_k68110684__nm_init) }

fn k_strata_kernel_ledger_decide_intent_5ed19a96_u_k70ab55cc__nm_init() -> Arc<Vec<Tstrata_types_EventBody>> {
return Arc::new(Vec::<Tstrata_types_EventBody>::new());
}

pub fn k_strata_kernel_ledger_decide_intent_5ed19a96_u_k70ab55cc() -> Arc<Vec<Tstrata_types_EventBody>> { __nm_konst(6909157788308212183u64, "k_strata_kernel_ledger_decide_intent_5ed19a96_u_k70ab55cc", k_strata_kernel_ledger_decide_intent_5ed19a96_u_k70ab55cc__nm_init) }

fn k_strata_kernel_ledger_decide_intent_5ed19a96_u_k76066acb__nm_init() -> Arc<Vec<Tstrata_types_LedgerPostingResult>> {
return Arc::new(Vec::<Tstrata_types_LedgerPostingResult>::new());
}

pub fn k_strata_kernel_ledger_decide_intent_5ed19a96_u_k76066acb() -> Arc<Vec<Tstrata_types_LedgerPostingResult>> { __nm_konst(18008306502181994203u64, "k_strata_kernel_ledger_decide_intent_5ed19a96_u_k76066acb", k_strata_kernel_ledger_decide_intent_5ed19a96_u_k76066acb__nm_init) }

fn k_strata_kernel_ledger_decide_intent_5ed19a96_u_k8637861a__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_ledger_decide_intent_5ed19a96_u_k8637861a() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(15463895904799836864u64, "k_strata_kernel_ledger_decide_intent_5ed19a96_u_k8637861a", k_strata_kernel_ledger_decide_intent_5ed19a96_u_k8637861a__nm_init) }

fn k_strata_kernel_ledger_decide_intent_5ed19a96_u_k88ea59b1__nm_init() -> Arc<Vec<Tstrata_types_DeltaOp>> {
return Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
}

pub fn k_strata_kernel_ledger_decide_intent_5ed19a96_u_k88ea59b1() -> Arc<Vec<Tstrata_types_DeltaOp>> { __nm_konst(13954203945107794921u64, "k_strata_kernel_ledger_decide_intent_5ed19a96_u_k88ea59b1", k_strata_kernel_ledger_decide_intent_5ed19a96_u_k88ea59b1__nm_init) }

fn k_strata_kernel_ledger_decide_intent_5ed19a96_u_k8a01d472__nm_init() -> Arc<String> {
return Arc::new(String::from("a posting change names 1 to "));
}

pub fn k_strata_kernel_ledger_decide_intent_5ed19a96_u_k8a01d472() -> Arc<String> { __nm_konst(9708409368997715090u64, "k_strata_kernel_ledger_decide_intent_5ed19a96_u_k8a01d472", k_strata_kernel_ledger_decide_intent_5ed19a96_u_k8a01d472__nm_init) }

fn k_strata_kernel_ledger_decide_intent_5ed19a96_u_kaa2a25aa__nm_init() -> Arc<String> {
return Arc::new(String::from("permission:capability:"));
}

pub fn k_strata_kernel_ledger_decide_intent_5ed19a96_u_kaa2a25aa() -> Arc<String> { __nm_konst(13983202115917095342u64, "k_strata_kernel_ledger_decide_intent_5ed19a96_u_kaa2a25aa", k_strata_kernel_ledger_decide_intent_5ed19a96_u_kaa2a25aa__nm_init) }

fn k_strata_kernel_ledger_decide_intent_5ed19a96_u_kb58e374d__nm_init() -> Arc<String> {
return Arc::new(String::from(" postings, not "));
}

pub fn k_strata_kernel_ledger_decide_intent_5ed19a96_u_kb58e374d() -> Arc<String> { __nm_konst(2354085612964451108u64, "k_strata_kernel_ledger_decide_intent_5ed19a96_u_kb58e374d", k_strata_kernel_ledger_decide_intent_5ed19a96_u_kb58e374d__nm_init) }

fn k_strata_kernel_ledger_decide_intent_5ed19a96_u_kbd4573c2__nm_init() -> Arc<String> {
return Arc::new(String::from("a posting needs the capability "));
}

pub fn k_strata_kernel_ledger_decide_intent_5ed19a96_u_kbd4573c2() -> Arc<String> { __nm_konst(8787179653345401552u64, "k_strata_kernel_ledger_decide_intent_5ed19a96_u_kbd4573c2", k_strata_kernel_ledger_decide_intent_5ed19a96_u_kbd4573c2__nm_init) }

fn k_strata_kernel_ledger_decide_intent_5ed19a96_u_kc6aed452__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_ledger_decide_intent_5ed19a96_u_kc6aed452() -> Tstrata_types_ErrorKind { __nm_konst(15894643787886976859u64, "k_strata_kernel_ledger_decide_intent_5ed19a96_u_kc6aed452", k_strata_kernel_ledger_decide_intent_5ed19a96_u_kc6aed452__nm_init) }

fn k_strata_kernel_ledger_decide_intent_5ed19a96_u_kdbf2fcc0__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
}

pub fn k_strata_kernel_ledger_decide_intent_5ed19a96_u_kdbf2fcc0() -> Tstrata_types_ErrorKind { __nm_konst(12356577874000584976u64, "k_strata_kernel_ledger_decide_intent_5ed19a96_u_kdbf2fcc0", k_strata_kernel_ledger_decide_intent_5ed19a96_u_kdbf2fcc0__nm_init) }

fn k_strata_kernel_ledger_decide_intent_5ed19a96_u_ke5fcc0de__nm_init() -> Arc<String> {
return Arc::new(String::from("tenant:exists"));
}

pub fn k_strata_kernel_ledger_decide_intent_5ed19a96_u_ke5fcc0de() -> Arc<String> { __nm_konst(7005236480967710534u64, "k_strata_kernel_ledger_decide_intent_5ed19a96_u_ke5fcc0de", k_strata_kernel_ledger_decide_intent_5ed19a96_u_ke5fcc0de__nm_init) }

fn k_strata_kernel_ledger_decide_intent_5ed19a96_u_kedcee692__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:postings"));
}

pub fn k_strata_kernel_ledger_decide_intent_5ed19a96_u_kedcee692() -> Arc<String> { __nm_konst(16529879235968390278u64, "k_strata_kernel_ledger_decide_intent_5ed19a96_u_kedcee692", k_strata_kernel_ledger_decide_intent_5ed19a96_u_kedcee692__nm_init) }

pub fn k_strata_kernel_ledger_expiry_EXPIRY_KEY_P_1dec9a23(mut a0: u8) -> Arc<String> {
return k_strata_kernel_ledger_expiry_EXPIRY_KEY_P_1dec9a23_kb58229a5();
}

fn k_strata_kernel_ledger_expiry_EXPIRY_KEY_P_1dec9a23_kb58229a5__nm_init() -> Arc<String> {
return Arc::new(String::from("expiry:"));
}

pub fn k_strata_kernel_ledger_expiry_EXPIRY_KEY_P_1dec9a23_kb58229a5() -> Arc<String> { __nm_konst(18123326773856063182u64, "k_strata_kernel_ledger_expiry_EXPIRY_KEY_P_1dec9a23_kb58229a5", k_strata_kernel_ledger_expiry_EXPIRY_KEY_P_1dec9a23_kb58229a5__nm_init) }

pub fn k_strata_kernel_ledger_expiry_apply_entry_6c429075_u(mut a0: Arc<Vec<Tstrata_types_LedgerBucket>>, mut a1: i64, mut a2: i64, mut a3: Tstrata_types_Timestamp, mut a4: Tstrata_types_LedgerExpiry) -> Arc<Vec<Tstrata_types_LedgerBucket>> {
let mut t_0: u8;
let mut r_96: Arc<Vec<Tstrata_types_LedgerBucket>>;
t_0 = ((((0u64 as i64)) < (a2)) as u8);
if (t_0) != 0 {
r_96 = k_strata_kernel_ledger_expiry_apply_entry_6c429075_u_o0(a1, a2, a4, a3, a0);
} else {
r_96 = k_strata_kernel_ledger_expiry_apply_entry_6c429075_u_o1(a2, a0);
}
return r_96;
}

fn k_strata_kernel_ledger_expiry_apply_entry_6c429075_u_k4d37bbc3__nm_init() -> Arc<Vec<Tstrata_types_LedgerBucket>> {
return Arc::new(Vec::<Tstrata_types_LedgerBucket>::new());
}

pub fn k_strata_kernel_ledger_expiry_apply_entry_6c429075_u_k4d37bbc3() -> Arc<Vec<Tstrata_types_LedgerBucket>> { __nm_konst(10541636392021319535u64, "k_strata_kernel_ledger_expiry_apply_entry_6c429075_u_k4d37bbc3", k_strata_kernel_ledger_expiry_apply_entry_6c429075_u_k4d37bbc3__nm_init) }

fn k_strata_kernel_ledger_expiry_apply_entry_6c429075_u_kdde8d357__nm_init() -> Tstd_Tuple2_f7675355 {
let mut t_0: Arc<Vec<Tstrata_types_LedgerBucket>>;
t_0 = Arc::new(Vec::<Tstrata_types_LedgerBucket>::new());
return Tstd_Tuple2_f7675355 { f_0: 0u8, f_1: t_0 };
}

pub fn k_strata_kernel_ledger_expiry_apply_entry_6c429075_u_kdde8d357() -> Tstd_Tuple2_f7675355 { __nm_konst(12805699618904207971u64, "k_strata_kernel_ledger_expiry_apply_entry_6c429075_u_kdde8d357", k_strata_kernel_ledger_expiry_apply_entry_6c429075_u_kdde8d357__nm_init) }

pub fn k_strata_kernel_ledger_expiry_apply_entry_6c429075_u_o0(mut a1: i64, mut a2: i64, mut a4: Tstrata_types_LedgerExpiry, mut a3: Tstrata_types_Timestamp, mut a0: Arc<Vec<Tstrata_types_LedgerBucket>>) -> Arc<Vec<Tstrata_types_LedgerBucket>> {
let mut t_1: u8;
let mut r_3: u64;
let mut x_4: u64;
let mut x_5: u64;
let mut t_6: u8;
let mut r_7: u64;
let mut x_8: u64;
let mut x_9: Tstrata_types_LedgerPeriod;
let mut x_10: Tstrata_types_Timestamp;
let mut t_11: Tstd_Tuple2_f7675355;
let mut t_12: Tstd_Tuple2_f7675355;
let mut t_14: u64;
let mut t_15: u64;
let mut x_27: Tstd_Tuple2_f7675355;
let mut x_28: u8;
let mut x_29: Arc<Vec<Tstrata_types_LedgerBucket>>;
let mut t_30: Tstrata_types_LedgerBucket;
let mut x_31: Arc<Vec<Tstrata_types_LedgerBucket>>;
let mut t_32: Arc<Vec<Tstrata_types_LedgerBucket>>;
let mut t_33: Arc<Vec<Tstrata_types_LedgerBucket>>;
let mut t_35: u64;
let mut t_36: u64;
let mut x_50: Arc<Vec<Tstrata_types_LedgerBucket>>;
let mut r_51: Arc<Vec<Tstrata_types_LedgerBucket>>;
let mut x_52: Arc<Vec<Tstrata_types_LedgerBucket>>;
let mut t_53: u8;
let mut r_76: Arc<Vec<Tstrata_types_LedgerBucket>>;
let mut x_77: Arc<Vec<Tstrata_types_LedgerBucket>>;
let mut r_96: Arc<Vec<Tstrata_types_LedgerBucket>>;
t_1 = (((a1) < ((0u64 as i64))) as u8);
if (t_1) != 0 {
let mut t_2: u64;
t_2 = ((a1) as u64);
r_3 = (0u64).wrapping_sub(t_2);
} else {
r_3 = 0u64;
}
x_4 = r_3;
x_5 = ((a2) as u64);
t_6 = (((x_5) < (x_4)) as u8);
if (t_6) != 0 {
r_7 = 0u64;
} else {
r_7 = (x_5).wrapping_sub(x_4);
}
x_8 = r_7;
x_9 = a4.f_0;
x_10 = k_strata_kernel_ledger_period_start_7e1c52fb_u(x_9, a3);
t_11 = k_strata_kernel_ledger_expiry_apply_entry_6c429075_u_kdde8d357();
t_12 = t_11;
t_14 = 0u64;
t_15 = (a0.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.ledger_expiry.apply_entry");
let mut t_13: Tstrata_types_LedgerBucket;
let mut t_17: u8;
let mut t_18: u8;
let mut t_19: u8;
let mut r_26: Tstd_Tuple2_f7675355;
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = a0[__nm_ix(t_14)].clone();
t_17 = ((t_12.f_0.clone()) ^ (1u8));
t_18 = k_strata_types_Timestamp_eq_9e38908b_u(t_13.f_0.clone(), x_10.clone());
t_19 = ((t_17) & (t_18));
if (t_19) != 0 {
let mut x_20: u64;
let mut t_21: u8;
let mut r_22: u64;
let mut t_23: Tstrata_types_LedgerBucket;
let mut t_24: Arc<Vec<Tstrata_types_LedgerBucket>>;
x_20 = (t_13.f_1.clone()).wrapping_add(x_8);
t_21 = (((x_20) < (t_13.f_1)) as u8);
if (t_21) != 0 {
r_22 = 18446744073709551615u64;
} else {
r_22 = x_20;
}
t_23 = Tstrata_types_LedgerBucket { f_0: t_13.f_0, f_1: r_22 };
t_24 = { let mut __t = t_12.f_1; let __v = t_23; __nm_push("strata.kernel.ledger_expiry.apply_entry", &mut __t, __v); __t };
r_26 = Tstd_Tuple2_f7675355 { f_0: 1u8, f_1: t_24 };
} else {
let mut t_25: Arc<Vec<Tstrata_types_LedgerBucket>>;
t_25 = { let mut __t = t_12.f_1; let __v = t_13; __nm_push("strata.kernel.ledger_expiry.apply_entry", &mut __t, __v); __t };
r_26 = Tstd_Tuple2_f7675355 { f_0: t_12.f_0, f_1: t_25 };
}
t_12 = r_26;
t_14 = (t_14).wrapping_add(1u64);
}
x_27 = t_12;
x_28 = x_27.f_0;
x_29 = x_27.f_1;
t_30 = Tstrata_types_LedgerBucket { f_0: x_10, f_1: x_8 };
x_31 = { let mut __t = a0.clone(); let __v = t_30; __nm_push("strata.kernel.ledger_expiry.apply_entry", &mut __t, __v); __t };
t_32 = k_strata_kernel_ledger_expiry_apply_entry_6c429075_u_k4d37bbc3();
t_33 = t_32;
t_35 = 0u64;
t_36 = (x_31.len() as u64);
'l_L_37: loop {
__nm_tick("strata.kernel.ledger_expiry.apply_entry");
let mut t_34: Tstrata_types_LedgerBucket;
let mut t_38: Big;
let mut t_39: Big;
let mut t_41: u64;
let mut t_42: u64;
let mut x_49: Big;
if ((((t_35) >= (t_36)) as u8)) != 0 {
break 'l_L_37;
} else {
}
t_34 = x_31[__nm_ix(t_35)].clone();
t_38 = Big::S(0i64);
t_39 = t_38;
t_41 = 0u64;
t_42 = (t_33.len() as u64);
'l_L_43: loop {
__nm_tick("strata.kernel.ledger_expiry.apply_entry");
let mut t_40: Tstrata_types_LedgerBucket;
let mut t_44: i64;
let mut t_45: i64;
let mut t_46: u8;
let mut r_48: Big;
if ((((t_41) >= (t_42)) as u8)) != 0 {
break 'l_L_43;
} else {
}
t_40 = t_33[__nm_ix(t_41)].clone();
t_44 = t_40.f_0.f_0;
t_45 = t_34.f_0.f_0.clone();
t_46 = (((t_44) <= (t_45)) as u8);
if (t_46) != 0 {
let mut t_47: Big;
t_47 = Big::S(1i64);
r_48 = __nm_badd(t_39, t_47);
} else {
r_48 = t_39;
}
t_39 = r_48;
t_41 = (t_41).wrapping_add(1u64);
}
x_49 = t_39;
t_33 = k_std_array_insert_at_5de97f91_u(t_33, x_49, t_34);
t_35 = (t_35).wrapping_add(1u64);
}
x_50 = t_33;
if (x_28) != 0 {
r_51 = x_29;
} else {
r_51 = x_50;
}
x_52 = r_51;
t_53 = (((0u64) < (x_8)) as u8);
if (t_53) != 0 {
let mut t_54: Big;
let mut t_55: Big;
let mut t_56: u8;
let mut r_75: Arc<Vec<Tstrata_types_LedgerBucket>>;
t_54 = k_strata_kernel_ledger_expiry_MAX_BUCKETS_5c62d3f0(0u8);
t_55 = __nm_bofu((((x_52.len() as u64)) as u128));
t_56 = __nm_blt(t_54, t_55);
if (t_56) != 0 {
let mut t_57: Big;
let mut t_58: Big;
let mut x_59: Tstrata_types_LedgerBucket;
let mut t_60: Big;
let mut t_61: Big;
let mut t_62: Big;
let mut t_63: Big;
let mut t_64: Big;
let mut x_65: Arc<Vec<Tstrata_types_LedgerBucket>>;
let mut t_66: Big;
let mut t_67: Big;
let mut x_68: Tstrata_types_LedgerBucket;
let mut x_69: u64;
let mut t_70: u8;
let mut r_71: u64;
let mut x_72: Tstrata_types_LedgerBucket;
let mut t_73: Big;
let mut t_74: Big;
t_57 = Big::S(0i64);
t_58 = __nm_bofu((((x_52.len() as u64)) as u128));
if (((__nm_blt(t_57.clone(), Big::S(0i64))) | (__nm_ble(t_58, t_57.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_expiry.apply_entry", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_59 = x_52[__nm_ix(((__nm_btos(t_57)) as u64))].clone();
t_60 = Big::S(1i64);
t_61 = __nm_bofu((((x_52.len() as u64)) as u128));
t_62 = Big::S(1i64);
t_63 = __nm_bsub(t_61, t_62);
t_64 = __nm_bofu((((x_52.len() as u64)) as u128));
if (((__nm_blt(t_60.clone(), Big::S(0i64))) | (((__nm_blt(t_63.clone(), Big::S(0i64))) | (((__nm_blt(t_64.clone(), t_60.clone())) | (__nm_blt(__nm_bsub(t_64.clone(), t_60.clone()), t_63.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger_expiry.apply_entry", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_65 = __nm_arr_slice("strata.kernel.ledger_expiry.apply_entry", x_52, ((__nm_btos(t_60)) as u64), ((__nm_btos(t_63)) as u64));
t_66 = Big::S(0i64);
t_67 = __nm_bofu((((x_65.len() as u64)) as u128));
if (((__nm_blt(t_66.clone(), Big::S(0i64))) | (__nm_ble(t_67, t_66.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_expiry.apply_entry", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_68 = x_65[__nm_ix(((__nm_btos(t_66)) as u64))].clone();
x_69 = (x_68.f_1.clone()).wrapping_add(x_59.f_1);
t_70 = (((x_69) < (x_68.f_1)) as u8);
if (t_70) != 0 {
r_71 = 18446744073709551615u64;
} else {
r_71 = x_69;
}
x_72 = Tstrata_types_LedgerBucket { f_0: x_68.f_0, f_1: r_71 };
t_73 = Big::S(0i64);
t_74 = __nm_bofu((((x_65.len() as u64)) as u128));
if (((__nm_blt(t_73.clone(), Big::S(0i64))) | (__nm_ble(t_74, t_73.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_expiry.apply_entry", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_75 = { let mut __t = x_65; let __i = __nm_ix(((__nm_btos(t_73)) as u64)); let __v = x_72; __nm_set("strata.kernel.ledger_expiry.apply_entry", &mut __t, __i, __v); __t };
} else {
r_75 = x_52;
}
r_76 = r_75;
} else {
r_76 = a0;
}
x_77 = r_76;
r_96 = x_77;
return r_96;
}

pub fn k_strata_kernel_ledger_expiry_apply_entry_6c429075_u_o1(mut a2: i64, mut a0: Arc<Vec<Tstrata_types_LedgerBucket>>) -> Arc<Vec<Tstrata_types_LedgerBucket>> {
let mut t_78: u64;
let mut x_79: u64;
let mut t_80: Arc<Vec<Tstrata_types_LedgerBucket>>;
let mut t_81: Tstd_Tuple2_216024bc;
let mut t_82: Tstd_Tuple2_216024bc;
let mut t_84: u64;
let mut t_85: u64;
let mut x_95: Tstd_Tuple2_216024bc;
let mut r_96: Arc<Vec<Tstrata_types_LedgerBucket>>;
t_78 = ((a2) as u64);
x_79 = (0u64).wrapping_sub(t_78);
t_80 = k_strata_kernel_ledger_expiry_apply_entry_6c429075_u_k4d37bbc3();
t_81 = Tstd_Tuple2_216024bc { f_0: x_79, f_1: t_80 };
t_82 = t_81;
t_84 = 0u64;
t_85 = (a0.len() as u64);
'l_L_86: loop {
__nm_tick("strata.kernel.ledger_expiry.apply_entry");
let mut t_83: Tstrata_types_LedgerBucket;
let mut t_87: u8;
let mut r_88: u64;
let mut x_89: u64;
let mut x_90: u64;
let mut x_91: u64;
let mut t_92: u8;
let mut r_94: Arc<Vec<Tstrata_types_LedgerBucket>>;
if ((((t_84) >= (t_85)) as u8)) != 0 {
break 'l_L_86;
} else {
}
t_83 = a0[__nm_ix(t_84)].clone();
t_87 = (((t_82.f_0.clone()) < (t_83.f_1.clone())) as u8);
if (t_87) != 0 {
r_88 = t_82.f_0.clone();
} else {
r_88 = t_83.f_1.clone();
}
x_89 = r_88;
x_90 = (t_83.f_1).wrapping_sub(x_89);
x_91 = (t_82.f_0).wrapping_sub(x_89);
t_92 = (((0u64) < (x_90)) as u8);
if (t_92) != 0 {
let mut t_93: Tstrata_types_LedgerBucket;
t_93 = Tstrata_types_LedgerBucket { f_0: t_83.f_0, f_1: x_90 };
r_94 = { let mut __t = t_82.f_1; let __v = t_93; __nm_push("strata.kernel.ledger_expiry.apply_entry", &mut __t, __v); __t };
} else {
r_94 = t_82.f_1;
}
t_82 = Tstd_Tuple2_216024bc { f_0: x_91, f_1: r_94 };
t_84 = (t_84).wrapping_add(1u64);
}
x_95 = t_82;
r_96 = x_95.f_1;
return r_96;
}

pub fn k_strata_kernel_ledger_expiry_expiry_of_37085838_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_LedgerUnit) -> Tstd_Option_28ed1865 {
let mut r_5: Tstd_Option_28ed1865;
{ let __nm_s = a0.f_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_5 = k_strata_kernel_ledger_expiry_expiry_of_37085838_u_kc49d56ae();
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
let mut v_0: Tstrata_types_LedgerDeclarations;
let mut t_1: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>;
let mut t_2: Tstd_Option_b2aeaf5b;
let mut r_4: Tstd_Option_28ed1865;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_2 = k_std_map_get_45faa19e_u(t_1, v_0.f_0, a1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b2aeaf5b::C0 => {
r_4 = k_strata_kernel_ledger_expiry_expiry_of_37085838_u_kc49d56ae();
}
__nm_Tstd_Option_b2aeaf5b::C1(__f0) => {
let mut v_3: Tstrata_types_LedgerUnitDecl;
v_3 = __f0;
r_4 = v_3.f_2;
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

fn k_strata_kernel_ledger_expiry_expiry_of_37085838_u_kc49d56ae__nm_init() -> Tstd_Option_28ed1865 {
return Tstd_Option_28ed1865 { v: Arc::new(__nm_Tstd_Option_28ed1865::C0) };
}

pub fn k_strata_kernel_ledger_expiry_expiry_of_37085838_u_kc49d56ae() -> Tstd_Option_28ed1865 { __nm_konst(11754048797267499227u64, "k_strata_kernel_ledger_expiry_expiry_of_37085838_u_kc49d56ae", k_strata_kernel_ledger_expiry_expiry_of_37085838_u_kc49d56ae__nm_init) }

pub fn k_strata_kernel_ledger_expiry_header_bucke_48b95898(mut a0: Arc<Vec<Tstrata_types_LedgerBucket>>) -> Tstd_Option_3b775134 {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_3: Tstd_Option_3b775134;
t_0 = __nm_bofu((((a0.len() as u64)) as u128));
t_1 = Big::S(0i64);
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
r_3 = k_strata_kernel_ledger_expiry_header_bucke_48b95898_ka6359abe();
} else {
r_3 = Tstd_Option_3b775134 { v: Arc::new(__nm_Tstd_Option_3b775134::C1(a0)) };
}
return r_3;
}

fn k_strata_kernel_ledger_expiry_header_bucke_48b95898_ka6359abe__nm_init() -> Tstd_Option_3b775134 {
return Tstd_Option_3b775134 { v: Arc::new(__nm_Tstd_Option_3b775134::C0) };
}

pub fn k_strata_kernel_ledger_expiry_header_bucke_48b95898_ka6359abe() -> Tstd_Option_3b775134 { __nm_konst(4033098710845111431u64, "k_strata_kernel_ledger_expiry_header_bucke_48b95898_ka6359abe", k_strata_kernel_ledger_expiry_header_bucke_48b95898_ka6359abe__nm_init) }

pub fn k_strata_kernel_ledger_header_1054e0dd_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_LedgerAccountId) -> Tstd_Option_ddb9eb7d {
let mut r_3: Tstd_Option_ddb9eb7d;
{ let __nm_s = a0.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7f437f1b::C0 => {
r_3 = k_strata_kernel_ledger_header_1054e0dd_u_k723af4fc();
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
let mut v_0: Tstrata_types_LedgerState;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Arc<String>;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_ledger_account_key_30bdee25(a1);
r_3 = k_std_map_get_e55d82a7_u(t_1, v_0.f_0, t_2);
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

fn k_strata_kernel_ledger_header_1054e0dd_u_k723af4fc__nm_init() -> Tstd_Option_ddb9eb7d {
return Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C0) };
}

pub fn k_strata_kernel_ledger_header_1054e0dd_u_k723af4fc() -> Tstd_Option_ddb9eb7d { __nm_konst(2955974902739280891u64, "k_strata_kernel_ledger_header_1054e0dd_u_k723af4fc", k_strata_kernel_ledger_header_1054e0dd_u_k723af4fc__nm_init) }

pub fn k_strata_kernel_ledger_holds_d112e576_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_Grant;
let mut t_1: Tstd_Set_1aa56dfa;
t_0 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(a2)) };
t_1 = k_std_set_singleton_448112f6(t_0);
return k_strata_kernel_rules_holds_any_eacfda35_u(a0, a1, t_1);
}

pub fn k_strata_kernel_ledger_limits_of_63a1b83b_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstd_Option_93418ad5, mut a2: Tstrata_types_LedgerUnit) -> Tstrata_kernel_ledger_Limits {
let mut r_70: Tstrata_kernel_ledger_Limits;
{ let __nm_s = a0.f_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_70 = k_strata_kernel_ledger_limits_of_63a1b83b_u_kee52ea40();
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
let mut v_0: Tstrata_types_LedgerDeclarations;
v_0 = __f0;
r_70 = k_strata_kernel_ledger_limits_of_63a1b83b_u_o0(a2, v_0, a1);
}
_ => {
__nm_trap();
}
}
}
return r_70;
}

fn k_strata_kernel_ledger_limits_of_63a1b83b_u_k08794dce__nm_init() -> Tstd_Option_f4e579db {
return Tstd_Option_f4e579db { v: Arc::new(__nm_Tstd_Option_f4e579db::C0) };
}

pub fn k_strata_kernel_ledger_limits_of_63a1b83b_u_k08794dce() -> Tstd_Option_f4e579db { __nm_konst(13817165128597356249u64, "k_strata_kernel_ledger_limits_of_63a1b83b_u_k08794dce", k_strata_kernel_ledger_limits_of_63a1b83b_u_k08794dce__nm_init) }

fn k_strata_kernel_ledger_limits_of_63a1b83b_u_ke653cc92__nm_init() -> Tstd_Option_960e8fd3 {
return Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}

pub fn k_strata_kernel_ledger_limits_of_63a1b83b_u_ke653cc92() -> Tstd_Option_960e8fd3 { __nm_konst(15832543765347477632u64, "k_strata_kernel_ledger_limits_of_63a1b83b_u_ke653cc92", k_strata_kernel_ledger_limits_of_63a1b83b_u_ke653cc92__nm_init) }

fn k_strata_kernel_ledger_limits_of_63a1b83b_u_kee52ea40__nm_init() -> Tstrata_kernel_ledger_Limits {
let mut t_0: Tstd_Option_960e8fd3;
let mut t_1: Tstd_Option_960e8fd3;
let mut t_2: Tstd_Option_f4e579db;
t_0 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
t_1 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
t_2 = Tstd_Option_f4e579db { v: Arc::new(__nm_Tstd_Option_f4e579db::C0) };
return Tstrata_kernel_ledger_Limits { f_0: t_0, f_1: t_1, f_2: t_2, f_3: 0u8 };
}

pub fn k_strata_kernel_ledger_limits_of_63a1b83b_u_kee52ea40() -> Tstrata_kernel_ledger_Limits { __nm_konst(6339588247515203061u64, "k_strata_kernel_ledger_limits_of_63a1b83b_u_kee52ea40", k_strata_kernel_ledger_limits_of_63a1b83b_u_kee52ea40__nm_init) }

fn k_strata_kernel_ledger_limits_of_63a1b83b_u_kf5a3fbd3__nm_init() -> Tstd_Option_93418ad5 {
return Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C0) };
}

pub fn k_strata_kernel_ledger_limits_of_63a1b83b_u_kf5a3fbd3() -> Tstd_Option_93418ad5 { __nm_konst(12913057301267811676u64, "k_strata_kernel_ledger_limits_of_63a1b83b_u_kf5a3fbd3", k_strata_kernel_ledger_limits_of_63a1b83b_u_kf5a3fbd3__nm_init) }

pub fn k_strata_kernel_ledger_limits_of_63a1b83b_u_o0(mut a2: Tstrata_types_LedgerUnit, mut v_0: Tstrata_types_LedgerDeclarations, mut a1: Tstd_Option_93418ad5) -> Tstrata_kernel_ledger_Limits {
let mut x_1: Arc<String>;
let mut t_2: Tstd_Option_93418ad5;
let mut t_3: Tstd_Option_93418ad5;
let mut t_5: u64;
let mut t_6: u64;
let mut x_16: Tstd_Option_93418ad5;
let mut r_20: Tstd_Option_960e8fd3;
let mut x_21: Tstd_Option_960e8fd3;
let mut r_25: Tstd_Option_960e8fd3;
let mut x_26: Tstd_Option_960e8fd3;
let mut r_28: Tstd_Option_960e8fd3;
let mut x_29: Tstd_Option_960e8fd3;
let mut r_33: Tstd_Option_960e8fd3;
let mut x_34: Tstd_Option_960e8fd3;
let mut r_38: Tstd_Option_960e8fd3;
let mut x_39: Tstd_Option_960e8fd3;
let mut r_41: Tstd_Option_960e8fd3;
let mut x_42: Tstd_Option_960e8fd3;
let mut r_49: Tstd_Option_f4e579db;
let mut x_50: Tstd_Option_f4e579db;
let mut r_57: Tstd_Option_f4e579db;
let mut x_58: Tstd_Option_f4e579db;
let mut r_60: Tstd_Option_f4e579db;
let mut x_61: Tstd_Option_f4e579db;
let mut r_63: Tstd_Option_93418ad5;
let mut x_64: Tstd_Option_93418ad5;
let mut r_68: u8;
let mut x_69: u8;
let mut r_70: Tstrata_kernel_ledger_Limits;
x_1 = a2.f_0;
t_2 = k_strata_kernel_ledger_limits_of_63a1b83b_u_kf5a3fbd3();
t_3 = t_2;
t_5 = 0u64;
t_6 = (v_0.f_2.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.ledger.limits_of");
let mut t_4: Tstrata_types_LedgerLimit;
let mut r_15: Tstd_Option_93418ad5;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = v_0.f_2[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
r_15 = k_strata_kernel_ledger_limits_of_63a1b83b_u_o1(t_4, x_1.clone());
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
r_15 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_15;
t_5 = (t_5).wrapping_add(1u64);
}
x_16 = t_3;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
r_20 = k_strata_kernel_ledger_limits_of_63a1b83b_u_ke653cc92();
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
let mut v_17: Tstrata_types_LedgerLimit;
v_17 = __f0.clone();
r_20 = k_strata_kernel_ledger_limits_of_63a1b83b_u_o2(v_17);
}
_ => {
__nm_trap();
}
}
}
x_21 = r_20;
{ let __nm_s = x_16.clone();
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
r_25 = k_strata_kernel_ledger_limits_of_63a1b83b_u_ke653cc92();
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
let mut v_22: Tstrata_types_LedgerLimit;
v_22 = __f0.clone();
r_25 = k_strata_kernel_ledger_limits_of_63a1b83b_u_o3(v_22);
}
_ => {
__nm_trap();
}
}
}
x_26 = r_25;
{ let __nm_s = x_21.clone();
match &*__nm_s.v {
__nm_Tstd_Option_960e8fd3::C0 => {
r_28 = x_26;
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
r_28 = x_21;
}
_ => {
__nm_trap();
}
}
}
x_29 = r_28;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
r_33 = k_strata_kernel_ledger_limits_of_63a1b83b_u_ke653cc92();
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
let mut v_30: Tstrata_types_LedgerLimit;
v_30 = __f0.clone();
r_33 = k_strata_kernel_ledger_limits_of_63a1b83b_u_o4(v_30);
}
_ => {
__nm_trap();
}
}
}
x_34 = r_33;
{ let __nm_s = x_16.clone();
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
r_38 = k_strata_kernel_ledger_limits_of_63a1b83b_u_ke653cc92();
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
let mut v_35: Tstrata_types_LedgerLimit;
v_35 = __f0.clone();
r_38 = k_strata_kernel_ledger_limits_of_63a1b83b_u_o5(v_35);
}
_ => {
__nm_trap();
}
}
}
x_39 = r_38;
{ let __nm_s = x_34.clone();
match &*__nm_s.v {
__nm_Tstd_Option_960e8fd3::C0 => {
r_41 = x_39;
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
r_41 = x_34;
}
_ => {
__nm_trap();
}
}
}
x_42 = r_41;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
r_49 = k_strata_kernel_ledger_limits_of_63a1b83b_u_k08794dce();
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
let mut v_43: Tstrata_types_LedgerLimit;
v_43 = __f0.clone();
r_49 = k_strata_kernel_ledger_limits_of_63a1b83b_u_o6(v_43);
}
_ => {
__nm_trap();
}
}
}
x_50 = r_49;
{ let __nm_s = x_16.clone();
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
r_57 = k_strata_kernel_ledger_limits_of_63a1b83b_u_k08794dce();
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
let mut v_51: Tstrata_types_LedgerLimit;
v_51 = __f0.clone();
r_57 = k_strata_kernel_ledger_limits_of_63a1b83b_u_o7(v_51);
}
_ => {
__nm_trap();
}
}
}
x_58 = r_57;
{ let __nm_s = x_50.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f4e579db::C0 => {
r_60 = x_58;
}
__nm_Tstd_Option_f4e579db::C1(__f0) => {
r_60 = x_50.clone();
}
_ => {
__nm_trap();
}
}
}
x_61 = r_60;
{ let __nm_s = x_50;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f4e579db::C0 => {
r_63 = x_16;
}
__nm_Tstd_Option_f4e579db::C1(__f0) => {
r_63 = a1;
}
_ => {
__nm_trap();
}
}
}
x_64 = r_63;
{ let __nm_s = x_64;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_93418ad5::C0 => {
r_68 = 0u8;
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
let mut v_65: Tstrata_types_LedgerLimit;
v_65 = __f0;
r_68 = k_strata_kernel_ledger_limits_of_63a1b83b_u_o8(v_65);
}
_ => {
__nm_trap();
}
}
}
x_69 = r_68;
r_70 = Tstrata_kernel_ledger_Limits { f_0: x_29, f_1: x_42, f_2: x_61, f_3: x_69 };
return r_70;
}

pub fn k_strata_kernel_ledger_limits_of_63a1b83b_u_o1(mut t_4: Tstrata_types_LedgerLimit, mut x_1: Arc<String>) -> Tstd_Option_93418ad5 {
let mut t_8: Arc<String>;
let mut t_9: u8;
let mut r_11: u8;
let mut t_12: u8;
let mut r_13: Tstd_Option_93418ad5;
let mut r_15: Tstd_Option_93418ad5;
t_8 = t_4.f_0.f_0.clone();
t_9 = __nm_seq(&*{t_8}, &*{x_1});
{ let __nm_s = t_4.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
r_11 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_12 = ((t_9) & (r_11));
if (t_12) != 0 {
r_13 = Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C1(t_4)) };
} else {
r_13 = k_strata_kernel_ledger_limits_of_63a1b83b_u_kf5a3fbd3();
}
r_15 = r_13;
return r_15;
}

pub fn k_strata_kernel_ledger_limits_of_63a1b83b_u_o2(mut v_17: Tstrata_types_LedgerLimit) -> Tstd_Option_960e8fd3 {
let mut r_19: Tstd_Option_960e8fd3;
let mut r_20: Tstd_Option_960e8fd3;
{ let __nm_s = v_17.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_04403683::C0 => {
r_19 = k_strata_kernel_ledger_limits_of_63a1b83b_u_ke653cc92();
}
__nm_Tstd_Option_04403683::C1(__f0) => {
let mut v_18: Tstrata_types_LedgerAmount;
v_18 = __f0;
r_19 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(v_18.f_0)) };
}
_ => {
__nm_trap();
}
}
}
r_20 = r_19;
return r_20;
}

pub fn k_strata_kernel_ledger_limits_of_63a1b83b_u_o3(mut v_22: Tstrata_types_LedgerLimit) -> Tstd_Option_960e8fd3 {
let mut r_24: Tstd_Option_960e8fd3;
let mut r_25: Tstd_Option_960e8fd3;
{ let __nm_s = v_22.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_04403683::C0 => {
r_24 = k_strata_kernel_ledger_limits_of_63a1b83b_u_ke653cc92();
}
__nm_Tstd_Option_04403683::C1(__f0) => {
let mut v_23: Tstrata_types_LedgerAmount;
v_23 = __f0;
r_24 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(v_23.f_0)) };
}
_ => {
__nm_trap();
}
}
}
r_25 = r_24;
return r_25;
}

pub fn k_strata_kernel_ledger_limits_of_63a1b83b_u_o4(mut v_30: Tstrata_types_LedgerLimit) -> Tstd_Option_960e8fd3 {
let mut r_32: Tstd_Option_960e8fd3;
let mut r_33: Tstd_Option_960e8fd3;
{ let __nm_s = v_30.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_04403683::C0 => {
r_32 = k_strata_kernel_ledger_limits_of_63a1b83b_u_ke653cc92();
}
__nm_Tstd_Option_04403683::C1(__f0) => {
let mut v_31: Tstrata_types_LedgerAmount;
v_31 = __f0;
r_32 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(v_31.f_0)) };
}
_ => {
__nm_trap();
}
}
}
r_33 = r_32;
return r_33;
}

pub fn k_strata_kernel_ledger_limits_of_63a1b83b_u_o5(mut v_35: Tstrata_types_LedgerLimit) -> Tstd_Option_960e8fd3 {
let mut r_37: Tstd_Option_960e8fd3;
let mut r_38: Tstd_Option_960e8fd3;
{ let __nm_s = v_35.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_04403683::C0 => {
r_37 = k_strata_kernel_ledger_limits_of_63a1b83b_u_ke653cc92();
}
__nm_Tstd_Option_04403683::C1(__f0) => {
let mut v_36: Tstrata_types_LedgerAmount;
v_36 = __f0;
r_37 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(v_36.f_0)) };
}
_ => {
__nm_trap();
}
}
}
r_38 = r_37;
return r_38;
}

pub fn k_strata_kernel_ledger_limits_of_63a1b83b_u_o6(mut v_43: Tstrata_types_LedgerLimit) -> Tstd_Option_f4e579db {
let mut r_48: Tstd_Option_f4e579db;
let mut r_49: Tstd_Option_f4e579db;
{ let __nm_s = v_43.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_48 = k_strata_kernel_ledger_limits_of_63a1b83b_u_k08794dce();
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
let mut v_44: u64;
let mut r_47: Tstd_Option_f4e579db;
v_44 = __f0;
{ let __nm_s = v_43.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3e83249f::C0 => {
r_47 = k_strata_kernel_ledger_limits_of_63a1b83b_u_k08794dce();
}
__nm_Tstd_Option_3e83249f::C1(__f0) => {
let mut v_45: Tstrata_types_LedgerPeriod;
let mut t_46: Tstd_Tuple2_5da6abea;
v_45 = __f0;
t_46 = Tstd_Tuple2_5da6abea { f_0: v_44, f_1: v_45 };
r_47 = Tstd_Option_f4e579db { v: Arc::new(__nm_Tstd_Option_f4e579db::C1(t_46)) };
}
_ => {
__nm_trap();
}
}
}
r_48 = r_47;
}
_ => {
__nm_trap();
}
}
}
r_49 = r_48;
return r_49;
}

pub fn k_strata_kernel_ledger_limits_of_63a1b83b_u_o7(mut v_51: Tstrata_types_LedgerLimit) -> Tstd_Option_f4e579db {
let mut r_56: Tstd_Option_f4e579db;
let mut r_57: Tstd_Option_f4e579db;
{ let __nm_s = v_51.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_56 = k_strata_kernel_ledger_limits_of_63a1b83b_u_k08794dce();
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
let mut v_52: u64;
let mut r_55: Tstd_Option_f4e579db;
v_52 = __f0;
{ let __nm_s = v_51.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3e83249f::C0 => {
r_55 = k_strata_kernel_ledger_limits_of_63a1b83b_u_k08794dce();
}
__nm_Tstd_Option_3e83249f::C1(__f0) => {
let mut v_53: Tstrata_types_LedgerPeriod;
let mut t_54: Tstd_Tuple2_5da6abea;
v_53 = __f0;
t_54 = Tstd_Tuple2_5da6abea { f_0: v_52, f_1: v_53 };
r_55 = Tstd_Option_f4e579db { v: Arc::new(__nm_Tstd_Option_f4e579db::C1(t_54)) };
}
_ => {
__nm_trap();
}
}
}
r_56 = r_55;
}
_ => {
__nm_trap();
}
}
}
r_57 = r_56;
return r_57;
}

pub fn k_strata_kernel_ledger_limits_of_63a1b83b_u_o8(mut v_65: Tstrata_types_LedgerLimit) -> u8 {
let mut r_67: u8;
let mut r_68: u8;
{ let __nm_s = v_65.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_67 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
let mut v_66: u8;
v_66 = __f0;
r_67 = v_66;
}
_ => {
__nm_trap();
}
}
}
r_68 = r_67;
return r_68;
}

pub fn k_strata_kernel_ledger_loaded_entries_697cb0d4_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_LedgerAccountId) -> Arc<Vec<Tstrata_types_LedgerEntry>> {
let mut r_6: Arc<Vec<Tstrata_types_LedgerEntry>>;
{ let __nm_s = a0.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7f437f1b::C0 => {
r_6 = k_strata_kernel_ledger_loaded_entries_697cb0d4_u_kac850ba4();
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
let mut v_0: Tstrata_types_LedgerState;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Arc<String>;
let mut t_3: Tstd_Option_b0fec59b;
let mut r_5: Arc<Vec<Tstrata_types_LedgerEntry>>;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_ledger_account_key_30bdee25(a1);
t_3 = k_std_map_get_1c58c2e9_u(t_1, v_0.f_1, t_2);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b0fec59b::C0 => {
r_5 = k_strata_kernel_ledger_loaded_entries_697cb0d4_u_kac850ba4();
}
__nm_Tstd_Option_b0fec59b::C1(__f0) => {
let mut v_4: Arc<Vec<Tstrata_types_LedgerEntry>>;
v_4 = __f0;
r_5 = v_4;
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

fn k_strata_kernel_ledger_loaded_entries_697cb0d4_u_kac850ba4__nm_init() -> Arc<Vec<Tstrata_types_LedgerEntry>> {
return Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
}

pub fn k_strata_kernel_ledger_loaded_entries_697cb0d4_u_kac850ba4() -> Arc<Vec<Tstrata_types_LedgerEntry>> { __nm_konst(17194512647384032903u64, "k_strata_kernel_ledger_loaded_entries_697cb0d4_u_kac850ba4", k_strata_kernel_ledger_loaded_entries_697cb0d4_u_kac850ba4__nm_init) }

pub fn k_strata_kernel_ledger_period_start_7e1c52fb_u(mut a0: Tstrata_types_LedgerPeriod, mut a1: Tstrata_types_Timestamp) -> Tstrata_types_Timestamp {
let mut r_36: Tstrata_types_Timestamp;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerPeriod::C0 => {
let mut t_0: Big;
let mut t_1: i64;
let mut t_2: Big;
let mut t_3: Big;
let mut x_4: i64;
let mut t_5: i64;
let mut t_6: i64;
t_0 = __nm_bofs(((a1.f_0) as i128));
t_1 = k_strata_kernel_ledger_HOUR_MS_ed349da0(0u8);
t_2 = __nm_bofs(((t_1) as i128));
t_3 = k_std_int_div_euclid_e279a2e8_u(t_0, t_2);
if (((__nm_blt(t_3.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_3.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.period_start", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
x_4 = ((__nm_btos(t_3)) as i64);
t_5 = k_strata_kernel_ledger_HOUR_MS_ed349da0(0u8);
t_6 = (x_4).wrapping_mul(t_5);
r_36 = Tstrata_types_Timestamp { f_0: t_6 };
}
__nm_Tstrata_types_LedgerPeriod::C1 => {
let mut t_7: Big;
let mut t_8: i64;
let mut t_9: Big;
let mut t_10: Big;
let mut x_11: i64;
let mut t_12: i64;
let mut t_13: i64;
t_7 = __nm_bofs(((a1.f_0) as i128));
t_8 = k_strata_kernel_ledger_DAY_MS_ae0986df(0u8);
t_9 = __nm_bofs(((t_8) as i128));
t_10 = k_std_int_div_euclid_e279a2e8_u(t_7, t_9);
if (((__nm_blt(t_10.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_10.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.period_start", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
x_11 = ((__nm_btos(t_10)) as i64);
t_12 = k_strata_kernel_ledger_DAY_MS_ae0986df(0u8);
t_13 = (x_11).wrapping_mul(t_12);
r_36 = Tstrata_types_Timestamp { f_0: t_13 };
}
__nm_Tstrata_types_LedgerPeriod::C2 => {
let mut t_14: Big;
let mut t_15: i64;
let mut t_16: Big;
let mut t_17: Big;
let mut x_18: i64;
let mut t_19: i64;
let mut t_20: Big;
let mut t_21: Big;
let mut t_22: Big;
let mut x_23: i64;
let mut t_24: i64;
let mut t_25: i64;
let mut t_26: i64;
t_14 = __nm_bofs(((a1.f_0) as i128));
t_15 = k_strata_kernel_ledger_DAY_MS_ae0986df(0u8);
t_16 = __nm_bofs(((t_15) as i128));
t_17 = k_std_int_div_euclid_e279a2e8_u(t_14, t_16);
if (((__nm_blt(t_17.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_17.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.period_start", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
x_18 = ((__nm_btos(t_17)) as i64);
t_19 = (x_18).wrapping_add((3u64 as i64));
t_20 = __nm_bofs(((t_19) as i128));
t_21 = Big::S(7i64);
t_22 = k_std_int_rem_euclid_cb15806e_u(t_20, t_21);
if (((__nm_blt(t_22.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_22.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.period_start", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
x_23 = ((__nm_btos(t_22)) as i64);
t_24 = (x_18).wrapping_sub(x_23);
t_25 = k_strata_kernel_ledger_DAY_MS_ae0986df(0u8);
t_26 = (t_24).wrapping_mul(t_25);
r_36 = Tstrata_types_Timestamp { f_0: t_26 };
}
__nm_Tstrata_types_LedgerPeriod::C3 => {
let mut t_27: Big;
let mut t_28: i64;
let mut t_29: Big;
let mut t_30: Big;
let mut x_31: i64;
let mut x_32: Tstd_Tuple2_ebe226a8;
let mut t_33: i64;
let mut t_34: i64;
let mut t_35: i64;
t_27 = __nm_bofs(((a1.f_0) as i128));
t_28 = k_strata_kernel_ledger_DAY_MS_ae0986df(0u8);
t_29 = __nm_bofs(((t_28) as i128));
t_30 = k_std_int_div_euclid_e279a2e8_u(t_27, t_29);
if (((__nm_blt(t_30.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_30.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.period_start", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
x_31 = ((__nm_btos(t_30)) as i64);
x_32 = k_strata_kernel_ledger_civil_month_40a95737(x_31);
t_33 = k_strata_kernel_ledger_days_from_civil_6236a38d_u(x_32.f_0, x_32.f_1, (1u64 as i64));
t_34 = k_strata_kernel_ledger_DAY_MS_ae0986df(0u8);
t_35 = (t_33).wrapping_mul(t_34);
r_36 = Tstrata_types_Timestamp { f_0: t_35 };
}
_ => {
__nm_trap();
}
}
}
return r_36;
}

pub fn k_strata_kernel_ledger_pool_declared_83f7135b_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_LedgerPoolName) -> u8 {
let mut r_2: u8;
{ let __nm_s = a0.f_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_2 = 0u8;
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
let mut v_0: Tstrata_types_LedgerDeclarations;
let mut t_1: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { k_strata_types_LedgerPoolName_cmp_98c5684b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>) };
r_2 = k_std_map_has_b0354769_u(t_1, v_0.f_1, a1);
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

pub fn k_strata_kernel_ledger_post_after_999b81e7_u(mut a0: Tstrata_types_State, mut a1: Arc<Vec<Tstrata_types_DeltaOp>>, mut a2: Tstrata_types_LedgerPostingRequest, mut a3: Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7 {
let mut t_0: Tstd_Option_ac72a09a;
t_0 = k_strata_kernel_ledger_post_after_999b81e7_u_kd7f9a943();
return k_strata_kernel_ledger_post_in_4e9ada9d_u(a0, a1, a2, t_0, a3);
}

fn k_strata_kernel_ledger_post_after_999b81e7_u_kd7f9a943__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_ledger_post_after_999b81e7_u_kd7f9a943() -> Tstd_Option_ac72a09a { __nm_konst(12619644060549482705u64, "k_strata_kernel_ledger_post_after_999b81e7_u_kd7f9a943", k_strata_kernel_ledger_post_after_999b81e7_u_kd7f9a943__nm_init) }

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u(mut a0: Tstrata_types_State, mut a1: Arc<Vec<Tstrata_types_DeltaOp>>, mut a2: Tstrata_types_LedgerPostingRequest, mut a3: Tstd_Option_ac72a09a, mut a4: Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7 {
let mut r_608: Tstrata_types_Result_e2eba7b7;
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
let mut t_0: Tstrata_types_ErrorKind;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_DomainError;
t_0 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k6cbf8824();
t_1 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k7a9a6733();
t_2 = k_strata_kernel_ledger_post_in_4e9ada9d_u_kdfb06fae();
t_3 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_0, t_1, t_2);
r_608 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(t_3)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_4: Tstrata_types_TenantState;
v_4 = __f0.clone();
r_608 = k_strata_kernel_ledger_post_in_4e9ada9d_u_o0(a2, v_4, a4, a1, a0, a3);
}
_ => {
__nm_trap();
}
}
}
return r_608;
}

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k0281bdb8__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:unit"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k0281bdb8() -> Arc<String> { __nm_konst(749192941413709517u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k0281bdb8", k_strata_kernel_ledger_post_in_4e9ada9d_u_k0281bdb8__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k058d2fda__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:floor"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k058d2fda() -> Arc<String> { __nm_konst(7620989343715059879u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k058d2fda", k_strata_kernel_ledger_post_in_4e9ada9d_u_k058d2fda__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k0bd42b6c__nm_init() -> Arc<Vec<Tstrata_types_DeltaOp>> {
return Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k0bd42b6c() -> Arc<Vec<Tstrata_types_DeltaOp>> { __nm_konst(1230890301974136244u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k0bd42b6c", k_strata_kernel_ledger_post_in_4e9ada9d_u_k0bd42b6c__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k0df172ee__nm_init() -> Arc<Vec<Tstrata_types_LedgerBucket>> {
return Arc::new(Vec::<Tstrata_types_LedgerBucket>::new());
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k0df172ee() -> Arc<Vec<Tstrata_types_LedgerBucket>> { __nm_konst(747168791118790000u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k0df172ee", k_strata_kernel_ledger_post_in_4e9ada9d_u_k0df172ee__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k117fcc3f__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:invalid-scope"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k117fcc3f() -> Arc<String> { __nm_konst(14122956953365101251u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k117fcc3f", k_strata_kernel_ledger_post_in_4e9ada9d_u_k117fcc3f__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k140a525c__nm_init() -> Arc<String> {
return Arc::new(String::from(" to "));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k140a525c() -> Arc<String> { __nm_konst(10494721544236070501u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k140a525c", k_strata_kernel_ledger_post_in_4e9ada9d_u_k140a525c__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k15cdc7a1__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k15cdc7a1() -> Tstrata_types_ErrorKind { __nm_konst(15077793607979985456u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k15cdc7a1", k_strata_kernel_ledger_post_in_4e9ada9d_u_k15cdc7a1__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k17bef898__nm_init() -> Arc<String> {
return Arc::new(String::from(" is declared"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k17bef898() -> Arc<String> { __nm_konst(1270199054151779078u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k17bef898", k_strata_kernel_ledger_post_in_4e9ada9d_u_k17bef898__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k23fa965c__nm_init() -> Tstd_Option_1e1b3699 {
return Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k23fa965c() -> Tstd_Option_1e1b3699 { __nm_konst(14220950447068880683u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k23fa965c", k_strata_kernel_ledger_post_in_4e9ada9d_u_k23fa965c__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k257f162d__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:idempotency-mismatch"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k257f162d() -> Arc<String> { __nm_konst(4996240227024096604u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k257f162d", k_strata_kernel_ledger_post_in_4e9ada9d_u_k257f162d__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k25ed9bff__nm_init() -> Tstrata_types_Result_edcafb61 {
let mut t_0: Tstd_Option_3b8476c3;
t_0 = Tstd_Option_3b8476c3 { v: Arc::new(__nm_Tstd_Option_3b8476c3::C0) };
return Tstrata_types_Result_edcafb61 { v: Arc::new(__nm_Tstrata_types_Result_edcafb61::C0(t_0)) };
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k25ed9bff() -> Tstrata_types_Result_edcafb61 { __nm_konst(11812827312437333611u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k25ed9bff", k_strata_kernel_ledger_post_in_4e9ada9d_u_k25ed9bff__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k29ebde19__nm_init() -> Arc<String> {
return Arc::new(String::from("the tenant has no principal "));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k29ebde19() -> Arc<String> { __nm_konst(239549215320064896u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k29ebde19", k_strata_kernel_ledger_post_in_4e9ada9d_u_k29ebde19__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k2ae472e3__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:unknown-owner"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k2ae472e3() -> Arc<String> { __nm_konst(14800043300415459292u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k2ae472e3", k_strata_kernel_ledger_post_in_4e9ada9d_u_k2ae472e3__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k2f25f7fd__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:self_action"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k2f25f7fd() -> Arc<String> { __nm_konst(11788440250224953964u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k2f25f7fd", k_strata_kernel_ledger_post_in_4e9ada9d_u_k2f25f7fd__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k3169cdf4__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:invalid-amount"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k3169cdf4() -> Arc<String> { __nm_konst(6637241753302137938u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k3169cdf4", k_strata_kernel_ledger_post_in_4e9ada9d_u_k3169cdf4__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k333168db__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:owner"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k333168db() -> Arc<String> { __nm_konst(3802737487397283586u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k333168db", k_strata_kernel_ledger_post_in_4e9ada9d_u_k333168db__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k379ac1ae__nm_init() -> Arc<String> {
return Arc::new(String::from(" with another amount, reason or correction"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k379ac1ae() -> Arc<String> { __nm_konst(4928525366097814377u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k379ac1ae", k_strata_kernel_ledger_post_in_4e9ada9d_u_k379ac1ae__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k3c070b6b__nm_init() -> Arc<String> {
return Arc::new(String::from("a scope is at most "));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k3c070b6b() -> Arc<String> { __nm_konst(3059006011342277848u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k3c070b6b", k_strata_kernel_ledger_post_in_4e9ada9d_u_k3c070b6b__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k3c3be789__nm_init() -> Arc<String> {
return Arc::new(String::from(" credits this "));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k3c3be789() -> Arc<String> { __nm_konst(1038074375721163696u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k3c3be789", k_strata_kernel_ledger_post_in_4e9ada9d_u_k3c3be789__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k3c4fee3b__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k3c4fee3b() -> Tstrata_types_ErrorKind { __nm_konst(10961749036881513355u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k3c4fee3b", k_strata_kernel_ledger_post_in_4e9ada9d_u_k3c4fee3b__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k3d34edf6__nm_init() -> Arc<String> {
return Arc::new(String::from("entry "));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k3d34edf6() -> Arc<String> { __nm_konst(11212292900743563694u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k3d34edf6", k_strata_kernel_ledger_post_in_4e9ada9d_u_k3d34edf6__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k4c299ae8__nm_init() -> Arc<String> {
return Arc::new(String::from("an amount is a whole number from -"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k4c299ae8() -> Arc<String> { __nm_konst(14744962457628614571u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k4c299ae8", k_strata_kernel_ledger_post_in_4e9ada9d_u_k4c299ae8__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k4edc5244__nm_init() -> Arc<String> {
return Arc::new(String::from(" would be above the cap "));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k4edc5244() -> Arc<String> { __nm_konst(16966546390691498802u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k4edc5244", k_strata_kernel_ledger_post_in_4e9ada9d_u_k4edc5244__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k50b4f4f4__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:below-floor"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k50b4f4f4() -> Arc<String> { __nm_konst(11042772800879586209u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k50b4f4f4", k_strata_kernel_ledger_post_in_4e9ada9d_u_k50b4f4f4__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k5513e078__nm_init() -> Arc<String> {
return Arc::new(String::from("the balance after the posting would be outside -"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k5513e078() -> Arc<String> { __nm_konst(3698548237964810098u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k5513e078", k_strata_kernel_ledger_post_in_4e9ada9d_u_k5513e078__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k55606f0a__nm_init() -> Tstd_Option_ddb9eb7d {
return Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C0) };
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k55606f0a() -> Tstd_Option_ddb9eb7d { __nm_konst(17154921763822809225u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k55606f0a", k_strata_kernel_ledger_post_in_4e9ada9d_u_k55606f0a__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k5924da07__nm_init() -> Arc<String> {
return Arc::new(String::from("the actor does not correct their own account"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k5924da07() -> Arc<String> { __nm_konst(18004252476955475872u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k5924da07", k_strata_kernel_ledger_post_in_4e9ada9d_u_k5924da07__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k5b422c17__nm_init() -> Arc<String> {
return Arc::new(String::from(" would be "));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k5b422c17() -> Arc<String> { __nm_konst(7027376399676336091u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k5b422c17", k_strata_kernel_ledger_post_in_4e9ada9d_u_k5b422c17__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k5c0826f9__nm_init() -> Arc<String> {
return Arc::new(String::from(", above the cap per period "));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k5c0826f9() -> Arc<String> { __nm_konst(90381533932014897u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k5c0826f9", k_strata_kernel_ledger_post_in_4e9ada9d_u_k5c0826f9__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k5fb28167__nm_init() -> Arc<String> {
return Arc::new(String::from(" is new"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k5fb28167() -> Arc<String> { __nm_konst(11555069935451307104u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k5fb28167", k_strata_kernel_ledger_post_in_4e9ada9d_u_k5fb28167__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k60631ca3__nm_init() -> Tstd_Option_7a827052 {
return Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k60631ca3() -> Tstd_Option_7a827052 { __nm_konst(7880075932321062704u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k60631ca3", k_strata_kernel_ledger_post_in_4e9ada9d_u_k60631ca3__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k653a14dc__nm_init() -> Arc<String> {
return Arc::new(String::from("week"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k653a14dc() -> Arc<String> { __nm_konst(9579782735390144413u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k653a14dc", k_strata_kernel_ledger_post_in_4e9ada9d_u_k653a14dc__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k65ffac9d__nm_init() -> Arc<String> {
return Arc::new(String::from("a reason is at most "));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k65ffac9d() -> Arc<String> { __nm_konst(3668975083627843364u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k65ffac9d", k_strata_kernel_ledger_post_in_4e9ada9d_u_k65ffac9d__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k6cbf8824__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k6cbf8824() -> Tstrata_types_ErrorKind { __nm_konst(2372912191618396268u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k6cbf8824", k_strata_kernel_ledger_post_in_4e9ada9d_u_k6cbf8824__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k707c25c5__nm_init() -> Arc<String> {
return Arc::new(String::from("the owner exists"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k707c25c5() -> Arc<String> { __nm_konst(9199451692769324396u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k707c25c5", k_strata_kernel_ledger_post_in_4e9ada9d_u_k707c25c5__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k7093dab2__nm_init() -> Arc<String> {
return Arc::new(String::from(" bytes"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k7093dab2() -> Arc<String> { __nm_konst(7607268514600996456u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k7093dab2", k_strata_kernel_ledger_post_in_4e9ada9d_u_k7093dab2__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k713f45fb__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:posted"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k713f45fb() -> Arc<String> { __nm_konst(14110283179675975131u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k713f45fb", k_strata_kernel_ledger_post_in_4e9ada9d_u_k713f45fb__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k730a753c__nm_init() -> Arc<String> {
return Arc::new(String::from("adjust"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k730a753c() -> Arc<String> { __nm_konst(12683761920866021293u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k730a753c", k_strata_kernel_ledger_post_in_4e9ada9d_u_k730a753c__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k73b6e0b0__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k73b6e0b0() -> Tstd_Option_ac72a09a { __nm_konst(10245349404286474652u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k73b6e0b0", k_strata_kernel_ledger_post_in_4e9ada9d_u_k73b6e0b0__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k759c2365__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:idempotency"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k759c2365() -> Arc<String> { __nm_konst(1719530454871069450u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k759c2365", k_strata_kernel_ledger_post_in_4e9ada9d_u_k759c2365__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k7793908b__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:invalid-key"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k7793908b() -> Arc<String> { __nm_konst(1053778013558768161u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k7793908b", k_strata_kernel_ledger_post_in_4e9ada9d_u_k7793908b__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k7a9a6733__nm_init() -> Arc<String> {
return Arc::new(String::from("tenant:exists"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k7a9a6733() -> Arc<String> { __nm_konst(1454126812509429379u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k7a9a6733", k_strata_kernel_ledger_post_in_4e9ada9d_u_k7a9a6733__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k837de37d__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:cap"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k837de37d() -> Arc<String> { __nm_konst(6197204734996443083u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k837de37d", k_strata_kernel_ledger_post_in_4e9ada9d_u_k837de37d__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k865a553a__nm_init() -> Tstrata_types_Result_dbc2092e {
let mut t_0: Tstd_Option_7a827052;
t_0 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
return Tstrata_types_Result_dbc2092e { v: Arc::new(__nm_Tstrata_types_Result_dbc2092e::C0(t_0)) };
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k865a553a() -> Tstrata_types_Result_dbc2092e { __nm_konst(8643375259315700468u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k865a553a", k_strata_kernel_ledger_post_in_4e9ada9d_u_k865a553a__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k873dc261__nm_init() -> Arc<String> {
return Arc::new(String::from("an idempotency key is 1 to "));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k873dc261() -> Arc<String> { __nm_konst(15473007013799150157u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k873dc261", k_strata_kernel_ledger_post_in_4e9ada9d_u_k873dc261__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k8c1136db__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:above-cap"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k8c1136db() -> Arc<String> { __nm_konst(13217604948648700998u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k8c1136db", k_strata_kernel_ledger_post_in_4e9ada9d_u_k8c1136db__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k8f1bf8fd__nm_init() -> Tstd_Option_6699705b {
return Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k8f1bf8fd() -> Tstd_Option_6699705b { __nm_konst(17545618704651703155u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k8f1bf8fd", k_strata_kernel_ledger_post_in_4e9ada9d_u_k8f1bf8fd__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k90520157__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:above-period-cap"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k90520157() -> Arc<String> { __nm_konst(14759479562100121935u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k90520157", k_strata_kernel_ledger_post_in_4e9ada9d_u_k90520157__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k91b0e171__nm_init() -> Arc<String> {
return Arc::new(String::from("the tenant declares no ledger unit "));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k91b0e171() -> Arc<String> { __nm_konst(13711700892203452682u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k91b0e171", k_strata_kernel_ledger_post_in_4e9ada9d_u_k91b0e171__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k91c51cd2__nm_init() -> Arc<String> {
return Arc::new(String::from("key "));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k91c51cd2() -> Arc<String> { __nm_konst(6137585836743975701u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k91c51cd2", k_strata_kernel_ledger_post_in_4e9ada9d_u_k91c51cd2__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k92874a7a__nm_init() -> Arc<String> {
return Arc::new(String::from(" other than 0, not "));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k92874a7a() -> Arc<String> { __nm_konst(14149646130583925540u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k92874a7a", k_strata_kernel_ledger_post_in_4e9ada9d_u_k92874a7a__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k9313dcf7__nm_init() -> Arc<String> {
return Arc::new(String::from("reverse"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k9313dcf7() -> Arc<String> { __nm_konst(7592432968691162903u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k9313dcf7", k_strata_kernel_ledger_post_in_4e9ada9d_u_k9313dcf7__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k93147b78__nm_init() -> Arc<String> {
return Arc::new(String::from(" against cap "));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k93147b78() -> Arc<String> { __nm_konst(2970065323491834795u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k93147b78", k_strata_kernel_ledger_post_in_4e9ada9d_u_k93147b78__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k931e9a40__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:bad-correction"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k931e9a40() -> Arc<String> { __nm_konst(5840231294230874893u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k931e9a40", k_strata_kernel_ledger_post_in_4e9ada9d_u_k931e9a40__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k968173b5__nm_init() -> Arc<String> {
return Arc::new(String::from("the balance "));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k968173b5() -> Arc<String> { __nm_konst(6786935583903659984u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k968173b5", k_strata_kernel_ledger_post_in_4e9ada9d_u_k968173b5__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k97f4b122__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_k97f4b122() -> Arc<String> { __nm_konst(7302052187698979806u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_k97f4b122", k_strata_kernel_ledger_post_in_4e9ada9d_u_k97f4b122__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kab18f89a__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kab18f89a() -> Tstrata_types_ErrorKind { __nm_konst(6123595744523586409u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_kab18f89a", k_strata_kernel_ledger_post_in_4e9ada9d_u_kab18f89a__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kaef96229__nm_init() -> Arc<String> {
return Arc::new(String::from(" was recorded as entry "));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kaef96229() -> Arc<String> { __nm_konst(1191979300467037867u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_kaef96229", k_strata_kernel_ledger_post_in_4e9ada9d_u_kaef96229__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kafee3d2e__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:invalid-reason"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kafee3d2e() -> Arc<String> { __nm_konst(2640824921200105065u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_kafee3d2e", k_strata_kernel_ledger_post_in_4e9ada9d_u_kafee3d2e__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kb1184e07__nm_init() -> Arc<String> {
return Arc::new(String::from(" to their own account"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kb1184e07() -> Arc<String> { __nm_konst(2738071793653444858u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_kb1184e07", k_strata_kernel_ledger_post_in_4e9ada9d_u_kb1184e07__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kb645df90__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kb645df90() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(17535641842134824732u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_kb645df90", k_strata_kernel_ledger_post_in_4e9ada9d_u_kb645df90__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kbc0d2998__nm_init() -> Arc<String> {
return Arc::new(String::from(" does not post an "));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kbc0d2998() -> Arc<String> { __nm_konst(964689719860878022u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_kbc0d2998", k_strata_kernel_ledger_post_in_4e9ada9d_u_kbc0d2998__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kc641c081__nm_init() -> Arc<String> {
return Arc::new(String::from("the account holds no entry "));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kc641c081() -> Arc<String> { __nm_konst(10828181882555655483u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_kc641c081", k_strata_kernel_ledger_post_in_4e9ada9d_u_kc641c081__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kc7dbb328__nm_init() -> Arc<String> {
return Arc::new(String::from("month"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kc7dbb328() -> Arc<String> { __nm_konst(13032479508587360413u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_kc7dbb328", k_strata_kernel_ledger_post_in_4e9ada9d_u_kc7dbb328__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kca611e5e__nm_init() -> Arc<String> {
return Arc::new(String::from("day"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kca611e5e() -> Arc<String> { __nm_konst(5609191193639297045u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_kca611e5e", k_strata_kernel_ledger_post_in_4e9ada9d_u_kca611e5e__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kca804d9d__nm_init() -> Arc<String> {
return Arc::new(String::from("the key prefix "));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kca804d9d() -> Arc<String> { __nm_konst(14205556193922366028u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_kca804d9d", k_strata_kernel_ledger_post_in_4e9ada9d_u_kca804d9d__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kcca7246f__nm_init() -> Arc<String> {
return Arc::new(String::from("the tenant declares no ledger pool "));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kcca7246f() -> Arc<String> { __nm_konst(10542712935865645238u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_kcca7246f", k_strata_kernel_ledger_post_in_4e9ada9d_u_kcca7246f__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kcef3f26e__nm_init() -> Arc<String> {
return Arc::new(String::from("hour"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kcef3f26e() -> Arc<String> { __nm_konst(13006444878845199553u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_kcef3f26e", k_strata_kernel_ledger_post_in_4e9ada9d_u_kcef3f26e__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kd2f33187__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C25) };
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kd2f33187() -> Tstrata_types_ErrorKind { __nm_konst(18118325299180275214u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_kd2f33187", k_strata_kernel_ledger_post_in_4e9ada9d_u_kd2f33187__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kd4e81f0e__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:unknown-unit"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kd4e81f0e() -> Arc<String> { __nm_konst(10442490379006852079u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_kd4e81f0e", k_strata_kernel_ledger_post_in_4e9ada9d_u_kd4e81f0e__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kd4fe7a5a__nm_init() -> Arc<Vec<Tstrata_types_EventBody>> {
return Arc::new(Vec::<Tstrata_types_EventBody>::new());
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kd4fe7a5a() -> Arc<Vec<Tstrata_types_EventBody>> { __nm_konst(13353128103706096633u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_kd4fe7a5a", k_strata_kernel_ledger_post_in_4e9ada9d_u_kd4fe7a5a__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kd659659e__nm_init() -> Arc<String> {
return Arc::new(String::from(" against "));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kd659659e() -> Arc<String> { __nm_konst(13949210502214741164u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_kd659659e", k_strata_kernel_ledger_post_in_4e9ada9d_u_kd659659e__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kdef137ff__nm_init() -> Arc<String> {
return Arc::new(String::from(" against floor "));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kdef137ff() -> Arc<String> { __nm_konst(17635136604368758033u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_kdef137ff", k_strata_kernel_ledger_post_in_4e9ada9d_u_kdef137ff__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kdfb06fae__nm_init() -> Arc<String> {
return Arc::new(String::from("no such tenant"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kdfb06fae() -> Arc<String> { __nm_konst(747212468298643447u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_kdfb06fae", k_strata_kernel_ledger_post_in_4e9ada9d_u_kdfb06fae__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_ke6dc3acf__nm_init() -> Arc<String> {
return Arc::new(String::from(" would be below the floor "));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_ke6dc3acf() -> Arc<String> { __nm_konst(12176657647446014790u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_ke6dc3acf", k_strata_kernel_ledger_post_in_4e9ada9d_u_ke6dc3acf__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_ke7383195__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:period-cap"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_ke7383195() -> Arc<String> { __nm_konst(15693225334363273261u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_ke7383195", k_strata_kernel_ledger_post_in_4e9ada9d_u_ke7383195__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_ke77d1cde__nm_init() -> Arc<String> {
return Arc::new(String::from("unit "));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_ke77d1cde() -> Arc<String> { __nm_konst(11595792702925370052u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_ke77d1cde", k_strata_kernel_ledger_post_in_4e9ada9d_u_ke77d1cde__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kf1e7c42f__nm_init() -> Tstd_Option_3b775134 {
return Tstd_Option_3b775134 { v: Arc::new(__nm_Tstd_Option_3b775134::C0) };
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kf1e7c42f() -> Tstd_Option_3b775134 { __nm_konst(8941559249003749518u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_kf1e7c42f", k_strata_kernel_ledger_post_in_4e9ada9d_u_kf1e7c42f__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kf3ffaab3__nm_init() -> Arc<String> {
return Arc::new(String::from(" belongs to the expiry of credits"));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kf3ffaab3() -> Arc<String> { __nm_konst(192436775059553812u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_kf3ffaab3", k_strata_kernel_ledger_post_in_4e9ada9d_u_kf3ffaab3__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kf7936ba6__nm_init() -> Arc<String> {
return Arc::new(String::from("the credits of this "));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kf7936ba6() -> Arc<String> { __nm_konst(6238713183395015097u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_kf7936ba6", k_strata_kernel_ledger_post_in_4e9ada9d_u_kf7936ba6__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kf9afd2ce__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C16) };
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kf9afd2ce() -> Tstrata_types_ErrorKind { __nm_konst(11932421350523419108u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_kf9afd2ce", k_strata_kernel_ledger_post_in_4e9ada9d_u_kf9afd2ce__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kfd76f70d__nm_init() -> Big {
return __nm_blit("18446744073709551615");
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kfd76f70d() -> Big { __nm_konst(14074340449448356758u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_kfd76f70d", k_strata_kernel_ledger_post_in_4e9ada9d_u_kfd76f70d__nm_init) }

fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kfe6ed460__nm_init() -> Arc<String> {
return Arc::new(String::from(" of the account, balance "));
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_kfe6ed460() -> Arc<String> { __nm_konst(9161820398524867563u64, "k_strata_kernel_ledger_post_in_4e9ada9d_u_kfe6ed460", k_strata_kernel_ledger_post_in_4e9ada9d_u_kfe6ed460__nm_init) }

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_l_496(mut cp_497: Tstd_Option_ddb9eb7d, mut cp_499: Tstrata_types_Timestamp, mut cp_503: u8, mut cp_505: i64, mut a0: Tstrata_types_LedgerPeriod) -> Tstrata_types_LedgerPeriodTotal {
let mut r_500: u64;
let mut x_501: u64;
let mut t_502: Tstrata_types_Timestamp;
let mut r_511: u64;
{ let __nm_s = cp_497;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_500 = 0u64;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
let mut v_498: Tstrata_types_LedgerAccount;
v_498 = __f0;
r_500 = k_strata_kernel_ledger_credits_in_7f81ee2b_u(v_498, a0.clone(), cp_499.clone());
}
_ => {
__nm_trap();
}
}
}
x_501 = r_500;
t_502 = k_strata_kernel_ledger_period_start_7e1c52fb_u(a0.clone(), cp_499);
if (cp_503) != 0 {
let mut t_504: Big;
let mut t_506: Big;
let mut x_507: Big;
let mut t_508: Big;
let mut t_509: u8;
let mut r_510: Big;
t_504 = __nm_bofu(((x_501) as u128));
t_506 = __nm_bofs(((cp_505) as i128));
x_507 = __nm_badd(t_504, t_506);
t_508 = k_strata_kernel_ledger_post_in_4e9ada9d_u_kfd76f70d();
t_509 = __nm_blt(t_508, x_507.clone());
if (t_509) != 0 {
r_510 = k_strata_kernel_ledger_post_in_4e9ada9d_u_kfd76f70d();
} else {
r_510 = x_507;
}
if (((__nm_blt(r_510.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), r_510.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.post_in", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
r_511 = ((__nm_btos(r_510)) as u64);
} else {
r_511 = x_501;
}
return Tstrata_types_LedgerPeriodTotal { f_0: a0, f_1: t_502, f_2: r_511 };
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_o0(mut a2: Tstrata_types_LedgerPostingRequest, mut v_4: Tstrata_types_TenantState, mut a4: Tstrata_types_Context, mut a1: Arc<Vec<Tstrata_types_DeltaOp>>, mut a0: Tstrata_types_State, mut a3: Tstd_Option_ac72a09a) -> Tstrata_types_Result_e2eba7b7 {
let mut x_5: Arc<String>;
let mut x_6: i64;
let mut x_7: Arc<Vec<Tstrata_types_Check>>;
let mut t_8: u8;
let mut t_9: u8;
let mut r_607: Tstrata_types_Result_e2eba7b7;
let mut r_608: Tstrata_types_Result_e2eba7b7;
x_5 = k_strata_kernel_ledger_scope_text_dc8db58d(a2.f_6.clone());
x_6 = a2.f_2.f_0.clone();
x_7 = k_strata_kernel_ledger_post_in_4e9ada9d_u_kb645df90();
t_8 = k_strata_kernel_ledger_unit_declared_32f837ff_u(v_4.f_5.clone(), a2.f_1.clone());
t_9 = ((t_8) ^ (1u8));
if (t_9) != 0 {
let mut t_10: Tstrata_types_ErrorKind;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Tstrata_types_DomainError;
t_10 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k3c4fee3b();
t_11 = k_strata_kernel_ledger_post_in_4e9ada9d_u_kd4e81f0e();
t_12 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k91b0e171();
t_13 = a2.f_1.f_0;
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = k_strata_kernel_ledger_refused_831dfb7b_u(x_7, t_10, t_11, t_14);
r_607 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(t_15)) };
} else {
r_607 = k_strata_kernel_ledger_post_in_4e9ada9d_u_o1(a2, x_7, v_4, a4, x_6, x_5, a1, a0, a3);
}
r_608 = r_607;
return r_608;
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_o1(mut a2: Tstrata_types_LedgerPostingRequest, mut x_7: Arc<Vec<Tstrata_types_Check>>, mut v_4: Tstrata_types_TenantState, mut a4: Tstrata_types_Context, mut x_6: i64, mut x_5: Arc<String>, mut a1: Arc<Vec<Tstrata_types_DeltaOp>>, mut a0: Tstrata_types_State, mut a3: Tstd_Option_ac72a09a) -> Tstrata_types_Result_e2eba7b7 {
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Tstrata_types_Check;
let mut x_23: Arc<Vec<Tstrata_types_Check>>;
let mut r_43: Tstd_Option_6699705b;
let mut x_44: Tstd_Option_6699705b;
let mut r_606: Tstrata_types_Result_e2eba7b7;
let mut r_607: Tstrata_types_Result_e2eba7b7;
t_16 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k0281bdb8();
t_17 = k_strata_kernel_ledger_post_in_4e9ada9d_u_ke77d1cde();
t_18 = a2.f_1.f_0.clone();
t_19 = __nm_cat(t_17, &*{t_18});
t_20 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k17bef898();
t_21 = __nm_cat(t_19, &*{t_20});
t_22 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_16, t_21);
x_23 = { let mut __t = x_7; let __v = t_22; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
{ let __nm_s = a2.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
let mut v_24: Tstrata_types_PrincipalId;
v_24 = __f0.clone();
r_43 = k_strata_kernel_ledger_post_in_4e9ada9d_u_o2(v_4.clone(), v_24, x_23.clone());
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
let mut v_34: Tstrata_types_LedgerPoolName;
let mut t_35: u8;
let mut t_36: u8;
let mut r_42: Tstd_Option_6699705b;
v_34 = __f0.clone();
t_35 = k_strata_kernel_ledger_pool_declared_83f7135b_u(v_4.f_5.clone(), v_34.clone());
t_36 = ((t_35) ^ (1u8));
if (t_36) != 0 {
let mut t_37: Tstrata_types_ErrorKind;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Tstrata_types_DomainError;
t_37 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k3c4fee3b();
t_38 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k2ae472e3();
t_39 = k_strata_kernel_ledger_post_in_4e9ada9d_u_kcca7246f();
t_40 = __nm_cat(t_39, &*{v_34.f_0});
t_41 = k_strata_kernel_ledger_refused_831dfb7b_u(x_23.clone(), t_37, t_38, t_40);
r_42 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_41)) };
} else {
r_42 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k8f1bf8fd();
}
r_43 = r_42;
}
_ => {
__nm_trap();
}
}
}
x_44 = r_43;
{ let __nm_s = x_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
r_606 = k_strata_kernel_ledger_post_in_4e9ada9d_u_o3(x_23, a2, a4, x_6, x_5, v_4, a1, a0, a3);
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
let mut v_605: Tstrata_types_DomainError;
v_605 = __f0;
r_606 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(v_605)) };
}
_ => {
__nm_trap();
}
}
}
r_607 = r_606;
return r_607;
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_o10(mut x_5: Arc<String>, mut x_84: Arc<Vec<Tstrata_types_Check>>, mut v_4: Tstrata_types_TenantState, mut a2: Tstrata_types_LedgerPostingRequest, mut a1: Arc<Vec<Tstrata_types_DeltaOp>>, mut a0: Tstrata_types_State, mut a3: Tstd_Option_ac72a09a, mut x_6: i64, mut a4: Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7 {
let mut t_154: Big;
let mut t_155: Big;
let mut t_156: u8;
let mut r_598: Tstrata_types_Result_e2eba7b7;
let mut r_599: Tstrata_types_Result_e2eba7b7;
t_154 = k_strata_kernel_limits_MAX_LEDGER_SCOPE_BY_939cca11(0u8);
t_155 = __nm_bofu(((__nm_sblen(&*{x_5.clone()})) as u128));
t_156 = __nm_blt(t_154, t_155);
if (t_156) != 0 {
let mut t_157: Tstrata_types_ErrorKind;
let mut t_158: Arc<String>;
let mut t_159: Arc<String>;
let mut t_160: Big;
let mut t_161: Arc<String>;
let mut t_162: Arc<String>;
let mut t_163: Arc<String>;
let mut t_164: Arc<String>;
let mut t_165: Tstrata_types_DomainError;
t_157 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k15cdc7a1();
t_158 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k117fcc3f();
t_159 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k3c070b6b();
t_160 = k_strata_kernel_limits_MAX_LEDGER_SCOPE_BY_939cca11(0u8);
t_161 = __nm_bdec(t_160);
t_162 = __nm_cat(t_159, &*{t_161});
t_163 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k7093dab2();
t_164 = __nm_cat(t_162, &*{t_163});
t_165 = k_strata_kernel_ledger_refused_831dfb7b_u(x_84, t_157, t_158, t_164);
r_598 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(t_165)) };
} else {
r_598 = k_strata_kernel_ledger_post_in_4e9ada9d_u_o11(v_4, a2, x_5, a1, a0, a3, x_84, x_6, a4);
}
r_599 = r_598;
return r_599;
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_o11(mut v_4: Tstrata_types_TenantState, mut a2: Tstrata_types_LedgerPostingRequest, mut x_5: Arc<String>, mut a1: Arc<Vec<Tstrata_types_DeltaOp>>, mut a0: Tstrata_types_State, mut a3: Tstd_Option_ac72a09a, mut x_84: Arc<Vec<Tstrata_types_Check>>, mut x_6: i64, mut a4: Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7 {
let mut x_166: Tstrata_types_LedgerAccountId;
let mut t_167: Tstd_Option_ddb9eb7d;
let mut t_168: Tstd_Option_ddb9eb7d;
let mut t_170: u64;
let mut t_171: u64;
let mut x_198: Tstd_Option_ddb9eb7d;
let mut r_207: Tstrata_types_Result_480696e4;
let mut r_597: Tstrata_types_Result_e2eba7b7;
let mut r_598: Tstrata_types_Result_e2eba7b7;
x_166 = k_strata_kernel_ledger_account_id_baae09fe_u(v_4.f_0.clone(), a2.f_0.clone(), a2.f_1.clone(), x_5.clone());
t_167 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k55606f0a();
t_168 = t_167;
t_170 = 0u64;
t_171 = (a1.len() as u64);
'l_L_172: loop {
__nm_tick("strata.kernel.ledger.post_in");
let mut t_169: Tstrata_types_DeltaOp;
let mut r_197: Tstd_Option_ddb9eb7d;
if ((((t_170) >= (t_171)) as u8)) != 0 {
break 'l_L_172;
} else {
}
t_169 = a1[__nm_ix(t_170)].clone();
{ let __nm_s = t_169;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
let mut v_186: Tstrata_types_LedgerDelta;
let mut r_195: Tstd_Option_ddb9eb7d;
v_186 = __f0;
{ let __nm_s = v_186;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerDelta::C0(__f0) => {
let mut v_187: Tstrata_types_LedgerAccount;
let mut t_188: u8;
let mut r_189: Tstd_Option_ddb9eb7d;
v_187 = __f0;
t_188 = k_strata_types_LedgerAccountId_eq_9271b7db_u(v_187.f_0.clone(), x_166.clone());
if (t_188) != 0 {
r_189 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C1(v_187)) };
} else {
r_189 = t_168;
}
r_195 = r_189;
}
_ => {
r_195 = t_168;
}
}
}
r_197 = r_195;
}
_ => {
r_197 = t_168;
}
}
}
t_168 = r_197;
t_170 = (t_170).wrapping_add(1u64);
}
x_198 = t_168;
{ let __nm_s = x_198;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ddb9eb7d::C0 => {
let mut t_199: Tstrata_types_LedgerNeed;
let mut t_200: Tstrata_types_Result_bf6b37d9;
let mut r_204: Tstrata_types_Result_480696e4;
t_199 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(x_166.clone())) };
t_200 = k_strata_kernel_ledger_require_9c7d9cc1_u(a0.clone(), t_199);
{ let __nm_s = t_200;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_202: Tstd_Option_ddb9eb7d;
t_202 = k_strata_kernel_ledger_header_1054e0dd_u(v_4.clone(), x_166.clone());
r_204 = Tstrata_types_Result_480696e4 { v: Arc::new(__nm_Tstrata_types_Result_480696e4::C0(t_202)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_203: Tstrata_types_DomainError;
v_203 = __f0;
r_204 = Tstrata_types_Result_480696e4 { v: Arc::new(__nm_Tstrata_types_Result_480696e4::C1(v_203)) };
}
_ => {
__nm_trap();
}
}
}
r_207 = r_204;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
let mut v_205: Tstrata_types_LedgerAccount;
let mut t_206: Tstd_Option_ddb9eb7d;
v_205 = __f0;
t_206 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C1(v_205)) };
r_207 = Tstrata_types_Result_480696e4 { v: Arc::new(__nm_Tstrata_types_Result_480696e4::C0(t_206)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_207;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_480696e4::C0(__f0) => {
let mut v_208: Tstd_Option_ddb9eb7d;
v_208 = __f0;
r_597 = k_strata_kernel_ledger_post_in_4e9ada9d_u_o12(v_208, a1, x_166, a2, a0, v_4, a3, x_84, x_6, x_5, a4);
}
__nm_Tstrata_types_Result_480696e4::C1(__f0) => {
let mut v_596: Tstrata_types_DomainError;
v_596 = __f0;
r_597 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(v_596)) };
}
_ => {
__nm_trap();
}
}
}
r_598 = r_597;
return r_598;
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_o12(mut v_208: Tstd_Option_ddb9eb7d, mut a1: Arc<Vec<Tstrata_types_DeltaOp>>, mut x_166: Tstrata_types_LedgerAccountId, mut a2: Tstrata_types_LedgerPostingRequest, mut a0: Tstrata_types_State, mut v_4: Tstrata_types_TenantState, mut a3: Tstd_Option_ac72a09a, mut x_84: Arc<Vec<Tstrata_types_Check>>, mut x_6: i64, mut x_5: Arc<String>, mut a4: Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7 {
let mut r_317: Tstrata_types_Result_edcafb61;
let mut r_595: Tstrata_types_Result_e2eba7b7;
let mut r_597: Tstrata_types_Result_e2eba7b7;
{ let __nm_s = v_208.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_317 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k25ed9bff();
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
let mut v_209: Tstrata_types_LedgerAccount;
v_209 = __f0.clone();
r_317 = k_strata_kernel_ledger_post_in_4e9ada9d_u_o13(a1, x_166.clone(), a2.clone(), v_209, a0.clone(), v_4.clone(), a3.clone(), x_84.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_317;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_edcafb61::C0(__f0) => {
let mut v_318: Tstd_Option_3b8476c3;
v_318 = __f0;
r_595 = k_strata_kernel_ledger_post_in_4e9ada9d_u_o17(v_318, a2, x_84, v_208, x_6, x_5, a0, v_4, a4, x_166, a3);
}
__nm_Tstrata_types_Result_edcafb61::C1(__f0) => {
let mut v_594: Tstrata_types_DomainError;
v_594 = __f0;
r_595 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(v_594)) };
}
_ => {
__nm_trap();
}
}
}
r_597 = r_595;
return r_597;
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_o13(mut a1: Arc<Vec<Tstrata_types_DeltaOp>>, mut x_166: Tstrata_types_LedgerAccountId, mut a2: Tstrata_types_LedgerPostingRequest, mut v_209: Tstrata_types_LedgerAccount, mut a0: Tstrata_types_State, mut v_4: Tstrata_types_TenantState, mut a3: Tstd_Option_ac72a09a, mut x_84: Arc<Vec<Tstrata_types_Check>>) -> Tstrata_types_Result_edcafb61 {
let mut t_210: Tstd_Option_7a827052;
let mut t_211: Tstd_Option_7a827052;
let mut t_213: u64;
let mut t_214: u64;
let mut r_265: Tstrata_types_Result_dbc2092e;
let mut r_316: Tstrata_types_Result_edcafb61;
let mut r_317: Tstrata_types_Result_edcafb61;
t_210 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k60631ca3();
t_211 = t_210;
t_213 = 0u64;
t_214 = (a1.len() as u64);
'l_L_215: loop {
__nm_tick("strata.kernel.ledger.post_in");
let mut t_212: Tstrata_types_DeltaOp;
let mut r_244: Tstd_Option_7a827052;
if ((((t_213) >= (t_214)) as u8)) != 0 {
break 'l_L_215;
} else {
}
t_212 = a1[__nm_ix(t_213)].clone();
{ let __nm_s = t_211.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7a827052::C0 => {
r_244 = k_strata_kernel_ledger_post_in_4e9ada9d_u_o14(t_212, x_166.clone(), a2.clone());
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
r_244 = t_211;
}
_ => {
__nm_trap();
}
}
}
t_211 = r_244;
t_213 = (t_213).wrapping_add(1u64);
}
{ let __nm_s = t_211;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7a827052::C0 => {
r_265 = k_strata_kernel_ledger_post_in_4e9ada9d_u_o15(v_209.clone(), x_166, a2.clone(), a0, v_4);
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
let mut v_263: Tstrata_types_LedgerEntry;
let mut t_264: Tstd_Option_7a827052;
v_263 = __f0;
t_264 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C1(v_263)) };
r_265 = Tstrata_types_Result_dbc2092e { v: Arc::new(__nm_Tstrata_types_Result_dbc2092e::C0(t_264)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_265;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_dbc2092e::C0(__f0) => {
let mut v_266: Tstd_Option_7a827052;
v_266 = __f0;
r_316 = k_strata_kernel_ledger_post_in_4e9ada9d_u_o16(v_266, a2, a3, v_209, x_84);
}
__nm_Tstrata_types_Result_dbc2092e::C1(__f0) => {
let mut v_315: Tstrata_types_DomainError;
v_315 = __f0;
r_316 = Tstrata_types_Result_edcafb61 { v: Arc::new(__nm_Tstrata_types_Result_edcafb61::C1(v_315)) };
}
_ => {
__nm_trap();
}
}
}
r_317 = r_316;
return r_317;
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_o14(mut t_212: Tstrata_types_DeltaOp, mut x_166: Tstrata_types_LedgerAccountId, mut a2: Tstrata_types_LedgerPostingRequest) -> Tstd_Option_7a827052 {
let mut r_242: Tstd_Option_7a827052;
let mut r_244: Tstd_Option_7a827052;
{ let __nm_s = t_212;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
let mut v_229: Tstrata_types_LedgerDelta;
let mut r_240: Tstd_Option_7a827052;
v_229 = __f0;
{ let __nm_s = v_229;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerDelta::C1(__f0) => {
let mut v_231: Tstrata_types_LedgerEntry;
let mut t_232: u8;
let mut t_233: u8;
let mut t_234: u8;
let mut r_235: Tstd_Option_7a827052;
v_231 = __f0;
t_232 = k_strata_types_LedgerAccountId_eq_9271b7db_u(v_231.f_0.clone(), x_166);
t_233 = __nm_seq(&*{v_231.f_3.clone()}, &*{a2.f_3});
t_234 = ((t_232) & (t_233));
if (t_234) != 0 {
r_235 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C1(v_231)) };
} else {
r_235 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k60631ca3();
}
r_240 = r_235;
}
_ => {
r_240 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k60631ca3();
}
}
}
r_242 = r_240;
}
_ => {
r_242 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k60631ca3();
}
}
}
r_244 = r_242;
return r_244;
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_o15(mut v_209: Tstrata_types_LedgerAccount, mut x_166: Tstrata_types_LedgerAccountId, mut a2: Tstrata_types_LedgerPostingRequest, mut a0: Tstrata_types_State, mut v_4: Tstrata_types_TenantState) -> Tstrata_types_Result_dbc2092e {
let mut t_245: u8;
let mut r_262: Tstrata_types_Result_dbc2092e;
let mut r_265: Tstrata_types_Result_dbc2092e;
t_245 = (((0u64) < (v_209.f_5)) as u8);
if (t_245) != 0 {
let mut t_246: Tstrata_types_LedgerNeed;
let mut t_247: Tstrata_types_Result_bf6b37d9;
let mut r_261: Tstrata_types_Result_dbc2092e;
t_246 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C1(x_166.clone(), a2.f_3.clone())) };
t_247 = k_strata_kernel_ledger_require_9c7d9cc1_u(a0, t_246);
{ let __nm_s = t_247;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_249: Arc<Vec<Tstrata_types_LedgerEntry>>;
let mut t_250: Tstd_Option_7a827052;
let mut t_251: Tstd_Option_7a827052;
let mut t_253: u64;
let mut t_254: u64;
t_249 = k_strata_kernel_ledger_loaded_entries_697cb0d4_u(v_4, x_166);
t_250 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k60631ca3();
t_251 = t_250;
t_253 = 0u64;
t_254 = (t_249.len() as u64);
'l_L_255: loop {
__nm_tick("strata.kernel.ledger.post_in");
let mut t_252: Tstrata_types_LedgerEntry;
let mut r_259: Tstd_Option_7a827052;
if ((((t_253) >= (t_254)) as u8)) != 0 {
break 'l_L_255;
} else {
}
t_252 = t_249[__nm_ix(t_253)].clone();
{ let __nm_s = t_251.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7a827052::C0 => {
let mut t_256: u8;
let mut r_257: Tstd_Option_7a827052;
t_256 = __nm_seq(&*{t_252.f_3.clone()}, &*{a2.f_3.clone()});
if (t_256) != 0 {
r_257 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C1(t_252)) };
} else {
r_257 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k60631ca3();
}
r_259 = r_257;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
r_259 = t_251;
}
_ => {
__nm_trap();
}
}
}
t_251 = r_259;
t_253 = (t_253).wrapping_add(1u64);
}
r_261 = Tstrata_types_Result_dbc2092e { v: Arc::new(__nm_Tstrata_types_Result_dbc2092e::C0(t_251)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_260: Tstrata_types_DomainError;
v_260 = __f0;
r_261 = Tstrata_types_Result_dbc2092e { v: Arc::new(__nm_Tstrata_types_Result_dbc2092e::C1(v_260)) };
}
_ => {
__nm_trap();
}
}
}
r_262 = r_261;
} else {
r_262 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k865a553a();
}
r_265 = r_262;
return r_265;
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_o16(mut v_266: Tstd_Option_7a827052, mut a2: Tstrata_types_LedgerPostingRequest, mut a3: Tstd_Option_ac72a09a, mut v_209: Tstrata_types_LedgerAccount, mut x_84: Arc<Vec<Tstrata_types_Check>>) -> Tstrata_types_Result_edcafb61 {
let mut r_314: Tstrata_types_Result_edcafb61;
let mut r_316: Tstrata_types_Result_edcafb61;
{ let __nm_s = v_266;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7a827052::C0 => {
r_314 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k25ed9bff();
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
let mut v_267: Tstrata_types_LedgerEntry;
let mut t_268: u8;
let mut t_269: u8;
let mut r_275: u8;
let mut r_281: u8;
let mut t_282: u8;
let mut t_283: u8;
let mut t_284: u8;
let mut r_313: Tstrata_types_Result_edcafb61;
v_267 = __f0;
t_268 = k_strata_types_LedgerAmount_eq_b318c94e_u(v_267.f_2.clone(), a2.f_2);
t_269 = __nm_seq(&*{v_267.f_4.clone()}, &*{a2.f_4});
{ let __nm_s = v_267.f_7.clone();
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
let mut r_271: u8;
{ let __nm_s = a2.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_271 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
r_271 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_275 = r_271;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
let mut v_272: u64;
let mut r_274: u8;
v_272 = __f0.clone();
{ let __nm_s = a2.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_274 = 0u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
let mut v_273: u64;
v_273 = __f0;
r_274 = (((v_272) == (v_273)) as u8);
}
_ => {
__nm_trap();
}
}
}
r_275 = r_274;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = v_267.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut r_277: u8;
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_277 = 1u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_277 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_281 = r_277;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_278: Arc<String>;
let mut r_280: u8;
v_278 = __f0.clone();
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_280 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_279: Arc<String>;
v_279 = __f0;
r_280 = __nm_seq(&*{v_278}, &*{v_279});
}
_ => {
__nm_trap();
}
}
}
r_281 = r_280;
}
_ => {
__nm_trap();
}
}
}
t_282 = ((r_275) & (r_281));
t_283 = ((t_269) & (t_282));
t_284 = ((t_268) & (t_283));
if (t_284) != 0 {
let mut t_285: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_286: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_287: Tstrata_types_LedgerBalance;
let mut t_288: Tstrata_types_LedgerPostingResult;
let mut t_289: Arc<String>;
let mut t_290: Arc<String>;
let mut t_291: Arc<String>;
let mut t_292: Arc<String>;
let mut t_293: Arc<String>;
let mut t_294: Big;
let mut t_295: Arc<String>;
let mut t_296: Arc<String>;
let mut t_297: Tstrata_types_Check;
let mut t_298: Arc<Vec<Tstrata_types_Check>>;
let mut t_299: Tstrata_kernel_ledger_Posted;
let mut t_300: Tstd_Option_3b8476c3;
t_285 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k0bd42b6c();
t_286 = k_strata_kernel_ledger_post_in_4e9ada9d_u_kd4fe7a5a();
t_287 = k_strata_kernel_ledger_balance_of_39f03729(v_209);
t_288 = Tstrata_types_LedgerPostingResult { f_0: v_267.clone(), f_1: t_287, f_2: 1u8 };
t_289 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k759c2365();
t_290 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k91c51cd2();
t_291 = __nm_cat(t_290, &*{a2.f_3});
t_292 = k_strata_kernel_ledger_post_in_4e9ada9d_u_kaef96229();
t_293 = __nm_cat(t_291, &*{t_292});
t_294 = __nm_bofu(((v_267.f_1) as u128));
t_295 = __nm_bdec(t_294);
t_296 = __nm_cat(t_293, &*{t_295});
t_297 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_289, t_296);
t_298 = { let mut __t = x_84; let __v = t_297; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
t_299 = Tstrata_kernel_ledger_Posted { f_0: t_285, f_1: t_286, f_2: t_288, f_3: t_298 };
t_300 = Tstd_Option_3b8476c3 { v: Arc::new(__nm_Tstd_Option_3b8476c3::C1(t_299)) };
r_313 = Tstrata_types_Result_edcafb61 { v: Arc::new(__nm_Tstrata_types_Result_edcafb61::C0(t_300)) };
} else {
let mut t_301: Tstrata_types_ErrorKind;
let mut t_302: Arc<String>;
let mut t_303: Arc<String>;
let mut t_304: Arc<String>;
let mut t_305: Arc<String>;
let mut t_306: Arc<String>;
let mut t_307: Big;
let mut t_308: Arc<String>;
let mut t_309: Arc<String>;
let mut t_310: Arc<String>;
let mut t_311: Arc<String>;
let mut t_312: Tstrata_types_DomainError;
t_301 = k_strata_kernel_ledger_post_in_4e9ada9d_u_kf9afd2ce();
t_302 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k257f162d();
t_303 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k91c51cd2();
t_304 = __nm_cat(t_303, &*{a2.f_3});
t_305 = k_strata_kernel_ledger_post_in_4e9ada9d_u_kaef96229();
t_306 = __nm_cat(t_304, &*{t_305});
t_307 = __nm_bofu(((v_267.f_1) as u128));
t_308 = __nm_bdec(t_307);
t_309 = __nm_cat(t_306, &*{t_308});
t_310 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k379ac1ae();
t_311 = __nm_cat(t_309, &*{t_310});
t_312 = k_strata_kernel_ledger_refused_831dfb7b_u(x_84, t_301, t_302, t_311);
r_313 = Tstrata_types_Result_edcafb61 { v: Arc::new(__nm_Tstrata_types_Result_edcafb61::C1(t_312)) };
}
r_314 = r_313;
}
_ => {
__nm_trap();
}
}
}
r_316 = r_314;
return r_316;
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_o17(mut v_318: Tstd_Option_3b8476c3, mut a2: Tstrata_types_LedgerPostingRequest, mut x_84: Arc<Vec<Tstrata_types_Check>>, mut v_208: Tstd_Option_ddb9eb7d, mut x_6: i64, mut x_5: Arc<String>, mut a0: Tstrata_types_State, mut v_4: Tstrata_types_TenantState, mut a4: Tstrata_types_Context, mut x_166: Tstrata_types_LedgerAccountId, mut a3: Tstd_Option_ac72a09a) -> Tstrata_types_Result_e2eba7b7 {
let mut r_593: Tstrata_types_Result_e2eba7b7;
let mut r_595: Tstrata_types_Result_e2eba7b7;
{ let __nm_s = v_318;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3b8476c3::C0 => {
r_593 = k_strata_kernel_ledger_post_in_4e9ada9d_u_o18(a2, x_84, v_208, x_6, x_5, a0, v_4, a4, x_166, a3);
}
__nm_Tstd_Option_3b8476c3::C1(__f0) => {
let mut v_592: Tstrata_kernel_ledger_Posted;
v_592 = __f0;
r_593 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C0(v_592)) };
}
_ => {
__nm_trap();
}
}
}
r_595 = r_593;
return r_595;
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_o18(mut a2: Tstrata_types_LedgerPostingRequest, mut x_84: Arc<Vec<Tstrata_types_Check>>, mut v_208: Tstd_Option_ddb9eb7d, mut x_6: i64, mut x_5: Arc<String>, mut a0: Tstrata_types_State, mut v_4: Tstrata_types_TenantState, mut a4: Tstrata_types_Context, mut x_166: Tstrata_types_LedgerAccountId, mut a3: Tstd_Option_ac72a09a) -> Tstrata_types_Result_e2eba7b7 {
let mut t_319: Arc<String>;
let mut t_320: Arc<String>;
let mut t_321: Arc<String>;
let mut t_322: Arc<String>;
let mut t_323: Arc<String>;
let mut t_324: Tstrata_types_Check;
let mut x_325: Arc<Vec<Tstrata_types_Check>>;
let mut r_327: i64;
let mut x_328: i64;
let mut r_330: u64;
let mut x_331: u64;
let mut r_344: Tstd_Option_6699705b;
let mut x_345: Tstd_Option_6699705b;
let mut r_591: Tstrata_types_Result_e2eba7b7;
let mut r_593: Tstrata_types_Result_e2eba7b7;
t_319 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k759c2365();
t_320 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k91c51cd2();
t_321 = __nm_cat(t_320, &*{a2.f_3.clone()});
t_322 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k5fb28167();
t_323 = __nm_cat(t_321, &*{t_322});
t_324 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_319, t_323);
x_325 = { let mut __t = x_84; let __v = t_324; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
{ let __nm_s = v_208.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_327 = (0u64 as i64);
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
let mut v_326: Tstrata_types_LedgerAccount;
v_326 = __f0.clone();
r_327 = v_326.f_4.f_0;
}
_ => {
__nm_trap();
}
}
}
x_328 = r_327;
{ let __nm_s = v_208.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_330 = 0u64;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
let mut v_329: Tstrata_types_LedgerAccount;
v_329 = __f0.clone();
r_330 = v_329.f_5;
}
_ => {
__nm_trap();
}
}
}
x_331 = r_330;
{ let __nm_s = a2.f_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_344 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k8f1bf8fd();
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
let mut v_332: u64;
v_332 = __f0.clone();
r_344 = k_strata_kernel_ledger_post_in_4e9ada9d_u_o19(v_332, x_331, x_325.clone());
}
_ => {
__nm_trap();
}
}
}
x_345 = r_344;
{ let __nm_s = x_345;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
r_591 = k_strata_kernel_ledger_post_in_4e9ada9d_u_o20(x_328, x_6, x_325, x_5, a2, a0, v_4, v_208, a4, x_331, x_166, a3);
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
let mut v_590: Tstrata_types_DomainError;
v_590 = __f0;
r_591 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(v_590)) };
}
_ => {
__nm_trap();
}
}
}
r_593 = r_591;
return r_593;
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_o19(mut v_332: u64, mut x_331: u64, mut x_325: Arc<Vec<Tstrata_types_Check>>) -> Tstd_Option_6699705b {
let mut t_333: u8;
let mut t_334: u8;
let mut t_335: u8;
let mut r_343: Tstd_Option_6699705b;
let mut r_344: Tstd_Option_6699705b;
t_333 = (((v_332) == (0u64)) as u8);
t_334 = (((x_331) < (v_332)) as u8);
t_335 = ((t_333) | (t_334));
if (t_335) != 0 {
let mut t_336: Tstrata_types_ErrorKind;
let mut t_337: Arc<String>;
let mut t_338: Arc<String>;
let mut t_339: Big;
let mut t_340: Arc<String>;
let mut t_341: Arc<String>;
let mut t_342: Tstrata_types_DomainError;
t_336 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k15cdc7a1();
t_337 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k931e9a40();
t_338 = k_strata_kernel_ledger_post_in_4e9ada9d_u_kc641c081();
t_339 = __nm_bofu(((v_332) as u128));
t_340 = __nm_bdec(t_339);
t_341 = __nm_cat(t_338, &*{t_340});
t_342 = k_strata_kernel_ledger_refused_831dfb7b_u(x_325, t_336, t_337, t_341);
r_343 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_342)) };
} else {
r_343 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k8f1bf8fd();
}
r_344 = r_343;
return r_344;
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_o2(mut v_4: Tstrata_types_TenantState, mut v_24: Tstrata_types_PrincipalId, mut x_23: Arc<Vec<Tstrata_types_Check>>) -> Tstd_Option_6699705b {
let mut t_25: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_26: u8;
let mut t_27: u8;
let mut r_33: Tstd_Option_6699705b;
let mut r_43: Tstd_Option_6699705b;
t_25 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_26 = k_std_map_has_364f4ccb_u(t_25, v_4.f_6, v_24.clone());
t_27 = ((t_26) ^ (1u8));
if (t_27) != 0 {
let mut t_28: Tstrata_types_ErrorKind;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Tstrata_types_DomainError;
t_28 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k3c4fee3b();
t_29 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k2ae472e3();
t_30 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k29ebde19();
t_31 = __nm_cat(t_30, &*{v_24.f_0});
t_32 = k_strata_kernel_ledger_refused_831dfb7b_u(x_23, t_28, t_29, t_31);
r_33 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_32)) };
} else {
r_33 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k8f1bf8fd();
}
r_43 = r_33;
return r_43;
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_o20(mut x_328: i64, mut x_6: i64, mut x_325: Arc<Vec<Tstrata_types_Check>>, mut x_5: Arc<String>, mut a2: Tstrata_types_LedgerPostingRequest, mut a0: Tstrata_types_State, mut v_4: Tstrata_types_TenantState, mut v_208: Tstd_Option_ddb9eb7d, mut a4: Tstrata_types_Context, mut x_331: u64, mut x_166: Tstrata_types_LedgerAccountId, mut a3: Tstd_Option_ac72a09a) -> Tstrata_types_Result_e2eba7b7 {
let mut t_346: Big;
let mut t_347: Big;
let mut x_348: Big;
let mut t_349: i64;
let mut t_350: Big;
let mut t_351: u8;
let mut t_352: Big;
let mut t_353: i64;
let mut t_354: Big;
let mut t_355: Big;
let mut t_356: u8;
let mut t_357: u8;
let mut r_589: Tstrata_types_Result_e2eba7b7;
let mut r_591: Tstrata_types_Result_e2eba7b7;
t_346 = __nm_bofs(((x_328) as i128));
t_347 = __nm_bofs(((x_6) as i128));
x_348 = __nm_badd(t_346, t_347);
t_349 = k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(0u8);
t_350 = __nm_bofs(((t_349) as i128));
t_351 = __nm_blt(t_350, x_348.clone());
t_352 = Big::S(0i64);
t_353 = k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(0u8);
t_354 = __nm_bofs(((t_353) as i128));
t_355 = __nm_bsub(t_352, t_354);
t_356 = __nm_blt(x_348.clone(), t_355);
t_357 = ((t_351) | (t_356));
if (t_357) != 0 {
r_589 = k_strata_kernel_ledger_post_in_4e9ada9d_u_o21(x_325);
} else {
r_589 = k_strata_kernel_ledger_post_in_4e9ada9d_u_o22(x_348, x_5, a2, a0, v_4, x_325, x_328, x_6, v_208, a4, x_331, x_166, a3);
}
r_591 = r_589;
return r_591;
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_o21(mut x_325: Arc<Vec<Tstrata_types_Check>>) -> Tstrata_types_Result_e2eba7b7 {
let mut t_358: Tstrata_types_ErrorKind;
let mut t_359: Arc<String>;
let mut t_360: Arc<String>;
let mut t_361: i64;
let mut t_362: Big;
let mut t_363: Arc<String>;
let mut t_364: Arc<String>;
let mut t_365: Arc<String>;
let mut t_366: Arc<String>;
let mut t_367: i64;
let mut t_368: Big;
let mut t_369: Arc<String>;
let mut t_370: Arc<String>;
let mut t_371: Tstrata_types_DomainError;
let mut r_589: Tstrata_types_Result_e2eba7b7;
t_358 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k15cdc7a1();
t_359 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k3169cdf4();
t_360 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k5513e078();
t_361 = k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(0u8);
t_362 = __nm_bofs(((t_361) as i128));
t_363 = __nm_bdec(t_362);
t_364 = __nm_cat(t_360, &*{t_363});
t_365 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k140a525c();
t_366 = __nm_cat(t_364, &*{t_365});
t_367 = k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(0u8);
t_368 = __nm_bofs(((t_367) as i128));
t_369 = __nm_bdec(t_368);
t_370 = __nm_cat(t_366, &*{t_369});
t_371 = k_strata_kernel_ledger_refused_831dfb7b_u(x_325, t_358, t_359, t_370);
r_589 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(t_371)) };
return r_589;
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_o22(mut x_348: Big, mut x_5: Arc<String>, mut a2: Tstrata_types_LedgerPostingRequest, mut a0: Tstrata_types_State, mut v_4: Tstrata_types_TenantState, mut x_325: Arc<Vec<Tstrata_types_Check>>, mut x_328: i64, mut x_6: i64, mut v_208: Tstd_Option_ddb9eb7d, mut a4: Tstrata_types_Context, mut x_331: u64, mut x_166: Tstrata_types_LedgerAccountId, mut a3: Tstd_Option_ac72a09a) -> Tstrata_types_Result_e2eba7b7 {
let mut x_372: i64;
let mut t_373: Tstrata_types_LedgerScope;
let mut t_374: Tstrata_types_LedgerNeed;
let mut t_375: Tstrata_types_Result_bf6b37d9;
let mut r_588: Tstrata_types_Result_e2eba7b7;
let mut r_589: Tstrata_types_Result_e2eba7b7;
if (((__nm_blt(x_348.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_348.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.post_in", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
x_372 = ((__nm_btos(x_348)) as i64);
t_373 = k_strata_kernel_ledger_scope_value_6b18bec3(x_5.clone());
t_374 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C6(a2.f_0.clone(), a2.f_1.clone(), t_373)) };
t_375 = k_strata_kernel_ledger_require_9c7d9cc1_u(a0, t_374);
{ let __nm_s = t_375;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_588 = k_strata_kernel_ledger_post_in_4e9ada9d_u_o23(v_4, a2, x_5, x_325, x_372, x_328, x_6, v_208, a4, x_331, x_166, a3);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_587: Tstrata_types_DomainError;
v_587 = __f0;
r_588 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(v_587)) };
}
_ => {
__nm_trap();
}
}
}
r_589 = r_588;
return r_589;
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_o23(mut v_4: Tstrata_types_TenantState, mut a2: Tstrata_types_LedgerPostingRequest, mut x_5: Arc<String>, mut x_325: Arc<Vec<Tstrata_types_Check>>, mut x_372: i64, mut x_328: i64, mut x_6: i64, mut v_208: Tstd_Option_ddb9eb7d, mut a4: Tstrata_types_Context, mut x_331: u64, mut x_166: Tstrata_types_LedgerAccountId, mut a3: Tstd_Option_ac72a09a) -> Tstrata_types_Result_e2eba7b7 {
let mut t_377: Tstd_Option_93418ad5;
let mut x_378: Tstrata_kernel_ledger_Limits;
let mut r_409: Tstrata_types_Result_c7820ccb;
let mut r_586: Tstrata_types_Result_e2eba7b7;
let mut r_588: Tstrata_types_Result_e2eba7b7;
t_377 = k_strata_kernel_ledger_account_limit_3c970318_u(v_4.clone(), a2.f_0.clone(), a2.f_1.clone(), x_5.clone());
x_378 = k_strata_kernel_ledger_limits_of_63a1b83b_u(v_4.f_5.clone(), t_377, a2.f_1.clone());
{ let __nm_s = x_378.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_960e8fd3::C0 => {
r_409 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(x_325)) };
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
let mut v_379: i64;
v_379 = __f0.clone();
r_409 = k_strata_kernel_ledger_post_in_4e9ada9d_u_o24(x_372, v_379, x_328, x_6, x_325);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_409;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c7820ccb::C0(__f0) => {
let mut v_410: Arc<Vec<Tstrata_types_Check>>;
v_410 = __f0;
r_586 = k_strata_kernel_ledger_post_in_4e9ada9d_u_o25(x_378, v_410, x_372, x_328, x_6, a2, v_208, a4, v_4, x_331, x_166, a3, x_5);
}
__nm_Tstrata_types_Result_c7820ccb::C1(__f0) => {
let mut v_585: Tstrata_types_DomainError;
v_585 = __f0;
r_586 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(v_585)) };
}
_ => {
__nm_trap();
}
}
}
r_588 = r_586;
return r_588;
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_o24(mut x_372: i64, mut v_379: i64, mut x_328: i64, mut x_6: i64, mut x_325: Arc<Vec<Tstrata_types_Check>>) -> Tstrata_types_Result_c7820ccb {
let mut t_380: u8;
let mut t_381: u8;
let mut t_382: u8;
let mut t_383: u8;
let mut t_384: u8;
let mut t_385: u8;
let mut r_408: Tstrata_types_Result_c7820ccb;
let mut r_409: Tstrata_types_Result_c7820ccb;
t_380 = (((x_372) < (v_379)) as u8);
t_381 = (((x_328) < (v_379)) as u8);
t_382 = (((x_6) > ((0u64 as i64))) as u8);
t_383 = ((t_381) & (t_382));
t_384 = ((t_383) ^ (1u8));
t_385 = ((t_380) & (t_384));
if (t_385) != 0 {
let mut t_386: Tstrata_types_ErrorKind;
let mut t_387: Arc<String>;
let mut t_388: Arc<String>;
let mut t_389: Big;
let mut t_390: Arc<String>;
let mut t_391: Arc<String>;
let mut t_392: Arc<String>;
let mut t_393: Arc<String>;
let mut t_394: Big;
let mut t_395: Arc<String>;
let mut t_396: Arc<String>;
let mut t_397: Tstrata_types_DomainError;
t_386 = k_strata_kernel_ledger_post_in_4e9ada9d_u_kab18f89a();
t_387 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k50b4f4f4();
t_388 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k968173b5();
t_389 = __nm_bofs(((x_372) as i128));
t_390 = __nm_bdec(t_389);
t_391 = __nm_cat(t_388, &*{t_390});
t_392 = k_strata_kernel_ledger_post_in_4e9ada9d_u_ke6dc3acf();
t_393 = __nm_cat(t_391, &*{t_392});
t_394 = __nm_bofs(((v_379) as i128));
t_395 = __nm_bdec(t_394);
t_396 = __nm_cat(t_393, &*{t_395});
t_397 = k_strata_kernel_ledger_refused_831dfb7b_u(x_325, t_386, t_387, t_396);
r_408 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_397)) };
} else {
let mut t_398: Arc<String>;
let mut t_399: Big;
let mut t_400: Arc<String>;
let mut t_401: Arc<String>;
let mut t_402: Arc<String>;
let mut t_403: Big;
let mut t_404: Arc<String>;
let mut t_405: Arc<String>;
let mut t_406: Tstrata_types_Check;
let mut t_407: Arc<Vec<Tstrata_types_Check>>;
t_398 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k058d2fda();
t_399 = __nm_bofs(((x_372) as i128));
t_400 = __nm_bdec(t_399);
t_401 = k_strata_kernel_ledger_post_in_4e9ada9d_u_kdef137ff();
t_402 = __nm_cat(t_400, &*{t_401});
t_403 = __nm_bofs(((v_379) as i128));
t_404 = __nm_bdec(t_403);
t_405 = __nm_cat(t_402, &*{t_404});
t_406 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_398, t_405);
t_407 = { let mut __t = x_325; let __v = t_406; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
r_408 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(t_407)) };
}
r_409 = r_408;
return r_409;
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_o25(mut x_378: Tstrata_kernel_ledger_Limits, mut v_410: Arc<Vec<Tstrata_types_Check>>, mut x_372: i64, mut x_328: i64, mut x_6: i64, mut a2: Tstrata_types_LedgerPostingRequest, mut v_208: Tstd_Option_ddb9eb7d, mut a4: Tstrata_types_Context, mut v_4: Tstrata_types_TenantState, mut x_331: u64, mut x_166: Tstrata_types_LedgerAccountId, mut a3: Tstd_Option_ac72a09a, mut x_5: Arc<String>) -> Tstrata_types_Result_e2eba7b7 {
let mut r_441: Tstrata_types_Result_c7820ccb;
let mut r_584: Tstrata_types_Result_e2eba7b7;
let mut r_586: Tstrata_types_Result_e2eba7b7;
{ let __nm_s = x_378.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_960e8fd3::C0 => {
r_441 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(v_410)) };
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
let mut v_411: i64;
v_411 = __f0.clone();
r_441 = k_strata_kernel_ledger_post_in_4e9ada9d_u_o26(x_372, v_411, x_328, x_6, v_410);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_441;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c7820ccb::C0(__f0) => {
let mut v_442: Arc<Vec<Tstrata_types_Check>>;
v_442 = __f0;
r_584 = k_strata_kernel_ledger_post_in_4e9ada9d_u_o27(x_6, a2, x_378, v_442, v_208, a4, v_4, x_328, x_331, x_166, a3, x_5, x_372);
}
__nm_Tstrata_types_Result_c7820ccb::C1(__f0) => {
let mut v_583: Tstrata_types_DomainError;
v_583 = __f0;
r_584 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(v_583)) };
}
_ => {
__nm_trap();
}
}
}
r_586 = r_584;
return r_586;
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_o26(mut x_372: i64, mut v_411: i64, mut x_328: i64, mut x_6: i64, mut v_410: Arc<Vec<Tstrata_types_Check>>) -> Tstrata_types_Result_c7820ccb {
let mut t_412: u8;
let mut t_413: u8;
let mut t_414: u8;
let mut t_415: u8;
let mut t_416: u8;
let mut t_417: u8;
let mut r_440: Tstrata_types_Result_c7820ccb;
let mut r_441: Tstrata_types_Result_c7820ccb;
t_412 = (((x_372) > (v_411)) as u8);
t_413 = (((x_328) > (v_411)) as u8);
t_414 = (((x_6) < ((0u64 as i64))) as u8);
t_415 = ((t_413) & (t_414));
t_416 = ((t_415) ^ (1u8));
t_417 = ((t_412) & (t_416));
if (t_417) != 0 {
let mut t_418: Tstrata_types_ErrorKind;
let mut t_419: Arc<String>;
let mut t_420: Arc<String>;
let mut t_421: Big;
let mut t_422: Arc<String>;
let mut t_423: Arc<String>;
let mut t_424: Arc<String>;
let mut t_425: Arc<String>;
let mut t_426: Big;
let mut t_427: Arc<String>;
let mut t_428: Arc<String>;
let mut t_429: Tstrata_types_DomainError;
t_418 = k_strata_kernel_ledger_post_in_4e9ada9d_u_kab18f89a();
t_419 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k8c1136db();
t_420 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k968173b5();
t_421 = __nm_bofs(((x_372) as i128));
t_422 = __nm_bdec(t_421);
t_423 = __nm_cat(t_420, &*{t_422});
t_424 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k4edc5244();
t_425 = __nm_cat(t_423, &*{t_424});
t_426 = __nm_bofs(((v_411) as i128));
t_427 = __nm_bdec(t_426);
t_428 = __nm_cat(t_425, &*{t_427});
t_429 = k_strata_kernel_ledger_refused_831dfb7b_u(v_410, t_418, t_419, t_428);
r_440 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_429)) };
} else {
let mut t_430: Arc<String>;
let mut t_431: Big;
let mut t_432: Arc<String>;
let mut t_433: Arc<String>;
let mut t_434: Arc<String>;
let mut t_435: Big;
let mut t_436: Arc<String>;
let mut t_437: Arc<String>;
let mut t_438: Tstrata_types_Check;
let mut t_439: Arc<Vec<Tstrata_types_Check>>;
t_430 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k837de37d();
t_431 = __nm_bofs(((x_372) as i128));
t_432 = __nm_bdec(t_431);
t_433 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k93147b78();
t_434 = __nm_cat(t_432, &*{t_433});
t_435 = __nm_bofs(((v_411) as i128));
t_436 = __nm_bdec(t_435);
t_437 = __nm_cat(t_434, &*{t_436});
t_438 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_430, t_437);
t_439 = { let mut __t = v_410; let __v = t_438; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
r_440 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(t_439)) };
}
r_441 = r_440;
return r_441;
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_o27(mut x_6: i64, mut a2: Tstrata_types_LedgerPostingRequest, mut x_378: Tstrata_kernel_ledger_Limits, mut v_442: Arc<Vec<Tstrata_types_Check>>, mut v_208: Tstd_Option_ddb9eb7d, mut a4: Tstrata_types_Context, mut v_4: Tstrata_types_TenantState, mut x_328: i64, mut x_331: u64, mut x_166: Tstrata_types_LedgerAccountId, mut a3: Tstd_Option_ac72a09a, mut x_5: Arc<String>, mut x_372: i64) -> Tstrata_types_Result_e2eba7b7 {
let mut t_443: u8;
let mut r_445: u8;
let mut t_446: u8;
let mut t_447: u8;
let mut x_448: u8;
let mut r_493: Tstrata_types_Result_c7820ccb;
let mut r_582: Tstrata_types_Result_e2eba7b7;
let mut r_584: Tstrata_types_Result_e2eba7b7;
t_443 = (((x_6) > ((0u64 as i64))) as u8);
{ let __nm_s = a2.f_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_445 = 0u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
r_445 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_446 = ((x_378.f_3) & (r_445));
t_447 = ((t_446) ^ (1u8));
x_448 = ((t_443) & (t_447));
{ let __nm_s = x_378.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f4e579db::C0 => {
r_493 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(v_442)) };
}
__nm_Tstd_Option_f4e579db::C1(__f0) => {
let mut v_449: Tstd_Tuple2_5da6abea;
v_449 = __f0;
r_493 = k_strata_kernel_ledger_post_in_4e9ada9d_u_o28(x_448, v_208.clone(), v_449, a4.clone(), x_6, v_442);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_493;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c7820ccb::C0(__f0) => {
let mut v_494: Arc<Vec<Tstrata_types_Check>>;
v_494 = __f0;
r_582 = k_strata_kernel_ledger_post_in_4e9ada9d_u_o29(v_208, a4, x_448, x_6, v_4, a2, x_328, x_331, x_166, a3, x_5, x_372, v_494);
}
__nm_Tstrata_types_Result_c7820ccb::C1(__f0) => {
let mut v_581: Tstrata_types_DomainError;
v_581 = __f0;
r_582 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(v_581)) };
}
_ => {
__nm_trap();
}
}
}
r_584 = r_582;
return r_584;
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_o28(mut x_448: u8, mut v_208: Tstd_Option_ddb9eb7d, mut v_449: Tstd_Tuple2_5da6abea, mut a4: Tstrata_types_Context, mut x_6: i64, mut v_442: Arc<Vec<Tstrata_types_Check>>) -> Tstrata_types_Result_c7820ccb {
let mut r_492: Tstrata_types_Result_c7820ccb;
let mut r_493: Tstrata_types_Result_c7820ccb;
if (x_448) != 0 {
let mut r_451: u64;
let mut x_452: u64;
let mut t_453: Big;
let mut t_454: Big;
let mut x_455: Big;
let mut t_456: Big;
let mut t_457: u8;
let mut r_458: Big;
let mut x_459: u64;
let mut t_460: u8;
let mut r_491: Tstrata_types_Result_c7820ccb;
{ let __nm_s = v_208;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_451 = 0u64;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
let mut v_450: Tstrata_types_LedgerAccount;
v_450 = __f0;
r_451 = k_strata_kernel_ledger_credits_in_7f81ee2b_u(v_450, v_449.f_1.clone(), a4.f_3);
}
_ => {
__nm_trap();
}
}
}
x_452 = r_451;
t_453 = __nm_bofu(((x_452) as u128));
t_454 = __nm_bofs(((x_6) as i128));
x_455 = __nm_badd(t_453, t_454);
t_456 = k_strata_kernel_ledger_post_in_4e9ada9d_u_kfd76f70d();
t_457 = __nm_blt(t_456, x_455.clone());
if (t_457) != 0 {
r_458 = k_strata_kernel_ledger_post_in_4e9ada9d_u_kfd76f70d();
} else {
r_458 = x_455;
}
if (((__nm_blt(r_458.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), r_458.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.post_in", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
x_459 = ((__nm_btos(r_458)) as u64);
t_460 = (((v_449.f_0.clone()) < (x_459)) as u8);
if (t_460) != 0 {
let mut t_461: Tstrata_types_ErrorKind;
let mut t_462: Arc<String>;
let mut t_463: Arc<String>;
let mut r_464: Arc<String>;
let mut t_465: Arc<String>;
let mut t_466: Arc<String>;
let mut t_467: Arc<String>;
let mut t_468: Big;
let mut t_469: Arc<String>;
let mut t_470: Arc<String>;
let mut t_471: Arc<String>;
let mut t_472: Arc<String>;
let mut t_473: Big;
let mut t_474: Arc<String>;
let mut t_475: Arc<String>;
let mut t_476: Tstrata_types_DomainError;
t_461 = k_strata_kernel_ledger_post_in_4e9ada9d_u_kab18f89a();
t_462 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k90520157();
t_463 = k_strata_kernel_ledger_post_in_4e9ada9d_u_kf7936ba6();
{ let __nm_s = v_449.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerPeriod::C0 => {
r_464 = k_strata_kernel_ledger_post_in_4e9ada9d_u_kcef3f26e();
}
__nm_Tstrata_types_LedgerPeriod::C1 => {
r_464 = k_strata_kernel_ledger_post_in_4e9ada9d_u_kca611e5e();
}
__nm_Tstrata_types_LedgerPeriod::C2 => {
r_464 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k653a14dc();
}
__nm_Tstrata_types_LedgerPeriod::C3 => {
r_464 = k_strata_kernel_ledger_post_in_4e9ada9d_u_kc7dbb328();
}
_ => {
__nm_trap();
}
}
}
t_465 = __nm_cat(t_463, &*{r_464});
t_466 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k5b422c17();
t_467 = __nm_cat(t_465, &*{t_466});
t_468 = __nm_bofu(((x_459) as u128));
t_469 = __nm_bdec(t_468);
t_470 = __nm_cat(t_467, &*{t_469});
t_471 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k5c0826f9();
t_472 = __nm_cat(t_470, &*{t_471});
t_473 = __nm_bofu(((v_449.f_0) as u128));
t_474 = __nm_bdec(t_473);
t_475 = __nm_cat(t_472, &*{t_474});
t_476 = k_strata_kernel_ledger_refused_831dfb7b_u(v_442, t_461, t_462, t_475);
r_491 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_476)) };
} else {
let mut t_477: Arc<String>;
let mut t_478: Big;
let mut t_479: Arc<String>;
let mut t_480: Arc<String>;
let mut t_481: Arc<String>;
let mut r_482: Arc<String>;
let mut t_483: Arc<String>;
let mut t_484: Arc<String>;
let mut t_485: Arc<String>;
let mut t_486: Big;
let mut t_487: Arc<String>;
let mut t_488: Arc<String>;
let mut t_489: Tstrata_types_Check;
let mut t_490: Arc<Vec<Tstrata_types_Check>>;
t_477 = k_strata_kernel_ledger_post_in_4e9ada9d_u_ke7383195();
t_478 = __nm_bofu(((x_459) as u128));
t_479 = __nm_bdec(t_478);
t_480 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k3c3be789();
t_481 = __nm_cat(t_479, &*{t_480});
{ let __nm_s = v_449.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerPeriod::C0 => {
r_482 = k_strata_kernel_ledger_post_in_4e9ada9d_u_kcef3f26e();
}
__nm_Tstrata_types_LedgerPeriod::C1 => {
r_482 = k_strata_kernel_ledger_post_in_4e9ada9d_u_kca611e5e();
}
__nm_Tstrata_types_LedgerPeriod::C2 => {
r_482 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k653a14dc();
}
__nm_Tstrata_types_LedgerPeriod::C3 => {
r_482 = k_strata_kernel_ledger_post_in_4e9ada9d_u_kc7dbb328();
}
_ => {
__nm_trap();
}
}
}
t_483 = __nm_cat(t_481, &*{r_482});
t_484 = k_strata_kernel_ledger_post_in_4e9ada9d_u_kd659659e();
t_485 = __nm_cat(t_483, &*{t_484});
t_486 = __nm_bofu(((v_449.f_0) as u128));
t_487 = __nm_bdec(t_486);
t_488 = __nm_cat(t_485, &*{t_487});
t_489 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_477, t_488);
t_490 = { let mut __t = v_442; let __v = t_489; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
r_491 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(t_490)) };
}
r_492 = r_491;
} else {
r_492 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(v_442)) };
}
r_493 = r_492;
return r_493;
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_o29(mut v_208: Tstd_Option_ddb9eb7d, mut a4: Tstrata_types_Context, mut x_448: u8, mut x_6: i64, mut v_4: Tstrata_types_TenantState, mut a2: Tstrata_types_LedgerPostingRequest, mut x_328: i64, mut x_331: u64, mut x_166: Tstrata_types_LedgerAccountId, mut a3: Tstd_Option_ac72a09a, mut x_5: Arc<String>, mut x_372: i64, mut v_494: Arc<Vec<Tstrata_types_Check>>) -> Tstrata_types_Result_e2eba7b7 {
let mut t_495: Arc<Vec<Tstrata_types_LedgerPeriod>>;
let mut t_512: Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Tstrata_types_LedgerPeriodTotal>;
let mut t_513: Arc<Vec<Tstrata_types_LedgerPeriodTotal>>;
let mut t_514: u64;
let mut t_515: u64;
let mut x_517: Arc<Vec<Tstrata_types_LedgerPeriodTotal>>;
let mut t_518: Tstd_Option_28ed1865;
let mut r_527: Tstd_Option_3b775134;
let mut x_528: Tstd_Option_3b775134;
let mut r_530: Tstd_Option_fa0a2375;
let mut x_531: Tstd_Option_fa0a2375;
let mut r_533: Tstrata_types_Timestamp;
let mut x_534: Tstrata_types_Timestamp;
let mut x_535: u64;
let mut x_536: Arc<String>;
let mut r_538: Tstd_Option_1e1b3699;
let mut t_539: Tstd_Option_ac72a09a;
let mut t_540: Tstd_Option_ac72a09a;
let mut t_541: Tstrata_types_LedgerEntry;
let mut x_542: Tstrata_types_LedgerEntry;
let mut x_543: Tstd_Option_ac72a09a;
let mut x_544: u64;
let mut t_545: Tstrata_types_LedgerScope;
let mut t_546: Tstrata_types_LedgerAmount;
let mut x_547: Tstrata_types_LedgerAccount;
let mut t_548: Tstrata_types_LedgerScope;
let mut t_549: Tstrata_types_LedgerAmount;
let mut t_550: Tstrata_types_LedgerAmount;
let mut x_551: Tstrata_types_EventBody;
let mut t_552: Arc<String>;
let mut t_553: Arc<String>;
let mut t_554: Big;
let mut t_555: Arc<String>;
let mut t_556: Arc<String>;
let mut t_557: Arc<String>;
let mut t_558: Arc<String>;
let mut t_559: Big;
let mut t_560: Arc<String>;
let mut t_561: Arc<String>;
let mut t_562: Arc<String>;
let mut t_563: Arc<String>;
let mut t_564: Big;
let mut t_565: Arc<String>;
let mut t_566: Arc<String>;
let mut t_567: Tstrata_types_Check;
let mut x_568: Arc<Vec<Tstrata_types_Check>>;
let mut t_569: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_570: Tstrata_types_LedgerDelta;
let mut t_571: Tstrata_types_DeltaOp;
let mut t_572: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_573: Tstrata_types_LedgerDelta;
let mut t_574: Tstrata_types_DeltaOp;
let mut t_575: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_576: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_577: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_578: Tstrata_types_LedgerBalance;
let mut t_579: Tstrata_types_LedgerPostingResult;
let mut t_580: Tstrata_kernel_ledger_Posted;
let mut r_582: Tstrata_types_Result_e2eba7b7;
t_495 = k_strata_kernel_ledger_PERIODS_00c6ec1a(0u8);
t_512 = { let __c0 = v_208.clone(); let __c1 = a4.f_3.clone(); let __c2 = x_448; let __c3 = x_6; (Arc::new(move |_a0: Tstrata_types_LedgerPeriod| -> Tstrata_types_LedgerPeriodTotal { k_strata_kernel_ledger_post_in_4e9ada9d_u_l_496(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Tstrata_types_LedgerPeriodTotal>) };
t_513 = Arc::new(Vec::<Tstrata_types_LedgerPeriodTotal>::new());
t_514 = 0u64;
t_515 = (t_495.len() as u64);
'l_L_516: loop {
__nm_tick("strata.kernel.ledger.post_in");
if ((((t_514) >= (t_515)) as u8)) != 0 {
break 'l_L_516;
} else {
}
{ let __v = (&*(t_512.clone()))(t_495[__nm_ix(t_514)].clone()); __nm_push("strata.kernel.ledger.post_in", &mut t_513, __v); }
t_514 = (t_514).wrapping_add(1u64);
}
x_517 = t_513;
t_518 = k_strata_kernel_ledger_expiry_expiry_of_37085838_u(v_4.f_5, a2.f_1.clone());
{ let __nm_s = t_518;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28ed1865::C0 => {
let mut r_520: Tstd_Option_3b775134;
{ let __nm_s = v_208.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_520 = k_strata_kernel_ledger_post_in_4e9ada9d_u_kf1e7c42f();
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
let mut v_519: Tstrata_types_LedgerAccount;
v_519 = __f0.clone();
r_520 = v_519.f_8;
}
_ => {
__nm_trap();
}
}
}
r_527 = r_520;
}
__nm_Tstd_Option_28ed1865::C1(__f0) => {
let mut v_521: Tstrata_types_LedgerExpiry;
let mut r_525: Arc<Vec<Tstrata_types_LedgerBucket>>;
let mut t_526: Arc<Vec<Tstrata_types_LedgerBucket>>;
v_521 = __f0;
{ let __nm_s = v_208.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_525 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k0df172ee();
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
let mut v_522: Tstrata_types_LedgerAccount;
let mut r_524: Arc<Vec<Tstrata_types_LedgerBucket>>;
v_522 = __f0.clone();
{ let __nm_s = v_522.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3b775134::C0 => {
r_524 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k0df172ee();
}
__nm_Tstd_Option_3b775134::C1(__f0) => {
let mut v_523: Arc<Vec<Tstrata_types_LedgerBucket>>;
v_523 = __f0;
r_524 = v_523;
}
_ => {
__nm_trap();
}
}
}
r_525 = r_524;
}
_ => {
__nm_trap();
}
}
}
t_526 = k_strata_kernel_ledger_expiry_apply_entry_6c429075_u(r_525, x_328, x_6, a4.f_3.clone(), v_521);
r_527 = k_strata_kernel_ledger_expiry_header_bucke_48b95898(t_526);
}
_ => {
__nm_trap();
}
}
}
x_528 = r_527;
{ let __nm_s = v_208.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_530 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(a2.f_0.clone())) };
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
let mut v_529: Tstrata_types_LedgerAccount;
v_529 = __f0.clone();
r_530 = v_529.f_1;
}
_ => {
__nm_trap();
}
}
}
x_531 = r_530;
{ let __nm_s = v_208.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_533 = a4.f_3.clone();
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
let mut v_532: Tstrata_types_LedgerAccount;
v_532 = __f0.clone();
r_533 = v_532.f_6;
}
_ => {
__nm_trap();
}
}
}
x_534 = r_533;
x_535 = (x_331).wrapping_add(1u64);
x_536 = k_strata_kernel_ledger_chain_previous_of_a6667eca_u(v_208, x_166.clone());
{ let __nm_s = a4.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_537: Tstrata_types_PrincipalId;
v_537 = __f0;
r_538 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_537)) };
}
_ => {
r_538 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k23fa965c();
}
}
}
t_539 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k73b6e0b0();
t_540 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k73b6e0b0();
t_541 = Tstrata_types_LedgerEntry { f_0: x_166.clone(), f_1: x_535, f_2: a2.f_2.clone(), f_3: a2.f_3, f_4: a2.f_4.clone(), f_5: r_538, f_6: a4.f_3, f_7: a2.f_5, f_8: a3, f_9: t_539, f_10: t_540 };
x_542 = k_strata_kernel_ledger_chain_seal_d53f28e4_u(t_541, x_536);
x_543 = x_542.f_10.clone();
x_544 = x_542.f_1.clone();
t_545 = k_strata_kernel_ledger_scope_value_6b18bec3(x_5.clone());
t_546 = Tstrata_types_LedgerAmount { f_0: x_372 };
x_547 = Tstrata_types_LedgerAccount { f_0: x_166.clone(), f_1: x_531, f_2: a2.f_1.clone(), f_3: t_545, f_4: t_546, f_5: x_535, f_6: x_534, f_7: x_517, f_8: x_528, f_9: x_543 };
t_548 = k_strata_kernel_ledger_scope_value_6b18bec3(x_5);
t_549 = Tstrata_types_LedgerAmount { f_0: x_372 };
t_550 = Tstrata_types_LedgerAmount { f_0: x_328 };
x_551 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C8(x_166, a2.f_0, a2.f_1, t_548, a2.f_2, t_549, t_550, x_544, a2.f_4)) };
t_552 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k713f45fb();
t_553 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k3d34edf6();
t_554 = __nm_bofu(((x_544) as u128));
t_555 = __nm_bdec(t_554);
t_556 = __nm_cat(t_553, &*{t_555});
t_557 = k_strata_kernel_ledger_post_in_4e9ada9d_u_kfe6ed460();
t_558 = __nm_cat(t_556, &*{t_557});
t_559 = __nm_bofs(((x_328) as i128));
t_560 = __nm_bdec(t_559);
t_561 = __nm_cat(t_558, &*{t_560});
t_562 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k140a525c();
t_563 = __nm_cat(t_561, &*{t_562});
t_564 = __nm_bofs(((x_372) as i128));
t_565 = __nm_bdec(t_564);
t_566 = __nm_cat(t_563, &*{t_565});
t_567 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_552, t_566);
x_568 = { let mut __t = v_494; let __v = t_567; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
t_569 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k0bd42b6c();
t_570 = Tstrata_types_LedgerDelta { v: Arc::new(__nm_Tstrata_types_LedgerDelta::C0(x_547.clone())) };
t_571 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C8(t_570)) };
t_572 = { let mut __t = t_569; let __v = t_571; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
t_573 = Tstrata_types_LedgerDelta { v: Arc::new(__nm_Tstrata_types_LedgerDelta::C1(x_542.clone())) };
t_574 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C8(t_573)) };
t_575 = { let mut __t = t_572; let __v = t_574; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
t_576 = k_strata_kernel_ledger_post_in_4e9ada9d_u_kd4fe7a5a();
t_577 = { let mut __t = t_576; let __v = x_551; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
t_578 = k_strata_kernel_ledger_balance_of_39f03729(x_547);
t_579 = Tstrata_types_LedgerPostingResult { f_0: x_542, f_1: t_578, f_2: 0u8 };
t_580 = Tstrata_kernel_ledger_Posted { f_0: t_575, f_1: t_577, f_2: t_579, f_3: x_568 };
r_582 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C0(t_580)) };
return r_582;
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_o3(mut x_23: Arc<Vec<Tstrata_types_Check>>, mut a2: Tstrata_types_LedgerPostingRequest, mut a4: Tstrata_types_Context, mut x_6: i64, mut x_5: Arc<String>, mut v_4: Tstrata_types_TenantState, mut a1: Arc<Vec<Tstrata_types_DeltaOp>>, mut a0: Tstrata_types_State, mut a3: Tstd_Option_ac72a09a) -> Tstrata_types_Result_e2eba7b7 {
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
let mut t_47: Tstrata_types_Check;
let mut x_48: Arc<Vec<Tstrata_types_Check>>;
let mut r_69: Tstd_Option_6699705b;
let mut x_70: Tstd_Option_6699705b;
let mut r_604: Tstrata_types_Result_e2eba7b7;
let mut r_606: Tstrata_types_Result_e2eba7b7;
t_45 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k333168db();
t_46 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k707c25c5();
t_47 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_45, t_46);
x_48 = { let mut __t = x_23; let __v = t_47; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
{ let __nm_s = a2.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
let mut v_49: Tstrata_types_PrincipalId;
v_49 = __f0.clone();
r_69 = k_strata_kernel_ledger_post_in_4e9ada9d_u_o4(a4.clone(), a2.clone(), v_49, x_48.clone());
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
r_69 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k8f1bf8fd();
}
_ => {
__nm_trap();
}
}
}
x_70 = r_69;
{ let __nm_s = x_70;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
r_604 = k_strata_kernel_ledger_post_in_4e9ada9d_u_o5(a2, a4, x_48, x_6, x_5, v_4, a1, a0, a3);
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
let mut v_603: Tstrata_types_DomainError;
v_603 = __f0;
r_604 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(v_603)) };
}
_ => {
__nm_trap();
}
}
}
r_606 = r_604;
return r_606;
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_o4(mut a4: Tstrata_types_Context, mut a2: Tstrata_types_LedgerPostingRequest, mut v_49: Tstrata_types_PrincipalId, mut x_48: Arc<Vec<Tstrata_types_Check>>) -> Tstd_Option_6699705b {
let mut r_67: Tstd_Option_6699705b;
let mut r_69: Tstd_Option_6699705b;
{ let __nm_s = a4.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_50: Tstrata_types_PrincipalId;
let mut t_51: Arc<String>;
let mut t_52: u8;
let mut t_53: Arc<String>;
let mut t_54: u8;
let mut t_55: u8;
let mut t_56: u8;
let mut t_57: u8;
let mut r_66: Tstd_Option_6699705b;
v_50 = __f0;
t_51 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k730a753c();
t_52 = __nm_seq(&*{a2.f_4.clone()}, &*{t_51});
t_53 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k9313dcf7();
t_54 = __nm_seq(&*{a2.f_4.clone()}, &*{t_53});
t_55 = ((t_52) | (t_54));
t_56 = k_strata_types_PrincipalId_eq_f32e258b_u(v_49, v_50.clone());
t_57 = ((t_55) & (t_56));
if (t_57) != 0 {
let mut t_58: Tstrata_types_ErrorKind;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Tstrata_types_DomainError;
t_58 = k_strata_kernel_ledger_post_in_4e9ada9d_u_kd2f33187();
t_59 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k2f25f7fd();
t_60 = k_strata_kernel_ledger_post_in_4e9ada9d_u_kbc0d2998();
t_61 = __nm_cat(v_50.f_0, &*{t_60});
t_62 = __nm_cat(t_61, &*{a2.f_4});
t_63 = k_strata_kernel_ledger_post_in_4e9ada9d_u_kb1184e07();
t_64 = __nm_cat(t_62, &*{t_63});
t_65 = k_strata_kernel_ledger_refused_831dfb7b_u(x_48, t_58, t_59, t_64);
r_66 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_65)) };
} else {
r_66 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k8f1bf8fd();
}
r_67 = r_66;
}
_ => {
r_67 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k8f1bf8fd();
}
}
}
r_69 = r_67;
return r_69;
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_o5(mut a2: Tstrata_types_LedgerPostingRequest, mut a4: Tstrata_types_Context, mut x_48: Arc<Vec<Tstrata_types_Check>>, mut x_6: i64, mut x_5: Arc<String>, mut v_4: Tstrata_types_TenantState, mut a1: Arc<Vec<Tstrata_types_DeltaOp>>, mut a0: Tstrata_types_State, mut a3: Tstd_Option_ac72a09a) -> Tstrata_types_Result_e2eba7b7 {
let mut r_79: u8;
let mut r_83: Arc<Vec<Tstrata_types_Check>>;
let mut x_84: Arc<Vec<Tstrata_types_Check>>;
let mut t_85: u8;
let mut t_86: i64;
let mut t_87: Big;
let mut t_88: Big;
let mut t_89: u8;
let mut t_90: Big;
let mut t_91: Big;
let mut t_92: i64;
let mut t_93: Big;
let mut t_94: Big;
let mut t_95: u8;
let mut t_96: u8;
let mut t_97: u8;
let mut r_602: Tstrata_types_Result_e2eba7b7;
let mut r_604: Tstrata_types_Result_e2eba7b7;
{ let __nm_s = a2.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
let mut r_77: u8;
{ let __nm_s = a4.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut t_73: Arc<String>;
let mut t_74: u8;
let mut t_75: Arc<String>;
let mut t_76: u8;
t_73 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k730a753c();
t_74 = __nm_seq(&*{a2.f_4.clone()}, &*{t_73});
t_75 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k9313dcf7();
t_76 = __nm_seq(&*{a2.f_4.clone()}, &*{t_75});
r_77 = ((t_74) | (t_76));
}
_ => {
r_77 = 0u8;
}
}
}
r_79 = r_77;
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
r_79 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_79) != 0 {
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: Tstrata_types_Check;
t_80 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k2f25f7fd();
t_81 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k5924da07();
t_82 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_80, t_81);
r_83 = { let mut __t = x_48; let __v = t_82; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
} else {
r_83 = x_48;
}
x_84 = r_83;
t_85 = (((x_6) == ((0u64 as i64))) as u8);
t_86 = k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(0u8);
t_87 = __nm_bofs(((t_86) as i128));
t_88 = __nm_bofs(((x_6) as i128));
t_89 = __nm_blt(t_87, t_88);
t_90 = __nm_bofs(((x_6) as i128));
t_91 = Big::S(0i64);
t_92 = k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(0u8);
t_93 = __nm_bofs(((t_92) as i128));
t_94 = __nm_bsub(t_91, t_93);
t_95 = __nm_blt(t_90, t_94);
t_96 = ((t_89) | (t_95));
t_97 = ((t_85) | (t_96));
if (t_97) != 0 {
r_602 = k_strata_kernel_ledger_post_in_4e9ada9d_u_o6(x_6, x_84);
} else {
r_602 = k_strata_kernel_ledger_post_in_4e9ada9d_u_o7(a2, x_84, x_5, v_4, a1, a0, a3, x_6, a4);
}
r_604 = r_602;
return r_604;
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_o6(mut x_6: i64, mut x_84: Arc<Vec<Tstrata_types_Check>>) -> Tstrata_types_Result_e2eba7b7 {
let mut t_98: Tstrata_types_ErrorKind;
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: i64;
let mut t_102: Big;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut t_107: i64;
let mut t_108: Big;
let mut t_109: Arc<String>;
let mut t_110: Arc<String>;
let mut t_111: Arc<String>;
let mut t_112: Arc<String>;
let mut t_113: Big;
let mut t_114: Arc<String>;
let mut t_115: Arc<String>;
let mut t_116: Tstrata_types_DomainError;
let mut r_602: Tstrata_types_Result_e2eba7b7;
t_98 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k15cdc7a1();
t_99 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k3169cdf4();
t_100 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k4c299ae8();
t_101 = k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(0u8);
t_102 = __nm_bofs(((t_101) as i128));
t_103 = __nm_bdec(t_102);
t_104 = __nm_cat(t_100, &*{t_103});
t_105 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k140a525c();
t_106 = __nm_cat(t_104, &*{t_105});
t_107 = k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(0u8);
t_108 = __nm_bofs(((t_107) as i128));
t_109 = __nm_bdec(t_108);
t_110 = __nm_cat(t_106, &*{t_109});
t_111 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k92874a7a();
t_112 = __nm_cat(t_110, &*{t_111});
t_113 = __nm_bofs(((x_6) as i128));
t_114 = __nm_bdec(t_113);
t_115 = __nm_cat(t_112, &*{t_114});
t_116 = k_strata_kernel_ledger_refused_831dfb7b_u(x_84, t_98, t_99, t_115);
r_602 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(t_116)) };
return r_602;
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_o7(mut a2: Tstrata_types_LedgerPostingRequest, mut x_84: Arc<Vec<Tstrata_types_Check>>, mut x_5: Arc<String>, mut v_4: Tstrata_types_TenantState, mut a1: Arc<Vec<Tstrata_types_DeltaOp>>, mut a0: Tstrata_types_State, mut a3: Tstd_Option_ac72a09a, mut x_6: i64, mut a4: Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7 {
let mut t_117: Arc<String>;
let mut t_118: u8;
let mut t_119: Big;
let mut t_120: Big;
let mut t_121: u8;
let mut t_122: u8;
let mut r_601: Tstrata_types_Result_e2eba7b7;
let mut r_602: Tstrata_types_Result_e2eba7b7;
t_117 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k97f4b122();
t_118 = __nm_seq(&*{a2.f_3.clone()}, &*{t_117});
t_119 = k_strata_kernel_limits_MAX_LEDGER_KEY_BYTE_4c59122c(0u8);
t_120 = __nm_bofu(((__nm_sblen(&*{a2.f_3.clone()})) as u128));
t_121 = __nm_blt(t_119, t_120);
t_122 = ((t_118) | (t_121));
if (t_122) != 0 {
let mut t_123: Tstrata_types_ErrorKind;
let mut t_124: Arc<String>;
let mut t_125: Arc<String>;
let mut t_126: Big;
let mut t_127: Arc<String>;
let mut t_128: Arc<String>;
let mut t_129: Arc<String>;
let mut t_130: Arc<String>;
let mut t_131: Tstrata_types_DomainError;
t_123 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k15cdc7a1();
t_124 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k7793908b();
t_125 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k873dc261();
t_126 = k_strata_kernel_limits_MAX_LEDGER_KEY_BYTE_4c59122c(0u8);
t_127 = __nm_bdec(t_126);
t_128 = __nm_cat(t_125, &*{t_127});
t_129 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k7093dab2();
t_130 = __nm_cat(t_128, &*{t_129});
t_131 = k_strata_kernel_ledger_refused_831dfb7b_u(x_84, t_123, t_124, t_130);
r_601 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(t_131)) };
} else {
r_601 = k_strata_kernel_ledger_post_in_4e9ada9d_u_o8(a2, x_84, x_5, v_4, a1, a0, a3, x_6, a4);
}
r_602 = r_601;
return r_602;
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_o8(mut a2: Tstrata_types_LedgerPostingRequest, mut x_84: Arc<Vec<Tstrata_types_Check>>, mut x_5: Arc<String>, mut v_4: Tstrata_types_TenantState, mut a1: Arc<Vec<Tstrata_types_DeltaOp>>, mut a0: Tstrata_types_State, mut a3: Tstd_Option_ac72a09a, mut x_6: i64, mut a4: Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7 {
let mut t_132: Arc<String>;
let mut t_133: u8;
let mut r_600: Tstrata_types_Result_e2eba7b7;
let mut r_601: Tstrata_types_Result_e2eba7b7;
t_132 = k_strata_kernel_ledger_expiry_EXPIRY_KEY_P_1dec9a23(0u8);
t_133 = k_std_str_starts_with_27c40306_u(a2.f_3.clone(), t_132);
if (t_133) != 0 {
let mut t_134: Tstrata_types_ErrorKind;
let mut t_135: Arc<String>;
let mut t_136: Arc<String>;
let mut t_137: Arc<String>;
let mut t_138: Arc<String>;
let mut t_139: Arc<String>;
let mut t_140: Arc<String>;
let mut t_141: Tstrata_types_DomainError;
t_134 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k15cdc7a1();
t_135 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k7793908b();
t_136 = k_strata_kernel_ledger_post_in_4e9ada9d_u_kca804d9d();
t_137 = k_strata_kernel_ledger_expiry_EXPIRY_KEY_P_1dec9a23(0u8);
t_138 = __nm_cat(t_136, &*{t_137});
t_139 = k_strata_kernel_ledger_post_in_4e9ada9d_u_kf3ffaab3();
t_140 = __nm_cat(t_138, &*{t_139});
t_141 = k_strata_kernel_ledger_refused_831dfb7b_u(x_84, t_134, t_135, t_140);
r_600 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(t_141)) };
} else {
r_600 = k_strata_kernel_ledger_post_in_4e9ada9d_u_o9(a2, x_84, x_5, v_4, a1, a0, a3, x_6, a4);
}
r_601 = r_600;
return r_601;
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_o9(mut a2: Tstrata_types_LedgerPostingRequest, mut x_84: Arc<Vec<Tstrata_types_Check>>, mut x_5: Arc<String>, mut v_4: Tstrata_types_TenantState, mut a1: Arc<Vec<Tstrata_types_DeltaOp>>, mut a0: Tstrata_types_State, mut a3: Tstd_Option_ac72a09a, mut x_6: i64, mut a4: Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7 {
let mut t_142: Big;
let mut t_143: Big;
let mut t_144: u8;
let mut r_599: Tstrata_types_Result_e2eba7b7;
let mut r_600: Tstrata_types_Result_e2eba7b7;
t_142 = k_strata_kernel_limits_MAX_LEDGER_REASON_B_be5c5555(0u8);
t_143 = __nm_bofu(((__nm_sblen(&*{a2.f_4.clone()})) as u128));
t_144 = __nm_blt(t_142, t_143);
if (t_144) != 0 {
let mut t_145: Tstrata_types_ErrorKind;
let mut t_146: Arc<String>;
let mut t_147: Arc<String>;
let mut t_148: Big;
let mut t_149: Arc<String>;
let mut t_150: Arc<String>;
let mut t_151: Arc<String>;
let mut t_152: Arc<String>;
let mut t_153: Tstrata_types_DomainError;
t_145 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k15cdc7a1();
t_146 = k_strata_kernel_ledger_post_in_4e9ada9d_u_kafee3d2e();
t_147 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k65ffac9d();
t_148 = k_strata_kernel_limits_MAX_LEDGER_REASON_B_be5c5555(0u8);
t_149 = __nm_bdec(t_148);
t_150 = __nm_cat(t_147, &*{t_149});
t_151 = k_strata_kernel_ledger_post_in_4e9ada9d_u_k7093dab2();
t_152 = __nm_cat(t_150, &*{t_151});
t_153 = k_strata_kernel_ledger_refused_831dfb7b_u(x_84, t_145, t_146, t_152);
r_599 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(t_153)) };
} else {
r_599 = k_strata_kernel_ledger_post_in_4e9ada9d_u_o10(x_5, x_84, v_4, a2, a1, a0, a3, x_6, a4);
}
r_600 = r_599;
return r_600;
}

pub fn k_strata_kernel_ledger_refuse_d26f06c6_u(mut a0: Tstrata_types_ErrorKind, mut a1: Arc<String>, mut a2: Arc<String>) -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_DomainError;
let mut t_1: Arc<Vec<Tstrata_types_Check>>;
let mut t_2: Tstrata_types_Check;
let mut t_3: Arc<Vec<Tstrata_types_Check>>;
t_0 = k_strata_kernel_intent_DomainError_new_996df661_u(a0, a2.clone());
t_1 = k_strata_kernel_ledger_refuse_d26f06c6_u_k37f68ca3();
t_2 = k_strata_kernel_intent_Check_fail_a37ca752_u(a1, a2);
t_3 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.ledger.refuse", &mut __t, __v); __t };
return k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_0, t_3);
}

fn k_strata_kernel_ledger_refuse_d26f06c6_u_k37f68ca3__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_ledger_refuse_d26f06c6_u_k37f68ca3() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(12865656048031629179u64, "k_strata_kernel_ledger_refuse_d26f06c6_u_k37f68ca3", k_strata_kernel_ledger_refuse_d26f06c6_u_k37f68ca3__nm_init) }

pub fn k_strata_kernel_ledger_refused_831dfb7b_u(mut a0: Arc<Vec<Tstrata_types_Check>>, mut a1: Tstrata_types_ErrorKind, mut a2: Arc<String>, mut a3: Arc<String>) -> Tstrata_types_DomainError {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_DomainError;
let mut t_4: Tstrata_types_Check;
let mut t_5: Arc<Vec<Tstrata_types_Check>>;
t_0 = k_strata_kernel_ledger_refused_831dfb7b_u_k4bb58267();
t_1 = __nm_cat(a2.clone(), &*{t_0});
t_2 = __nm_cat(t_1, &*{a3.clone()});
t_3 = k_strata_kernel_intent_DomainError_new_996df661_u(a1, t_2);
t_4 = k_strata_kernel_intent_Check_fail_a37ca752_u(a2, a3);
t_5 = { let mut __t = a0; let __v = t_4; __nm_push("strata.kernel.ledger.refused", &mut __t, __v); __t };
return k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_3, t_5);
}

fn k_strata_kernel_ledger_refused_831dfb7b_u_k4bb58267__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_ledger_refused_831dfb7b_u_k4bb58267() -> Arc<String> { __nm_konst(8028535661284436055u64, "k_strata_kernel_ledger_refused_831dfb7b_u_k4bb58267", k_strata_kernel_ledger_refused_831dfb7b_u_k4bb58267__nm_init) }

pub fn k_strata_kernel_ledger_require_9c7d9cc1_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_LedgerNeed) -> Tstrata_types_Result_bf6b37d9 {
let mut t_0: Tstrata_types_StateNeed;
let mut t_1: u8;
let mut r_4: Tstrata_types_Result_bf6b37d9;
t_0 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(a1.clone())) };
t_1 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a0.f_2, t_0);
if (t_1) != 0 {
r_4 = k_strata_kernel_ledger_require_9c7d9cc1_u_kbb48b398();
} else {
let mut t_2: Tstrata_types_StateNeed;
let mut t_3: Tstrata_types_DomainError;
t_2 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(a1)) };
t_3 = k_strata_kernel_rules_insufficient_f1fa08ec(t_2);
r_4 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_3)) };
}
return r_4;
}

fn k_strata_kernel_ledger_require_9c7d9cc1_u_kbb48b398__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_ledger_require_9c7d9cc1_u_kbb48b398() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(12594804181728707689u64, "k_strata_kernel_ledger_require_9c7d9cc1_u_kbb48b398", k_strata_kernel_ledger_require_9c7d9cc1_u_kbb48b398__nm_init) }

pub fn k_strata_kernel_ledger_unit_declared_32f837ff_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_LedgerUnit) -> u8 {
let mut r_2: u8;
{ let __nm_s = a0.f_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_2 = 0u8;
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
let mut v_0: Tstrata_types_LedgerDeclarations;
let mut t_1: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
r_2 = k_std_map_has_cccebae6_u(t_1, v_0.f_0, a1);
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

pub fn k_strata_kernel_rules_Lookup_page_of_7f74adf0_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstd_Option_9c2dd50d, mut a3: u32) -> Tstrata_types_Result_ead41353 {
let mut x_0: Tstrata_types_StateNeed;
let mut t_1: u8;
let mut r_33: Tstrata_types_Result_ead41353;
x_0 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(a1.clone(), a2.clone(), a3)) };
t_1 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a0.f_1, x_0.clone());
if (t_1) != 0 {
let mut t_2: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_3: Tstd_Map_4bb70482;
let mut t_4: Tstd_Option_91f6afcc;
let mut r_6: Arc<Vec<Tstd_Tuple2_6f32a235>>;
let mut x_7: Arc<Vec<Tstd_Tuple2_6f32a235>>;
let mut x_8: Big;
let mut r_20: Big;
let mut x_21: Big;
let mut t_22: Big;
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: Big;
let mut t_26: Arc<Vec<Tstd_Tuple2_6f32a235>>;
let mut t_27: Arc<dyn Fn(Tstd_Tuple2_6f32a235) -> Tstrata_types_Record>;
let mut t_28: Arc<Vec<Tstrata_types_Record>>;
let mut t_29: u64;
let mut t_30: u64;
t_2 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_3 = a0.f_0.f_7;
t_4 = k_std_map_get_c0f25c9a_u(t_2, t_3, a1);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_91f6afcc::C0 => {
r_6 = k_strata_kernel_rules_Lookup_page_of_7f74adf0_u_k6d9044e0();
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
let mut v_5: Tstd_Map_b6bfd7da;
v_5 = __f0;
r_6 = k_std_map_entries_3e431efe(v_5);
}
_ => {
__nm_trap();
}
}
}
x_7 = r_6;
x_8 = __nm_bofu((((x_7.len() as u64)) as u128));
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9c2dd50d::C0 => {
r_20 = Big::S(0i64);
}
__nm_Tstd_Option_9c2dd50d::C1(__f0) => {
let mut v_9: Tstrata_types_RecordId;
let mut t_10: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_11: Arc<dyn Fn(Tstd_Tuple2_6f32a235) -> Tstrata_types_RecordId>;
let mut x_12: Big;
let mut t_13: Big;
let mut t_14: u8;
let mut r_19: Big;
v_9 = __f0;
t_10 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_11 = { (Arc::new(move |_a0: Tstd_Tuple2_6f32a235| -> Tstrata_types_RecordId { k_std_fst_01c26bc0(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_6f32a235) -> Tstrata_types_RecordId>) };
x_12 = k_std_array_bsearch_b88beb36_u(t_10, t_11, x_7.clone(), v_9);
t_13 = Big::S(0i64);
t_14 = __nm_ble(t_13, x_12.clone());
if (t_14) != 0 {
let mut t_15: Big;
t_15 = Big::S(1i64);
r_19 = __nm_badd(x_12, t_15);
} else {
let mut t_16: Big;
let mut t_17: Big;
let mut t_18: Big;
t_16 = Big::S(0i64);
t_17 = __nm_bsub(t_16, x_12);
t_18 = Big::S(1i64);
r_19 = __nm_bsub(t_17, t_18);
}
r_20 = r_19;
}
_ => {
__nm_trap();
}
}
}
x_21 = r_20;
t_22 = __nm_bsub(x_8, x_21.clone());
t_23 = __nm_bofu(((a3) as u128));
t_24 = k_std_int_min_dc475d91_u(t_22, t_23);
t_25 = __nm_bofu((((x_7.len() as u64)) as u128));
if (((__nm_blt(x_21.clone(), Big::S(0i64))) | (((__nm_blt(t_24.clone(), Big::S(0i64))) | (((__nm_blt(t_25.clone(), x_21.clone())) | (__nm_blt(__nm_bsub(t_25.clone(), x_21.clone()), t_24.clone())))))))) != 0 {
__nm_fail("strata.kernel.rules.Lookup.page_of", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_26 = __nm_arr_slice("strata.kernel.rules.Lookup.page_of", x_7, ((__nm_btos(x_21)) as u64), ((__nm_btos(t_24)) as u64));
t_27 = { (Arc::new(move |_a0: Tstd_Tuple2_6f32a235| -> Tstrata_types_Record { k_std_snd_ca98b90c(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_6f32a235) -> Tstrata_types_Record>) };
t_28 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_29 = 0u64;
t_30 = (t_26.len() as u64);
'l_L_31: loop {
__nm_tick("strata.kernel.rules.Lookup.page_of");
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
{ let __v = (&*(t_27.clone()))(t_26[__nm_ix(t_29)].clone()); __nm_push("strata.kernel.rules.Lookup.page_of", &mut t_28, __v); }
t_29 = (t_29).wrapping_add(1u64);
}
r_33 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_28)) };
} else {
let mut t_32: Tstrata_types_DomainError;
t_32 = k_strata_kernel_rules_insufficient_f1fa08ec(x_0);
r_33 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_32)) };
}
return r_33;
}

fn k_strata_kernel_rules_Lookup_page_of_7f74adf0_u_k6d9044e0__nm_init() -> Arc<Vec<Tstd_Tuple2_6f32a235>> {
return Arc::new(Vec::<Tstd_Tuple2_6f32a235>::new());
}

pub fn k_strata_kernel_rules_Lookup_page_of_7f74adf0_u_k6d9044e0() -> Arc<Vec<Tstd_Tuple2_6f32a235>> { __nm_konst(8177384414063303101u64, "k_strata_kernel_rules_Lookup_page_of_7f74adf0_u_k6d9044e0", k_strata_kernel_rules_Lookup_page_of_7f74adf0_u_k6d9044e0__nm_init) }

pub fn k_strata_kernel_rules_Validation_into_resu_bdd715b0_u(mut a0: Tstrata_kernel_rules_Validation, mut a1: Arc<Vec<Tstrata_types_Check>>) -> Tstd_Tuple2_4e3a805f {
let mut x_0: Arc<Vec<Tstrata_types_Check>>;
let mut t_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_23: Tstd_Tuple2_4e3a805f;
x_0 = k_std_array_concat_a022c4f7_u(a1, a0.f_0);
t_1 = Big::S(0i64);
t_2 = __nm_bofu((((a0.f_1.len() as u64)) as u128));
t_3 = __nm_blt(t_1, t_2);
if (t_3) != 0 {
let mut t_4: Big;
let mut t_5: Big;
let mut x_6: Tstrata_kernel_rules_Failure;
let mut t_8: Arc<dyn Fn(Tstrata_kernel_rules_Failure) -> Tstrata_types_Check>;
let mut t_9: Arc<Vec<Tstrata_types_Check>>;
let mut t_10: u64;
let mut t_11: u64;
let mut x_13: Arc<Vec<Tstrata_types_Check>>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Tstrata_types_DomainError;
let mut t_20: Tstrata_types_DomainError;
let mut t_21: Tstrata_types_Result_bf6b37d9;
t_4 = Big::S(0i64);
t_5 = __nm_bofu((((a0.f_1.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (__nm_ble(t_5, t_4.clone())))) != 0 {
__nm_fail("strata.kernel.rules.Validation.into_result", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_6 = a0.f_1[__nm_ix(((__nm_btos(t_4)) as u64))].clone();
t_8 = { (Arc::new(move |_a0: Tstrata_kernel_rules_Failure| -> Tstrata_types_Check { k_strata_kernel_rules_Validation_into_resu_bdd715b0_u_l_7(_a0) }) as Arc<dyn Fn(Tstrata_kernel_rules_Failure) -> Tstrata_types_Check>) };
t_9 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_10 = 0u64;
t_11 = (a0.f_1.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.rules.Validation.into_result");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
{ let __v = (&*(t_8.clone()))(a0.f_1[__nm_ix(t_10)].clone()); __nm_push("strata.kernel.rules.Validation.into_result", &mut t_9, __v); }
t_10 = (t_10).wrapping_add(1u64);
}
x_13 = k_std_array_concat_a022c4f7_u(x_0, t_9);
t_14 = x_6.f_0.f_0.clone();
t_15 = k_strata_kernel_rules_Validation_into_resu_bdd715b0_u_k3403f7a2();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = x_6.f_0.f_2;
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = k_strata_kernel_intent_DomainError_new_996df661_u(x_6.f_1, t_18);
t_20 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_19, x_13.clone());
t_21 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_20)) };
r_23 = Tstd_Tuple2_4e3a805f { f_0: t_21, f_1: x_13 };
} else {
let mut t_22: Tstrata_types_Result_bf6b37d9;
t_22 = k_strata_kernel_rules_Validation_into_resu_bdd715b0_u_k2abdeca3();
r_23 = Tstd_Tuple2_4e3a805f { f_0: t_22, f_1: x_0 };
}
return r_23;
}

fn k_strata_kernel_rules_Validation_into_resu_bdd715b0_u_k2abdeca3__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_rules_Validation_into_resu_bdd715b0_u_k2abdeca3() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(10641337893956336735u64, "k_strata_kernel_rules_Validation_into_resu_bdd715b0_u_k2abdeca3", k_strata_kernel_rules_Validation_into_resu_bdd715b0_u_k2abdeca3__nm_init) }

fn k_strata_kernel_rules_Validation_into_resu_bdd715b0_u_k3403f7a2__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_rules_Validation_into_resu_bdd715b0_u_k3403f7a2() -> Arc<String> { __nm_konst(3355547438139413278u64, "k_strata_kernel_rules_Validation_into_resu_bdd715b0_u_k3403f7a2", k_strata_kernel_rules_Validation_into_resu_bdd715b0_u_k3403f7a2__nm_init) }

pub fn k_strata_kernel_rules_Validation_into_resu_bdd715b0_u_l_7(mut a0: Tstrata_kernel_rules_Failure) -> Tstrata_types_Check {
return a0.f_0;
}

pub fn k_strata_kernel_rules_constraint_breaks_6382ccc4_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeDef, mut a2: Tstrata_types_Record, mut a3: Tstrata_types_Principal, mut a4: Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7 {
let mut x_0: Tstd_Set_a4e5261e;
let mut t_1: Tstd_Option_f8e46209;
let mut t_2: Tstd_Option_f8e46209;
let mut t_3: Tstd_Option_f8e46209;
let mut t_4: Tstd_Map_7ba94ddd;
let mut t_5: Tstd_Option_af2ab5ca;
let mut x_6: Tstrata_kernel_expr_Env;
let mut t_7: Arc<Vec<Tstrata_types_ConstraintDef>>;
let mut t_8: Tstd_Option_a4668637;
let mut t_9: Tstd_Option_a4668637;
let mut t_11: u64;
let mut t_12: u64;
let mut x_33: Tstd_Option_a4668637;
let mut r_35: Tstrata_types_Result_c4a3b3f7;
x_0 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.f_0.clone(), a3.clone());
t_1 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a2.clone())) };
t_2 = k_strata_kernel_rules_constraint_breaks_6382ccc4_u_kf2e52627();
t_3 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a2)) };
t_4 = k_std_map_empty_a5915e25();
t_5 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a0)) };
x_6 = Tstrata_kernel_expr_Env { f_0: t_1, f_1: t_2, f_2: t_3, f_3: t_4, f_4: a4, f_5: a3, f_6: x_0, f_7: t_5 };
t_7 = k_std_map_values_8ee93d36(a1.f_3);
t_8 = k_strata_kernel_rules_constraint_breaks_6382ccc4_u_kc90ac4ca();
t_9 = t_8;
t_11 = 0u64;
t_12 = (t_7.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.rules.constraint_breaks");
let mut t_10: Tstrata_types_ConstraintDef;
let mut r_32: Tstd_Option_a4668637;
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = t_7[__nm_ix(t_11)].clone();
{ let __nm_s = t_9.clone();
match &*__nm_s.v {
__nm_Tstd_Option_a4668637::C0 => {
let mut x_14: Tstrata_types_Result_862bda5f;
let mut r_30: Tstd_Option_a4668637;
x_14 = k_strata_kernel_expr_eval_1a19cd7b_u(t_10.f_1.clone(), x_6.clone());
{ let __nm_s = x_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_15: Tstrata_types_Value;
let mut r_24: Tstd_Option_a4668637;
v_15 = __f0;
{ let __nm_s = v_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_16: u8;
let mut t_17: u8;
let mut r_18: Tstd_Option_a4668637;
v_16 = __f0;
t_17 = ((v_16) ^ (1u8));
if (t_17) != 0 {
r_18 = k_strata_kernel_rules_constraint_breaks_6382ccc4_u_k14d3d64d();
} else {
r_18 = k_strata_kernel_rules_constraint_breaks_6382ccc4_u_kc90ac4ca();
}
r_24 = r_18;
}
_ => {
r_24 = k_strata_kernel_rules_constraint_breaks_6382ccc4_u_kc90ac4ca();
}
}
}
r_30 = r_24;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut t_26: Tstd_Option_6699705b;
let mut r_29: Tstd_Option_a4668637;
t_26 = k_strata_kernel_rules_missing_error_4c4b271b_u(t_10.f_1, x_6.clone());
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
r_29 = k_strata_kernel_rules_constraint_breaks_6382ccc4_u_k14d3d64d();
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
let mut v_27: Tstrata_types_DomainError;
let mut t_28: Tstrata_types_Result_c4a3b3f7;
v_27 = __f0;
t_28 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(v_27)) };
r_29 = Tstd_Option_a4668637 { v: Arc::new(__nm_Tstd_Option_a4668637::C1(t_28)) };
}
_ => {
__nm_trap();
}
}
}
r_30 = r_29;
}
_ => {
__nm_trap();
}
}
}
r_32 = r_30;
}
__nm_Tstd_Option_a4668637::C1(__f0) => {
r_32 = t_9;
}
_ => {
__nm_trap();
}
}
}
t_9 = r_32;
t_11 = (t_11).wrapping_add(1u64);
}
x_33 = t_9;
{ let __nm_s = x_33;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a4668637::C0 => {
r_35 = k_strata_kernel_rules_constraint_breaks_6382ccc4_u_kabc9ad84();
}
__nm_Tstd_Option_a4668637::C1(__f0) => {
let mut v_34: Tstrata_types_Result_c4a3b3f7;
v_34 = __f0;
r_35 = v_34;
}
_ => {
__nm_trap();
}
}
}
return r_35;
}

fn k_strata_kernel_rules_constraint_breaks_6382ccc4_u_k14d3d64d__nm_init() -> Tstd_Option_a4668637 {
let mut t_0: Tstrata_types_Result_c4a3b3f7;
t_0 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(1u8)) };
return Tstd_Option_a4668637 { v: Arc::new(__nm_Tstd_Option_a4668637::C1(t_0)) };
}

pub fn k_strata_kernel_rules_constraint_breaks_6382ccc4_u_k14d3d64d() -> Tstd_Option_a4668637 { __nm_konst(13303307331244146200u64, "k_strata_kernel_rules_constraint_breaks_6382ccc4_u_k14d3d64d", k_strata_kernel_rules_constraint_breaks_6382ccc4_u_k14d3d64d__nm_init) }

fn k_strata_kernel_rules_constraint_breaks_6382ccc4_u_kabc9ad84__nm_init() -> Tstrata_types_Result_c4a3b3f7 {
return Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}

pub fn k_strata_kernel_rules_constraint_breaks_6382ccc4_u_kabc9ad84() -> Tstrata_types_Result_c4a3b3f7 { __nm_konst(15353191368509101232u64, "k_strata_kernel_rules_constraint_breaks_6382ccc4_u_kabc9ad84", k_strata_kernel_rules_constraint_breaks_6382ccc4_u_kabc9ad84__nm_init) }

fn k_strata_kernel_rules_constraint_breaks_6382ccc4_u_kc90ac4ca__nm_init() -> Tstd_Option_a4668637 {
return Tstd_Option_a4668637 { v: Arc::new(__nm_Tstd_Option_a4668637::C0) };
}

pub fn k_strata_kernel_rules_constraint_breaks_6382ccc4_u_kc90ac4ca() -> Tstd_Option_a4668637 { __nm_konst(7748077927742109591u64, "k_strata_kernel_rules_constraint_breaks_6382ccc4_u_kc90ac4ca", k_strata_kernel_rules_constraint_breaks_6382ccc4_u_kc90ac4ca__nm_init) }

fn k_strata_kernel_rules_constraint_breaks_6382ccc4_u_kf2e52627__nm_init() -> Tstd_Option_f8e46209 {
return Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}

pub fn k_strata_kernel_rules_constraint_breaks_6382ccc4_u_kf2e52627() -> Tstd_Option_f8e46209 { __nm_konst(12930135821852433998u64, "k_strata_kernel_rules_constraint_breaks_6382ccc4_u_kf2e52627", k_strata_kernel_rules_constraint_breaks_6382ccc4_u_kf2e52627__nm_init) }

pub fn k_strata_kernel_schema_TenantSchema_invita_241ceb39_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_InvitationId, mut a2: Tstrata_types_InvitationDef) -> Tstrata_types_TenantSchema {
let mut r_7: Tstrata_types_TenantSchema;
{ let __nm_s = a0.f_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e14a480e::C0 => {
r_7 = a0;
}
__nm_Tstd_Option_e14a480e::C1(__f0) => {
let mut v_0: Tstd_Map_ba2d27d0;
let mut t_1: Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>;
let mut t_2: u8;
let mut r_6: Tstrata_types_TenantSchema;
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: Tstrata_types_InvitationId| -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering> { k_strata_types_InvitationId_cmp_faf3d958(_a0) }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>) };
t_2 = k_std_map_has_bcf68d4e_u(t_1, v_0.clone(), a1.clone());
if (t_2) != 0 {
let mut t_3: Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>;
let mut t_4: Tstd_Map_ba2d27d0;
let mut t_5: Tstd_Option_e14a480e;
t_3 = { (Arc::new(move |_a0: Tstrata_types_InvitationId| -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering> { k_strata_types_InvitationId_cmp_faf3d958(_a0) }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>) };
t_4 = k_std_map_insert_b635af97_u(t_3, v_0, a1, a2);
t_5 = Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C1(t_4)) };
r_6 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: t_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
} else {
r_6 = a0;
}
r_7 = r_6;
}
_ => {
__nm_trap();
}
}
}
return r_7;
}

pub fn k_strata_kernel_schema_TenantSchema_invita_4d0bd579_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_InvitationId) -> Tstd_Option_03224bf2 {
let mut r_2: Tstd_Option_03224bf2;
{ let __nm_s = a0.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e14a480e::C0 => {
r_2 = k_strata_kernel_schema_TenantSchema_invita_4d0bd579_u_k4ab1d80f();
}
__nm_Tstd_Option_e14a480e::C1(__f0) => {
let mut v_0: Tstd_Map_ba2d27d0;
let mut t_1: Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_InvitationId| -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering> { k_strata_types_InvitationId_cmp_faf3d958(_a0) }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>) };
r_2 = k_std_map_get_db957964_u(t_1, v_0, a1);
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

fn k_strata_kernel_schema_TenantSchema_invita_4d0bd579_u_k4ab1d80f__nm_init() -> Tstd_Option_03224bf2 {
return Tstd_Option_03224bf2 { v: Arc::new(__nm_Tstd_Option_03224bf2::C0) };
}

pub fn k_strata_kernel_schema_TenantSchema_invita_4d0bd579_u_k4ab1d80f() -> Tstd_Option_03224bf2 { __nm_konst(11069674126473320907u64, "k_strata_kernel_schema_TenantSchema_invita_4d0bd579_u_k4ab1d80f", k_strata_kernel_schema_TenantSchema_invita_4d0bd579_u_k4ab1d80f__nm_init) }

pub fn k_strata_kernel_schema_TenantSchema_invita_d937a4e4_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_InvitationId) -> Tstd_Option_03224bf2 {
let mut r_2: Tstd_Option_03224bf2;
{ let __nm_s = a0.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e14a480e::C0 => {
r_2 = k_strata_kernel_schema_TenantSchema_invita_d937a4e4_u_ke4111694();
}
__nm_Tstd_Option_e14a480e::C1(__f0) => {
let mut v_0: Tstd_Map_ba2d27d0;
let mut t_1: Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_InvitationId| -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering> { k_strata_types_InvitationId_cmp_faf3d958(_a0) }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>) };
r_2 = k_std_map_get_db957964_u(t_1, v_0, a1);
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

fn k_strata_kernel_schema_TenantSchema_invita_d937a4e4_u_ke4111694__nm_init() -> Tstd_Option_03224bf2 {
return Tstd_Option_03224bf2 { v: Arc::new(__nm_Tstd_Option_03224bf2::C0) };
}

pub fn k_strata_kernel_schema_TenantSchema_invita_d937a4e4_u_ke4111694() -> Tstd_Option_03224bf2 { __nm_konst(2574831397423700508u64, "k_strata_kernel_schema_TenantSchema_invita_d937a4e4_u_ke4111694", k_strata_kernel_schema_TenantSchema_invita_d937a4e4_u_ke4111694__nm_init) }

pub fn k_strata_kernel_schema_TenantSchema_put_in_01eba2b9_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_InvitationDef) -> Tstrata_types_TenantSchema {
let mut r_1: Tstd_Map_ba2d27d0;
let mut x_2: Tstd_Map_ba2d27d0;
let mut t_3: Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>;
let mut x_4: Tstd_Map_ba2d27d0;
let mut t_5: Tstd_Option_e14a480e;
{ let __nm_s = a0.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e14a480e::C0 => {
r_1 = k_std_map_empty_27ab29ea();
}
__nm_Tstd_Option_e14a480e::C1(__f0) => {
let mut v_0: Tstd_Map_ba2d27d0;
v_0 = __f0;
r_1 = v_0;
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
t_3 = { (Arc::new(move |_a0: Tstrata_types_InvitationId| -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering> { k_strata_types_InvitationId_cmp_faf3d958(_a0) }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>) };
x_4 = k_std_map_insert_b635af97_u(t_3, x_2, a1.f_0.clone(), a1.clone());
t_5 = Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C1(x_4)) };
return Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: t_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
}

pub fn k_strata_kernel_schema_TenantSchema_put_te_b4ec7810_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_TeamDef) -> Tstrata_types_TenantSchema {
let mut r_1: Tstd_Map_190c4ff7;
let mut x_2: Tstd_Map_190c4ff7;
let mut t_3: Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>;
let mut x_4: Tstd_Map_190c4ff7;
let mut t_5: Tstd_Option_c530722e;
{ let __nm_s = a0.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c530722e::C0 => {
r_1 = k_std_map_empty_6e622362();
}
__nm_Tstd_Option_c530722e::C1(__f0) => {
let mut v_0: Tstd_Map_190c4ff7;
v_0 = __f0;
r_1 = v_0;
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
t_3 = { (Arc::new(move |_a0: Tstrata_types_TeamId| -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering> { k_strata_types_TeamId_cmp_a2d988ce(_a0) }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>) };
x_4 = k_std_map_insert_c089af85_u(t_3, x_2, a1.f_0.clone(), a1.clone());
t_5 = Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C1(x_4)) };
return Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: t_5, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
}

pub fn k_strata_kernel_schema_TenantSchema_referr_3cb62d2c_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId) -> Arc<Vec<Tstd_Tuple3_1c1ab26c>> {
let mut t_0: Arc<Vec<Tstrata_types_ObjectTypeDef>>;
let mut t_1: Arc<Vec<Tstd_Tuple3_1c1ab26c>>;
let mut t_2: Arc<Vec<Tstd_Tuple3_1c1ab26c>>;
let mut t_4: u64;
let mut t_5: u64;
t_0 = k_std_map_values_0e7cc881(a0.f_1);
t_1 = k_strata_kernel_schema_TenantSchema_referr_3cb62d2c_u_kd3369c52();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.schema.TenantSchema.referrers");
let mut t_3: Tstrata_types_ObjectTypeDef;
let mut t_7: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_8: Arc<Vec<Tstd_Tuple3_1c1ab26c>>;
let mut t_10: u64;
let mut t_11: u64;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = k_std_map_values_e3472a93(t_3.f_2.clone());
t_8 = t_2;
t_10 = 0u64;
t_11 = (t_7.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.schema.TenantSchema.referrers");
let mut t_9: Tstrata_types_FieldDef;
let mut t_13: Tstd_Option_7c596d00;
let mut r_18: Arc<Vec<Tstd_Tuple3_1c1ab26c>>;
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = t_7[__nm_ix(t_10)].clone();
t_13 = k_strata_kernel_types_FieldType_ref_target_01044950(t_9.f_2.clone());
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_18 = t_8;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_14: Tstd_Tuple3_80823475;
let mut t_15: u8;
let mut r_17: Arc<Vec<Tstd_Tuple3_1c1ab26c>>;
v_14 = __f0;
t_15 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_14.f_0, a1.clone());
if (t_15) != 0 {
let mut t_16: Tstd_Tuple3_1c1ab26c;
t_16 = Tstd_Tuple3_1c1ab26c { f_0: t_3.clone(), f_1: t_9, f_2: v_14.f_2 };
r_17 = { let mut __t = t_8; let __v = t_16; __nm_push("strata.kernel.schema.TenantSchema.referrers", &mut __t, __v); __t };
} else {
r_17 = t_8;
}
r_18 = r_17;
}
_ => {
__nm_trap();
}
}
}
t_8 = r_18;
t_10 = (t_10).wrapping_add(1u64);
}
t_2 = t_8;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

fn k_strata_kernel_schema_TenantSchema_referr_3cb62d2c_u_kd3369c52__nm_init() -> Arc<Vec<Tstd_Tuple3_1c1ab26c>> {
return Arc::new(Vec::<Tstd_Tuple3_1c1ab26c>::new());
}

pub fn k_strata_kernel_schema_TenantSchema_referr_3cb62d2c_u_kd3369c52() -> Arc<Vec<Tstd_Tuple3_1c1ab26c>> { __nm_konst(5553778876016166927u64, "k_strata_kernel_schema_TenantSchema_referr_3cb62d2c_u_kd3369c52", k_strata_kernel_schema_TenantSchema_referr_3cb62d2c_u_kd3369c52__nm_init) }

pub fn k_strata_kernel_schema_TenantSchema_team_03cda6cd_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_TeamId) -> Tstd_Option_f234e490 {
let mut r_2: Tstd_Option_f234e490;
{ let __nm_s = a0.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c530722e::C0 => {
r_2 = k_strata_kernel_schema_TenantSchema_team_03cda6cd_u_k2d23452d();
}
__nm_Tstd_Option_c530722e::C1(__f0) => {
let mut v_0: Tstd_Map_190c4ff7;
let mut t_1: Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_TeamId| -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering> { k_strata_types_TeamId_cmp_a2d988ce(_a0) }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>) };
r_2 = k_std_map_get_16f7a146_u(t_1, v_0, a1);
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

fn k_strata_kernel_schema_TenantSchema_team_03cda6cd_u_k2d23452d__nm_init() -> Tstd_Option_f234e490 {
return Tstd_Option_f234e490 { v: Arc::new(__nm_Tstd_Option_f234e490::C0) };
}

pub fn k_strata_kernel_schema_TenantSchema_team_03cda6cd_u_k2d23452d() -> Tstd_Option_f234e490 { __nm_konst(10598126168806533867u64, "k_strata_kernel_schema_TenantSchema_team_03cda6cd_u_k2d23452d", k_strata_kernel_schema_TenantSchema_team_03cda6cd_u_k2d23452d__nm_init) }

pub fn k_strata_kernel_schema_normalise_address_cdfb9eaa(mut a0: Arc<String>) -> Arc<String> {
let mut t_0: Arc<String>;
t_0 = k_std_str_trim_f3b21b62(a0);
return k_std_str_lower_ascii_e68674d5(t_0);
}

pub fn k_strata_kernel_scoped_without_4e02bb34_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_types_RoleId) -> Tstd_Tuple2_ed9b306f {
let mut r_17: Tstd_Tuple2_ed9b306f;
{ let __nm_s = a0.f_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_5ecd551b::C0 => {
r_17 = k_strata_kernel_scoped_without_4e02bb34_u_k4eb777b7();
}
__nm_Tstd_Option_5ecd551b::C1(__f0) => {
let mut v_0: Arc<Vec<Tstrata_types_ScopedRole>>;
let mut t_7: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>;
let mut x_8: Arc<Vec<Tstrata_types_ScopedRole>>;
let mut t_9: Big;
let mut t_10: Big;
let mut t_11: u8;
let mut r_12: Tstd_Option_5ecd551b;
let mut t_13: Big;
let mut t_14: Big;
let mut t_15: u8;
let mut t_16: u8;
v_0 = __f0;
t_7 = { let __c0 = a1; let __c1 = a2; (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_scoped_without_4e02bb34_u_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
x_8 = k_std_array_filter_718768e5_u(t_7, v_0.clone());
t_9 = __nm_bofu((((x_8.len() as u64)) as u128));
t_10 = Big::S(0i64);
t_11 = __nm_beq(t_9, t_10);
if (t_11) != 0 {
r_12 = k_strata_kernel_scoped_without_4e02bb34_u_kb57bce87();
} else {
r_12 = Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C1(x_8.clone())) };
}
t_13 = __nm_bofu(((({x_8}.len() as u64)) as u128));
t_14 = __nm_bofu(((({v_0}.len() as u64)) as u128));
t_15 = __nm_beq(t_13, t_14);
t_16 = ((t_15) ^ (1u8));
r_17 = Tstd_Tuple2_ed9b306f { f_0: r_12, f_1: t_16 };
}
_ => {
__nm_trap();
}
}
}
return r_17;
}

fn k_strata_kernel_scoped_without_4e02bb34_u_k4eb777b7__nm_init() -> Tstd_Tuple2_ed9b306f {
let mut t_0: Tstd_Option_5ecd551b;
t_0 = Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) };
return Tstd_Tuple2_ed9b306f { f_0: t_0, f_1: 0u8 };
}

pub fn k_strata_kernel_scoped_without_4e02bb34_u_k4eb777b7() -> Tstd_Tuple2_ed9b306f { __nm_konst(7924578130470849925u64, "k_strata_kernel_scoped_without_4e02bb34_u_k4eb777b7", k_strata_kernel_scoped_without_4e02bb34_u_k4eb777b7__nm_init) }

fn k_strata_kernel_scoped_without_4e02bb34_u_kb57bce87__nm_init() -> Tstd_Option_5ecd551b {
return Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) };
}

pub fn k_strata_kernel_scoped_without_4e02bb34_u_kb57bce87() -> Tstd_Option_5ecd551b { __nm_konst(3275491029252033033u64, "k_strata_kernel_scoped_without_4e02bb34_u_kb57bce87", k_strata_kernel_scoped_without_4e02bb34_u_kb57bce87__nm_init) }

pub fn k_strata_kernel_scoped_without_4e02bb34_u_l_1(mut cp_2: Tstrata_types_PrincipalId, mut cp_4: Tstrata_types_RoleId, mut a0: Tstrata_types_ScopedRole) -> u8 {
let mut t_3: u8;
let mut t_5: u8;
let mut t_6: u8;
t_3 = k_strata_types_PrincipalId_eq_f32e258b_u(a0.f_0, cp_2);
t_5 = k_strata_types_RoleId_eq_72a603d0_u(a0.f_1, cp_4);
t_6 = ((t_3) & (t_5));
return ((t_6) ^ (1u8));
}

pub fn k_strata_kernel_scoped_without_one_97ca4600_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_types_RoleId, mut a3: Tstrata_types_ObjectTypeId) -> Tstd_Option_7beab53f {
let mut r_21: Tstd_Option_7beab53f;
{ let __nm_s = a0.f_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_5ecd551b::C0 => {
r_21 = k_strata_kernel_scoped_without_one_97ca4600_u_k3d9af30d();
}
__nm_Tstd_Option_5ecd551b::C1(__f0) => {
let mut v_0: Arc<Vec<Tstrata_types_ScopedRole>>;
let mut t_10: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>;
let mut x_11: Arc<Vec<Tstrata_types_ScopedRole>>;
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: u8;
let mut r_20: Tstd_Option_7beab53f;
v_0 = __f0;
t_10 = { let __c0 = a1; let __c1 = a2; let __c2 = a3; (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_scoped_without_one_97ca4600_u_l_1(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
x_11 = k_std_array_filter_718768e5_u(t_10, v_0.clone());
t_12 = __nm_bofu((((x_11.len() as u64)) as u128));
t_13 = __nm_bofu(((({v_0}.len() as u64)) as u128));
t_14 = __nm_beq(t_12, t_13);
if (t_14) != 0 {
r_20 = k_strata_kernel_scoped_without_one_97ca4600_u_k3d9af30d();
} else {
let mut t_15: Big;
let mut t_16: Big;
let mut t_17: u8;
let mut r_18: Tstd_Option_5ecd551b;
let mut t_19: Tstrata_types_TenantSchema;
t_15 = __nm_bofu((((x_11.len() as u64)) as u128));
t_16 = Big::S(0i64);
t_17 = __nm_beq(t_15, t_16);
if (t_17) != 0 {
r_18 = k_strata_kernel_scoped_without_one_97ca4600_u_kd2c8fd43();
} else {
r_18 = Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C1(x_11)) };
}
t_19 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: r_18, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_20 = Tstd_Option_7beab53f { v: Arc::new(__nm_Tstd_Option_7beab53f::C1(t_19)) };
}
r_21 = r_20;
}
_ => {
__nm_trap();
}
}
}
return r_21;
}

fn k_strata_kernel_scoped_without_one_97ca4600_u_k3d9af30d__nm_init() -> Tstd_Option_7beab53f {
return Tstd_Option_7beab53f { v: Arc::new(__nm_Tstd_Option_7beab53f::C0) };
}

pub fn k_strata_kernel_scoped_without_one_97ca4600_u_k3d9af30d() -> Tstd_Option_7beab53f { __nm_konst(11334360839607731293u64, "k_strata_kernel_scoped_without_one_97ca4600_u_k3d9af30d", k_strata_kernel_scoped_without_one_97ca4600_u_k3d9af30d__nm_init) }

fn k_strata_kernel_scoped_without_one_97ca4600_u_kd2c8fd43__nm_init() -> Tstd_Option_5ecd551b {
return Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) };
}

pub fn k_strata_kernel_scoped_without_one_97ca4600_u_kd2c8fd43() -> Tstd_Option_5ecd551b { __nm_konst(17733206025508460958u64, "k_strata_kernel_scoped_without_one_97ca4600_u_kd2c8fd43", k_strata_kernel_scoped_without_one_97ca4600_u_kd2c8fd43__nm_init) }

pub fn k_strata_kernel_scoped_without_one_97ca4600_u_l_1(mut cp_2: Tstrata_types_PrincipalId, mut cp_4: Tstrata_types_RoleId, mut cp_6: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_ScopedRole) -> u8 {
let mut t_3: u8;
let mut t_5: u8;
let mut t_7: u8;
let mut t_8: u8;
let mut t_9: u8;
t_3 = k_strata_types_PrincipalId_eq_f32e258b_u(a0.f_0, cp_2);
t_5 = k_strata_types_RoleId_eq_72a603d0_u(a0.f_1, cp_4);
t_7 = k_strata_types_ObjectTypeId_eq_ee014195_u(a0.f_2, cp_6);
t_8 = ((t_5) & (t_7));
t_9 = ((t_3) & (t_8));
return ((t_9) ^ (1u8));
}

pub fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_SettingAllowed, mut a3: Tstrata_types_Value) -> Tstd_Option_930dde03 {
let mut r_147: Tstd_Option_930dde03;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingAllowed::C0(__f0) => {
let mut v_0: Arc<Vec<Tstrata_types_Value>>;
let mut t_3: Arc<dyn Fn(Tstrata_types_Value) -> u8>;
let mut t_4: u8;
let mut t_5: u8;
let mut r_12: Tstd_Option_930dde03;
v_0 = __f0;
t_3 = { let __c0 = a3.clone(); (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_l_1(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
t_4 = k_std_array_any_8ead2542_u(t_3, v_0);
t_5 = ((t_4) ^ (1u8));
if (t_5) != 0 {
let mut t_6: Tstrata_types_ErrorKind;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Tstd_Tuple3_738af0b6;
t_6 = k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k2ba2e368();
t_7 = k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kf69bba1a();
t_8 = k_strata_kernel_debug_types_Value_e585e563(a3);
t_9 = k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k20a6f6c0();
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = Tstd_Tuple3_738af0b6 { f_0: t_6, f_1: t_7, f_2: t_10 };
r_12 = Tstd_Option_930dde03 { v: Arc::new(__nm_Tstd_Option_930dde03::C1(t_11)) };
} else {
r_12 = k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k9564924f();
}
r_147 = r_12;
}
__nm_Tstrata_types_SettingAllowed::C1(__f0, __f1) => {
let mut v_13: i64;
let mut v_14: i64;
let mut r_113: Tstd_Option_930dde03;
v_13 = __f0;
v_14 = __f1;
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_40: i64;
let mut t_41: u8;
let mut t_42: u8;
let mut t_43: u8;
let mut r_56: Tstd_Option_930dde03;
v_40 = __f0;
t_41 = (((v_13) <= (v_40)) as u8);
t_42 = (((v_40) <= (v_14)) as u8);
t_43 = ((t_41) & (t_42));
if (t_43) != 0 {
r_56 = k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k9564924f();
} else {
let mut t_44: Tstrata_types_ErrorKind;
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
let mut t_47: Big;
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Big;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
let mut t_53: Arc<String>;
let mut t_54: Arc<String>;
let mut t_55: Tstd_Tuple3_738af0b6;
t_44 = k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kf0c55f22();
t_45 = k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kc7014764();
t_46 = k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k0beac118();
t_47 = __nm_bofs(((v_13) as i128));
t_48 = __nm_bdec(t_47);
t_49 = k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kd304e74b();
t_50 = __nm_bofs(((v_14) as i128));
t_51 = __nm_bdec(t_50);
t_52 = __nm_cat(t_49, &*{t_51});
t_53 = __nm_cat(t_48, &*{t_52});
t_54 = __nm_cat(t_46, &*{t_53});
t_55 = Tstd_Tuple3_738af0b6 { f_0: t_44, f_1: t_45, f_2: t_54 };
r_56 = Tstd_Option_930dde03 { v: Arc::new(__nm_Tstd_Option_930dde03::C1(t_55)) };
}
r_113 = r_56;
}
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_70: i64;
let mut t_71: u8;
let mut t_72: u8;
let mut t_73: u8;
let mut r_86: Tstd_Option_930dde03;
v_70 = __f0;
t_71 = (((v_13) <= (v_70)) as u8);
t_72 = (((v_70) <= (v_14)) as u8);
t_73 = ((t_71) & (t_72));
if (t_73) != 0 {
r_86 = k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k9564924f();
} else {
let mut t_74: Tstrata_types_ErrorKind;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Big;
let mut t_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Big;
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Arc<String>;
let mut t_85: Tstd_Tuple3_738af0b6;
t_74 = k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kf0c55f22();
t_75 = k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kc7014764();
t_76 = k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k0beac118();
t_77 = __nm_bofs(((v_13) as i128));
t_78 = __nm_bdec(t_77);
t_79 = k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kd304e74b();
t_80 = __nm_bofs(((v_14) as i128));
t_81 = __nm_bdec(t_80);
t_82 = __nm_cat(t_79, &*{t_81});
t_83 = __nm_cat(t_78, &*{t_82});
t_84 = __nm_cat(t_76, &*{t_83});
t_85 = Tstd_Tuple3_738af0b6 { f_0: t_74, f_1: t_75, f_2: t_84 };
r_86 = Tstd_Option_930dde03 { v: Arc::new(__nm_Tstd_Option_930dde03::C1(t_85)) };
}
r_113 = r_86;
}
_ => {
let mut t_15: Tstrata_types_ErrorKind;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Big;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Big;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Tstd_Tuple3_738af0b6;
t_15 = k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kf0c55f22();
t_16 = k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kc7014764();
t_17 = k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k0beac118();
t_18 = __nm_bofs(((v_13) as i128));
t_19 = __nm_bdec(t_18);
t_20 = k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kd304e74b();
t_21 = __nm_bofs(((v_14) as i128));
t_22 = __nm_bdec(t_21);
t_23 = __nm_cat(t_20, &*{t_22});
t_24 = __nm_cat(t_19, &*{t_23});
t_25 = __nm_cat(t_17, &*{t_24});
t_26 = Tstd_Tuple3_738af0b6 { f_0: t_15, f_1: t_16, f_2: t_25 };
r_113 = Tstd_Option_930dde03 { v: Arc::new(__nm_Tstd_Option_930dde03::C1(t_26)) };
}
}
}
r_147 = r_113;
}
__nm_Tstrata_types_SettingAllowed::C2(__f0) => {
let mut v_114: Tstrata_types_ObjectTypeId;
let mut r_146: Tstd_Option_930dde03;
v_114 = __f0;
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_116: i64;
let mut t_117: u8;
let mut r_128: u8;
let mut r_141: Tstd_Option_930dde03;
v_116 = __f0;
t_117 = ((((0u64 as i64)) <= (v_116)) as u8);
if (t_117) != 0 {
let mut x_118: u64;
let mut t_119: Tstrata_types_RecordId;
let mut t_120: Tstd_Option_f8e46209;
let mut r_127: u8;
x_118 = ((v_116) as u64);
t_119 = Tstrata_types_RecordId { f_0: x_118 };
t_120 = k_strata_kernel_state_TenantState_record_0f3416b9_u(a0.clone(), v_114.clone(), t_119);
{ let __nm_s = t_120;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_127 = 0u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_121: Tstrata_types_Record;
let mut t_122: Tstrata_types_Action;
let mut t_123: Tstrata_types_Resource;
let mut t_124: Tstrata_kernel_rules_Subject;
let mut t_125: Tstd_Option_af2ab5ca;
let mut t_126: Tstd_Tuple2_2c640bef;
v_121 = __f0;
t_122 = k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kf21201aa();
t_123 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(v_114.clone())) };
t_124 = k_strata_kernel_rules_Subject_stored_2b30de6e(v_121);
t_125 = k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k6bf638da();
t_126 = k_strata_kernel_rules_authorize_6067ffab_u(a0.clone(), a0.f_5.clone(), a1.f_1, a1.f_3, t_122, t_123, t_124, t_125);
r_127 = t_126.f_0;
}
_ => {
__nm_trap();
}
}
}
r_128 = r_127;
} else {
r_128 = 0u8;
}
if (r_128) != 0 {
r_141 = k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k9564924f();
} else {
let mut t_129: Tstrata_types_ErrorKind;
let mut t_130: Arc<String>;
let mut t_131: Arc<String>;
let mut t_132: Big;
let mut t_133: Arc<String>;
let mut t_134: Arc<String>;
let mut t_135: Arc<String>;
let mut t_136: Arc<String>;
let mut t_137: Arc<String>;
let mut t_138: Arc<String>;
let mut t_139: Arc<String>;
let mut t_140: Tstd_Tuple3_738af0b6;
t_129 = k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k5e6312b8();
t_130 = k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k6123a386();
t_131 = k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k06173e08();
t_132 = __nm_bofs(((v_116) as i128));
t_133 = __nm_bdec(t_132);
t_134 = k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kf22d28f4();
t_135 = k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k938e60e7();
t_136 = __nm_cat(v_114.f_0, &*{t_135});
t_137 = __nm_cat(t_134, &*{t_136});
t_138 = __nm_cat(t_133, &*{t_137});
t_139 = __nm_cat(t_131, &*{t_138});
t_140 = Tstd_Tuple3_738af0b6 { f_0: t_129, f_1: t_130, f_2: t_139 };
r_141 = Tstd_Option_930dde03 { v: Arc::new(__nm_Tstd_Option_930dde03::C1(t_140)) };
}
r_146 = r_141;
}
_ => {
r_146 = k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_ke38bae82();
}
}
}
r_147 = r_146;
}
_ => {
__nm_trap();
}
}
}
return r_147;
}

fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k06173e08__nm_init() -> Arc<String> {
return Arc::new(String::from("no record "));
}

pub fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k06173e08() -> Arc<String> { __nm_konst(63848645415788243u64, "k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k06173e08", k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k06173e08__nm_init) }

fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k0beac118__nm_init() -> Arc<String> {
return Arc::new(String::from("the setting takes a whole number from "));
}

pub fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k0beac118() -> Arc<String> { __nm_konst(9187187308975749795u64, "k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k0beac118", k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k0beac118__nm_init) }

fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k20a6f6c0__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not one of the values the setting allows"));
}

pub fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k20a6f6c0() -> Arc<String> { __nm_konst(14850856317301574627u64, "k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k20a6f6c0", k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k20a6f6c0__nm_init) }

fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k2ba2e368__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k2ba2e368() -> Tstrata_types_ErrorKind { __nm_konst(4925358321854007937u64, "k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k2ba2e368", k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k2ba2e368__nm_init) }

fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k5e6312b8__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
}

pub fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k5e6312b8() -> Tstrata_types_ErrorKind { __nm_konst(5830032380473439601u64, "k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k5e6312b8", k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k5e6312b8__nm_init) }

fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k6123a386__nm_init() -> Arc<String> {
return Arc::new(String::from("setting:record_is_readable"));
}

pub fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k6123a386() -> Arc<String> { __nm_konst(7991828678962137941u64, "k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k6123a386", k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k6123a386__nm_init) }

fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k6bf638da__nm_init() -> Tstd_Option_af2ab5ca {
return Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) };
}

pub fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k6bf638da() -> Tstd_Option_af2ab5ca { __nm_konst(16128566785725161231u64, "k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k6bf638da", k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k6bf638da__nm_init) }

fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k938e60e7__nm_init() -> Arc<String> {
return Arc::new(String::from(" is one the writer may read"));
}

pub fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k938e60e7() -> Arc<String> { __nm_konst(7649826108161800242u64, "k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k938e60e7", k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k938e60e7__nm_init) }

fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k9564924f__nm_init() -> Tstd_Option_930dde03 {
return Tstd_Option_930dde03 { v: Arc::new(__nm_Tstd_Option_930dde03::C0) };
}

pub fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k9564924f() -> Tstd_Option_930dde03 { __nm_konst(10154554280553195618u64, "k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k9564924f", k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_k9564924f__nm_init) }

fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kc7014764__nm_init() -> Arc<String> {
return Arc::new(String::from("setting:value_in_range"));
}

pub fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kc7014764() -> Arc<String> { __nm_konst(15764233552111284881u64, "k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kc7014764", k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kc7014764__nm_init) }

fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kd304e74b__nm_init() -> Arc<String> {
return Arc::new(String::from(" to "));
}

pub fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kd304e74b() -> Arc<String> { __nm_konst(2645299713835543030u64, "k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kd304e74b", k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kd304e74b__nm_init) }

fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_ke38bae82__nm_init() -> Tstd_Option_930dde03 {
let mut t_0: Tstrata_types_ErrorKind;
let mut t_1: Tstd_Tuple3_738af0b6;
t_0 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C9) };
t_1 = Tstd_Tuple3_738af0b6 { f_0: t_0, f_1: Arc::new(String::from("setting:value_names_a_record")), f_2: Arc::new(String::from("a reference names a record by its whole-number id")) };
return Tstd_Option_930dde03 { v: Arc::new(__nm_Tstd_Option_930dde03::C1(t_1)) };
}

pub fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_ke38bae82() -> Tstd_Option_930dde03 { __nm_konst(13057287819182238334u64, "k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_ke38bae82", k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_ke38bae82__nm_init) }

fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kf0c55f22__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kf0c55f22() -> Tstrata_types_ErrorKind { __nm_konst(1786661122673203148u64, "k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kf0c55f22", k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kf0c55f22__nm_init) }

fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kf21201aa__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
}

pub fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kf21201aa() -> Tstrata_types_Action { __nm_konst(8467058695013776569u64, "k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kf21201aa", k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kf21201aa__nm_init) }

fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kf22d28f4__nm_init() -> Arc<String> {
return Arc::new(String::from(" of "));
}

pub fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kf22d28f4() -> Arc<String> { __nm_konst(14493373574822689944u64, "k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kf22d28f4", k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kf22d28f4__nm_init) }

fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kf69bba1a__nm_init() -> Arc<String> {
return Arc::new(String::from("setting:value_is_allowed"));
}

pub fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kf69bba1a() -> Arc<String> { __nm_konst(16179319599380917659u64, "k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kf69bba1a", k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_kf69bba1a__nm_init) }

pub fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_l_1(mut cp_2: Tstrata_types_Value, mut a0: Tstrata_types_Value) -> u8 {
return k_strata_types_Value_eq_f48447d0_u(a0, cp_2);
}

pub fn k_strata_kernel_settings_refuse_919fcf01_u(mut a0: Arc<Vec<Tstrata_types_Check>>, mut a1: Tstrata_types_ErrorKind, mut a2: Arc<String>, mut a3: Arc<String>) -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_DomainError;
let mut t_1: Tstrata_types_Check;
let mut t_2: Arc<Vec<Tstrata_types_Check>>;
t_0 = k_strata_kernel_intent_DomainError_new_996df661_u(a1, a3.clone());
t_1 = k_strata_kernel_intent_Check_fail_a37ca752_u(a2, a3);
t_2 = { let mut __t = a0; let __v = t_1; __nm_push("strata.kernel.settings.refuse", &mut __t, __v); __t };
return k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_0, t_2);
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_SettingId, mut a3: Tstrata_types_SettingLevel, mut a4: Tstd_Option_55a4d743, mut a5: Tstd_Option_c822ccc5, mut a6: u64) -> Tstrata_types_Result_f661cfd8 {
let mut r_702: Tstrata_types_Result_f661cfd8;
{ let __nm_s = a1.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_10: Tstrata_types_PrincipalId;
v_10 = __f0.clone();
r_702 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_o0(v_10, a3, a0, a1, a2, a4, a5, a6);
}
_ => {
let mut t_0: Arc<Vec<Tstrata_types_Check>>;
let mut t_1: Tstrata_types_ErrorKind;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Tstrata_types_DomainError;
t_0 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kce4eef63();
t_1 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k58cc5729();
t_2 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k18d79750();
t_3 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k236b2e2a();
t_4 = k_strata_kernel_settings_refuse_919fcf01_u(t_0, t_1, t_2, t_3);
r_702 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_4)) };
}
}
}
return r_702;
}

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k1253b31f__nm_init() -> Arc<String> {
return Arc::new(String::from(" level: "));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k1253b31f() -> Arc<String> { __nm_konst(9629476038619117661u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_k1253b31f", k_strata_kernel_settings_write_setting_0e5ebbcf_u_k1253b31f__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k164295ca__nm_init() -> Arc<String> {
return Arc::new(String::from("setting:overrides_within_the_maximum"));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k164295ca() -> Arc<String> { __nm_konst(7510722262186143705u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_k164295ca", k_strata_kernel_settings_write_setting_0e5ebbcf_u_k164295ca__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k18d79750__nm_init() -> Arc<String> {
return Arc::new(String::from("setting:caller_is_a_person"));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k18d79750() -> Arc<String> { __nm_konst(17088381672987285061u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_k18d79750", k_strata_kernel_settings_write_setting_0e5ebbcf_u_k18d79750__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k22e03dac__nm_init() -> Arc<String> {
return Arc::new(String::from("setting:level_is_open"));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k22e03dac() -> Arc<String> { __nm_konst(9115430635179799160u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_k22e03dac", k_strata_kernel_settings_write_setting_0e5ebbcf_u_k22e03dac__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k236b2e2a__nm_init() -> Arc<String> {
return Arc::new(String::from("only a signed-in person writes a setting"));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k236b2e2a() -> Arc<String> { __nm_konst(14361784115529819058u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_k236b2e2a", k_strata_kernel_settings_write_setting_0e5ebbcf_u_k236b2e2a__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k24ca7e44__nm_init() -> Arc<String> {
return Arc::new(String::from("setting:override_exists"));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k24ca7e44() -> Arc<String> { __nm_konst(14154352965386589749u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_k24ca7e44", k_strata_kernel_settings_write_setting_0e5ebbcf_u_k24ca7e44__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k26fd6802__nm_init() -> Arc<String> {
return Arc::new(String::from(" takes no override at the "));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k26fd6802() -> Arc<String> { __nm_konst(2322391911640770960u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_k26fd6802", k_strata_kernel_settings_write_setting_0e5ebbcf_u_k26fd6802__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k2719167d__nm_init() -> Arc<String> {
return Arc::new(String::from("holds "));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k2719167d() -> Arc<String> { __nm_konst(4941973775707951354u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_k2719167d", k_strata_kernel_settings_write_setting_0e5ebbcf_u_k2719167d__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k2c75c5db__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C9) };
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k2c75c5db() -> Tstrata_types_ErrorKind { __nm_konst(9797746499654317443u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_k2c75c5db", k_strata_kernel_settings_write_setting_0e5ebbcf_u_k2c75c5db__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k393c833f__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k393c833f() -> Arc<String> { __nm_konst(16484740316581948818u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_k393c833f", k_strata_kernel_settings_write_setting_0e5ebbcf_u_k393c833f__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k3b16932e__nm_init() -> Arc<String> {
return Arc::new(String::from("a null is no value of a setting; remove the override instead"));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k3b16932e() -> Arc<String> { __nm_konst(12726722335285262176u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_k3b16932e", k_strata_kernel_settings_write_setting_0e5ebbcf_u_k3b16932e__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k3bd4d1e0__nm_init() -> Arc<String> {
return Arc::new(String::from("setting "));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k3bd4d1e0() -> Arc<String> { __nm_konst(10409315535594146181u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_k3bd4d1e0", k_strata_kernel_settings_write_setting_0e5ebbcf_u_k3bd4d1e0__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k423df7c6__nm_init() -> Arc<String> {
return Arc::new(String::from("setting:team_exists"));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k423df7c6() -> Arc<String> { __nm_konst(2384448282739838234u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_k423df7c6", k_strata_kernel_settings_write_setting_0e5ebbcf_u_k423df7c6__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k4c35cf4d__nm_init() -> Arc<String> {
return Arc::new(String::from("there is no override of "));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k4c35cf4d() -> Arc<String> { __nm_konst(1144449529492888166u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_k4c35cf4d", k_strata_kernel_settings_write_setting_0e5ebbcf_u_k4c35cf4d__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k4d5d8961__nm_init() -> Arc<String> {
return Arc::new(String::from("setting:is_defined"));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k4d5d8961() -> Arc<String> { __nm_konst(17221000711079642085u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_k4d5d8961", k_strata_kernel_settings_write_setting_0e5ebbcf_u_k4d5d8961__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k508fe289__nm_init() -> Arc<String> {
return Arc::new(String::from(" to remove"));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k508fe289() -> Arc<String> { __nm_konst(8528791305625644818u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_k508fe289", k_strata_kernel_settings_write_setting_0e5ebbcf_u_k508fe289__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k560ad26f__nm_init() -> Tstd_Option_deb35bda {
return Tstd_Option_deb35bda { v: Arc::new(__nm_Tstd_Option_deb35bda::C0) };
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k560ad26f() -> Tstd_Option_deb35bda { __nm_konst(12325334277296061752u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_k560ad26f", k_strata_kernel_settings_write_setting_0e5ebbcf_u_k560ad26f__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k569a51e9__nm_init() -> Arc<String> {
return Arc::new(String::from("tenant"));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k569a51e9() -> Arc<String> { __nm_konst(11811624278051195053u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_k569a51e9", k_strata_kernel_settings_write_setting_0e5ebbcf_u_k569a51e9__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k56f995c6__nm_init() -> Arc<Vec<Tstrata_types_DeltaOp>> {
return Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k56f995c6() -> Arc<Vec<Tstrata_types_DeltaOp>> { __nm_konst(13506770147527789262u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_k56f995c6", k_strata_kernel_settings_write_setting_0e5ebbcf_u_k56f995c6__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k572fef9f__nm_init() -> Arc<String> {
return Arc::new(String::from("a write at the team level names the team"));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k572fef9f() -> Arc<String> { __nm_konst(945534325015606434u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_k572fef9f", k_strata_kernel_settings_write_setting_0e5ebbcf_u_k572fef9f__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k57429ac6__nm_init() -> Arc<String> {
return Arc::new(String::from("person"));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k57429ac6() -> Arc<String> { __nm_konst(18219540252718062986u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_k57429ac6", k_strata_kernel_settings_write_setting_0e5ebbcf_u_k57429ac6__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k58cc5729__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k58cc5729() -> Tstrata_types_ErrorKind { __nm_konst(1573654539806948616u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_k58cc5729", k_strata_kernel_settings_write_setting_0e5ebbcf_u_k58cc5729__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k5a2057f5__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k5a2057f5() -> Tstrata_types_ErrorKind { __nm_konst(17515340236202193591u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_k5a2057f5", k_strata_kernel_settings_write_setting_0e5ebbcf_u_k5a2057f5__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k78f9f3e7__nm_init() -> Arc<String> {
return Arc::new(String::from("setting:platform_level_is_the_control_planes"));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k78f9f3e7() -> Arc<String> { __nm_konst(3576119006509598236u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_k78f9f3e7", k_strata_kernel_settings_write_setting_0e5ebbcf_u_k78f9f3e7__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7934c3d4__nm_init() -> Arc<String> {
return Arc::new(String::from("platform"));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7934c3d4() -> Arc<String> { __nm_konst(7915964398175097002u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7934c3d4", k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7934c3d4__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7a5154c6__nm_init() -> Arc<String> {
return Arc::new(String::from(" is at revision "));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7a5154c6() -> Arc<String> { __nm_konst(1884006148288628521u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7a5154c6", k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7a5154c6__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7e4b274b__nm_init() -> Arc<String> {
return Arc::new(String::from("setting:team_only_at_team_level"));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7e4b274b() -> Arc<String> { __nm_konst(8835739746461190630u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7e4b274b", k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7e4b274b__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k868e9b2f__nm_init() -> Arc<String> {
return Arc::new(String::from("the override of "));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k868e9b2f() -> Arc<String> { __nm_konst(15465139863321172986u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_k868e9b2f", k_strata_kernel_settings_write_setting_0e5ebbcf_u_k868e9b2f__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k981d0308__nm_init() -> Arc<String> {
return Arc::new(String::from("setting:revision_is_current"));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k981d0308() -> Arc<String> { __nm_konst(12675158560670837893u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_k981d0308", k_strata_kernel_settings_write_setting_0e5ebbcf_u_k981d0308__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k9aa0b0ff__nm_init() -> Arc<String> {
return Arc::new(String::from("a write at the "));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k9aa0b0ff() -> Arc<String> { __nm_konst(4238947022961991134u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_k9aa0b0ff", k_strata_kernel_settings_write_setting_0e5ebbcf_u_k9aa0b0ff__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k9d2ab40e__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_k9d2ab40e() -> Tstrata_types_ErrorKind { __nm_konst(13660606404935651156u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_k9d2ab40e", k_strata_kernel_settings_write_setting_0e5ebbcf_u_k9d2ab40e__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_ka321a749__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_ka321a749() -> Arc<String> { __nm_konst(6666479015061382456u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_ka321a749", k_strata_kernel_settings_write_setting_0e5ebbcf_u_ka321a749__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb0b2262c__nm_init() -> Arc<String> {
return Arc::new(String::from(" overrides is the maximum of "));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb0b2262c() -> Arc<String> { __nm_konst(14766473228086465317u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb0b2262c", k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb0b2262c__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb814240e__nm_init() -> Arc<String> {
return Arc::new(String::from(" level names no team"));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb814240e() -> Arc<String> { __nm_konst(4190235199865013238u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb814240e", k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb814240e__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb8eb55cd__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb8eb55cd() -> Tstrata_types_ErrorKind { __nm_konst(3565230351857175841u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb8eb55cd", k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb8eb55cd__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_kc0bebb19__nm_init() -> Arc<String> {
return Arc::new(String::from("the platform level of a setting is written by the control plane"));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_kc0bebb19() -> Arc<String> { __nm_konst(10148664404601143365u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_kc0bebb19", k_strata_kernel_settings_write_setting_0e5ebbcf_u_kc0bebb19__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_kc766add0__nm_init() -> Arc<String> {
return Arc::new(String::from(" level needs the capability "));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_kc766add0() -> Arc<String> { __nm_konst(6378395532446310413u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_kc766add0", k_strata_kernel_settings_write_setting_0e5ebbcf_u_kc766add0__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_kca5d8997__nm_init() -> Arc<String> {
return Arc::new(String::from("setting:value_is_allowed"));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_kca5d8997() -> Arc<String> { __nm_konst(14117306391348858265u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_kca5d8997", k_strata_kernel_settings_write_setting_0e5ebbcf_u_kca5d8997__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_kccd2b7bb__nm_init() -> Arc<String> {
return Arc::new(String::from("setting:team_named"));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_kccd2b7bb() -> Arc<String> { __nm_konst(17467767190676515857u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_kccd2b7bb", k_strata_kernel_settings_write_setting_0e5ebbcf_u_kccd2b7bb__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_kce4eef63__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_kce4eef63() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(14564718424894364519u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_kce4eef63", k_strata_kernel_settings_write_setting_0e5ebbcf_u_kce4eef63__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_kdba1da36__nm_init() -> Arc<String> {
return Arc::new(String::from("a lock of the definition closes it"));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_kdba1da36() -> Arc<String> { __nm_konst(7334894729594422789u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_kdba1da36", k_strata_kernel_settings_write_setting_0e5ebbcf_u_kdba1da36__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_kdbd1e97f__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C16) };
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_kdbd1e97f() -> Tstrata_types_ErrorKind { __nm_konst(219885326840656947u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_kdbd1e97f", k_strata_kernel_settings_write_setting_0e5ebbcf_u_kdbd1e97f__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke170b4af__nm_init() -> Arc<Vec<Tstrata_types_EventBody>> {
return Arc::new(Vec::<Tstrata_types_EventBody>::new());
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke170b4af() -> Arc<Vec<Tstrata_types_EventBody>> { __nm_konst(16553533730874225090u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke170b4af", k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke170b4af__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke259e0d6__nm_init() -> Arc<String> {
return Arc::new(String::from("setting:value_has_the_type"));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke259e0d6() -> Arc<String> { __nm_konst(11083535857871284051u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke259e0d6", k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke259e0d6__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke4e5698c__nm_init() -> Arc<String> {
return Arc::new(String::from("no setting "));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke4e5698c() -> Arc<String> { __nm_konst(17884152920193038694u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke4e5698c", k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke4e5698c__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke822df70__nm_init() -> Arc<String> {
return Arc::new(String::from("team"));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke822df70() -> Arc<String> { __nm_konst(13843883858506063707u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke822df70", k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke822df70__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_kf98bfc3c__nm_init() -> Arc<String> {
return Arc::new(String::from("the definition does not allow it"));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_kf98bfc3c() -> Arc<String> { __nm_konst(12948278422234795734u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_kf98bfc3c", k_strata_kernel_settings_write_setting_0e5ebbcf_u_kf98bfc3c__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_kfe1c8396__nm_init() -> Arc<String> {
return Arc::new(String::from("permission:capability:"));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_kfe1c8396() -> Arc<String> { __nm_konst(15644735047463684003u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_kfe1c8396", k_strata_kernel_settings_write_setting_0e5ebbcf_u_kfe1c8396__nm_init) }

fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_kfe8ef075__nm_init() -> Arc<String> {
return Arc::new(String::from("no team "));
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_kfe8ef075() -> Arc<String> { __nm_konst(131234886474728011u64, "k_strata_kernel_settings_write_setting_0e5ebbcf_u_kfe8ef075", k_strata_kernel_settings_write_setting_0e5ebbcf_u_kfe8ef075__nm_init) }

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_o0(mut v_10: Tstrata_types_PrincipalId, mut a3: Tstrata_types_SettingLevel, mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_SettingId, mut a4: Tstd_Option_55a4d743, mut a5: Tstd_Option_c822ccc5, mut a6: u64) -> Tstrata_types_Result_f661cfd8 {
let mut t_11: Arc<Vec<Tstrata_types_Check>>;
let mut t_12: Arc<String>;
let mut t_13: Tstrata_types_Check;
let mut x_14: Arc<Vec<Tstrata_types_Check>>;
let mut r_701: Tstrata_types_Result_f661cfd8;
let mut r_702: Tstrata_types_Result_f661cfd8;
t_11 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kce4eef63();
t_12 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k18d79750();
t_13 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_12, v_10.f_0.clone());
x_14 = { let mut __t = t_11; let __v = t_13; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
let mut t_15: Tstrata_types_ErrorKind;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Tstrata_types_DomainError;
t_15 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb8eb55cd();
t_16 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k78f9f3e7();
t_17 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kc0bebb19();
t_18 = k_strata_kernel_settings_refuse_919fcf01_u(x_14, t_15, t_16, t_17);
r_701 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_18)) };
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_701 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_o1(a0, a1, x_14, a2, a3, a4, v_10, a5, a6);
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_701 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_o12(a0, a1, x_14, a2, a3, a4, v_10, a5, a6);
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_701 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_o23(a0, a2, x_14, a3, a4, v_10, a5, a1, a6);
}
_ => {
__nm_trap();
}
}
}
r_702 = r_701;
return r_702;
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_o1(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Context, mut x_14: Arc<Vec<Tstrata_types_Check>>, mut a2: Tstrata_types_SettingId, mut a3: Tstrata_types_SettingLevel, mut a4: Tstd_Option_55a4d743, mut v_10: Tstrata_types_PrincipalId, mut a5: Tstd_Option_c822ccc5, mut a6: u64) -> Tstrata_types_Result_f661cfd8 {
let mut x_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut x_22: Arc<String>;
let mut t_23: Tstrata_types_Grant;
let mut t_24: Tstd_Set_1aa56dfa;
let mut t_25: u8;
let mut r_252: Tstrata_types_Result_f661cfd8;
let mut r_701: Tstrata_types_Result_f661cfd8;
x_19 = k_strata_kernel_settings_SETTING_WRITE_TEN_d4d4d81c(0u8);
t_20 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kfe1c8396();
t_21 = k_strata_kernel_settings_SETTING_WRITE_TEN_d4d4d81c(0u8);
x_22 = __nm_cat(t_20, &*{t_21});
t_23 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(x_19.clone())) };
t_24 = k_std_set_singleton_448112f6(t_23);
t_25 = k_strata_kernel_rules_holds_any_eacfda35_u(a0.clone(), a1.f_1.clone(), t_24);
if (t_25) != 0 {
r_252 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_o2(x_19, x_22, x_14, a0, a2, a3, a4, v_10, a5, a1, a6);
} else {
r_252 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_o11(a3, x_19, x_14, x_22);
}
r_701 = r_252;
return r_701;
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_o10(mut a3: Tstrata_types_SettingLevel, mut v_36: Tstrata_types_SettingDef, mut a2: Tstrata_types_SettingId, mut x_39: Arc<Vec<Tstrata_types_Check>>) -> Tstrata_types_Result_f661cfd8 {
let mut t_227: Tstrata_types_ErrorKind;
let mut t_228: Arc<String>;
let mut t_229: Arc<String>;
let mut t_230: Arc<String>;
let mut r_231: Arc<String>;
let mut t_232: Arc<String>;
let mut t_233: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>;
let mut t_234: u8;
let mut r_235: Arc<String>;
let mut t_236: Arc<String>;
let mut t_237: Arc<String>;
let mut t_238: Arc<String>;
let mut t_239: Arc<String>;
let mut t_240: Arc<String>;
let mut t_241: Tstrata_types_DomainError;
let mut r_242: Tstrata_types_Result_f661cfd8;
t_227 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb8eb55cd();
t_228 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k22e03dac();
t_229 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k3bd4d1e0();
t_230 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k26fd6802();
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_231 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7934c3d4();
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_231 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k569a51e9();
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_231 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke822df70();
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_231 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k57429ac6();
}
_ => {
__nm_trap();
}
}
}
t_232 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k1253b31f();
t_233 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_234 = k_std_set_has_bc5e3875_u(t_233, v_36.f_4, a3);
if (t_234) != 0 {
r_235 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kdba1da36();
} else {
r_235 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kf98bfc3c();
}
t_236 = __nm_cat(t_232, &*{r_235});
t_237 = __nm_cat(r_231, &*{t_236});
t_238 = __nm_cat(t_230, &*{t_237});
t_239 = __nm_cat(a2.f_0, &*{t_238});
t_240 = __nm_cat(t_229, &*{t_239});
t_241 = k_strata_kernel_settings_refuse_919fcf01_u(x_39, t_227, t_228, t_240);
r_242 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_241)) };
return r_242;
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_o11(mut a3: Tstrata_types_SettingLevel, mut x_19: Arc<String>, mut x_14: Arc<Vec<Tstrata_types_Check>>, mut x_22: Arc<String>) -> Tstrata_types_Result_f661cfd8 {
let mut t_244: Tstrata_types_ErrorKind;
let mut t_245: Arc<String>;
let mut r_246: Arc<String>;
let mut t_247: Arc<String>;
let mut t_248: Arc<String>;
let mut t_249: Arc<String>;
let mut t_250: Arc<String>;
let mut t_251: Tstrata_types_DomainError;
let mut r_252: Tstrata_types_Result_f661cfd8;
t_244 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k58cc5729();
t_245 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k9aa0b0ff();
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingLevel::C0 => {
r_246 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7934c3d4();
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_246 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k569a51e9();
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_246 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke822df70();
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_246 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k57429ac6();
}
_ => {
__nm_trap();
}
}
}
t_247 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kc766add0();
t_248 = __nm_cat(t_247, &*{x_19});
t_249 = __nm_cat(r_246, &*{t_248});
t_250 = __nm_cat(t_245, &*{t_249});
t_251 = k_strata_kernel_settings_refuse_919fcf01_u(x_14, t_244, x_22, t_250);
r_252 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_251)) };
return r_252;
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_o12(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Context, mut x_14: Arc<Vec<Tstrata_types_Check>>, mut a2: Tstrata_types_SettingId, mut a3: Tstrata_types_SettingLevel, mut a4: Tstd_Option_55a4d743, mut v_10: Tstrata_types_PrincipalId, mut a5: Tstd_Option_c822ccc5, mut a6: u64) -> Tstrata_types_Result_f661cfd8 {
let mut x_253: Arc<String>;
let mut t_254: Arc<String>;
let mut t_255: Arc<String>;
let mut x_256: Arc<String>;
let mut t_257: Tstrata_types_Grant;
let mut t_258: Tstd_Set_1aa56dfa;
let mut t_259: u8;
let mut r_486: Tstrata_types_Result_f661cfd8;
let mut r_701: Tstrata_types_Result_f661cfd8;
x_253 = k_strata_kernel_settings_SETTING_WRITE_TEA_f9fc0caa(0u8);
t_254 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kfe1c8396();
t_255 = k_strata_kernel_settings_SETTING_WRITE_TEA_f9fc0caa(0u8);
x_256 = __nm_cat(t_254, &*{t_255});
t_257 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(x_253.clone())) };
t_258 = k_std_set_singleton_448112f6(t_257);
t_259 = k_strata_kernel_rules_holds_any_eacfda35_u(a0.clone(), a1.f_1.clone(), t_258);
if (t_259) != 0 {
r_486 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_o13(x_253, x_256, x_14, a0, a2, a3, a4, v_10, a5, a1, a6);
} else {
r_486 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_o22(a3, x_253, x_14, x_256);
}
r_701 = r_486;
return r_701;
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_o13(mut x_253: Arc<String>, mut x_256: Arc<String>, mut x_14: Arc<Vec<Tstrata_types_Check>>, mut a0: Tstrata_types_TenantState, mut a2: Tstrata_types_SettingId, mut a3: Tstrata_types_SettingLevel, mut a4: Tstd_Option_55a4d743, mut v_10: Tstrata_types_PrincipalId, mut a5: Tstd_Option_c822ccc5, mut a1: Tstrata_types_Context, mut a6: u64) -> Tstrata_types_Result_f661cfd8 {
let mut t_260: Arc<String>;
let mut t_261: Arc<String>;
let mut t_262: Tstrata_types_Check;
let mut x_263: Arc<Vec<Tstrata_types_Check>>;
let mut t_264: Tstd_Option_81423e43;
let mut r_477: Tstrata_types_Result_f661cfd8;
let mut r_486: Tstrata_types_Result_f661cfd8;
t_260 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k2719167d();
t_261 = __nm_cat(t_260, &*{x_253});
t_262 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(x_256, t_261);
x_263 = { let mut __t = x_14; let __v = t_262; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_264 = k_strata_kernel_settings_definition_4873b07d_u(a0.f_5.clone(), a2.clone());
{ let __nm_s = t_264;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_81423e43::C0 => {
let mut t_265: Tstrata_types_ErrorKind;
let mut t_266: Arc<String>;
let mut t_267: Arc<String>;
let mut t_268: Arc<String>;
let mut t_269: Tstrata_types_DomainError;
t_265 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k9d2ab40e();
t_266 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k4d5d8961();
t_267 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke4e5698c();
t_268 = __nm_cat(t_267, &*{a2.f_0});
t_269 = k_strata_kernel_settings_refuse_919fcf01_u(x_263, t_265, t_266, t_268);
r_477 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_269)) };
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
let mut v_270: Tstrata_types_SettingDef;
v_270 = __f0;
r_477 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_o14(a2, x_263, v_270, a3, a4, a0, v_10, a5, a1, a6);
}
_ => {
__nm_trap();
}
}
}
r_486 = r_477;
return r_486;
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_o14(mut a2: Tstrata_types_SettingId, mut x_263: Arc<Vec<Tstrata_types_Check>>, mut v_270: Tstrata_types_SettingDef, mut a3: Tstrata_types_SettingLevel, mut a4: Tstd_Option_55a4d743, mut a0: Tstrata_types_TenantState, mut v_10: Tstrata_types_PrincipalId, mut a5: Tstd_Option_c822ccc5, mut a1: Tstrata_types_Context, mut a6: u64) -> Tstrata_types_Result_f661cfd8 {
let mut t_271: Arc<String>;
let mut t_272: Tstrata_types_Check;
let mut x_273: Arc<Vec<Tstrata_types_Check>>;
let mut t_274: u8;
let mut r_476: Tstrata_types_Result_f661cfd8;
let mut r_477: Tstrata_types_Result_f661cfd8;
t_271 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k4d5d8961();
t_272 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_271, a2.f_0.clone());
x_273 = { let mut __t = x_263; let __v = t_272; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_274 = k_strata_kernel_settings_is_open_4b796051_u(v_270.clone(), a3.clone());
if (t_274) != 0 {
r_476 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_o15(a3, x_273, a4, a0, v_10, a5, v_270, a1, a2, a6);
} else {
r_476 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_o21(a3, v_270, a2, x_273);
}
r_477 = r_476;
return r_477;
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_o15(mut a3: Tstrata_types_SettingLevel, mut x_273: Arc<Vec<Tstrata_types_Check>>, mut a4: Tstd_Option_55a4d743, mut a0: Tstrata_types_TenantState, mut v_10: Tstrata_types_PrincipalId, mut a5: Tstd_Option_c822ccc5, mut v_270: Tstrata_types_SettingDef, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_SettingId, mut a6: u64) -> Tstrata_types_Result_f661cfd8 {
let mut t_275: Arc<String>;
let mut r_276: Arc<String>;
let mut t_277: Tstrata_types_Check;
let mut x_278: Arc<Vec<Tstrata_types_Check>>;
let mut r_327: Tstrata_types_Result_e830d00b;
let mut x_328: Tstrata_types_Result_e830d00b;
let mut r_460: Tstrata_types_Result_f661cfd8;
let mut r_476: Tstrata_types_Result_f661cfd8;
t_275 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k22e03dac();
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_276 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7934c3d4();
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_276 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k569a51e9();
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_276 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke822df70();
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_276 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k57429ac6();
}
_ => {
__nm_trap();
}
}
}
t_277 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_275, r_276);
x_278 = { let mut __t = x_273; let __v = t_277; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_55a4d743::C0 => {
r_327 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_o16(a3.clone(), x_278.clone(), a0.clone(), v_10.clone());
}
__nm_Tstd_Option_55a4d743::C1(__f0) => {
let mut v_293: Tstrata_types_TeamId;
v_293 = __f0;
r_327 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_o17(a3.clone(), a0.clone(), v_293, x_278.clone());
}
_ => {
__nm_trap();
}
}
}
x_328 = r_327;
{ let __nm_s = x_328;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
let mut v_329: Arc<String>;
v_329 = __f0;
r_460 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_o18(a5, x_278, v_270, a0, a1, a2, a3, v_329, a6, v_10);
}
__nm_Tstrata_types_Result_e830d00b::C1(__f0) => {
let mut v_459: Tstrata_types_DomainError;
v_459 = __f0;
r_460 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(v_459)) };
}
_ => {
__nm_trap();
}
}
}
r_476 = r_460;
return r_476;
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_o16(mut a3: Tstrata_types_SettingLevel, mut x_278: Arc<Vec<Tstrata_types_Check>>, mut a0: Tstrata_types_TenantState, mut v_10: Tstrata_types_PrincipalId) -> Tstrata_types_Result_e830d00b {
let mut r_292: Tstrata_types_Result_e830d00b;
let mut r_327: Tstrata_types_Result_e830d00b;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
let mut t_279: Tstrata_types_ErrorKind;
let mut t_280: Arc<String>;
let mut t_281: Arc<String>;
let mut r_282: Arc<String>;
let mut t_283: Arc<String>;
let mut t_284: Arc<String>;
let mut t_285: Arc<String>;
let mut t_286: Tstrata_types_DomainError;
t_279 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb8eb55cd();
t_280 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7e4b274b();
t_281 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k9aa0b0ff();
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingLevel::C0 => {
r_282 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7934c3d4();
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_282 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k569a51e9();
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_282 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke822df70();
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_282 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k57429ac6();
}
_ => {
__nm_trap();
}
}
}
t_283 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb814240e();
t_284 = __nm_cat(r_282, &*{t_283});
t_285 = __nm_cat(t_281, &*{t_284});
t_286 = k_strata_kernel_settings_refuse_919fcf01_u(x_278, t_279, t_280, t_285);
r_292 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_286)) };
}
__nm_Tstrata_types_SettingLevel::C1 => {
let mut t_287: Arc<String>;
t_287 = a0.f_0.f_0;
r_292 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(t_287)) };
}
__nm_Tstrata_types_SettingLevel::C2 => {
let mut t_288: Tstrata_types_ErrorKind;
let mut t_289: Arc<String>;
let mut t_290: Arc<String>;
let mut t_291: Tstrata_types_DomainError;
t_288 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb8eb55cd();
t_289 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kccd2b7bb();
t_290 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k572fef9f();
t_291 = k_strata_kernel_settings_refuse_919fcf01_u(x_278, t_288, t_289, t_290);
r_292 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_291)) };
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_292 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(v_10.f_0)) };
}
_ => {
__nm_trap();
}
}
}
r_327 = r_292;
return r_327;
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_o17(mut a3: Tstrata_types_SettingLevel, mut a0: Tstrata_types_TenantState, mut v_293: Tstrata_types_TeamId, mut x_278: Arc<Vec<Tstrata_types_Check>>) -> Tstrata_types_Result_e830d00b {
let mut r_326: Tstrata_types_Result_e830d00b;
let mut r_327: Tstrata_types_Result_e830d00b;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C2 => {
let mut t_310: Tstd_Option_f234e490;
let mut r_317: Tstrata_types_Result_e830d00b;
t_310 = k_strata_kernel_schema_TenantSchema_team_03cda6cd_u(a0.f_5, v_293.clone());
{ let __nm_s = t_310;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f234e490::C0 => {
let mut t_311: Tstrata_types_ErrorKind;
let mut t_312: Arc<String>;
let mut t_313: Arc<String>;
let mut t_314: Arc<String>;
let mut t_315: Tstrata_types_DomainError;
t_311 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb8eb55cd();
t_312 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k423df7c6();
t_313 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kfe8ef075();
t_314 = __nm_cat(t_313, &*{v_293.f_0});
t_315 = k_strata_kernel_settings_refuse_919fcf01_u(x_278, t_311, t_312, t_314);
r_317 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_315)) };
}
__nm_Tstd_Option_f234e490::C1(__f0) => {
r_317 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(v_293.f_0)) };
}
_ => {
__nm_trap();
}
}
}
r_326 = r_317;
}
_ => {
let mut t_294: Tstrata_types_ErrorKind;
let mut t_295: Arc<String>;
let mut t_296: Arc<String>;
let mut r_297: Arc<String>;
let mut t_298: Arc<String>;
let mut t_299: Arc<String>;
let mut t_300: Arc<String>;
let mut t_301: Tstrata_types_DomainError;
t_294 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb8eb55cd();
t_295 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7e4b274b();
t_296 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k9aa0b0ff();
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingLevel::C0 => {
r_297 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7934c3d4();
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_297 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k569a51e9();
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_297 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke822df70();
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_297 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k57429ac6();
}
_ => {
__nm_trap();
}
}
}
t_298 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb814240e();
t_299 = __nm_cat(r_297, &*{t_298});
t_300 = __nm_cat(t_296, &*{t_299});
t_301 = k_strata_kernel_settings_refuse_919fcf01_u(x_278, t_294, t_295, t_300);
r_326 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_301)) };
}
}
}
r_327 = r_326;
return r_327;
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_o18(mut a5: Tstd_Option_c822ccc5, mut x_278: Arc<Vec<Tstrata_types_Check>>, mut v_270: Tstrata_types_SettingDef, mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_SettingId, mut a3: Tstrata_types_SettingLevel, mut v_329: Arc<String>, mut a6: u64, mut v_10: Tstrata_types_PrincipalId) -> Tstrata_types_Result_f661cfd8 {
let mut r_375: Tstrata_types_Result_c7820ccb;
let mut x_376: Tstrata_types_Result_c7820ccb;
let mut r_458: Tstrata_types_Result_f661cfd8;
let mut r_460: Tstrata_types_Result_f661cfd8;
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_375 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(x_278)) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_330: Tstrata_types_Value;
v_330 = __f0.clone();
r_375 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_o19(v_330, x_278, v_270, a0.clone(), a1.clone(), a2.clone());
}
_ => {
__nm_trap();
}
}
}
x_376 = r_375;
{ let __nm_s = x_376;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c7820ccb::C0(__f0) => {
let mut v_377: Arc<Vec<Tstrata_types_Check>>;
v_377 = __f0;
r_458 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_o20(a0, a2, a3, v_329, a6, v_377, a5, v_10, a1);
}
__nm_Tstrata_types_Result_c7820ccb::C1(__f0) => {
let mut v_457: Tstrata_types_DomainError;
v_457 = __f0;
r_458 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(v_457)) };
}
_ => {
__nm_trap();
}
}
}
r_460 = r_458;
return r_460;
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_o19(mut v_330: Tstrata_types_Value, mut x_278: Arc<Vec<Tstrata_types_Check>>, mut v_270: Tstrata_types_SettingDef, mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_SettingId) -> Tstrata_types_Result_c7820ccb {
let mut t_331: u8;
let mut r_374: Tstrata_types_Result_c7820ccb;
let mut r_375: Tstrata_types_Result_c7820ccb;
t_331 = k_strata_kernel_types_Value_is_null_1f043704(v_330.clone());
if (t_331) != 0 {
let mut t_332: Tstrata_types_ErrorKind;
let mut t_333: Arc<String>;
let mut t_334: Arc<String>;
let mut t_335: Tstrata_types_DomainError;
t_332 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k2c75c5db();
t_333 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke259e0d6();
t_334 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k3b16932e();
t_335 = k_strata_kernel_settings_refuse_919fcf01_u(x_278, t_332, t_333, t_334);
r_374 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_335)) };
} else {
let mut t_336: Arc<String>;
let mut t_337: Tstd_Option_01f6520e;
let mut r_373: Tstrata_types_Result_c7820ccb;
t_336 = v_270.f_2.f_0.clone();
t_337 = k_strata_kernel_settings_type_problem_e4ffa5bd_u(t_336, v_330.clone());
{ let __nm_s = t_337;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_01f6520e::C0 => {
let mut r_364: Tstrata_types_Result_c7820ccb;
{ let __nm_s = v_270.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_94b86190::C0 => {
let mut t_338: Arc<String>;
let mut t_339: Arc<String>;
let mut t_340: Tstrata_types_Check;
let mut t_341: Arc<Vec<Tstrata_types_Check>>;
t_338 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke259e0d6();
t_339 = v_270.f_2.f_0;
t_340 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_338, t_339);
t_341 = { let mut __t = x_278; let __v = t_340; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
r_364 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(t_341)) };
}
__nm_Tstd_Option_94b86190::C1(__f0) => {
let mut v_342: Tstrata_types_SettingAllowed;
let mut t_343: Tstd_Option_930dde03;
let mut r_363: Tstrata_types_Result_c7820ccb;
v_342 = __f0;
t_343 = k_strata_kernel_settings_allowed_problem_a3fa7e2f_u(a0, a1, v_342, v_330);
{ let __nm_s = t_343;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_930dde03::C0 => {
let mut t_344: Arc<String>;
let mut t_345: Arc<String>;
let mut t_346: Tstrata_types_Check;
let mut t_347: Arc<Vec<Tstrata_types_Check>>;
let mut t_348: Arc<String>;
let mut t_349: Arc<String>;
let mut t_350: Tstrata_types_Check;
let mut t_351: Arc<Vec<Tstrata_types_Check>>;
t_344 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke259e0d6();
t_345 = v_270.f_2.f_0.clone();
t_346 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_344, t_345);
t_347 = { let mut __t = x_278; let __v = t_346; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_348 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kca5d8997();
t_349 = v_270.f_2.f_0;
t_350 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_348, t_349);
t_351 = { let mut __t = t_347; let __v = t_350; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
r_363 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(t_351)) };
}
__nm_Tstd_Option_930dde03::C1(__f0) => {
let mut v_352: Tstd_Tuple3_738af0b6;
let mut t_353: Arc<String>;
let mut t_354: Arc<String>;
let mut t_355: Tstrata_types_Check;
let mut t_356: Arc<Vec<Tstrata_types_Check>>;
let mut t_357: Arc<String>;
let mut t_358: Arc<String>;
let mut t_359: Arc<String>;
let mut t_360: Arc<String>;
let mut t_361: Arc<String>;
let mut t_362: Tstrata_types_DomainError;
v_352 = __f0;
t_353 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke259e0d6();
t_354 = v_270.f_2.f_0;
t_355 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_353, t_354);
t_356 = { let mut __t = x_278; let __v = t_355; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_357 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k3bd4d1e0();
t_358 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ka321a749();
t_359 = __nm_cat(t_358, &*{v_352.f_2});
t_360 = __nm_cat(a2.f_0, &*{t_359});
t_361 = __nm_cat(t_357, &*{t_360});
t_362 = k_strata_kernel_settings_refuse_919fcf01_u(t_356, v_352.f_0, v_352.f_1, t_361);
r_363 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_362)) };
}
_ => {
__nm_trap();
}
}
}
r_364 = r_363;
}
_ => {
__nm_trap();
}
}
}
r_373 = r_364;
}
__nm_Tstd_Option_01f6520e::C1(__f0) => {
let mut v_365: Tstd_Tuple2_72ac6b2c;
let mut t_366: Arc<String>;
let mut t_367: Arc<String>;
let mut t_368: Arc<String>;
let mut t_369: Arc<String>;
let mut t_370: Arc<String>;
let mut t_371: Arc<String>;
let mut t_372: Tstrata_types_DomainError;
v_365 = __f0;
t_366 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke259e0d6();
t_367 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k3bd4d1e0();
t_368 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ka321a749();
t_369 = __nm_cat(t_368, &*{v_365.f_1});
t_370 = __nm_cat(a2.f_0, &*{t_369});
t_371 = __nm_cat(t_367, &*{t_370});
t_372 = k_strata_kernel_settings_refuse_919fcf01_u(x_278, v_365.f_0, t_366, t_371);
r_373 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_372)) };
}
_ => {
__nm_trap();
}
}
}
r_374 = r_373;
}
r_375 = r_374;
return r_375;
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_o2(mut x_19: Arc<String>, mut x_22: Arc<String>, mut x_14: Arc<Vec<Tstrata_types_Check>>, mut a0: Tstrata_types_TenantState, mut a2: Tstrata_types_SettingId, mut a3: Tstrata_types_SettingLevel, mut a4: Tstd_Option_55a4d743, mut v_10: Tstrata_types_PrincipalId, mut a5: Tstd_Option_c822ccc5, mut a1: Tstrata_types_Context, mut a6: u64) -> Tstrata_types_Result_f661cfd8 {
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Tstrata_types_Check;
let mut x_29: Arc<Vec<Tstrata_types_Check>>;
let mut t_30: Tstd_Option_81423e43;
let mut r_243: Tstrata_types_Result_f661cfd8;
let mut r_252: Tstrata_types_Result_f661cfd8;
t_26 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k2719167d();
t_27 = __nm_cat(t_26, &*{x_19});
t_28 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(x_22, t_27);
x_29 = { let mut __t = x_14; let __v = t_28; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_30 = k_strata_kernel_settings_definition_4873b07d_u(a0.f_5.clone(), a2.clone());
{ let __nm_s = t_30;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_81423e43::C0 => {
let mut t_31: Tstrata_types_ErrorKind;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Tstrata_types_DomainError;
t_31 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k9d2ab40e();
t_32 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k4d5d8961();
t_33 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke4e5698c();
t_34 = __nm_cat(t_33, &*{a2.f_0});
t_35 = k_strata_kernel_settings_refuse_919fcf01_u(x_29, t_31, t_32, t_34);
r_243 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_35)) };
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
let mut v_36: Tstrata_types_SettingDef;
v_36 = __f0;
r_243 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_o3(a2, x_29, v_36, a3, a4, a0, v_10, a5, a1, a6);
}
_ => {
__nm_trap();
}
}
}
r_252 = r_243;
return r_252;
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_o20(mut a0: Tstrata_types_TenantState, mut a2: Tstrata_types_SettingId, mut a3: Tstrata_types_SettingLevel, mut v_329: Arc<String>, mut a6: u64, mut v_377: Arc<Vec<Tstrata_types_Check>>, mut a5: Tstd_Option_c822ccc5, mut v_10: Tstrata_types_PrincipalId, mut a1: Tstrata_types_Context) -> Tstrata_types_Result_f661cfd8 {
let mut r_381: Tstd_Option_deb35bda;
let mut x_382: Tstd_Option_deb35bda;
let mut r_384: u64;
let mut x_385: u64;
let mut t_386: u8;
let mut r_456: Tstrata_types_Result_f661cfd8;
let mut r_458: Tstrata_types_Result_f661cfd8;
{ let __nm_s = a0.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_381 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k560ad26f();
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
let mut v_378: Tstrata_types_SettingValues;
let mut t_379: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_380: Arc<String>;
v_378 = __f0.clone();
t_379 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_380 = k_strata_kernel_settings_override_key_33b5d0f9_u(a2.clone(), a3.clone(), v_329.clone());
r_381 = k_std_map_get_13336c4e_u(t_379, v_378.f_0, t_380);
}
_ => {
__nm_trap();
}
}
}
x_382 = r_381;
{ let __nm_s = x_382.clone();
match &*__nm_s.v {
__nm_Tstd_Option_deb35bda::C0 => {
r_384 = 0u64;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
let mut v_383: Tstrata_types_SettingOverride;
v_383 = __f0.clone();
r_384 = v_383.f_4;
}
_ => {
__nm_trap();
}
}
}
x_385 = r_384;
t_386 = (((a6) == (x_385)) as u8);
if (t_386) != 0 {
let mut t_387: Arc<String>;
let mut t_388: Big;
let mut t_389: Arc<String>;
let mut t_390: Tstrata_types_Check;
let mut x_391: Arc<Vec<Tstrata_types_Check>>;
let mut r_393: u8;
let mut r_395: u8;
let mut t_396: u8;
let mut r_440: Tstrata_types_Result_f661cfd8;
t_387 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k981d0308();
t_388 = __nm_bofu(((x_385) as u128));
t_389 = __nm_bdec(t_388);
t_390 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_387, t_389);
x_391 = { let mut __t = v_377; let __v = t_390; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_393 = 1u8;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
r_393 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_382.clone();
match &*__nm_s.v {
__nm_Tstd_Option_deb35bda::C0 => {
r_395 = 1u8;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
r_395 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_396 = ((r_393) & (r_395));
if (t_396) != 0 {
let mut t_397: Tstrata_types_ErrorKind;
let mut t_398: Arc<String>;
let mut t_399: Arc<String>;
let mut t_400: Arc<String>;
let mut t_401: Arc<String>;
let mut t_402: Arc<String>;
let mut t_403: Tstrata_types_DomainError;
t_397 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb8eb55cd();
t_398 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k24ca7e44();
t_399 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k4c35cf4d();
t_400 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k508fe289();
t_401 = __nm_cat(a2.f_0, &*{t_400});
t_402 = __nm_cat(t_399, &*{t_401});
t_403 = k_strata_kernel_settings_refuse_919fcf01_u(x_391, t_397, t_398, t_402);
r_440 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_403)) };
} else {
let mut r_405: Big;
let mut x_406: Big;
let mut r_408: u8;
let mut r_410: u8;
let mut t_411: Big;
let mut t_412: u8;
let mut t_413: u8;
let mut t_414: u8;
let mut r_439: Tstrata_types_Result_f661cfd8;
{ let __nm_s = a0.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_405 = Big::S(0i64);
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
let mut v_404: Tstrata_types_SettingValues;
v_404 = __f0.clone();
r_405 = k_std_map_size_7f8d5389(v_404.f_0);
}
_ => {
__nm_trap();
}
}
}
x_406 = r_405;
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_408 = 0u8;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
r_408 = 1u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_382;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb35bda::C0 => {
r_410 = 1u8;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
r_410 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_411 = k_strata_kernel_limits_MAX_SETTING_OVERRID_cee896eb(0u8);
t_412 = __nm_ble(t_411, x_406.clone());
t_413 = ((r_410) & (t_412));
t_414 = ((r_408) & (t_413));
if (t_414) != 0 {
let mut t_415: Tstrata_types_ErrorKind;
let mut t_416: Arc<String>;
let mut t_417: Arc<String>;
let mut t_418: Arc<String>;
let mut t_419: Big;
let mut t_420: Arc<String>;
let mut t_421: Arc<String>;
let mut t_422: Arc<String>;
let mut t_423: Tstrata_types_DomainError;
t_415 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k5a2057f5();
t_416 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k164295ca();
t_417 = __nm_bdec(x_406);
t_418 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb0b2262c();
t_419 = k_strata_kernel_limits_MAX_SETTING_OVERRID_cee896eb(0u8);
t_420 = __nm_bdec(t_419);
t_421 = __nm_cat(t_418, &*{t_420});
t_422 = __nm_cat(t_417, &*{t_421});
t_423 = k_strata_kernel_settings_refuse_919fcf01_u(x_391, t_415, t_416, t_422);
r_439 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_423)) };
} else {
let mut t_424: u64;
let mut x_425: u64;
let mut r_428: Tstrata_types_DeltaOp;
let mut x_429: Tstrata_types_DeltaOp;
let mut t_430: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_431: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_432: Tstrata_types_DeltaOp;
let mut t_433: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_434: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_435: Tstrata_types_EventBody;
let mut t_436: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_437: Tstrata_types_Output;
let mut t_438: Tstrata_kernel_settings_SettingDecision;
t_424 = k_strata_kernel_settings_tenant_revision_e2978f36_u(a0, a2.clone());
x_425 = (t_424).wrapping_add(1u64);
{ let __nm_s = a5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_428 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C6(a2.clone(), a3.clone(), v_329.clone())) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_426: Tstrata_types_Value;
let mut t_427: Tstrata_types_SettingOverride;
v_426 = __f0;
t_427 = Tstrata_types_SettingOverride { f_0: a2.clone(), f_1: a3.clone(), f_2: v_329.clone(), f_3: v_426, f_4: x_425, f_5: v_10, f_6: a1.f_3 };
r_428 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C5(t_427)) };
}
_ => {
__nm_trap();
}
}
}
x_429 = r_428;
t_430 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k56f995c6();
t_431 = { let mut __t = t_430; let __v = x_429; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_432 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C7(a2.clone(), x_425)) };
t_433 = { let mut __t = t_431; let __v = t_432; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_434 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke170b4af();
t_435 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C7(a2.clone(), a3, v_329)) };
t_436 = { let mut __t = t_434; let __v = t_435; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_437 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C7(a2, x_425)) };
t_438 = Tstrata_kernel_settings_SettingDecision { f_0: t_433, f_1: t_436, f_2: x_391, f_3: t_437 };
r_439 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C0(t_438)) };
}
r_440 = r_439;
}
r_456 = r_440;
} else {
let mut t_441: Tstrata_types_ErrorKind;
let mut t_442: Arc<String>;
let mut t_443: Arc<String>;
let mut t_444: Arc<String>;
let mut t_445: Big;
let mut t_446: Arc<String>;
let mut t_447: Arc<String>;
let mut t_448: Big;
let mut t_449: Arc<String>;
let mut t_450: Arc<String>;
let mut t_451: Arc<String>;
let mut t_452: Arc<String>;
let mut t_453: Arc<String>;
let mut t_454: Arc<String>;
let mut t_455: Tstrata_types_DomainError;
t_441 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kdbd1e97f();
t_442 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k981d0308();
t_443 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k868e9b2f();
t_444 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7a5154c6();
t_445 = __nm_bofu(((x_385) as u128));
t_446 = __nm_bdec(t_445);
t_447 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k393c833f();
t_448 = __nm_bofu(((a6) as u128));
t_449 = __nm_bdec(t_448);
t_450 = __nm_cat(t_447, &*{t_449});
t_451 = __nm_cat(t_446, &*{t_450});
t_452 = __nm_cat(t_444, &*{t_451});
t_453 = __nm_cat(a2.f_0, &*{t_452});
t_454 = __nm_cat(t_443, &*{t_453});
t_455 = k_strata_kernel_settings_refuse_919fcf01_u(v_377, t_441, t_442, t_454);
r_456 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_455)) };
}
r_458 = r_456;
return r_458;
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_o21(mut a3: Tstrata_types_SettingLevel, mut v_270: Tstrata_types_SettingDef, mut a2: Tstrata_types_SettingId, mut x_273: Arc<Vec<Tstrata_types_Check>>) -> Tstrata_types_Result_f661cfd8 {
let mut t_461: Tstrata_types_ErrorKind;
let mut t_462: Arc<String>;
let mut t_463: Arc<String>;
let mut t_464: Arc<String>;
let mut r_465: Arc<String>;
let mut t_466: Arc<String>;
let mut t_467: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>;
let mut t_468: u8;
let mut r_469: Arc<String>;
let mut t_470: Arc<String>;
let mut t_471: Arc<String>;
let mut t_472: Arc<String>;
let mut t_473: Arc<String>;
let mut t_474: Arc<String>;
let mut t_475: Tstrata_types_DomainError;
let mut r_476: Tstrata_types_Result_f661cfd8;
t_461 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb8eb55cd();
t_462 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k22e03dac();
t_463 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k3bd4d1e0();
t_464 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k26fd6802();
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_465 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7934c3d4();
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_465 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k569a51e9();
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_465 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke822df70();
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_465 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k57429ac6();
}
_ => {
__nm_trap();
}
}
}
t_466 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k1253b31f();
t_467 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_468 = k_std_set_has_bc5e3875_u(t_467, v_270.f_4, a3);
if (t_468) != 0 {
r_469 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kdba1da36();
} else {
r_469 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kf98bfc3c();
}
t_470 = __nm_cat(t_466, &*{r_469});
t_471 = __nm_cat(r_465, &*{t_470});
t_472 = __nm_cat(t_464, &*{t_471});
t_473 = __nm_cat(a2.f_0, &*{t_472});
t_474 = __nm_cat(t_463, &*{t_473});
t_475 = k_strata_kernel_settings_refuse_919fcf01_u(x_273, t_461, t_462, t_474);
r_476 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_475)) };
return r_476;
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_o22(mut a3: Tstrata_types_SettingLevel, mut x_253: Arc<String>, mut x_14: Arc<Vec<Tstrata_types_Check>>, mut x_256: Arc<String>) -> Tstrata_types_Result_f661cfd8 {
let mut t_478: Tstrata_types_ErrorKind;
let mut t_479: Arc<String>;
let mut r_480: Arc<String>;
let mut t_481: Arc<String>;
let mut t_482: Arc<String>;
let mut t_483: Arc<String>;
let mut t_484: Arc<String>;
let mut t_485: Tstrata_types_DomainError;
let mut r_486: Tstrata_types_Result_f661cfd8;
t_478 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k58cc5729();
t_479 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k9aa0b0ff();
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingLevel::C0 => {
r_480 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7934c3d4();
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_480 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k569a51e9();
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_480 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke822df70();
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_480 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k57429ac6();
}
_ => {
__nm_trap();
}
}
}
t_481 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kc766add0();
t_482 = __nm_cat(t_481, &*{x_253});
t_483 = __nm_cat(r_480, &*{t_482});
t_484 = __nm_cat(t_479, &*{t_483});
t_485 = k_strata_kernel_settings_refuse_919fcf01_u(x_14, t_478, x_256, t_484);
r_486 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_485)) };
return r_486;
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_o23(mut a0: Tstrata_types_TenantState, mut a2: Tstrata_types_SettingId, mut x_14: Arc<Vec<Tstrata_types_Check>>, mut a3: Tstrata_types_SettingLevel, mut a4: Tstd_Option_55a4d743, mut v_10: Tstrata_types_PrincipalId, mut a5: Tstd_Option_c822ccc5, mut a1: Tstrata_types_Context, mut a6: u64) -> Tstrata_types_Result_f661cfd8 {
let mut t_487: Tstd_Option_81423e43;
let mut r_700: Tstrata_types_Result_f661cfd8;
let mut r_701: Tstrata_types_Result_f661cfd8;
t_487 = k_strata_kernel_settings_definition_4873b07d_u(a0.f_5.clone(), a2.clone());
{ let __nm_s = t_487;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_81423e43::C0 => {
let mut t_488: Tstrata_types_ErrorKind;
let mut t_489: Arc<String>;
let mut t_490: Arc<String>;
let mut t_491: Arc<String>;
let mut t_492: Tstrata_types_DomainError;
t_488 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k9d2ab40e();
t_489 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k4d5d8961();
t_490 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke4e5698c();
t_491 = __nm_cat(t_490, &*{a2.f_0});
t_492 = k_strata_kernel_settings_refuse_919fcf01_u(x_14, t_488, t_489, t_491);
r_700 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_492)) };
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
let mut v_493: Tstrata_types_SettingDef;
v_493 = __f0;
r_700 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_o24(a2, x_14, v_493, a3, a4, a0, v_10, a5, a1, a6);
}
_ => {
__nm_trap();
}
}
}
r_701 = r_700;
return r_701;
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_o24(mut a2: Tstrata_types_SettingId, mut x_14: Arc<Vec<Tstrata_types_Check>>, mut v_493: Tstrata_types_SettingDef, mut a3: Tstrata_types_SettingLevel, mut a4: Tstd_Option_55a4d743, mut a0: Tstrata_types_TenantState, mut v_10: Tstrata_types_PrincipalId, mut a5: Tstd_Option_c822ccc5, mut a1: Tstrata_types_Context, mut a6: u64) -> Tstrata_types_Result_f661cfd8 {
let mut t_494: Arc<String>;
let mut t_495: Tstrata_types_Check;
let mut x_496: Arc<Vec<Tstrata_types_Check>>;
let mut t_497: u8;
let mut r_699: Tstrata_types_Result_f661cfd8;
let mut r_700: Tstrata_types_Result_f661cfd8;
t_494 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k4d5d8961();
t_495 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_494, a2.f_0.clone());
x_496 = { let mut __t = x_14; let __v = t_495; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_497 = k_strata_kernel_settings_is_open_4b796051_u(v_493.clone(), a3.clone());
if (t_497) != 0 {
r_699 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_o25(a3, x_496, a4, a0, v_10, a5, v_493, a1, a2, a6);
} else {
r_699 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_o31(a3, v_493, a2, x_496);
}
r_700 = r_699;
return r_700;
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_o25(mut a3: Tstrata_types_SettingLevel, mut x_496: Arc<Vec<Tstrata_types_Check>>, mut a4: Tstd_Option_55a4d743, mut a0: Tstrata_types_TenantState, mut v_10: Tstrata_types_PrincipalId, mut a5: Tstd_Option_c822ccc5, mut v_493: Tstrata_types_SettingDef, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_SettingId, mut a6: u64) -> Tstrata_types_Result_f661cfd8 {
let mut t_498: Arc<String>;
let mut r_499: Arc<String>;
let mut t_500: Tstrata_types_Check;
let mut x_501: Arc<Vec<Tstrata_types_Check>>;
let mut r_550: Tstrata_types_Result_e830d00b;
let mut x_551: Tstrata_types_Result_e830d00b;
let mut r_683: Tstrata_types_Result_f661cfd8;
let mut r_699: Tstrata_types_Result_f661cfd8;
t_498 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k22e03dac();
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_499 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7934c3d4();
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_499 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k569a51e9();
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_499 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke822df70();
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_499 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k57429ac6();
}
_ => {
__nm_trap();
}
}
}
t_500 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_498, r_499);
x_501 = { let mut __t = x_496; let __v = t_500; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_55a4d743::C0 => {
r_550 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_o26(a3.clone(), x_501.clone(), a0.clone(), v_10.clone());
}
__nm_Tstd_Option_55a4d743::C1(__f0) => {
let mut v_516: Tstrata_types_TeamId;
v_516 = __f0;
r_550 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_o27(a3.clone(), a0.clone(), v_516, x_501.clone());
}
_ => {
__nm_trap();
}
}
}
x_551 = r_550;
{ let __nm_s = x_551;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
let mut v_552: Arc<String>;
v_552 = __f0;
r_683 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_o28(a5, x_501, v_493, a0, a1, a2, a3, v_552, a6, v_10);
}
__nm_Tstrata_types_Result_e830d00b::C1(__f0) => {
let mut v_682: Tstrata_types_DomainError;
v_682 = __f0;
r_683 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(v_682)) };
}
_ => {
__nm_trap();
}
}
}
r_699 = r_683;
return r_699;
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_o26(mut a3: Tstrata_types_SettingLevel, mut x_501: Arc<Vec<Tstrata_types_Check>>, mut a0: Tstrata_types_TenantState, mut v_10: Tstrata_types_PrincipalId) -> Tstrata_types_Result_e830d00b {
let mut r_515: Tstrata_types_Result_e830d00b;
let mut r_550: Tstrata_types_Result_e830d00b;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
let mut t_502: Tstrata_types_ErrorKind;
let mut t_503: Arc<String>;
let mut t_504: Arc<String>;
let mut r_505: Arc<String>;
let mut t_506: Arc<String>;
let mut t_507: Arc<String>;
let mut t_508: Arc<String>;
let mut t_509: Tstrata_types_DomainError;
t_502 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb8eb55cd();
t_503 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7e4b274b();
t_504 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k9aa0b0ff();
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingLevel::C0 => {
r_505 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7934c3d4();
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_505 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k569a51e9();
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_505 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke822df70();
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_505 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k57429ac6();
}
_ => {
__nm_trap();
}
}
}
t_506 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb814240e();
t_507 = __nm_cat(r_505, &*{t_506});
t_508 = __nm_cat(t_504, &*{t_507});
t_509 = k_strata_kernel_settings_refuse_919fcf01_u(x_501, t_502, t_503, t_508);
r_515 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_509)) };
}
__nm_Tstrata_types_SettingLevel::C1 => {
let mut t_510: Arc<String>;
t_510 = a0.f_0.f_0;
r_515 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(t_510)) };
}
__nm_Tstrata_types_SettingLevel::C2 => {
let mut t_511: Tstrata_types_ErrorKind;
let mut t_512: Arc<String>;
let mut t_513: Arc<String>;
let mut t_514: Tstrata_types_DomainError;
t_511 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb8eb55cd();
t_512 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kccd2b7bb();
t_513 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k572fef9f();
t_514 = k_strata_kernel_settings_refuse_919fcf01_u(x_501, t_511, t_512, t_513);
r_515 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_514)) };
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_515 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(v_10.f_0)) };
}
_ => {
__nm_trap();
}
}
}
r_550 = r_515;
return r_550;
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_o27(mut a3: Tstrata_types_SettingLevel, mut a0: Tstrata_types_TenantState, mut v_516: Tstrata_types_TeamId, mut x_501: Arc<Vec<Tstrata_types_Check>>) -> Tstrata_types_Result_e830d00b {
let mut r_549: Tstrata_types_Result_e830d00b;
let mut r_550: Tstrata_types_Result_e830d00b;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C2 => {
let mut t_533: Tstd_Option_f234e490;
let mut r_540: Tstrata_types_Result_e830d00b;
t_533 = k_strata_kernel_schema_TenantSchema_team_03cda6cd_u(a0.f_5, v_516.clone());
{ let __nm_s = t_533;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f234e490::C0 => {
let mut t_534: Tstrata_types_ErrorKind;
let mut t_535: Arc<String>;
let mut t_536: Arc<String>;
let mut t_537: Arc<String>;
let mut t_538: Tstrata_types_DomainError;
t_534 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb8eb55cd();
t_535 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k423df7c6();
t_536 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kfe8ef075();
t_537 = __nm_cat(t_536, &*{v_516.f_0});
t_538 = k_strata_kernel_settings_refuse_919fcf01_u(x_501, t_534, t_535, t_537);
r_540 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_538)) };
}
__nm_Tstd_Option_f234e490::C1(__f0) => {
r_540 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(v_516.f_0)) };
}
_ => {
__nm_trap();
}
}
}
r_549 = r_540;
}
_ => {
let mut t_517: Tstrata_types_ErrorKind;
let mut t_518: Arc<String>;
let mut t_519: Arc<String>;
let mut r_520: Arc<String>;
let mut t_521: Arc<String>;
let mut t_522: Arc<String>;
let mut t_523: Arc<String>;
let mut t_524: Tstrata_types_DomainError;
t_517 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb8eb55cd();
t_518 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7e4b274b();
t_519 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k9aa0b0ff();
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingLevel::C0 => {
r_520 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7934c3d4();
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_520 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k569a51e9();
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_520 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke822df70();
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_520 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k57429ac6();
}
_ => {
__nm_trap();
}
}
}
t_521 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb814240e();
t_522 = __nm_cat(r_520, &*{t_521});
t_523 = __nm_cat(t_519, &*{t_522});
t_524 = k_strata_kernel_settings_refuse_919fcf01_u(x_501, t_517, t_518, t_523);
r_549 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_524)) };
}
}
}
r_550 = r_549;
return r_550;
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_o28(mut a5: Tstd_Option_c822ccc5, mut x_501: Arc<Vec<Tstrata_types_Check>>, mut v_493: Tstrata_types_SettingDef, mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_SettingId, mut a3: Tstrata_types_SettingLevel, mut v_552: Arc<String>, mut a6: u64, mut v_10: Tstrata_types_PrincipalId) -> Tstrata_types_Result_f661cfd8 {
let mut r_598: Tstrata_types_Result_c7820ccb;
let mut x_599: Tstrata_types_Result_c7820ccb;
let mut r_681: Tstrata_types_Result_f661cfd8;
let mut r_683: Tstrata_types_Result_f661cfd8;
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_598 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(x_501)) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_553: Tstrata_types_Value;
v_553 = __f0.clone();
r_598 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_o29(v_553, x_501, v_493, a0.clone(), a1.clone(), a2.clone());
}
_ => {
__nm_trap();
}
}
}
x_599 = r_598;
{ let __nm_s = x_599;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c7820ccb::C0(__f0) => {
let mut v_600: Arc<Vec<Tstrata_types_Check>>;
v_600 = __f0;
r_681 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_o30(a0, a2, a3, v_552, a6, v_600, a5, v_10, a1);
}
__nm_Tstrata_types_Result_c7820ccb::C1(__f0) => {
let mut v_680: Tstrata_types_DomainError;
v_680 = __f0;
r_681 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(v_680)) };
}
_ => {
__nm_trap();
}
}
}
r_683 = r_681;
return r_683;
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_o29(mut v_553: Tstrata_types_Value, mut x_501: Arc<Vec<Tstrata_types_Check>>, mut v_493: Tstrata_types_SettingDef, mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_SettingId) -> Tstrata_types_Result_c7820ccb {
let mut t_554: u8;
let mut r_597: Tstrata_types_Result_c7820ccb;
let mut r_598: Tstrata_types_Result_c7820ccb;
t_554 = k_strata_kernel_types_Value_is_null_1f043704(v_553.clone());
if (t_554) != 0 {
let mut t_555: Tstrata_types_ErrorKind;
let mut t_556: Arc<String>;
let mut t_557: Arc<String>;
let mut t_558: Tstrata_types_DomainError;
t_555 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k2c75c5db();
t_556 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke259e0d6();
t_557 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k3b16932e();
t_558 = k_strata_kernel_settings_refuse_919fcf01_u(x_501, t_555, t_556, t_557);
r_597 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_558)) };
} else {
let mut t_559: Arc<String>;
let mut t_560: Tstd_Option_01f6520e;
let mut r_596: Tstrata_types_Result_c7820ccb;
t_559 = v_493.f_2.f_0.clone();
t_560 = k_strata_kernel_settings_type_problem_e4ffa5bd_u(t_559, v_553.clone());
{ let __nm_s = t_560;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_01f6520e::C0 => {
let mut r_587: Tstrata_types_Result_c7820ccb;
{ let __nm_s = v_493.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_94b86190::C0 => {
let mut t_561: Arc<String>;
let mut t_562: Arc<String>;
let mut t_563: Tstrata_types_Check;
let mut t_564: Arc<Vec<Tstrata_types_Check>>;
t_561 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke259e0d6();
t_562 = v_493.f_2.f_0;
t_563 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_561, t_562);
t_564 = { let mut __t = x_501; let __v = t_563; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
r_587 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(t_564)) };
}
__nm_Tstd_Option_94b86190::C1(__f0) => {
let mut v_565: Tstrata_types_SettingAllowed;
let mut t_566: Tstd_Option_930dde03;
let mut r_586: Tstrata_types_Result_c7820ccb;
v_565 = __f0;
t_566 = k_strata_kernel_settings_allowed_problem_a3fa7e2f_u(a0, a1, v_565, v_553);
{ let __nm_s = t_566;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_930dde03::C0 => {
let mut t_567: Arc<String>;
let mut t_568: Arc<String>;
let mut t_569: Tstrata_types_Check;
let mut t_570: Arc<Vec<Tstrata_types_Check>>;
let mut t_571: Arc<String>;
let mut t_572: Arc<String>;
let mut t_573: Tstrata_types_Check;
let mut t_574: Arc<Vec<Tstrata_types_Check>>;
t_567 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke259e0d6();
t_568 = v_493.f_2.f_0.clone();
t_569 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_567, t_568);
t_570 = { let mut __t = x_501; let __v = t_569; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_571 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kca5d8997();
t_572 = v_493.f_2.f_0;
t_573 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_571, t_572);
t_574 = { let mut __t = t_570; let __v = t_573; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
r_586 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(t_574)) };
}
__nm_Tstd_Option_930dde03::C1(__f0) => {
let mut v_575: Tstd_Tuple3_738af0b6;
let mut t_576: Arc<String>;
let mut t_577: Arc<String>;
let mut t_578: Tstrata_types_Check;
let mut t_579: Arc<Vec<Tstrata_types_Check>>;
let mut t_580: Arc<String>;
let mut t_581: Arc<String>;
let mut t_582: Arc<String>;
let mut t_583: Arc<String>;
let mut t_584: Arc<String>;
let mut t_585: Tstrata_types_DomainError;
v_575 = __f0;
t_576 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke259e0d6();
t_577 = v_493.f_2.f_0;
t_578 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_576, t_577);
t_579 = { let mut __t = x_501; let __v = t_578; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_580 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k3bd4d1e0();
t_581 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ka321a749();
t_582 = __nm_cat(t_581, &*{v_575.f_2});
t_583 = __nm_cat(a2.f_0, &*{t_582});
t_584 = __nm_cat(t_580, &*{t_583});
t_585 = k_strata_kernel_settings_refuse_919fcf01_u(t_579, v_575.f_0, v_575.f_1, t_584);
r_586 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_585)) };
}
_ => {
__nm_trap();
}
}
}
r_587 = r_586;
}
_ => {
__nm_trap();
}
}
}
r_596 = r_587;
}
__nm_Tstd_Option_01f6520e::C1(__f0) => {
let mut v_588: Tstd_Tuple2_72ac6b2c;
let mut t_589: Arc<String>;
let mut t_590: Arc<String>;
let mut t_591: Arc<String>;
let mut t_592: Arc<String>;
let mut t_593: Arc<String>;
let mut t_594: Arc<String>;
let mut t_595: Tstrata_types_DomainError;
v_588 = __f0;
t_589 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke259e0d6();
t_590 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k3bd4d1e0();
t_591 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ka321a749();
t_592 = __nm_cat(t_591, &*{v_588.f_1});
t_593 = __nm_cat(a2.f_0, &*{t_592});
t_594 = __nm_cat(t_590, &*{t_593});
t_595 = k_strata_kernel_settings_refuse_919fcf01_u(x_501, v_588.f_0, t_589, t_594);
r_596 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_595)) };
}
_ => {
__nm_trap();
}
}
}
r_597 = r_596;
}
r_598 = r_597;
return r_598;
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_o3(mut a2: Tstrata_types_SettingId, mut x_29: Arc<Vec<Tstrata_types_Check>>, mut v_36: Tstrata_types_SettingDef, mut a3: Tstrata_types_SettingLevel, mut a4: Tstd_Option_55a4d743, mut a0: Tstrata_types_TenantState, mut v_10: Tstrata_types_PrincipalId, mut a5: Tstd_Option_c822ccc5, mut a1: Tstrata_types_Context, mut a6: u64) -> Tstrata_types_Result_f661cfd8 {
let mut t_37: Arc<String>;
let mut t_38: Tstrata_types_Check;
let mut x_39: Arc<Vec<Tstrata_types_Check>>;
let mut t_40: u8;
let mut r_242: Tstrata_types_Result_f661cfd8;
let mut r_243: Tstrata_types_Result_f661cfd8;
t_37 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k4d5d8961();
t_38 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_37, a2.f_0.clone());
x_39 = { let mut __t = x_29; let __v = t_38; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_40 = k_strata_kernel_settings_is_open_4b796051_u(v_36.clone(), a3.clone());
if (t_40) != 0 {
r_242 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_o4(a3, x_39, a4, a0, v_10, a5, v_36, a1, a2, a6);
} else {
r_242 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_o10(a3, v_36, a2, x_39);
}
r_243 = r_242;
return r_243;
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_o30(mut a0: Tstrata_types_TenantState, mut a2: Tstrata_types_SettingId, mut a3: Tstrata_types_SettingLevel, mut v_552: Arc<String>, mut a6: u64, mut v_600: Arc<Vec<Tstrata_types_Check>>, mut a5: Tstd_Option_c822ccc5, mut v_10: Tstrata_types_PrincipalId, mut a1: Tstrata_types_Context) -> Tstrata_types_Result_f661cfd8 {
let mut r_604: Tstd_Option_deb35bda;
let mut x_605: Tstd_Option_deb35bda;
let mut r_607: u64;
let mut x_608: u64;
let mut t_609: u8;
let mut r_679: Tstrata_types_Result_f661cfd8;
let mut r_681: Tstrata_types_Result_f661cfd8;
{ let __nm_s = a0.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_604 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k560ad26f();
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
let mut v_601: Tstrata_types_SettingValues;
let mut t_602: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_603: Arc<String>;
v_601 = __f0.clone();
t_602 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_603 = k_strata_kernel_settings_override_key_33b5d0f9_u(a2.clone(), a3.clone(), v_552.clone());
r_604 = k_std_map_get_13336c4e_u(t_602, v_601.f_0, t_603);
}
_ => {
__nm_trap();
}
}
}
x_605 = r_604;
{ let __nm_s = x_605.clone();
match &*__nm_s.v {
__nm_Tstd_Option_deb35bda::C0 => {
r_607 = 0u64;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
let mut v_606: Tstrata_types_SettingOverride;
v_606 = __f0.clone();
r_607 = v_606.f_4;
}
_ => {
__nm_trap();
}
}
}
x_608 = r_607;
t_609 = (((a6) == (x_608)) as u8);
if (t_609) != 0 {
let mut t_610: Arc<String>;
let mut t_611: Big;
let mut t_612: Arc<String>;
let mut t_613: Tstrata_types_Check;
let mut x_614: Arc<Vec<Tstrata_types_Check>>;
let mut r_616: u8;
let mut r_618: u8;
let mut t_619: u8;
let mut r_663: Tstrata_types_Result_f661cfd8;
t_610 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k981d0308();
t_611 = __nm_bofu(((x_608) as u128));
t_612 = __nm_bdec(t_611);
t_613 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_610, t_612);
x_614 = { let mut __t = v_600; let __v = t_613; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_616 = 1u8;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
r_616 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_605.clone();
match &*__nm_s.v {
__nm_Tstd_Option_deb35bda::C0 => {
r_618 = 1u8;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
r_618 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_619 = ((r_616) & (r_618));
if (t_619) != 0 {
let mut t_620: Tstrata_types_ErrorKind;
let mut t_621: Arc<String>;
let mut t_622: Arc<String>;
let mut t_623: Arc<String>;
let mut t_624: Arc<String>;
let mut t_625: Arc<String>;
let mut t_626: Tstrata_types_DomainError;
t_620 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb8eb55cd();
t_621 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k24ca7e44();
t_622 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k4c35cf4d();
t_623 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k508fe289();
t_624 = __nm_cat(a2.f_0, &*{t_623});
t_625 = __nm_cat(t_622, &*{t_624});
t_626 = k_strata_kernel_settings_refuse_919fcf01_u(x_614, t_620, t_621, t_625);
r_663 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_626)) };
} else {
let mut r_628: Big;
let mut x_629: Big;
let mut r_631: u8;
let mut r_633: u8;
let mut t_634: Big;
let mut t_635: u8;
let mut t_636: u8;
let mut t_637: u8;
let mut r_662: Tstrata_types_Result_f661cfd8;
{ let __nm_s = a0.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_628 = Big::S(0i64);
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
let mut v_627: Tstrata_types_SettingValues;
v_627 = __f0.clone();
r_628 = k_std_map_size_7f8d5389(v_627.f_0);
}
_ => {
__nm_trap();
}
}
}
x_629 = r_628;
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_631 = 0u8;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
r_631 = 1u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_605;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb35bda::C0 => {
r_633 = 1u8;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
r_633 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_634 = k_strata_kernel_limits_MAX_SETTING_OVERRID_cee896eb(0u8);
t_635 = __nm_ble(t_634, x_629.clone());
t_636 = ((r_633) & (t_635));
t_637 = ((r_631) & (t_636));
if (t_637) != 0 {
let mut t_638: Tstrata_types_ErrorKind;
let mut t_639: Arc<String>;
let mut t_640: Arc<String>;
let mut t_641: Arc<String>;
let mut t_642: Big;
let mut t_643: Arc<String>;
let mut t_644: Arc<String>;
let mut t_645: Arc<String>;
let mut t_646: Tstrata_types_DomainError;
t_638 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k5a2057f5();
t_639 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k164295ca();
t_640 = __nm_bdec(x_629);
t_641 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb0b2262c();
t_642 = k_strata_kernel_limits_MAX_SETTING_OVERRID_cee896eb(0u8);
t_643 = __nm_bdec(t_642);
t_644 = __nm_cat(t_641, &*{t_643});
t_645 = __nm_cat(t_640, &*{t_644});
t_646 = k_strata_kernel_settings_refuse_919fcf01_u(x_614, t_638, t_639, t_645);
r_662 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_646)) };
} else {
let mut t_647: u64;
let mut x_648: u64;
let mut r_651: Tstrata_types_DeltaOp;
let mut x_652: Tstrata_types_DeltaOp;
let mut t_653: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_654: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_655: Tstrata_types_DeltaOp;
let mut t_656: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_657: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_658: Tstrata_types_EventBody;
let mut t_659: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_660: Tstrata_types_Output;
let mut t_661: Tstrata_kernel_settings_SettingDecision;
t_647 = k_strata_kernel_settings_tenant_revision_e2978f36_u(a0, a2.clone());
x_648 = (t_647).wrapping_add(1u64);
{ let __nm_s = a5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_651 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C6(a2.clone(), a3.clone(), v_552.clone())) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_649: Tstrata_types_Value;
let mut t_650: Tstrata_types_SettingOverride;
v_649 = __f0;
t_650 = Tstrata_types_SettingOverride { f_0: a2.clone(), f_1: a3.clone(), f_2: v_552.clone(), f_3: v_649, f_4: x_648, f_5: v_10, f_6: a1.f_3 };
r_651 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C5(t_650)) };
}
_ => {
__nm_trap();
}
}
}
x_652 = r_651;
t_653 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k56f995c6();
t_654 = { let mut __t = t_653; let __v = x_652; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_655 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C7(a2.clone(), x_648)) };
t_656 = { let mut __t = t_654; let __v = t_655; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_657 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke170b4af();
t_658 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C7(a2.clone(), a3, v_552)) };
t_659 = { let mut __t = t_657; let __v = t_658; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_660 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C7(a2, x_648)) };
t_661 = Tstrata_kernel_settings_SettingDecision { f_0: t_656, f_1: t_659, f_2: x_614, f_3: t_660 };
r_662 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C0(t_661)) };
}
r_663 = r_662;
}
r_679 = r_663;
} else {
let mut t_664: Tstrata_types_ErrorKind;
let mut t_665: Arc<String>;
let mut t_666: Arc<String>;
let mut t_667: Arc<String>;
let mut t_668: Big;
let mut t_669: Arc<String>;
let mut t_670: Arc<String>;
let mut t_671: Big;
let mut t_672: Arc<String>;
let mut t_673: Arc<String>;
let mut t_674: Arc<String>;
let mut t_675: Arc<String>;
let mut t_676: Arc<String>;
let mut t_677: Arc<String>;
let mut t_678: Tstrata_types_DomainError;
t_664 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kdbd1e97f();
t_665 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k981d0308();
t_666 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k868e9b2f();
t_667 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7a5154c6();
t_668 = __nm_bofu(((x_608) as u128));
t_669 = __nm_bdec(t_668);
t_670 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k393c833f();
t_671 = __nm_bofu(((a6) as u128));
t_672 = __nm_bdec(t_671);
t_673 = __nm_cat(t_670, &*{t_672});
t_674 = __nm_cat(t_669, &*{t_673});
t_675 = __nm_cat(t_667, &*{t_674});
t_676 = __nm_cat(a2.f_0, &*{t_675});
t_677 = __nm_cat(t_666, &*{t_676});
t_678 = k_strata_kernel_settings_refuse_919fcf01_u(v_600, t_664, t_665, t_677);
r_679 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_678)) };
}
r_681 = r_679;
return r_681;
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_o31(mut a3: Tstrata_types_SettingLevel, mut v_493: Tstrata_types_SettingDef, mut a2: Tstrata_types_SettingId, mut x_496: Arc<Vec<Tstrata_types_Check>>) -> Tstrata_types_Result_f661cfd8 {
let mut t_684: Tstrata_types_ErrorKind;
let mut t_685: Arc<String>;
let mut t_686: Arc<String>;
let mut t_687: Arc<String>;
let mut r_688: Arc<String>;
let mut t_689: Arc<String>;
let mut t_690: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>;
let mut t_691: u8;
let mut r_692: Arc<String>;
let mut t_693: Arc<String>;
let mut t_694: Arc<String>;
let mut t_695: Arc<String>;
let mut t_696: Arc<String>;
let mut t_697: Arc<String>;
let mut t_698: Tstrata_types_DomainError;
let mut r_699: Tstrata_types_Result_f661cfd8;
t_684 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb8eb55cd();
t_685 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k22e03dac();
t_686 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k3bd4d1e0();
t_687 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k26fd6802();
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_688 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7934c3d4();
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_688 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k569a51e9();
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_688 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke822df70();
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_688 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k57429ac6();
}
_ => {
__nm_trap();
}
}
}
t_689 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k1253b31f();
t_690 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_691 = k_std_set_has_bc5e3875_u(t_690, v_493.f_4, a3);
if (t_691) != 0 {
r_692 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kdba1da36();
} else {
r_692 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kf98bfc3c();
}
t_693 = __nm_cat(t_689, &*{r_692});
t_694 = __nm_cat(r_688, &*{t_693});
t_695 = __nm_cat(t_687, &*{t_694});
t_696 = __nm_cat(a2.f_0, &*{t_695});
t_697 = __nm_cat(t_686, &*{t_696});
t_698 = k_strata_kernel_settings_refuse_919fcf01_u(x_496, t_684, t_685, t_697);
r_699 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_698)) };
return r_699;
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_o4(mut a3: Tstrata_types_SettingLevel, mut x_39: Arc<Vec<Tstrata_types_Check>>, mut a4: Tstd_Option_55a4d743, mut a0: Tstrata_types_TenantState, mut v_10: Tstrata_types_PrincipalId, mut a5: Tstd_Option_c822ccc5, mut v_36: Tstrata_types_SettingDef, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_SettingId, mut a6: u64) -> Tstrata_types_Result_f661cfd8 {
let mut t_41: Arc<String>;
let mut r_42: Arc<String>;
let mut t_43: Tstrata_types_Check;
let mut x_44: Arc<Vec<Tstrata_types_Check>>;
let mut r_93: Tstrata_types_Result_e830d00b;
let mut x_94: Tstrata_types_Result_e830d00b;
let mut r_226: Tstrata_types_Result_f661cfd8;
let mut r_242: Tstrata_types_Result_f661cfd8;
t_41 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k22e03dac();
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_42 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7934c3d4();
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_42 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k569a51e9();
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_42 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke822df70();
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_42 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k57429ac6();
}
_ => {
__nm_trap();
}
}
}
t_43 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_41, r_42);
x_44 = { let mut __t = x_39; let __v = t_43; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_55a4d743::C0 => {
r_93 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_o5(a3.clone(), x_44.clone(), a0.clone(), v_10.clone());
}
__nm_Tstd_Option_55a4d743::C1(__f0) => {
let mut v_59: Tstrata_types_TeamId;
v_59 = __f0;
r_93 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_o6(a3.clone(), a0.clone(), v_59, x_44.clone());
}
_ => {
__nm_trap();
}
}
}
x_94 = r_93;
{ let __nm_s = x_94;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
let mut v_95: Arc<String>;
v_95 = __f0;
r_226 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_o7(a5, x_44, v_36, a0, a1, a2, a3, v_95, a6, v_10);
}
__nm_Tstrata_types_Result_e830d00b::C1(__f0) => {
let mut v_225: Tstrata_types_DomainError;
v_225 = __f0;
r_226 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(v_225)) };
}
_ => {
__nm_trap();
}
}
}
r_242 = r_226;
return r_242;
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_o5(mut a3: Tstrata_types_SettingLevel, mut x_44: Arc<Vec<Tstrata_types_Check>>, mut a0: Tstrata_types_TenantState, mut v_10: Tstrata_types_PrincipalId) -> Tstrata_types_Result_e830d00b {
let mut r_58: Tstrata_types_Result_e830d00b;
let mut r_93: Tstrata_types_Result_e830d00b;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
let mut t_45: Tstrata_types_ErrorKind;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut r_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Tstrata_types_DomainError;
t_45 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb8eb55cd();
t_46 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7e4b274b();
t_47 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k9aa0b0ff();
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingLevel::C0 => {
r_48 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7934c3d4();
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_48 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k569a51e9();
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_48 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke822df70();
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_48 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k57429ac6();
}
_ => {
__nm_trap();
}
}
}
t_49 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb814240e();
t_50 = __nm_cat(r_48, &*{t_49});
t_51 = __nm_cat(t_47, &*{t_50});
t_52 = k_strata_kernel_settings_refuse_919fcf01_u(x_44, t_45, t_46, t_51);
r_58 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_52)) };
}
__nm_Tstrata_types_SettingLevel::C1 => {
let mut t_53: Arc<String>;
t_53 = a0.f_0.f_0;
r_58 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(t_53)) };
}
__nm_Tstrata_types_SettingLevel::C2 => {
let mut t_54: Tstrata_types_ErrorKind;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Tstrata_types_DomainError;
t_54 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb8eb55cd();
t_55 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kccd2b7bb();
t_56 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k572fef9f();
t_57 = k_strata_kernel_settings_refuse_919fcf01_u(x_44, t_54, t_55, t_56);
r_58 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_57)) };
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_58 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(v_10.f_0)) };
}
_ => {
__nm_trap();
}
}
}
r_93 = r_58;
return r_93;
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_o6(mut a3: Tstrata_types_SettingLevel, mut a0: Tstrata_types_TenantState, mut v_59: Tstrata_types_TeamId, mut x_44: Arc<Vec<Tstrata_types_Check>>) -> Tstrata_types_Result_e830d00b {
let mut r_92: Tstrata_types_Result_e830d00b;
let mut r_93: Tstrata_types_Result_e830d00b;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C2 => {
let mut t_76: Tstd_Option_f234e490;
let mut r_83: Tstrata_types_Result_e830d00b;
t_76 = k_strata_kernel_schema_TenantSchema_team_03cda6cd_u(a0.f_5, v_59.clone());
{ let __nm_s = t_76;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f234e490::C0 => {
let mut t_77: Tstrata_types_ErrorKind;
let mut t_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Tstrata_types_DomainError;
t_77 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb8eb55cd();
t_78 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k423df7c6();
t_79 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kfe8ef075();
t_80 = __nm_cat(t_79, &*{v_59.f_0});
t_81 = k_strata_kernel_settings_refuse_919fcf01_u(x_44, t_77, t_78, t_80);
r_83 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_81)) };
}
__nm_Tstd_Option_f234e490::C1(__f0) => {
r_83 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(v_59.f_0)) };
}
_ => {
__nm_trap();
}
}
}
r_92 = r_83;
}
_ => {
let mut t_60: Tstrata_types_ErrorKind;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut r_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Tstrata_types_DomainError;
t_60 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb8eb55cd();
t_61 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7e4b274b();
t_62 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k9aa0b0ff();
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingLevel::C0 => {
r_63 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7934c3d4();
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_63 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k569a51e9();
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_63 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke822df70();
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_63 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k57429ac6();
}
_ => {
__nm_trap();
}
}
}
t_64 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb814240e();
t_65 = __nm_cat(r_63, &*{t_64});
t_66 = __nm_cat(t_62, &*{t_65});
t_67 = k_strata_kernel_settings_refuse_919fcf01_u(x_44, t_60, t_61, t_66);
r_92 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_67)) };
}
}
}
r_93 = r_92;
return r_93;
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_o7(mut a5: Tstd_Option_c822ccc5, mut x_44: Arc<Vec<Tstrata_types_Check>>, mut v_36: Tstrata_types_SettingDef, mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_SettingId, mut a3: Tstrata_types_SettingLevel, mut v_95: Arc<String>, mut a6: u64, mut v_10: Tstrata_types_PrincipalId) -> Tstrata_types_Result_f661cfd8 {
let mut r_141: Tstrata_types_Result_c7820ccb;
let mut x_142: Tstrata_types_Result_c7820ccb;
let mut r_224: Tstrata_types_Result_f661cfd8;
let mut r_226: Tstrata_types_Result_f661cfd8;
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_141 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(x_44)) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_96: Tstrata_types_Value;
v_96 = __f0.clone();
r_141 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_o8(v_96, x_44, v_36, a0.clone(), a1.clone(), a2.clone());
}
_ => {
__nm_trap();
}
}
}
x_142 = r_141;
{ let __nm_s = x_142;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c7820ccb::C0(__f0) => {
let mut v_143: Arc<Vec<Tstrata_types_Check>>;
v_143 = __f0;
r_224 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_o9(a0, a2, a3, v_95, a6, v_143, a5, v_10, a1);
}
__nm_Tstrata_types_Result_c7820ccb::C1(__f0) => {
let mut v_223: Tstrata_types_DomainError;
v_223 = __f0;
r_224 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(v_223)) };
}
_ => {
__nm_trap();
}
}
}
r_226 = r_224;
return r_226;
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_o8(mut v_96: Tstrata_types_Value, mut x_44: Arc<Vec<Tstrata_types_Check>>, mut v_36: Tstrata_types_SettingDef, mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_SettingId) -> Tstrata_types_Result_c7820ccb {
let mut t_97: u8;
let mut r_140: Tstrata_types_Result_c7820ccb;
let mut r_141: Tstrata_types_Result_c7820ccb;
t_97 = k_strata_kernel_types_Value_is_null_1f043704(v_96.clone());
if (t_97) != 0 {
let mut t_98: Tstrata_types_ErrorKind;
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Tstrata_types_DomainError;
t_98 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k2c75c5db();
t_99 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke259e0d6();
t_100 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k3b16932e();
t_101 = k_strata_kernel_settings_refuse_919fcf01_u(x_44, t_98, t_99, t_100);
r_140 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_101)) };
} else {
let mut t_102: Arc<String>;
let mut t_103: Tstd_Option_01f6520e;
let mut r_139: Tstrata_types_Result_c7820ccb;
t_102 = v_36.f_2.f_0.clone();
t_103 = k_strata_kernel_settings_type_problem_e4ffa5bd_u(t_102, v_96.clone());
{ let __nm_s = t_103;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_01f6520e::C0 => {
let mut r_130: Tstrata_types_Result_c7820ccb;
{ let __nm_s = v_36.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_94b86190::C0 => {
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Tstrata_types_Check;
let mut t_107: Arc<Vec<Tstrata_types_Check>>;
t_104 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke259e0d6();
t_105 = v_36.f_2.f_0;
t_106 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_104, t_105);
t_107 = { let mut __t = x_44; let __v = t_106; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
r_130 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(t_107)) };
}
__nm_Tstd_Option_94b86190::C1(__f0) => {
let mut v_108: Tstrata_types_SettingAllowed;
let mut t_109: Tstd_Option_930dde03;
let mut r_129: Tstrata_types_Result_c7820ccb;
v_108 = __f0;
t_109 = k_strata_kernel_settings_allowed_problem_a3fa7e2f_u(a0, a1, v_108, v_96);
{ let __nm_s = t_109;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_930dde03::C0 => {
let mut t_110: Arc<String>;
let mut t_111: Arc<String>;
let mut t_112: Tstrata_types_Check;
let mut t_113: Arc<Vec<Tstrata_types_Check>>;
let mut t_114: Arc<String>;
let mut t_115: Arc<String>;
let mut t_116: Tstrata_types_Check;
let mut t_117: Arc<Vec<Tstrata_types_Check>>;
t_110 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke259e0d6();
t_111 = v_36.f_2.f_0.clone();
t_112 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_110, t_111);
t_113 = { let mut __t = x_44; let __v = t_112; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_114 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kca5d8997();
t_115 = v_36.f_2.f_0;
t_116 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_114, t_115);
t_117 = { let mut __t = t_113; let __v = t_116; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
r_129 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(t_117)) };
}
__nm_Tstd_Option_930dde03::C1(__f0) => {
let mut v_118: Tstd_Tuple3_738af0b6;
let mut t_119: Arc<String>;
let mut t_120: Arc<String>;
let mut t_121: Tstrata_types_Check;
let mut t_122: Arc<Vec<Tstrata_types_Check>>;
let mut t_123: Arc<String>;
let mut t_124: Arc<String>;
let mut t_125: Arc<String>;
let mut t_126: Arc<String>;
let mut t_127: Arc<String>;
let mut t_128: Tstrata_types_DomainError;
v_118 = __f0;
t_119 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke259e0d6();
t_120 = v_36.f_2.f_0;
t_121 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_119, t_120);
t_122 = { let mut __t = x_44; let __v = t_121; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_123 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k3bd4d1e0();
t_124 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ka321a749();
t_125 = __nm_cat(t_124, &*{v_118.f_2});
t_126 = __nm_cat(a2.f_0, &*{t_125});
t_127 = __nm_cat(t_123, &*{t_126});
t_128 = k_strata_kernel_settings_refuse_919fcf01_u(t_122, v_118.f_0, v_118.f_1, t_127);
r_129 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_128)) };
}
_ => {
__nm_trap();
}
}
}
r_130 = r_129;
}
_ => {
__nm_trap();
}
}
}
r_139 = r_130;
}
__nm_Tstd_Option_01f6520e::C1(__f0) => {
let mut v_131: Tstd_Tuple2_72ac6b2c;
let mut t_132: Arc<String>;
let mut t_133: Arc<String>;
let mut t_134: Arc<String>;
let mut t_135: Arc<String>;
let mut t_136: Arc<String>;
let mut t_137: Arc<String>;
let mut t_138: Tstrata_types_DomainError;
v_131 = __f0;
t_132 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke259e0d6();
t_133 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k3bd4d1e0();
t_134 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ka321a749();
t_135 = __nm_cat(t_134, &*{v_131.f_1});
t_136 = __nm_cat(a2.f_0, &*{t_135});
t_137 = __nm_cat(t_133, &*{t_136});
t_138 = k_strata_kernel_settings_refuse_919fcf01_u(x_44, v_131.f_0, t_132, t_137);
r_139 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_138)) };
}
_ => {
__nm_trap();
}
}
}
r_140 = r_139;
}
r_141 = r_140;
return r_141;
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u_o9(mut a0: Tstrata_types_TenantState, mut a2: Tstrata_types_SettingId, mut a3: Tstrata_types_SettingLevel, mut v_95: Arc<String>, mut a6: u64, mut v_143: Arc<Vec<Tstrata_types_Check>>, mut a5: Tstd_Option_c822ccc5, mut v_10: Tstrata_types_PrincipalId, mut a1: Tstrata_types_Context) -> Tstrata_types_Result_f661cfd8 {
let mut r_147: Tstd_Option_deb35bda;
let mut x_148: Tstd_Option_deb35bda;
let mut r_150: u64;
let mut x_151: u64;
let mut t_152: u8;
let mut r_222: Tstrata_types_Result_f661cfd8;
let mut r_224: Tstrata_types_Result_f661cfd8;
{ let __nm_s = a0.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_147 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k560ad26f();
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
let mut v_144: Tstrata_types_SettingValues;
let mut t_145: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_146: Arc<String>;
v_144 = __f0.clone();
t_145 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_146 = k_strata_kernel_settings_override_key_33b5d0f9_u(a2.clone(), a3.clone(), v_95.clone());
r_147 = k_std_map_get_13336c4e_u(t_145, v_144.f_0, t_146);
}
_ => {
__nm_trap();
}
}
}
x_148 = r_147;
{ let __nm_s = x_148.clone();
match &*__nm_s.v {
__nm_Tstd_Option_deb35bda::C0 => {
r_150 = 0u64;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
let mut v_149: Tstrata_types_SettingOverride;
v_149 = __f0.clone();
r_150 = v_149.f_4;
}
_ => {
__nm_trap();
}
}
}
x_151 = r_150;
t_152 = (((a6) == (x_151)) as u8);
if (t_152) != 0 {
let mut t_153: Arc<String>;
let mut t_154: Big;
let mut t_155: Arc<String>;
let mut t_156: Tstrata_types_Check;
let mut x_157: Arc<Vec<Tstrata_types_Check>>;
let mut r_159: u8;
let mut r_161: u8;
let mut t_162: u8;
let mut r_206: Tstrata_types_Result_f661cfd8;
t_153 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k981d0308();
t_154 = __nm_bofu(((x_151) as u128));
t_155 = __nm_bdec(t_154);
t_156 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_153, t_155);
x_157 = { let mut __t = v_143; let __v = t_156; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_159 = 1u8;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
r_159 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_148.clone();
match &*__nm_s.v {
__nm_Tstd_Option_deb35bda::C0 => {
r_161 = 1u8;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
r_161 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_162 = ((r_159) & (r_161));
if (t_162) != 0 {
let mut t_163: Tstrata_types_ErrorKind;
let mut t_164: Arc<String>;
let mut t_165: Arc<String>;
let mut t_166: Arc<String>;
let mut t_167: Arc<String>;
let mut t_168: Arc<String>;
let mut t_169: Tstrata_types_DomainError;
t_163 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb8eb55cd();
t_164 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k24ca7e44();
t_165 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k4c35cf4d();
t_166 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k508fe289();
t_167 = __nm_cat(a2.f_0, &*{t_166});
t_168 = __nm_cat(t_165, &*{t_167});
t_169 = k_strata_kernel_settings_refuse_919fcf01_u(x_157, t_163, t_164, t_168);
r_206 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_169)) };
} else {
let mut r_171: Big;
let mut x_172: Big;
let mut r_174: u8;
let mut r_176: u8;
let mut t_177: Big;
let mut t_178: u8;
let mut t_179: u8;
let mut t_180: u8;
let mut r_205: Tstrata_types_Result_f661cfd8;
{ let __nm_s = a0.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_171 = Big::S(0i64);
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
let mut v_170: Tstrata_types_SettingValues;
v_170 = __f0.clone();
r_171 = k_std_map_size_7f8d5389(v_170.f_0);
}
_ => {
__nm_trap();
}
}
}
x_172 = r_171;
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_174 = 0u8;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
r_174 = 1u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_148;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb35bda::C0 => {
r_176 = 1u8;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
r_176 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_177 = k_strata_kernel_limits_MAX_SETTING_OVERRID_cee896eb(0u8);
t_178 = __nm_ble(t_177, x_172.clone());
t_179 = ((r_176) & (t_178));
t_180 = ((r_174) & (t_179));
if (t_180) != 0 {
let mut t_181: Tstrata_types_ErrorKind;
let mut t_182: Arc<String>;
let mut t_183: Arc<String>;
let mut t_184: Arc<String>;
let mut t_185: Big;
let mut t_186: Arc<String>;
let mut t_187: Arc<String>;
let mut t_188: Arc<String>;
let mut t_189: Tstrata_types_DomainError;
t_181 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k5a2057f5();
t_182 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k164295ca();
t_183 = __nm_bdec(x_172);
t_184 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kb0b2262c();
t_185 = k_strata_kernel_limits_MAX_SETTING_OVERRID_cee896eb(0u8);
t_186 = __nm_bdec(t_185);
t_187 = __nm_cat(t_184, &*{t_186});
t_188 = __nm_cat(t_183, &*{t_187});
t_189 = k_strata_kernel_settings_refuse_919fcf01_u(x_157, t_181, t_182, t_188);
r_205 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_189)) };
} else {
let mut t_190: u64;
let mut x_191: u64;
let mut r_194: Tstrata_types_DeltaOp;
let mut x_195: Tstrata_types_DeltaOp;
let mut t_196: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_197: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_198: Tstrata_types_DeltaOp;
let mut t_199: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_200: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_201: Tstrata_types_EventBody;
let mut t_202: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_203: Tstrata_types_Output;
let mut t_204: Tstrata_kernel_settings_SettingDecision;
t_190 = k_strata_kernel_settings_tenant_revision_e2978f36_u(a0, a2.clone());
x_191 = (t_190).wrapping_add(1u64);
{ let __nm_s = a5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_194 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C6(a2.clone(), a3.clone(), v_95.clone())) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_192: Tstrata_types_Value;
let mut t_193: Tstrata_types_SettingOverride;
v_192 = __f0;
t_193 = Tstrata_types_SettingOverride { f_0: a2.clone(), f_1: a3.clone(), f_2: v_95.clone(), f_3: v_192, f_4: x_191, f_5: v_10, f_6: a1.f_3 };
r_194 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C5(t_193)) };
}
_ => {
__nm_trap();
}
}
}
x_195 = r_194;
t_196 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k56f995c6();
t_197 = { let mut __t = t_196; let __v = x_195; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_198 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C7(a2.clone(), x_191)) };
t_199 = { let mut __t = t_197; let __v = t_198; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_200 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_ke170b4af();
t_201 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C7(a2.clone(), a3, v_95)) };
t_202 = { let mut __t = t_200; let __v = t_201; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_203 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C7(a2, x_191)) };
t_204 = Tstrata_kernel_settings_SettingDecision { f_0: t_199, f_1: t_202, f_2: x_157, f_3: t_203 };
r_205 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C0(t_204)) };
}
r_206 = r_205;
}
r_222 = r_206;
} else {
let mut t_207: Tstrata_types_ErrorKind;
let mut t_208: Arc<String>;
let mut t_209: Arc<String>;
let mut t_210: Arc<String>;
let mut t_211: Big;
let mut t_212: Arc<String>;
let mut t_213: Arc<String>;
let mut t_214: Big;
let mut t_215: Arc<String>;
let mut t_216: Arc<String>;
let mut t_217: Arc<String>;
let mut t_218: Arc<String>;
let mut t_219: Arc<String>;
let mut t_220: Arc<String>;
let mut t_221: Tstrata_types_DomainError;
t_207 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_kdbd1e97f();
t_208 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k981d0308();
t_209 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k868e9b2f();
t_210 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k7a5154c6();
t_211 = __nm_bofu(((x_151) as u128));
t_212 = __nm_bdec(t_211);
t_213 = k_strata_kernel_settings_write_setting_0e5ebbcf_u_k393c833f();
t_214 = __nm_bofu(((a6) as u128));
t_215 = __nm_bdec(t_214);
t_216 = __nm_cat(t_213, &*{t_215});
t_217 = __nm_cat(t_212, &*{t_216});
t_218 = __nm_cat(t_210, &*{t_217});
t_219 = __nm_cat(a2.f_0, &*{t_218});
t_220 = __nm_cat(t_209, &*{t_219});
t_221 = k_strata_kernel_settings_refuse_919fcf01_u(v_143, t_207, t_208, t_220);
r_222 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_221)) };
}
r_224 = r_222;
return r_224;
}

pub fn k_strata_kernel_transition_Draft_finish_0dd371bb_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_Output) -> Tstrata_types_TransitionResult {
let mut t_0: Tstrata_types_StateRevision;
let mut x_1: u64;
let mut t_2: u64;
let mut x_3: Tstrata_types_StateRevision;
let mut t_4: u64;
let mut x_5: u64;
let mut t_6: Big;
let mut t_19: Arc<dyn Fn(Big) -> Tstrata_types_DomainEvent>;
let mut x_20: Arc<Vec<Tstrata_types_DomainEvent>>;
let mut t_22: Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstrata_types_Effect>;
let mut t_23: Arc<Vec<Tstrata_types_Effect>>;
let mut t_24: u64;
let mut t_25: u64;
let mut x_27: Arc<Vec<Tstrata_types_Effect>>;
let mut x_28: Arc<Vec<Tstrata_types_Effect>>;
let mut t_29: Tstrata_types_TenantId;
let mut t_30: Tstrata_types_StateRevision;
let mut t_31: Tstd_Option_41bef1c5;
let mut t_32: u64;
let mut t_33: Big;
let mut t_34: u64;
let mut t_35: u64;
let mut t_36: Tstrata_types_StateDelta;
t_0 = a0.f_0.f_2.clone();
x_1 = t_0.f_0;
t_2 = (x_1).wrapping_add(1u64);
x_3 = Tstrata_types_StateRevision { f_0: t_2 };
t_4 = a0.f_0.f_4.clone();
x_5 = (t_4).wrapping_add(1u64);
t_6 = __nm_bofu((((a0.f_4.len() as u64)) as u128));
t_19 = { let __c0 = a0.f_0.f_0.clone(); let __c1 = x_5; let __c2 = x_3.clone(); let __c3 = a0.f_1.f_3.clone(); let __c4 = a0.f_1.f_1.clone(); let __c5 = a0.f_1.f_4.clone(); let __c6 = a0.f_4; (Arc::new(move |_a0: Big| -> Tstrata_types_DomainEvent { k_strata_kernel_transition_Draft_finish_0dd371bb_u_l_7(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), __c6.clone(), _a0) }) as Arc<dyn Fn(Big) -> Tstrata_types_DomainEvent>) };
x_20 = k_std_array_tabulate_baa081a8_u(t_6, t_19);
t_22 = { (Arc::new(move |_a0: Tstrata_types_DomainEvent| -> Tstrata_types_Effect { k_strata_kernel_transition_Draft_finish_0dd371bb_u_l_21(_a0) }) as Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstrata_types_Effect>) };
t_23 = Arc::new(Vec::<Tstrata_types_Effect>::new());
t_24 = 0u64;
t_25 = (x_20.len() as u64);
'l_L_26: loop {
__nm_tick("strata.kernel.transition.Draft.finish");
if ((((t_24) >= (t_25)) as u8)) != 0 {
break 'l_L_26;
} else {
}
{ let __v = (&*(t_22.clone()))(x_20[__nm_ix(t_24)].clone()); __nm_push("strata.kernel.transition.Draft.finish", &mut t_23, __v); }
t_24 = (t_24).wrapping_add(1u64);
}
x_27 = t_23;
x_28 = k_std_array_concat_2bf125dc_u(x_27, a0.f_5);
t_29 = a0.f_0.f_0.clone();
t_30 = a0.f_0.f_2.clone();
t_31 = Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C1(t_30)) };
t_32 = a0.f_0.f_4;
t_33 = __nm_bofu((((x_20.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_33.clone())))) != 0 {
__nm_fail("strata.kernel.transition.Draft.finish", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_34 = ((__nm_btos(t_33)) as u64);
t_35 = (t_32).wrapping_add(t_34);
t_36 = Tstrata_types_StateDelta { f_0: t_29, f_1: t_31, f_2: x_3, f_3: a0.f_7, f_4: t_35, f_5: a0.f_3 };
return Tstrata_types_TransitionResult { f_0: t_36, f_1: x_20, f_2: x_28, f_3: a0.f_6, f_4: a1 };
}

pub fn k_strata_kernel_transition_Draft_finish_0dd371bb_u_l_21(mut a0: Tstrata_types_DomainEvent) -> Tstrata_types_Effect {
return Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C0(a0.f_1)) };
}

pub fn k_strata_kernel_transition_Draft_finish_0dd371bb_u_l_7(mut cp_8: Tstrata_types_TenantId, mut cp_9: u64, mut cp_12: Tstrata_types_StateRevision, mut cp_13: Tstrata_types_Timestamp, mut cp_14: Tstrata_types_Principal, mut cp_15: Arc<String>, mut cp_16: Arc<Vec<Tstrata_types_EventBody>>, mut a0: Big) -> Tstrata_types_DomainEvent {
let mut t_10: u64;
let mut t_11: u64;
let mut t_17: Big;
let mut t_18: Tstrata_types_EventBody;
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), a0.clone())))) != 0 {
__nm_fail("strata.kernel.transition.Draft.finish", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_10 = ((__nm_btos(a0.clone())) as u64);
t_11 = (cp_9).wrapping_add(t_10);
t_17 = __nm_bofu((((cp_16.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_17, a0.clone())))) != 0 {
__nm_fail("strata.kernel.transition.Draft.finish", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_18 = {cp_16}[__nm_ix(((__nm_btos(a0)) as u64))].clone();
return Tstrata_types_DomainEvent { f_0: cp_8, f_1: t_11, f_2: cp_12, f_3: cp_13, f_4: cp_14, f_5: cp_15, f_6: t_18 };
}

pub fn k_strata_kernel_transition_INVITATION_LIFE_35a8c718(mut a0: u8) -> i64 {
return (1209600000u64 as i64);
}

pub fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_types_RoleId, mut a3: Tstrata_types_ObjectTypeId, mut a4: Tstrata_types_Expr) -> Tstd_Tuple2_a1f209cb {
let mut t_0: Tstrata_types_Action;
let mut t_1: Tstrata_types_Resource;
let mut t_2: Tstrata_kernel_rules_Subject;
let mut t_3: Tstd_Tuple2_3701589a;
let mut r_130: Tstd_Tuple2_a1f209cb;
t_0 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k506ad971();
t_1 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k2b33d771();
t_2 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k117ac709();
t_3 = k_strata_kernel_transition_Draft_require_932cbb15_u(a0, t_0, t_1, t_2);
{ let __nm_s = t_3.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_130 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_o0(t_3, a2, a3, a4, a1);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_128: Tstrata_types_DomainError;
let mut t_129: Tstrata_types_Result_a3dd50c8;
v_128 = __f0.clone();
t_129 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_128)) };
r_130 = Tstd_Tuple2_a1f209cb { f_0: t_129, f_1: t_3.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_130;
}

fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k0217f26b__nm_init() -> Arc<Vec<Tstrata_types_ScopedRole>> {
return Arc::new(Vec::<Tstrata_types_ScopedRole>::new());
}

pub fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k0217f26b() -> Arc<Vec<Tstrata_types_ScopedRole>> { __nm_konst(8499647245754259427u64, "k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k0217f26b", k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k0217f26b__nm_init) }

fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k117ac709__nm_init() -> Tstrata_kernel_rules_Subject {
let mut t_0: Tstd_Option_f8e46209;
let mut t_1: Tstd_Option_f8e46209;
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_1 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
return Tstrata_kernel_rules_Subject { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k117ac709() -> Tstrata_kernel_rules_Subject { __nm_konst(18015480992518277754u64, "k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k117ac709", k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k117ac709__nm_init) }

fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k18e8567b__nm_init() -> Arc<String> {
return Arc::new(String::from("scope:predicate"));
}

pub fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k18e8567b() -> Arc<String> { __nm_konst(16128378511723137056u64, "k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k18e8567b", k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k18e8567b__nm_init) }

fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k1dc74afd__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C7) };
}

pub fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k1dc74afd() -> Tstrata_types_ErrorKind { __nm_konst(16300224533963049501u64, "k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k1dc74afd", k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k1dc74afd__nm_init) }

fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k2b33d771__nm_init() -> Tstrata_types_Resource {
return Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C3) };
}

pub fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k2b33d771() -> Tstrata_types_Resource { __nm_konst(3313600528416787787u64, "k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k2b33d771", k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k2b33d771__nm_init) }

fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k3c697d21__nm_init() -> Arc<String> {
return Arc::new(String::from(" is named by a hold rule, which a scoped assignment does not go through"));
}

pub fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k3c697d21() -> Arc<String> { __nm_konst(4218479675591927488u64, "k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k3c697d21", k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k3c697d21__nm_init) }

fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k4aa33118__nm_init() -> Arc<String> {
return Arc::new(String::from("no role "));
}

pub fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k4aa33118() -> Arc<String> { __nm_konst(16678615314440796302u64, "k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k4aa33118", k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k4aa33118__nm_init) }

fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k506ad971__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C4) };
}

pub fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k506ad971() -> Tstrata_types_Action { __nm_konst(9683161823861991346u64, "k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k506ad971", k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k506ad971__nm_init) }

fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k5d48dc67__nm_init() -> Arc<String> {
return Arc::new(String::from("the role "));
}

pub fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k5d48dc67() -> Arc<String> { __nm_konst(14427058534094555806u64, "k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k5d48dc67", k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k5d48dc67__nm_init) }

fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k646664be__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not narrowed by a scope"));
}

pub fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k646664be() -> Arc<String> { __nm_konst(10956144103393024999u64, "k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k646664be", k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k646664be__nm_init) }

fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_ka64251e7__nm_init() -> Arc<String> {
return Arc::new(String::from("more than "));
}

pub fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_ka64251e7() -> Arc<String> { __nm_konst(8611814894900931822u64, "k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_ka64251e7", k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_ka64251e7__nm_init) }

fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kaf95af70__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kaf95af70() -> Tstrata_types_ErrorKind { __nm_konst(11976860781174558728u64, "k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kaf95af70", k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kaf95af70__nm_init) }

fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kc532eb3f__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kc532eb3f() -> Tstrata_types_ErrorKind { __nm_konst(5391778283582746407u64, "k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kc532eb3f", k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kc532eb3f__nm_init) }

fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kdba6ad32__nm_init() -> Arc<String> {
return Arc::new(String::from(" scoped role assignments"));
}

pub fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kdba6ad32() -> Arc<String> { __nm_konst(17727257461570578970u64, "k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kdba6ad32", k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kdba6ad32__nm_init) }

fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_ke6707148__nm_init() -> Arc<Vec<Tstrata_types_RoleId>> {
return Arc::new(Vec::<Tstrata_types_RoleId>::new());
}

pub fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_ke6707148() -> Arc<Vec<Tstrata_types_RoleId>> { __nm_konst(6159822169422536084u64, "k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_ke6707148", k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_ke6707148__nm_init) }

fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kecd13dde__nm_init() -> Arc<String> {
return Arc::new(String::from(" is reserved for a staged upgrade and is not assigned"));
}

pub fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kecd13dde() -> Arc<String> { __nm_konst(13263380831672874950u64, "k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kecd13dde", k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kecd13dde__nm_init) }

fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kee723760__nm_init() -> Tstrata_types_Result_a3dd50c8 {
let mut t_0: Tstrata_types_Output;
t_0 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C2) };
return Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_0)) };
}

pub fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kee723760() -> Tstrata_types_Result_a3dd50c8 { __nm_konst(2222164576664027698u64, "k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kee723760", k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kee723760__nm_init) }

pub fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_o0(mut t_3: Tstd_Tuple2_3701589a, mut a2: Tstrata_types_RoleId, mut a3: Tstrata_types_ObjectTypeId, mut a4: Tstrata_types_Expr, mut a1: Tstrata_types_PrincipalId) -> Tstd_Tuple2_a1f209cb {
let mut t_5: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_6: Tstrata_types_TenantState;
let mut t_7: Tstd_Map_d57eb5a3;
let mut t_8: u8;
let mut t_9: u8;
let mut r_127: Tstd_Tuple2_a1f209cb;
let mut r_130: Tstd_Tuple2_a1f209cb;
t_5 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_6 = t_3.f_1.f_0.clone();
t_7 = t_6.f_5.f_2;
t_8 = k_std_map_has_17017063_u(t_5, t_7, a2.clone());
t_9 = ((t_8) ^ (1u8));
if (t_9) != 0 {
let mut t_10: Tstrata_types_ErrorKind;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Tstrata_types_DomainError;
let mut t_14: Tstrata_types_Result_a3dd50c8;
t_10 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k1dc74afd();
t_11 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k4aa33118();
t_12 = __nm_cat(t_11, &*{a2.f_0});
t_13 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_10, t_12);
t_14 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_13)) };
r_127 = Tstd_Tuple2_a1f209cb { f_0: t_14, f_1: t_3.f_1 };
} else {
r_127 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_o1(a2, t_3, a3, a4, a1);
}
r_130 = r_127;
return r_130;
}

pub fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_o1(mut a2: Tstrata_types_RoleId, mut t_3: Tstd_Tuple2_3701589a, mut a3: Tstrata_types_ObjectTypeId, mut a4: Tstrata_types_Expr, mut a1: Tstrata_types_PrincipalId) -> Tstd_Tuple2_a1f209cb {
let mut t_15: Tstrata_types_RoleId;
let mut t_16: u8;
let mut t_17: Tstrata_types_RoleId;
let mut t_18: u8;
let mut t_19: u8;
let mut r_126: Tstd_Tuple2_a1f209cb;
let mut r_127: Tstd_Tuple2_a1f209cb;
t_15 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_16 = k_strata_types_RoleId_eq_72a603d0_u(a2.clone(), t_15);
t_17 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_18 = k_strata_types_RoleId_eq_72a603d0_u(a2.clone(), t_17);
t_19 = ((t_16) | (t_18));
if (t_19) != 0 {
let mut t_20: Tstrata_types_ErrorKind;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Tstrata_types_DomainError;
let mut t_26: Tstrata_types_Result_a3dd50c8;
t_20 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kaf95af70();
t_21 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k5d48dc67();
t_22 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k646664be();
t_23 = __nm_cat(a2.f_0, &*{t_22});
t_24 = __nm_cat(t_21, &*{t_23});
t_25 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_20, t_24);
t_26 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_25)) };
r_126 = Tstd_Tuple2_a1f209cb { f_0: t_26, f_1: t_3.f_1 };
} else {
r_126 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_o2(a2, t_3, a3, a4, a1);
}
r_127 = r_126;
return r_127;
}

pub fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_o2(mut a2: Tstrata_types_RoleId, mut t_3: Tstd_Tuple2_3701589a, mut a3: Tstrata_types_ObjectTypeId, mut a4: Tstrata_types_Expr, mut a1: Tstrata_types_PrincipalId) -> Tstd_Tuple2_a1f209cb {
let mut t_27: u8;
let mut r_125: Tstd_Tuple2_a1f209cb;
let mut r_126: Tstd_Tuple2_a1f209cb;
t_27 = k_strata_kernel_products_is_staging_role_7ec0bfc5(a2.f_0.clone());
if (t_27) != 0 {
let mut t_28: Tstrata_types_ErrorKind;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Tstrata_types_DomainError;
let mut t_34: Tstrata_types_Result_a3dd50c8;
t_28 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kaf95af70();
t_29 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k5d48dc67();
t_30 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kecd13dde();
t_31 = __nm_cat(a2.f_0, &*{t_30});
t_32 = __nm_cat(t_29, &*{t_31});
t_33 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_28, t_32);
t_34 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_33)) };
r_125 = Tstd_Tuple2_a1f209cb { f_0: t_34, f_1: t_3.f_1 };
} else {
r_125 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_o3(t_3, a2, a3, a4, a1);
}
r_126 = r_125;
return r_126;
}

pub fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_o3(mut t_3: Tstd_Tuple2_3701589a, mut a2: Tstrata_types_RoleId, mut a3: Tstrata_types_ObjectTypeId, mut a4: Tstrata_types_Expr, mut a1: Tstrata_types_PrincipalId) -> Tstd_Tuple2_a1f209cb {
let mut t_35: Tstrata_types_TenantState;
let mut t_36: Tstd_Option_ad3387a8;
let mut r_49: u8;
let mut r_124: Tstd_Tuple2_a1f209cb;
let mut r_125: Tstd_Tuple2_a1f209cb;
t_35 = t_3.f_1.f_0.clone();
t_36 = t_35.f_5.f_22;
{ let __nm_s = t_36;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ad3387a8::C0 => {
r_49 = 0u8;
}
__nm_Tstd_Option_ad3387a8::C1(__f0) => {
let mut v_37: Tstd_Map_b34b1416;
let mut t_38: Arc<Vec<Tstd_Tuple2_01560dd5>>;
let mut t_39: u8;
let mut t_41: u64;
let mut t_42: u64;
v_37 = __f0;
t_38 = k_std_map_entries_2fe3e1f8(v_37);
t_39 = 0u8;
t_41 = 0u64;
t_42 = (t_38.len() as u64);
'l_L_43: loop {
__nm_tick("strata.kernel.transition.assign_scoped_role");
let mut t_40: Tstd_Tuple2_01560dd5;
let mut t_44: Tstrata_types_HoldTarget;
let mut r_48: u8;
if ((((t_41) >= (t_42)) as u8)) != 0 {
break 'l_L_43;
} else {
}
t_40 = t_38[__nm_ix(t_41)].clone();
t_44 = t_40.f_1.f_2;
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_HoldTarget::C1(__f0) => {
let mut v_46: Tstrata_types_RoleId;
v_46 = __f0;
r_48 = k_strata_types_RoleId_eq_72a603d0_u(v_46, a2.clone());
}
_ => {
r_48 = 0u8;
}
}
}
t_39 = ((t_39) | (r_48));
t_41 = (t_41).wrapping_add(1u64);
}
r_49 = t_39;
}
_ => {
__nm_trap();
}
}
}
if (r_49) != 0 {
let mut t_50: Tstrata_types_ErrorKind;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
let mut t_53: Arc<String>;
let mut t_54: Arc<String>;
let mut t_55: Tstrata_types_DomainError;
let mut t_56: Tstrata_types_Result_a3dd50c8;
t_50 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kaf95af70();
t_51 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k5d48dc67();
t_52 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k3c697d21();
t_53 = __nm_cat(a2.f_0, &*{t_52});
t_54 = __nm_cat(t_51, &*{t_53});
t_55 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_50, t_54);
t_56 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_55)) };
r_124 = Tstd_Tuple2_a1f209cb { f_0: t_56, f_1: t_3.f_1 };
} else {
let mut t_57: Tstrata_types_TenantState;
let mut t_58: Tstd_Option_01f6520e;
let mut r_123: Tstd_Tuple2_a1f209cb;
t_57 = t_3.f_1.f_0.clone();
t_58 = k_strata_kernel_scoped_predicate_problem_cb79191d_u(t_57.f_5, a3.clone(), a4.clone());
{ let __nm_s = t_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_01f6520e::C0 => {
let mut t_59: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_60: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_61: Tstd_Tuple2_3701589a;
let mut r_114: Tstd_Tuple2_a1f209cb;
t_59 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_ke6707148();
t_60 = { let mut __t = t_59; let __v = a2.clone(); __nm_push("strata.kernel.transition.assign_scoped_role", &mut __t, __v); __t };
t_61 = k_strata_kernel_transition_require_conferr_c2af8fb6_u(t_3.f_1, t_60);
{ let __nm_s = t_61.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_63: Tstrata_types_TenantState;
let mut t_64: Tstd_Option_7beab53f;
let mut r_67: Tstrata_types_TenantSchema;
let mut t_68: Tstrata_types_TenantState;
let mut t_69: Tstd_Option_7beab53f;
let mut r_72: Tstrata_types_TenantSchema;
let mut r_74: Arc<Vec<Tstrata_types_ScopedRole>>;
let mut t_75: Tstrata_types_ScopedRole;
let mut t_76: Arc<Vec<Tstrata_types_ScopedRole>>;
let mut t_77: Tstd_Option_5ecd551b;
let mut x_78: Tstrata_types_TenantSchema;
let mut t_79: Tstrata_types_TenantState;
let mut t_80: Tstd_Option_7beab53f;
let mut r_83: Tstrata_types_TenantSchema;
let mut r_85: Arc<Vec<Tstrata_types_ScopedRole>>;
let mut t_86: Tstrata_types_ScopedRole;
let mut t_87: Arc<Vec<Tstrata_types_ScopedRole>>;
let mut t_88: Big;
let mut t_89: Big;
let mut t_90: u8;
let mut r_111: Tstd_Tuple2_a1f209cb;
t_63 = t_61.f_1.f_0.clone();
t_64 = k_strata_kernel_scoped_without_one_97ca4600_u(t_63.f_5, a1.clone(), a2.clone(), a3.clone());
{ let __nm_s = t_64;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7beab53f::C0 => {
let mut t_65: Tstrata_types_TenantState;
t_65 = t_61.f_1.f_0.clone();
r_67 = t_65.f_5;
}
__nm_Tstd_Option_7beab53f::C1(__f0) => {
let mut v_66: Tstrata_types_TenantSchema;
v_66 = __f0;
r_67 = v_66;
}
_ => {
__nm_trap();
}
}
}
t_68 = t_61.f_1.f_0.clone();
t_69 = k_strata_kernel_scoped_without_one_97ca4600_u(t_68.f_5, a1.clone(), a2.clone(), a3.clone());
{ let __nm_s = t_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7beab53f::C0 => {
let mut t_70: Tstrata_types_TenantState;
t_70 = t_61.f_1.f_0.clone();
r_72 = t_70.f_5;
}
__nm_Tstd_Option_7beab53f::C1(__f0) => {
let mut v_71: Tstrata_types_TenantSchema;
v_71 = __f0;
r_72 = v_71;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_72.f_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_5ecd551b::C0 => {
r_74 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k0217f26b();
}
__nm_Tstd_Option_5ecd551b::C1(__f0) => {
let mut v_73: Arc<Vec<Tstrata_types_ScopedRole>>;
v_73 = __f0;
r_74 = v_73;
}
_ => {
__nm_trap();
}
}
}
t_75 = Tstrata_types_ScopedRole { f_0: a1.clone(), f_1: a2.clone(), f_2: a3.clone(), f_3: a4.clone() };
t_76 = { let mut __t = r_74; let __v = t_75; __nm_push("strata.kernel.transition.assign_scoped_role", &mut __t, __v); __t };
t_77 = Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C1(t_76)) };
x_78 = Tstrata_types_TenantSchema { f_0: r_67.f_0, f_1: r_67.f_1, f_2: r_67.f_2, f_3: r_67.f_3, f_4: r_67.f_4, f_5: r_67.f_5, f_6: r_67.f_6, f_7: r_67.f_7, f_8: r_67.f_8, f_9: r_67.f_9, f_10: r_67.f_10, f_11: r_67.f_11, f_12: r_67.f_12, f_13: r_67.f_13, f_14: r_67.f_14, f_15: r_67.f_15, f_16: r_67.f_16, f_17: r_67.f_17, f_18: r_67.f_18, f_19: r_67.f_19, f_20: r_67.f_20, f_21: t_77, f_22: r_67.f_22, f_23: r_67.f_23, f_24: r_67.f_24 };
t_79 = t_61.f_1.f_0.clone();
t_80 = k_strata_kernel_scoped_without_one_97ca4600_u(t_79.f_5, a1.clone(), a2.clone(), a3.clone());
{ let __nm_s = t_80;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7beab53f::C0 => {
let mut t_81: Tstrata_types_TenantState;
t_81 = t_61.f_1.f_0.clone();
r_83 = t_81.f_5;
}
__nm_Tstd_Option_7beab53f::C1(__f0) => {
let mut v_82: Tstrata_types_TenantSchema;
v_82 = __f0;
r_83 = v_82;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_83.f_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_5ecd551b::C0 => {
r_85 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k0217f26b();
}
__nm_Tstd_Option_5ecd551b::C1(__f0) => {
let mut v_84: Arc<Vec<Tstrata_types_ScopedRole>>;
v_84 = __f0;
r_85 = v_84;
}
_ => {
__nm_trap();
}
}
}
t_86 = Tstrata_types_ScopedRole { f_0: a1, f_1: a2, f_2: a3, f_3: a4 };
t_87 = { let mut __t = r_85; let __v = t_86; __nm_push("strata.kernel.transition.assign_scoped_role", &mut __t, __v); __t };
t_88 = __nm_bofu(((({t_87}.len() as u64)) as u128));
t_89 = k_strata_kernel_scoped_MAX_SCOPED_ROLES_7f55dc31(0u8);
t_90 = __nm_ble(t_88, t_89);
if (t_90) != 0 {
let mut t_91: Tstrata_types_TenantState;
let mut t_92: Tstrata_types_Result_bf6b37d9;
let mut r_101: Tstd_Tuple2_a1f209cb;
t_91 = t_61.f_1.f_0.clone();
t_92 = k_strata_kernel_transition_require_duties__361bdafa_u(t_61.f_1.clone(), t_91.f_6, x_78.clone());
{ let __nm_s = t_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_94: Tstrata_types_Result_a3dd50c8;
let mut t_95: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_96: Tstrata_types_DeltaOp;
let mut t_97: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_98: Tstrata_kernel_transition_Draft;
t_94 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kee723760();
t_95 = t_61.f_1.f_3.clone();
t_96 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(x_78)) };
t_97 = { let mut __t = t_95; let __v = t_96; __nm_push("strata.kernel.transition.assign_scoped_role", &mut __t, __v); __t };
t_98 = Tstrata_kernel_transition_Draft { f_3: t_97, ..t_61.f_1 };
r_101 = Tstd_Tuple2_a1f209cb { f_0: t_94, f_1: t_98 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_99: Tstrata_types_DomainError;
let mut t_100: Tstrata_types_Result_a3dd50c8;
v_99 = __f0;
t_100 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_99)) };
r_101 = Tstd_Tuple2_a1f209cb { f_0: t_100, f_1: t_61.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_111 = r_101;
} else {
let mut t_102: Tstrata_types_ErrorKind;
let mut t_103: Arc<String>;
let mut t_104: Big;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut t_107: Arc<String>;
let mut t_108: Arc<String>;
let mut t_109: Tstrata_types_DomainError;
let mut t_110: Tstrata_types_Result_a3dd50c8;
t_102 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kc532eb3f();
t_103 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_ka64251e7();
t_104 = k_strata_kernel_scoped_MAX_SCOPED_ROLES_7f55dc31(0u8);
t_105 = __nm_bdec(t_104);
t_106 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kdba6ad32();
t_107 = __nm_cat(t_105, &*{t_106});
t_108 = __nm_cat(t_103, &*{t_107});
t_109 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_61.f_1.clone(), t_102, t_108);
t_110 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_109)) };
r_111 = Tstd_Tuple2_a1f209cb { f_0: t_110, f_1: t_61.f_1 };
}
r_114 = r_111;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_112: Tstrata_types_DomainError;
let mut t_113: Tstrata_types_Result_a3dd50c8;
v_112 = __f0;
t_113 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_112)) };
r_114 = Tstd_Tuple2_a1f209cb { f_0: t_113, f_1: t_61.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_123 = r_114;
}
__nm_Tstd_Option_01f6520e::C1(__f0) => {
let mut v_115: Tstd_Tuple2_72ac6b2c;
let mut t_116: Arc<Vec<Tstrata_types_Check>>;
let mut t_117: Arc<String>;
let mut t_118: Tstrata_types_Check;
let mut t_119: Arc<Vec<Tstrata_types_Check>>;
let mut x_120: Tstrata_kernel_transition_Draft;
let mut t_121: Tstrata_types_DomainError;
let mut t_122: Tstrata_types_Result_a3dd50c8;
v_115 = __f0;
t_116 = t_3.f_1.f_6.clone();
t_117 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k18e8567b();
t_118 = Tstrata_types_Check { f_0: t_117, f_1: 0u8, f_2: v_115.f_1.clone() };
t_119 = { let mut __t = t_116; let __v = t_118; __nm_push("strata.kernel.transition.assign_scoped_role", &mut __t, __v); __t };
x_120 = Tstrata_kernel_transition_Draft { f_6: t_119, ..t_3.f_1 };
t_121 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_120.clone(), v_115.f_0, v_115.f_1);
t_122 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_121)) };
r_123 = Tstd_Tuple2_a1f209cb { f_0: t_122, f_1: x_120 };
}
_ => {
__nm_trap();
}
}
}
r_124 = r_123;
}
r_125 = r_124;
return r_125;
}

pub fn k_strata_kernel_transition_change_member_0a3a873d_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_types_RoleId, mut a3: u8) -> Tstd_Tuple2_a1f209cb {
let mut t_0: Tstrata_types_Action;
let mut t_1: Tstrata_types_Resource;
let mut t_2: Tstrata_kernel_rules_Subject;
let mut t_3: Tstd_Tuple2_3701589a;
let mut r_136: Tstd_Tuple2_a1f209cb;
t_0 = k_strata_kernel_transition_change_member_0a3a873d_u_ka9b2a243();
t_1 = k_strata_kernel_transition_change_member_0a3a873d_u_keb510cf4();
t_2 = k_strata_kernel_transition_change_member_0a3a873d_u_k96cb8736();
t_3 = k_strata_kernel_transition_Draft_require_932cbb15_u(a0, t_0, t_1, t_2);
{ let __nm_s = t_3.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_136 = k_strata_kernel_transition_change_member_0a3a873d_u_o0(t_3, a2, a3, a1);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_134: Tstrata_types_DomainError;
let mut t_135: Tstrata_types_Result_a3dd50c8;
v_134 = __f0.clone();
t_135 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_134)) };
r_136 = Tstd_Tuple2_a1f209cb { f_0: t_135, f_1: t_3.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_136;
}

fn k_strata_kernel_transition_change_member_0a3a873d_u_k09620fd9__nm_init() -> Tstrata_types_Result_a3dd50c8 {
let mut t_0: Tstrata_types_Output;
t_0 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C2) };
return Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_0)) };
}

pub fn k_strata_kernel_transition_change_member_0a3a873d_u_k09620fd9() -> Tstrata_types_Result_a3dd50c8 { __nm_konst(8498654829815679825u64, "k_strata_kernel_transition_change_member_0a3a873d_u_k09620fd9", k_strata_kernel_transition_change_member_0a3a873d_u_k09620fd9__nm_init) }

fn k_strata_kernel_transition_change_member_0a3a873d_u_k0d666d73__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_transition_change_member_0a3a873d_u_k0d666d73() -> Tstrata_types_ErrorKind { __nm_konst(10848566956059122191u64, "k_strata_kernel_transition_change_member_0a3a873d_u_k0d666d73", k_strata_kernel_transition_change_member_0a3a873d_u_k0d666d73__nm_init) }

fn k_strata_kernel_transition_change_member_0a3a873d_u_k5a1e2deb__nm_init() -> Arc<String> {
return Arc::new(String::from(" is reserved for a product's staged upgrade and is not assigned"));
}

pub fn k_strata_kernel_transition_change_member_0a3a873d_u_k5a1e2deb() -> Arc<String> { __nm_konst(15701954566403602388u64, "k_strata_kernel_transition_change_member_0a3a873d_u_k5a1e2deb", k_strata_kernel_transition_change_member_0a3a873d_u_k5a1e2deb__nm_init) }

fn k_strata_kernel_transition_change_member_0a3a873d_u_k5c380645__nm_init() -> Arc<String> {
return Arc::new(String::from("no role "));
}

pub fn k_strata_kernel_transition_change_member_0a3a873d_u_k5c380645() -> Arc<String> { __nm_konst(11487824564415486717u64, "k_strata_kernel_transition_change_member_0a3a873d_u_k5c380645", k_strata_kernel_transition_change_member_0a3a873d_u_k5c380645__nm_init) }

fn k_strata_kernel_transition_change_member_0a3a873d_u_k7d9639dd__nm_init() -> Arc<Vec<Tstrata_types_RoleId>> {
return Arc::new(Vec::<Tstrata_types_RoleId>::new());
}

pub fn k_strata_kernel_transition_change_member_0a3a873d_u_k7d9639dd() -> Arc<Vec<Tstrata_types_RoleId>> { __nm_konst(17866206518405196987u64, "k_strata_kernel_transition_change_member_0a3a873d_u_k7d9639dd", k_strata_kernel_transition_change_member_0a3a873d_u_k7d9639dd__nm_init) }

fn k_strata_kernel_transition_change_member_0a3a873d_u_k8bcc3b94__nm_init() -> Arc<String> {
return Arc::new(String::from("the role "));
}

pub fn k_strata_kernel_transition_change_member_0a3a873d_u_k8bcc3b94() -> Arc<String> { __nm_konst(4549381957554670602u64, "k_strata_kernel_transition_change_member_0a3a873d_u_k8bcc3b94", k_strata_kernel_transition_change_member_0a3a873d_u_k8bcc3b94__nm_init) }

fn k_strata_kernel_transition_change_member_0a3a873d_u_k92eec689__nm_init() -> Arc<String> {
return Arc::new(String::from("everyone already holds public"));
}

pub fn k_strata_kernel_transition_change_member_0a3a873d_u_k92eec689() -> Arc<String> { __nm_konst(4344926339127423247u64, "k_strata_kernel_transition_change_member_0a3a873d_u_k92eec689", k_strata_kernel_transition_change_member_0a3a873d_u_k92eec689__nm_init) }

fn k_strata_kernel_transition_change_member_0a3a873d_u_k96cb8736__nm_init() -> Tstrata_kernel_rules_Subject {
let mut t_0: Tstd_Option_f8e46209;
let mut t_1: Tstd_Option_f8e46209;
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_1 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
return Tstrata_kernel_rules_Subject { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_transition_change_member_0a3a873d_u_k96cb8736() -> Tstrata_kernel_rules_Subject { __nm_konst(9789636620604212626u64, "k_strata_kernel_transition_change_member_0a3a873d_u_k96cb8736", k_strata_kernel_transition_change_member_0a3a873d_u_k96cb8736__nm_init) }

fn k_strata_kernel_transition_change_member_0a3a873d_u_ka9b2a243__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C4) };
}

pub fn k_strata_kernel_transition_change_member_0a3a873d_u_ka9b2a243() -> Tstrata_types_Action { __nm_konst(13058500137569088601u64, "k_strata_kernel_transition_change_member_0a3a873d_u_ka9b2a243", k_strata_kernel_transition_change_member_0a3a873d_u_ka9b2a243__nm_init) }

fn k_strata_kernel_transition_change_member_0a3a873d_u_kb1061ab6__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C7) };
}

pub fn k_strata_kernel_transition_change_member_0a3a873d_u_kb1061ab6() -> Tstrata_types_ErrorKind { __nm_konst(13823894501134353136u64, "k_strata_kernel_transition_change_member_0a3a873d_u_kb1061ab6", k_strata_kernel_transition_change_member_0a3a873d_u_kb1061ab6__nm_init) }

fn k_strata_kernel_transition_change_member_0a3a873d_u_ke8298c6b__nm_init() -> Tstd_Option_7beab53f {
return Tstd_Option_7beab53f { v: Arc::new(__nm_Tstd_Option_7beab53f::C0) };
}

pub fn k_strata_kernel_transition_change_member_0a3a873d_u_ke8298c6b() -> Tstd_Option_7beab53f { __nm_konst(63635116760803953u64, "k_strata_kernel_transition_change_member_0a3a873d_u_ke8298c6b", k_strata_kernel_transition_change_member_0a3a873d_u_ke8298c6b__nm_init) }

fn k_strata_kernel_transition_change_member_0a3a873d_u_keb510cf4__nm_init() -> Tstrata_types_Resource {
return Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C3) };
}

pub fn k_strata_kernel_transition_change_member_0a3a873d_u_keb510cf4() -> Tstrata_types_Resource { __nm_konst(949078993438196727u64, "k_strata_kernel_transition_change_member_0a3a873d_u_keb510cf4", k_strata_kernel_transition_change_member_0a3a873d_u_keb510cf4__nm_init) }

pub fn k_strata_kernel_transition_change_member_0a3a873d_u_o0(mut t_3: Tstd_Tuple2_3701589a, mut a2: Tstrata_types_RoleId, mut a3: u8, mut a1: Tstrata_types_PrincipalId) -> Tstd_Tuple2_a1f209cb {
let mut t_5: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_6: Tstrata_types_TenantState;
let mut t_7: Tstd_Map_d57eb5a3;
let mut t_8: u8;
let mut t_9: u8;
let mut r_133: Tstd_Tuple2_a1f209cb;
let mut r_136: Tstd_Tuple2_a1f209cb;
t_5 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_6 = t_3.f_1.f_0.clone();
t_7 = t_6.f_5.f_2;
t_8 = k_std_map_has_17017063_u(t_5, t_7, a2.clone());
t_9 = ((t_8) ^ (1u8));
if (t_9) != 0 {
let mut t_10: Tstrata_types_ErrorKind;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Tstrata_types_DomainError;
let mut t_14: Tstrata_types_Result_a3dd50c8;
t_10 = k_strata_kernel_transition_change_member_0a3a873d_u_kb1061ab6();
t_11 = k_strata_kernel_transition_change_member_0a3a873d_u_k5c380645();
t_12 = __nm_cat(t_11, &*{a2.f_0});
t_13 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_10, t_12);
t_14 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_13)) };
r_133 = Tstd_Tuple2_a1f209cb { f_0: t_14, f_1: t_3.f_1 };
} else {
r_133 = k_strata_kernel_transition_change_member_0a3a873d_u_o1(a2, t_3, a3, a1);
}
r_136 = r_133;
return r_136;
}

pub fn k_strata_kernel_transition_change_member_0a3a873d_u_o1(mut a2: Tstrata_types_RoleId, mut t_3: Tstd_Tuple2_3701589a, mut a3: u8, mut a1: Tstrata_types_PrincipalId) -> Tstd_Tuple2_a1f209cb {
let mut t_15: Tstrata_types_RoleId;
let mut t_16: u8;
let mut r_132: Tstd_Tuple2_a1f209cb;
let mut r_133: Tstd_Tuple2_a1f209cb;
t_15 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_16 = k_strata_types_RoleId_eq_72a603d0_u(a2.clone(), t_15);
if (t_16) != 0 {
let mut t_17: Tstrata_types_ErrorKind;
let mut t_18: Arc<String>;
let mut t_19: Tstrata_types_DomainError;
let mut t_20: Tstrata_types_Result_a3dd50c8;
t_17 = k_strata_kernel_transition_change_member_0a3a873d_u_k0d666d73();
t_18 = k_strata_kernel_transition_change_member_0a3a873d_u_k92eec689();
t_19 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_17, t_18);
t_20 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_19)) };
r_132 = Tstd_Tuple2_a1f209cb { f_0: t_20, f_1: t_3.f_1 };
} else {
r_132 = k_strata_kernel_transition_change_member_0a3a873d_u_o2(a2, a3, t_3, a1);
}
r_133 = r_132;
return r_133;
}

pub fn k_strata_kernel_transition_change_member_0a3a873d_u_o2(mut a2: Tstrata_types_RoleId, mut a3: u8, mut t_3: Tstd_Tuple2_3701589a, mut a1: Tstrata_types_PrincipalId) -> Tstd_Tuple2_a1f209cb {
let mut t_21: u8;
let mut t_22: u8;
let mut r_131: Tstd_Tuple2_a1f209cb;
let mut r_132: Tstd_Tuple2_a1f209cb;
t_21 = k_strata_kernel_products_is_staging_role_7ec0bfc5(a2.f_0.clone());
t_22 = ((a3) & (t_21));
if (t_22) != 0 {
let mut t_23: Tstrata_types_ErrorKind;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Tstrata_types_DomainError;
let mut t_29: Tstrata_types_Result_a3dd50c8;
t_23 = k_strata_kernel_transition_change_member_0a3a873d_u_k0d666d73();
t_24 = k_strata_kernel_transition_change_member_0a3a873d_u_k8bcc3b94();
t_25 = k_strata_kernel_transition_change_member_0a3a873d_u_k5a1e2deb();
t_26 = __nm_cat(a2.f_0, &*{t_25});
t_27 = __nm_cat(t_24, &*{t_26});
t_28 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_23, t_27);
t_29 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_28)) };
r_131 = Tstd_Tuple2_a1f209cb { f_0: t_29, f_1: t_3.f_1 };
} else {
r_131 = k_strata_kernel_transition_change_member_0a3a873d_u_o3(a2, t_3, a3, a1);
}
r_132 = r_131;
return r_132;
}

pub fn k_strata_kernel_transition_change_member_0a3a873d_u_o3(mut a2: Tstrata_types_RoleId, mut t_3: Tstd_Tuple2_3701589a, mut a3: u8, mut a1: Tstrata_types_PrincipalId) -> Tstd_Tuple2_a1f209cb {
let mut t_30: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_31: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_32: Tstd_Tuple2_3701589a;
let mut r_130: Tstd_Tuple2_a1f209cb;
let mut r_131: Tstd_Tuple2_a1f209cb;
t_30 = k_strata_kernel_transition_change_member_0a3a873d_u_k7d9639dd();
t_31 = { let mut __t = t_30; let __v = a2.clone(); __nm_push("strata.kernel.transition.change_member", &mut __t, __v); __t };
t_32 = k_strata_kernel_transition_require_conferr_c2af8fb6_u(t_3.f_1, t_31);
{ let __nm_s = t_32.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_130 = k_strata_kernel_transition_change_member_0a3a873d_u_o4(a3, t_32, a1, a2);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_128: Tstrata_types_DomainError;
let mut t_129: Tstrata_types_Result_a3dd50c8;
v_128 = __f0.clone();
t_129 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_128)) };
r_130 = Tstd_Tuple2_a1f209cb { f_0: t_129, f_1: t_32.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_131 = r_130;
return r_131;
}

pub fn k_strata_kernel_transition_change_member_0a3a873d_u_o4(mut a3: u8, mut t_32: Tstd_Tuple2_3701589a, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_types_RoleId) -> Tstd_Tuple2_a1f209cb {
let mut r_46: Tstd_Set_a4e5261e;
let mut x_47: Tstd_Set_a4e5261e;
let mut t_48: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_49: Tstrata_types_TenantState;
let mut x_50: Tstd_Map_b4c7e4e8;
let mut r_56: Tstd_Option_7beab53f;
let mut x_57: Tstd_Option_7beab53f;
let mut t_58: Tstd_Map_b4c7e4e8;
let mut t_59: Tstrata_types_TenantState;
let mut x_60: Tstd_Set_a4e5261e;
let mut r_127: Tstd_Tuple2_a1f209cb;
let mut r_130: Tstd_Tuple2_a1f209cb;
if (a3) != 0 {
let mut t_34: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_35: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_36: Tstrata_types_TenantState;
let mut t_37: Tstd_Option_c3522f9c;
let mut r_39: Tstd_Set_a4e5261e;
t_34 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_35 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_36 = t_32.f_1.f_0.clone();
t_37 = k_std_map_get_30473c54_u(t_35, t_36.f_6, a1.clone());
{ let __nm_s = t_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c3522f9c::C0 => {
r_39 = k_std_set_empty_1c7e9b02();
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
let mut v_38: Tstd_Set_a4e5261e;
v_38 = __f0;
r_39 = v_38;
}
_ => {
__nm_trap();
}
}
}
r_46 = k_std_set_insert_d807bca6_u(t_34, r_39, a2.clone());
} else {
let mut t_40: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_41: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_42: Tstrata_types_TenantState;
let mut t_43: Tstd_Option_c3522f9c;
let mut r_45: Tstd_Set_a4e5261e;
t_40 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_41 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_42 = t_32.f_1.f_0.clone();
t_43 = k_std_map_get_30473c54_u(t_41, t_42.f_6, a1.clone());
{ let __nm_s = t_43;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c3522f9c::C0 => {
r_45 = k_std_set_empty_1c7e9b02();
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
let mut v_44: Tstd_Set_a4e5261e;
v_44 = __f0;
r_45 = v_44;
}
_ => {
__nm_trap();
}
}
}
r_46 = k_std_set_remove_4e204902_u(t_40, r_45, a2.clone());
}
x_47 = r_46;
t_48 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_49 = t_32.f_1.f_0.clone();
x_50 = k_std_map_insert_ab8055dc_u(t_48, t_49.f_6, a1.clone(), x_47.clone());
if (a3) != 0 {
r_56 = k_strata_kernel_transition_change_member_0a3a873d_u_ke8298c6b();
} else {
let mut t_51: Tstrata_types_TenantState;
let mut t_52: Tstd_Tuple2_ed9b306f;
let mut r_55: Tstd_Option_7beab53f;
t_51 = t_32.f_1.f_0.clone();
t_52 = k_strata_kernel_scoped_without_4e02bb34_u(t_51.f_5, a1.clone(), a2);
if (t_52.f_1) != 0 {
let mut t_53: Tstrata_types_TenantState;
let mut t_54: Tstrata_types_TenantSchema;
t_53 = t_32.f_1.f_0.clone();
t_54 = Tstrata_types_TenantSchema { f_21: t_52.f_0, ..t_53.f_5 };
r_55 = Tstd_Option_7beab53f { v: Arc::new(__nm_Tstd_Option_7beab53f::C1(t_54)) };
} else {
r_55 = k_strata_kernel_transition_change_member_0a3a873d_u_ke8298c6b();
}
r_56 = r_55;
}
x_57 = r_56;
t_58 = k_std_map_empty_de116854();
t_59 = t_32.f_1.f_0.clone();
x_60 = k_strata_kernel_rules_assigned_roles_a8e09eeb_u(t_58, t_59.f_5, a1.clone());
if (a3) != 0 {
let mut t_61: Tstrata_types_TenantState;
let mut t_62: Tstrata_types_Result_bf6b37d9;
let mut r_93: Tstd_Tuple2_a1f209cb;
t_61 = t_32.f_1.f_0.clone();
t_62 = k_strata_kernel_transition_require_duties__361bdafa_u(t_32.f_1.clone(), x_50, t_61.f_5);
{ let __nm_s = t_62;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_64: Tstrata_types_Result_a3dd50c8;
let mut r_72: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_73: Tstrata_kernel_transition_Draft;
let mut t_74: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_75: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_76: Tstd_Set_a4e5261e;
let mut t_77: Tstrata_types_EventBody;
let mut t_78: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_79: Tstrata_kernel_transition_Draft;
let mut t_80: Big;
let mut t_81: Big;
let mut t_82: u8;
let mut t_83: Big;
let mut t_84: Big;
let mut t_85: u8;
let mut t_86: u8;
let mut r_89: Arc<Vec<Tstrata_types_Effect>>;
let mut t_90: Tstrata_kernel_transition_Draft;
t_64 = k_strata_kernel_transition_change_member_0a3a873d_u_k09620fd9();
{ let __nm_s = x_57;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7beab53f::C0 => {
let mut t_65: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_66: Tstrata_types_DeltaOp;
t_65 = t_32.f_1.f_3.clone();
t_66 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C2(a1.clone(), x_47.clone())) };
r_72 = { let mut __t = t_65; let __v = t_66; __nm_push("strata.kernel.transition.change_member", &mut __t, __v); __t };
}
__nm_Tstd_Option_7beab53f::C1(__f0) => {
let mut v_67: Tstrata_types_TenantSchema;
let mut t_68: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_69: Tstrata_types_DeltaOp;
let mut t_70: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_71: Tstrata_types_DeltaOp;
v_67 = __f0;
t_68 = t_32.f_1.f_3.clone();
t_69 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C2(a1.clone(), x_47.clone())) };
t_70 = { let mut __t = t_68; let __v = t_69; __nm_push("strata.kernel.transition.change_member", &mut __t, __v); __t };
t_71 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(v_67)) };
r_72 = { let mut __t = t_70; let __v = t_71; __nm_push("strata.kernel.transition.change_member", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_73 = Tstrata_kernel_transition_Draft { f_3: r_72, ..t_32.f_1.clone() };
t_74 = t_32.f_1.f_4.clone();
t_75 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_76 = k_std_set_union_8cc807ba_u(t_75, x_47.clone(), x_60.clone());
t_77 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C2(a1.clone(), t_76)) };
t_78 = { let mut __t = t_74; let __v = t_77; __nm_push("strata.kernel.transition.change_member", &mut __t, __v); __t };
t_79 = Tstrata_kernel_transition_Draft { f_0: t_73.f_0, f_1: t_73.f_1, f_2: t_73.f_2, f_3: t_73.f_3, f_4: t_78, f_5: t_73.f_5, f_6: t_73.f_6, f_7: t_73.f_7 };
t_80 = k_std_set_size_906a4d9b(x_47);
t_81 = Big::S(0i64);
t_82 = __nm_beq(t_80, t_81);
t_83 = k_std_set_size_906a4d9b(x_60);
t_84 = Big::S(0i64);
t_85 = __nm_beq(t_83, t_84);
t_86 = ((t_82) & (t_85));
if (t_86) != 0 {
let mut t_87: Arc<Vec<Tstrata_types_Effect>>;
let mut t_88: Tstrata_types_Effect;
t_87 = t_32.f_1.f_5;
t_88 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C1(a1)) };
r_89 = { let mut __t = t_87; let __v = t_88; __nm_push("strata.kernel.transition.change_member", &mut __t, __v); __t };
} else {
r_89 = t_32.f_1.f_5;
}
t_90 = Tstrata_kernel_transition_Draft { f_0: t_79.f_0, f_1: t_79.f_1, f_2: t_79.f_2, f_3: t_79.f_3, f_4: t_79.f_4, f_5: r_89, f_6: t_79.f_6, f_7: t_79.f_7 };
r_93 = Tstd_Tuple2_a1f209cb { f_0: t_64, f_1: t_90 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_91: Tstrata_types_DomainError;
let mut t_92: Tstrata_types_Result_a3dd50c8;
v_91 = __f0;
t_92 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_91)) };
r_93 = Tstd_Tuple2_a1f209cb { f_0: t_92, f_1: t_32.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_127 = r_93;
} else {
let mut t_94: Tstrata_types_TenantState;
let mut t_95: Tstrata_types_Result_bf6b37d9;
let mut r_126: Tstd_Tuple2_a1f209cb;
t_94 = t_32.f_1.f_0.clone();
t_95 = k_strata_kernel_transition_require_an_owne_0cfe2d36_u(t_32.f_1.clone(), x_50, t_94.f_5);
{ let __nm_s = t_95;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_97: Tstrata_types_Result_a3dd50c8;
let mut r_105: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_106: Tstrata_kernel_transition_Draft;
let mut t_107: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_108: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_109: Tstd_Set_a4e5261e;
let mut t_110: Tstrata_types_EventBody;
let mut t_111: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_112: Tstrata_kernel_transition_Draft;
let mut t_113: Big;
let mut t_114: Big;
let mut t_115: u8;
let mut t_116: Big;
let mut t_117: Big;
let mut t_118: u8;
let mut t_119: u8;
let mut r_122: Arc<Vec<Tstrata_types_Effect>>;
let mut t_123: Tstrata_kernel_transition_Draft;
t_97 = k_strata_kernel_transition_change_member_0a3a873d_u_k09620fd9();
{ let __nm_s = x_57;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7beab53f::C0 => {
let mut t_98: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_99: Tstrata_types_DeltaOp;
t_98 = t_32.f_1.f_3.clone();
t_99 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C2(a1.clone(), x_47.clone())) };
r_105 = { let mut __t = t_98; let __v = t_99; __nm_push("strata.kernel.transition.change_member", &mut __t, __v); __t };
}
__nm_Tstd_Option_7beab53f::C1(__f0) => {
let mut v_100: Tstrata_types_TenantSchema;
let mut t_101: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_102: Tstrata_types_DeltaOp;
let mut t_103: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_104: Tstrata_types_DeltaOp;
v_100 = __f0;
t_101 = t_32.f_1.f_3.clone();
t_102 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C2(a1.clone(), x_47.clone())) };
t_103 = { let mut __t = t_101; let __v = t_102; __nm_push("strata.kernel.transition.change_member", &mut __t, __v); __t };
t_104 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(v_100)) };
r_105 = { let mut __t = t_103; let __v = t_104; __nm_push("strata.kernel.transition.change_member", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_106 = Tstrata_kernel_transition_Draft { f_3: r_105, ..t_32.f_1.clone() };
t_107 = t_32.f_1.f_4.clone();
t_108 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_109 = k_std_set_union_8cc807ba_u(t_108, x_47.clone(), x_60.clone());
t_110 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C2(a1.clone(), t_109)) };
t_111 = { let mut __t = t_107; let __v = t_110; __nm_push("strata.kernel.transition.change_member", &mut __t, __v); __t };
t_112 = Tstrata_kernel_transition_Draft { f_0: t_106.f_0, f_1: t_106.f_1, f_2: t_106.f_2, f_3: t_106.f_3, f_4: t_111, f_5: t_106.f_5, f_6: t_106.f_6, f_7: t_106.f_7 };
t_113 = k_std_set_size_906a4d9b(x_47);
t_114 = Big::S(0i64);
t_115 = __nm_beq(t_113, t_114);
t_116 = k_std_set_size_906a4d9b(x_60);
t_117 = Big::S(0i64);
t_118 = __nm_beq(t_116, t_117);
t_119 = ((t_115) & (t_118));
if (t_119) != 0 {
let mut t_120: Arc<Vec<Tstrata_types_Effect>>;
let mut t_121: Tstrata_types_Effect;
t_120 = t_32.f_1.f_5;
t_121 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C1(a1)) };
r_122 = { let mut __t = t_120; let __v = t_121; __nm_push("strata.kernel.transition.change_member", &mut __t, __v); __t };
} else {
r_122 = t_32.f_1.f_5;
}
t_123 = Tstrata_kernel_transition_Draft { f_0: t_112.f_0, f_1: t_112.f_1, f_2: t_112.f_2, f_3: t_112.f_3, f_4: t_112.f_4, f_5: r_122, f_6: t_112.f_6, f_7: t_112.f_7 };
r_126 = Tstd_Tuple2_a1f209cb { f_0: t_97, f_1: t_123 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_124: Tstrata_types_DomainError;
let mut t_125: Tstrata_types_Result_a3dd50c8;
v_124 = __f0;
t_125 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_124)) };
r_126 = Tstd_Tuple2_a1f209cb { f_0: t_125, f_1: t_32.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_127 = r_126;
}
r_130 = r_127;
return r_130;
}

pub fn k_strata_kernel_transition_check_version_a6b09e28_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_Record, mut a2: Tstd_Option_dc91a3d8) -> Tstrata_types_Result_bf6b37d9 {
let mut r_14: Tstrata_types_Result_bf6b37d9;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_14 = k_strata_kernel_transition_check_version_a6b09e28_u_k3d930475();
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
let mut v_0: u64;
let mut t_1: u8;
let mut r_13: Tstrata_types_Result_bf6b37d9;
v_0 = __f0;
t_1 = (((v_0) == (a1.f_2.clone())) as u8);
if (t_1) != 0 {
r_13 = k_strata_kernel_transition_check_version_a6b09e28_u_k3d930475();
} else {
let mut t_2: Tstrata_types_ErrorKind;
let mut t_3: Arc<String>;
let mut t_4: Big;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Big;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Tstrata_types_DomainError;
t_2 = k_strata_kernel_transition_check_version_a6b09e28_u_ked150403();
t_3 = k_strata_kernel_transition_check_version_a6b09e28_u_kb6293ecd();
t_4 = __nm_bofu(((a1.f_2) as u128));
t_5 = __nm_bdec(t_4);
t_6 = k_strata_kernel_transition_check_version_a6b09e28_u_kae3ef28c();
t_7 = __nm_bofu(((v_0) as u128));
t_8 = __nm_bdec(t_7);
t_9 = __nm_cat(t_6, &*{t_8});
t_10 = __nm_cat(t_5, &*{t_9});
t_11 = __nm_cat(t_3, &*{t_10});
t_12 = k_strata_kernel_transition_Draft_reject_11a534ca_u(a0, t_2, t_11);
r_13 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_12)) };
}
r_14 = r_13;
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

fn k_strata_kernel_transition_check_version_a6b09e28_u_k3d930475__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_transition_check_version_a6b09e28_u_k3d930475() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(13654857782856729203u64, "k_strata_kernel_transition_check_version_a6b09e28_u_k3d930475", k_strata_kernel_transition_check_version_a6b09e28_u_k3d930475__nm_init) }

fn k_strata_kernel_transition_check_version_a6b09e28_u_kae3ef28c__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_transition_check_version_a6b09e28_u_kae3ef28c() -> Arc<String> { __nm_konst(4797669470921317109u64, "k_strata_kernel_transition_check_version_a6b09e28_u_kae3ef28c", k_strata_kernel_transition_check_version_a6b09e28_u_kae3ef28c__nm_init) }

fn k_strata_kernel_transition_check_version_a6b09e28_u_kb6293ecd__nm_init() -> Arc<String> {
return Arc::new(String::from("record is at version "));
}

pub fn k_strata_kernel_transition_check_version_a6b09e28_u_kb6293ecd() -> Arc<String> { __nm_konst(12285131370607443663u64, "k_strata_kernel_transition_check_version_a6b09e28_u_kb6293ecd", k_strata_kernel_transition_check_version_a6b09e28_u_kb6293ecd__nm_init) }

fn k_strata_kernel_transition_check_version_a6b09e28_u_ked150403__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C16) };
}

pub fn k_strata_kernel_transition_check_version_a6b09e28_u_ked150403() -> Tstrata_types_ErrorKind { __nm_konst(5524861925814768884u64, "k_strata_kernel_transition_check_version_a6b09e28_u_ked150403", k_strata_kernel_transition_check_version_a6b09e28_u_ked150403__nm_init) }

pub fn k_strata_kernel_transition_create_invitati_32d39bbc_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_InvitationId, mut a2: Arc<String>, mut a3: Tstd_Set_a4e5261e) -> Tstd_Tuple2_a1f209cb {
let mut t_0: Tstrata_types_Action;
let mut t_1: Tstrata_types_Resource;
let mut t_2: Tstrata_kernel_rules_Subject;
let mut t_3: Tstd_Tuple2_3701589a;
let mut r_105: Tstd_Tuple2_a1f209cb;
t_0 = k_strata_kernel_transition_create_invitati_32d39bbc_u_k435004b6();
t_1 = k_strata_kernel_transition_create_invitati_32d39bbc_u_keb098b8f();
t_2 = k_strata_kernel_transition_create_invitati_32d39bbc_u_kc0a52f69();
t_3 = k_strata_kernel_transition_Draft_require_932cbb15_u(a0, t_0, t_1, t_2);
{ let __nm_s = t_3.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_105 = k_strata_kernel_transition_create_invitati_32d39bbc_u_o0(t_3, a2, a3, a1);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_103: Tstrata_types_DomainError;
let mut t_104: Tstrata_types_Result_a3dd50c8;
v_103 = __f0.clone();
t_104 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_103)) };
r_105 = Tstd_Tuple2_a1f209cb { f_0: t_104, f_1: t_3.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_105;
}

fn k_strata_kernel_transition_create_invitati_32d39bbc_u_k0cd8e667__nm_init() -> Arc<String> {
return Arc::new(String::from("a person issues an invitation"));
}

pub fn k_strata_kernel_transition_create_invitati_32d39bbc_u_k0cd8e667() -> Arc<String> { __nm_konst(6812318196469859421u64, "k_strata_kernel_transition_create_invitati_32d39bbc_u_k0cd8e667", k_strata_kernel_transition_create_invitati_32d39bbc_u_k0cd8e667__nm_init) }

fn k_strata_kernel_transition_create_invitati_32d39bbc_u_k0d8b332f__nm_init() -> Arc<String> {
return Arc::new(String::from("an invitation names an address"));
}

pub fn k_strata_kernel_transition_create_invitati_32d39bbc_u_k0d8b332f() -> Arc<String> { __nm_konst(15100687153755625654u64, "k_strata_kernel_transition_create_invitati_32d39bbc_u_k0d8b332f", k_strata_kernel_transition_create_invitati_32d39bbc_u_k0d8b332f__nm_init) }

fn k_strata_kernel_transition_create_invitati_32d39bbc_u_k2b1bb46d__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C7) };
}

pub fn k_strata_kernel_transition_create_invitati_32d39bbc_u_k2b1bb46d() -> Tstrata_types_ErrorKind { __nm_konst(3133453595184589771u64, "k_strata_kernel_transition_create_invitati_32d39bbc_u_k2b1bb46d", k_strata_kernel_transition_create_invitati_32d39bbc_u_k2b1bb46d__nm_init) }

fn k_strata_kernel_transition_create_invitati_32d39bbc_u_k2c64cb4f__nm_init() -> Tstrata_types_Result_a3dd50c8 {
let mut t_0: Tstrata_types_Output;
t_0 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C2) };
return Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_0)) };
}

pub fn k_strata_kernel_transition_create_invitati_32d39bbc_u_k2c64cb4f() -> Tstrata_types_Result_a3dd50c8 { __nm_konst(333277394482782392u64, "k_strata_kernel_transition_create_invitati_32d39bbc_u_k2c64cb4f", k_strata_kernel_transition_create_invitati_32d39bbc_u_k2c64cb4f__nm_init) }

fn k_strata_kernel_transition_create_invitati_32d39bbc_u_k435004b6__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C4) };
}

pub fn k_strata_kernel_transition_create_invitati_32d39bbc_u_k435004b6() -> Tstrata_types_Action { __nm_konst(12183614838463107387u64, "k_strata_kernel_transition_create_invitati_32d39bbc_u_k435004b6", k_strata_kernel_transition_create_invitati_32d39bbc_u_k435004b6__nm_init) }

fn k_strata_kernel_transition_create_invitati_32d39bbc_u_k4585daf5__nm_init() -> Arc<String> {
return Arc::new(String::from("an invitation grants a role"));
}

pub fn k_strata_kernel_transition_create_invitati_32d39bbc_u_k4585daf5() -> Arc<String> { __nm_konst(11197571667524794755u64, "k_strata_kernel_transition_create_invitati_32d39bbc_u_k4585daf5", k_strata_kernel_transition_create_invitati_32d39bbc_u_k4585daf5__nm_init) }

fn k_strata_kernel_transition_create_invitati_32d39bbc_u_k59f29b6c__nm_init() -> Arc<String> {
return Arc::new(String::from(" already exists"));
}

pub fn k_strata_kernel_transition_create_invitati_32d39bbc_u_k59f29b6c() -> Arc<String> { __nm_konst(2330394075398151997u64, "k_strata_kernel_transition_create_invitati_32d39bbc_u_k59f29b6c", k_strata_kernel_transition_create_invitati_32d39bbc_u_k59f29b6c__nm_init) }

fn k_strata_kernel_transition_create_invitati_32d39bbc_u_k64f10846__nm_init() -> Arc<String> {
return Arc::new(String::from("@"));
}

pub fn k_strata_kernel_transition_create_invitati_32d39bbc_u_k64f10846() -> Arc<String> { __nm_konst(6146544463043881587u64, "k_strata_kernel_transition_create_invitati_32d39bbc_u_k64f10846", k_strata_kernel_transition_create_invitati_32d39bbc_u_k64f10846__nm_init) }

fn k_strata_kernel_transition_create_invitati_32d39bbc_u_k7a867d77__nm_init() -> Tstd_Option_1e1b3699 {
return Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}

pub fn k_strata_kernel_transition_create_invitati_32d39bbc_u_k7a867d77() -> Tstd_Option_1e1b3699 { __nm_konst(3306461448164605515u64, "k_strata_kernel_transition_create_invitati_32d39bbc_u_k7a867d77", k_strata_kernel_transition_create_invitati_32d39bbc_u_k7a867d77__nm_init) }

fn k_strata_kernel_transition_create_invitati_32d39bbc_u_k824b8b3d__nm_init() -> Arc<String> {
return Arc::new(String::from("invitation "));
}

pub fn k_strata_kernel_transition_create_invitati_32d39bbc_u_k824b8b3d() -> Arc<String> { __nm_konst(16041741454027407495u64, "k_strata_kernel_transition_create_invitati_32d39bbc_u_k824b8b3d", k_strata_kernel_transition_create_invitati_32d39bbc_u_k824b8b3d__nm_init) }

fn k_strata_kernel_transition_create_invitati_32d39bbc_u_kaee52436__nm_init() -> Arc<String> {
return Arc::new(String::from("everyone already holds public"));
}

pub fn k_strata_kernel_transition_create_invitati_32d39bbc_u_kaee52436() -> Arc<String> { __nm_konst(3018445686353930576u64, "k_strata_kernel_transition_create_invitati_32d39bbc_u_kaee52436", k_strata_kernel_transition_create_invitati_32d39bbc_u_kaee52436__nm_init) }

fn k_strata_kernel_transition_create_invitati_32d39bbc_u_kb08ce645__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_transition_create_invitati_32d39bbc_u_kb08ce645() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(6228682901397752738u64, "k_strata_kernel_transition_create_invitati_32d39bbc_u_kb08ce645", k_strata_kernel_transition_create_invitati_32d39bbc_u_kb08ce645__nm_init) }

fn k_strata_kernel_transition_create_invitati_32d39bbc_u_kc0a52f69__nm_init() -> Tstrata_kernel_rules_Subject {
let mut t_0: Tstd_Option_f8e46209;
let mut t_1: Tstd_Option_f8e46209;
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_1 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
return Tstrata_kernel_rules_Subject { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_transition_create_invitati_32d39bbc_u_kc0a52f69() -> Tstrata_kernel_rules_Subject { __nm_konst(18002449169709694676u64, "k_strata_kernel_transition_create_invitati_32d39bbc_u_kc0a52f69", k_strata_kernel_transition_create_invitati_32d39bbc_u_kc0a52f69__nm_init) }

fn k_strata_kernel_transition_create_invitati_32d39bbc_u_kcc602a80__nm_init() -> Arc<String> {
return Arc::new(String::from("no role "));
}

pub fn k_strata_kernel_transition_create_invitati_32d39bbc_u_kcc602a80() -> Arc<String> { __nm_konst(9293676101124078372u64, "k_strata_kernel_transition_create_invitati_32d39bbc_u_kcc602a80", k_strata_kernel_transition_create_invitati_32d39bbc_u_kcc602a80__nm_init) }

fn k_strata_kernel_transition_create_invitati_32d39bbc_u_kdb27ef5b__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_transition_create_invitati_32d39bbc_u_kdb27ef5b() -> Tstrata_types_ErrorKind { __nm_konst(1042360123183371429u64, "k_strata_kernel_transition_create_invitati_32d39bbc_u_kdb27ef5b", k_strata_kernel_transition_create_invitati_32d39bbc_u_kdb27ef5b__nm_init) }

fn k_strata_kernel_transition_create_invitati_32d39bbc_u_keb098b8f__nm_init() -> Tstrata_types_Resource {
return Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C3) };
}

pub fn k_strata_kernel_transition_create_invitati_32d39bbc_u_keb098b8f() -> Tstrata_types_Resource { __nm_konst(10994439482444044752u64, "k_strata_kernel_transition_create_invitati_32d39bbc_u_keb098b8f", k_strata_kernel_transition_create_invitati_32d39bbc_u_keb098b8f__nm_init) }

pub fn k_strata_kernel_transition_create_invitati_32d39bbc_u_o0(mut t_3: Tstd_Tuple2_3701589a, mut a2: Arc<String>, mut a3: Tstd_Set_a4e5261e, mut a1: Tstrata_types_InvitationId) -> Tstd_Tuple2_a1f209cb {
let mut t_5: Tstrata_types_Context;
let mut r_102: Tstd_Tuple2_a1f209cb;
let mut r_105: Tstd_Tuple2_a1f209cb;
t_5 = t_3.f_1.f_1.clone();
{ let __nm_s = t_5.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_14: Tstrata_types_PrincipalId;
let mut x_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: u8;
let mut t_18: u8;
let mut r_101: Tstd_Tuple2_a1f209cb;
v_14 = __f0;
x_15 = k_strata_kernel_schema_normalise_address_cdfb9eaa(a2);
t_16 = k_strata_kernel_transition_create_invitati_32d39bbc_u_k64f10846();
t_17 = k_std_str_contains_d3ca5232_u(x_15.clone(), t_16);
t_18 = ((t_17) ^ (1u8));
if (t_18) != 0 {
let mut t_19: Tstrata_types_ErrorKind;
let mut t_20: Arc<String>;
let mut t_21: Tstrata_types_DomainError;
let mut t_22: Tstrata_types_Result_a3dd50c8;
t_19 = k_strata_kernel_transition_create_invitati_32d39bbc_u_kdb27ef5b();
t_20 = k_strata_kernel_transition_create_invitati_32d39bbc_u_k0d8b332f();
t_21 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_19, t_20);
t_22 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_21)) };
r_101 = Tstd_Tuple2_a1f209cb { f_0: t_22, f_1: t_3.f_1 };
} else {
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: u8;
let mut r_100: Tstd_Tuple2_a1f209cb;
t_23 = k_std_set_size_906a4d9b(a3.clone());
t_24 = Big::S(0i64);
t_25 = __nm_beq(t_23, t_24);
if (t_25) != 0 {
let mut t_26: Tstrata_types_ErrorKind;
let mut t_27: Arc<String>;
let mut t_28: Tstrata_types_DomainError;
let mut t_29: Tstrata_types_Result_a3dd50c8;
t_26 = k_strata_kernel_transition_create_invitati_32d39bbc_u_kdb27ef5b();
t_27 = k_strata_kernel_transition_create_invitati_32d39bbc_u_k4585daf5();
t_28 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_26, t_27);
t_29 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_28)) };
r_100 = Tstd_Tuple2_a1f209cb { f_0: t_29, f_1: t_3.f_1 };
} else {
let mut t_30: Tstrata_types_TenantState;
let mut t_31: Tstd_Option_03224bf2;
let mut r_33: u8;
let mut r_99: Tstd_Tuple2_a1f209cb;
t_30 = t_3.f_1.f_0.clone();
t_31 = k_strata_kernel_schema_TenantSchema_invita_4d0bd579_u(t_30.f_5, a1.clone());
{ let __nm_s = t_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_03224bf2::C0 => {
r_33 = 0u8;
}
__nm_Tstd_Option_03224bf2::C1(__f0) => {
r_33 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_33) != 0 {
let mut t_34: Tstrata_types_ErrorKind;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Tstrata_types_DomainError;
let mut t_40: Tstrata_types_Result_a3dd50c8;
t_34 = k_strata_kernel_transition_create_invitati_32d39bbc_u_kdb27ef5b();
t_35 = k_strata_kernel_transition_create_invitati_32d39bbc_u_k824b8b3d();
t_36 = __nm_cat(t_35, &*{a1.f_0});
t_37 = k_strata_kernel_transition_create_invitati_32d39bbc_u_k59f29b6c();
t_38 = __nm_cat(t_36, &*{t_37});
t_39 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_34, t_38);
t_40 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_39)) };
r_99 = Tstd_Tuple2_a1f209cb { f_0: t_40, f_1: t_3.f_1 };
} else {
let mut t_41: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_42: Tstrata_types_Result_bf6b37d9;
let mut t_43: Tstrata_types_Result_bf6b37d9;
let mut t_45: u64;
let mut t_46: u64;
let mut r_98: Tstd_Tuple2_a1f209cb;
t_41 = k_std_set_elements_7ed4fff1(a3.clone());
t_42 = k_strata_kernel_transition_create_invitati_32d39bbc_u_kb08ce645();
t_43 = t_42;
t_45 = 0u64;
t_46 = (t_41.len() as u64);
'l_L_47: loop {
__nm_tick("strata.kernel.transition.create_invitation");
let mut t_44: Tstrata_types_RoleId;
let mut r_66: Tstrata_types_Result_bf6b37d9;
if ((((t_45) >= (t_46)) as u8)) != 0 {
break 'l_L_47;
} else {
}
t_44 = t_41[__nm_ix(t_45)].clone();
{ let __nm_s = t_43.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_49: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_50: Tstrata_types_TenantState;
let mut t_51: Tstd_Map_d57eb5a3;
let mut t_52: u8;
let mut t_53: u8;
let mut r_64: Tstrata_types_Result_bf6b37d9;
t_49 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_50 = t_3.f_1.f_0.clone();
t_51 = t_50.f_5.f_2;
t_52 = k_std_map_has_17017063_u(t_49, t_51, t_44.clone());
t_53 = ((t_52) ^ (1u8));
if (t_53) != 0 {
let mut t_54: Tstrata_types_ErrorKind;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Tstrata_types_DomainError;
t_54 = k_strata_kernel_transition_create_invitati_32d39bbc_u_k2b1bb46d();
t_55 = k_strata_kernel_transition_create_invitati_32d39bbc_u_kcc602a80();
t_56 = __nm_cat(t_55, &*{t_44.f_0});
t_57 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_54, t_56);
r_64 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_57)) };
} else {
let mut t_58: Tstrata_types_RoleId;
let mut t_59: u8;
let mut r_63: Tstrata_types_Result_bf6b37d9;
t_58 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_59 = k_strata_types_RoleId_eq_72a603d0_u(t_44, t_58);
if (t_59) != 0 {
let mut t_60: Tstrata_types_ErrorKind;
let mut t_61: Arc<String>;
let mut t_62: Tstrata_types_DomainError;
t_60 = k_strata_kernel_transition_create_invitati_32d39bbc_u_kdb27ef5b();
t_61 = k_strata_kernel_transition_create_invitati_32d39bbc_u_kaee52436();
t_62 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_60, t_61);
r_63 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_62)) };
} else {
r_63 = k_strata_kernel_transition_create_invitati_32d39bbc_u_kb08ce645();
}
r_64 = r_63;
}
r_66 = r_64;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
r_66 = t_43;
}
_ => {
__nm_trap();
}
}
}
t_43 = r_66;
t_45 = (t_45).wrapping_add(1u64);
}
{ let __nm_s = t_43;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_68: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_69: Tstd_Tuple2_3701589a;
let mut r_95: Tstd_Tuple2_a1f209cb;
t_68 = k_std_set_elements_7ed4fff1(a3.clone());
t_69 = k_strata_kernel_transition_require_conferr_c2af8fb6_u(t_3.f_1, t_68);
{ let __nm_s = t_69.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_71: Tstrata_types_TenantState;
let mut t_72: Tstd_Option_1e1b3699;
let mut t_73: Tstrata_types_Context;
let mut t_74: i64;
let mut t_75: Big;
let mut t_76: i64;
let mut t_77: Big;
let mut t_78: Big;
let mut t_79: Big;
let mut t_80: Big;
let mut t_81: Big;
let mut t_82: i64;
let mut t_83: Tstrata_types_Timestamp;
let mut t_84: Tstd_Option_b2614e51;
let mut t_85: Tstd_Option_1e1b3699;
let mut t_86: Tstrata_types_InvitationDef;
let mut x_87: Tstrata_types_TenantSchema;
let mut t_88: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_89: Tstrata_types_DeltaOp;
let mut t_90: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut x_91: Tstrata_kernel_transition_Draft;
let mut t_92: Tstrata_types_Result_a3dd50c8;
t_71 = t_69.f_1.f_0.clone();
t_72 = k_strata_kernel_transition_create_invitati_32d39bbc_u_k7a867d77();
t_73 = t_69.f_1.f_1.clone();
t_74 = t_73.f_3.f_0;
t_75 = __nm_bofs(((t_74) as i128));
t_76 = k_strata_kernel_transition_INVITATION_LIFE_35a8c718(0u8);
t_77 = __nm_bofs(((t_76) as i128));
t_78 = __nm_badd(t_75, t_77);
t_79 = Big::S(-9223372036854775808i64);
t_80 = Big::S(9223372036854775807i64);
t_81 = k_std_int_clamp_4947f762_u(t_78, t_79, t_80);
if (((__nm_blt(t_81.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_81.clone())))) != 0 {
__nm_fail("strata.kernel.transition.create_invitation", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_82 = ((__nm_btos(t_81)) as i64);
t_83 = Tstrata_types_Timestamp { f_0: t_82 };
t_84 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(t_83)) };
t_85 = k_strata_kernel_transition_create_invitati_32d39bbc_u_k7a867d77();
t_86 = Tstrata_types_InvitationDef { f_0: a1, f_1: x_15, f_2: a3, f_3: v_14, f_4: t_72, f_5: t_84, f_6: t_85 };
x_87 = k_strata_kernel_schema_TenantSchema_put_in_01eba2b9_u(t_71.f_5, t_86);
t_88 = t_69.f_1.f_3.clone();
t_89 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(x_87)) };
t_90 = { let mut __t = t_88; let __v = t_89; __nm_push("strata.kernel.transition.create_invitation", &mut __t, __v); __t };
x_91 = Tstrata_kernel_transition_Draft { f_3: t_90, ..t_69.f_1 };
t_92 = k_strata_kernel_transition_create_invitati_32d39bbc_u_k2c64cb4f();
r_95 = Tstd_Tuple2_a1f209cb { f_0: t_92, f_1: x_91 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_93: Tstrata_types_DomainError;
let mut t_94: Tstrata_types_Result_a3dd50c8;
v_93 = __f0;
t_94 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_93)) };
r_95 = Tstd_Tuple2_a1f209cb { f_0: t_94, f_1: t_69.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_98 = r_95;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_96: Tstrata_types_DomainError;
let mut t_97: Tstrata_types_Result_a3dd50c8;
v_96 = __f0;
t_97 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_96)) };
r_98 = Tstd_Tuple2_a1f209cb { f_0: t_97, f_1: t_3.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_99 = r_98;
}
r_100 = r_99;
}
r_101 = r_100;
}
r_102 = r_101;
}
_ => {
let mut t_6: Tstrata_types_ErrorKind;
let mut t_7: Arc<String>;
let mut t_8: Tstrata_types_DomainError;
let mut t_9: Tstrata_types_Result_a3dd50c8;
t_6 = k_strata_kernel_transition_create_invitati_32d39bbc_u_kdb27ef5b();
t_7 = k_strata_kernel_transition_create_invitati_32d39bbc_u_k0cd8e667();
t_8 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_6, t_7);
t_9 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_8)) };
r_102 = Tstd_Tuple2_a1f209cb { f_0: t_9, f_1: t_3.f_1 };
}
}
}
r_105 = r_102;
return r_105;
}

pub fn k_strata_kernel_transition_create_record_3fbdbfd9_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstd_Map_53439446) -> Tstd_Tuple2_a1f209cb {
let mut t_0: Tstrata_types_Action;
let mut t_1: Tstd_Tuple2_c96303f2;
let mut r_217: Tstd_Tuple2_a1f209cb;
t_0 = k_strata_kernel_transition_create_record_3fbdbfd9_u_k3042aa69();
t_1 = k_strata_kernel_transition_object_def_8a6277c5_u(a0, a2.clone(), t_0);
{ let __nm_s = t_1.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_da398f44::C0(__f0) => {
let mut v_2: Tstrata_types_ObjectTypeDef;
v_2 = __f0.clone();
r_217 = k_strata_kernel_transition_create_record_3fbdbfd9_u_o0(t_1, v_2, a3, a2, a1);
}
__nm_Tstrata_types_Result_da398f44::C1(__f0) => {
let mut v_215: Tstrata_types_DomainError;
let mut t_216: Tstrata_types_Result_a3dd50c8;
v_215 = __f0.clone();
t_216 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_215)) };
r_217 = Tstd_Tuple2_a1f209cb { f_0: t_216, f_1: t_1.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_217;
}

fn k_strata_kernel_transition_create_record_3fbdbfd9_u_k0801d023__nm_init() -> Arc<String> {
return Arc::new(String::from(" may not Create "));
}

pub fn k_strata_kernel_transition_create_record_3fbdbfd9_u_k0801d023() -> Arc<String> { __nm_konst(13157400291557362778u64, "k_strata_kernel_transition_create_record_3fbdbfd9_u_k0801d023", k_strata_kernel_transition_create_record_3fbdbfd9_u_k0801d023__nm_init) }

fn k_strata_kernel_transition_create_record_3fbdbfd9_u_k2751df4a__nm_init() -> Tstd_Option_1e1b3699 {
return Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}

pub fn k_strata_kernel_transition_create_record_3fbdbfd9_u_k2751df4a() -> Tstd_Option_1e1b3699 { __nm_konst(7003165487356618258u64, "k_strata_kernel_transition_create_record_3fbdbfd9_u_k2751df4a", k_strata_kernel_transition_create_record_3fbdbfd9_u_k2751df4a__nm_init) }

fn k_strata_kernel_transition_create_record_3fbdbfd9_u_k3042aa69__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C1) };
}

pub fn k_strata_kernel_transition_create_record_3fbdbfd9_u_k3042aa69() -> Tstrata_types_Action { __nm_konst(16613228858482853568u64, "k_strata_kernel_transition_create_record_3fbdbfd9_u_k3042aa69", k_strata_kernel_transition_create_record_3fbdbfd9_u_k3042aa69__nm_init) }

fn k_strata_kernel_transition_create_record_3fbdbfd9_u_k316844a6__nm_init() -> Arc<String> {
return Arc::new(String::from("starts in "));
}

pub fn k_strata_kernel_transition_create_record_3fbdbfd9_u_k316844a6() -> Arc<String> { __nm_konst(4889743907903320521u64, "k_strata_kernel_transition_create_record_3fbdbfd9_u_k316844a6", k_strata_kernel_transition_create_record_3fbdbfd9_u_k316844a6__nm_init) }

fn k_strata_kernel_transition_create_record_3fbdbfd9_u_k34b9ac55__nm_init() -> Tstd_Option_f8e46209 {
return Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}

pub fn k_strata_kernel_transition_create_record_3fbdbfd9_u_k34b9ac55() -> Tstd_Option_f8e46209 { __nm_konst(18342651028720859681u64, "k_strata_kernel_transition_create_record_3fbdbfd9_u_k34b9ac55", k_strata_kernel_transition_create_record_3fbdbfd9_u_k34b9ac55__nm_init) }

fn k_strata_kernel_transition_create_record_3fbdbfd9_u_k4be27f91__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_transition_create_record_3fbdbfd9_u_k4be27f91() -> Tstrata_types_ErrorKind { __nm_konst(8798548496185534397u64, "k_strata_kernel_transition_create_record_3fbdbfd9_u_k4be27f91", k_strata_kernel_transition_create_record_3fbdbfd9_u_k4be27f91__nm_init) }

fn k_strata_kernel_transition_create_record_3fbdbfd9_u_k50b9d0eb__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
}

pub fn k_strata_kernel_transition_create_record_3fbdbfd9_u_k50b9d0eb() -> Tstrata_types_ErrorKind { __nm_konst(1255605874069924169u64, "k_strata_kernel_transition_create_record_3fbdbfd9_u_k50b9d0eb", k_strata_kernel_transition_create_record_3fbdbfd9_u_k50b9d0eb__nm_init) }

fn k_strata_kernel_transition_create_record_3fbdbfd9_u_k5861a2c4__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_transition_create_record_3fbdbfd9_u_k5861a2c4() -> Arc<String> { __nm_konst(4600788545765842188u64, "k_strata_kernel_transition_create_record_3fbdbfd9_u_k5861a2c4", k_strata_kernel_transition_create_record_3fbdbfd9_u_k5861a2c4__nm_init) }

fn k_strata_kernel_transition_create_record_3fbdbfd9_u_k60e9fb36__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C15) };
}

pub fn k_strata_kernel_transition_create_record_3fbdbfd9_u_k60e9fb36() -> Tstrata_types_ErrorKind { __nm_konst(16423246671109758087u64, "k_strata_kernel_transition_create_record_3fbdbfd9_u_k60e9fb36", k_strata_kernel_transition_create_record_3fbdbfd9_u_k60e9fb36__nm_init) }

fn k_strata_kernel_transition_create_record_3fbdbfd9_u_k64b460e0__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
}

pub fn k_strata_kernel_transition_create_record_3fbdbfd9_u_k64b460e0() -> Tstrata_types_ErrorKind { __nm_konst(12268859202793798524u64, "k_strata_kernel_transition_create_record_3fbdbfd9_u_k64b460e0", k_strata_kernel_transition_create_record_3fbdbfd9_u_k64b460e0__nm_init) }

fn k_strata_kernel_transition_create_record_3fbdbfd9_u_k6b3516d9__nm_init() -> Arc<String> {
return Arc::new(String::from("workflow:"));
}

pub fn k_strata_kernel_transition_create_record_3fbdbfd9_u_k6b3516d9() -> Arc<String> { __nm_konst(13210262778971427974u64, "k_strata_kernel_transition_create_record_3fbdbfd9_u_k6b3516d9", k_strata_kernel_transition_create_record_3fbdbfd9_u_k6b3516d9__nm_init) }

fn k_strata_kernel_transition_create_record_3fbdbfd9_u_ka08d2d53__nm_init() -> Arc<String> {
return Arc::new(String::from("default of "));
}

pub fn k_strata_kernel_transition_create_record_3fbdbfd9_u_ka08d2d53() -> Arc<String> { __nm_konst(5409217527940950138u64, "k_strata_kernel_transition_create_record_3fbdbfd9_u_ka08d2d53", k_strata_kernel_transition_create_record_3fbdbfd9_u_ka08d2d53__nm_init) }

fn k_strata_kernel_transition_create_record_3fbdbfd9_u_kbdaa7d80__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not an initial state of "));
}

pub fn k_strata_kernel_transition_create_record_3fbdbfd9_u_kbdaa7d80() -> Arc<String> { __nm_konst(2496544253716139861u64, "k_strata_kernel_transition_create_record_3fbdbfd9_u_kbdaa7d80", k_strata_kernel_transition_create_record_3fbdbfd9_u_kbdaa7d80__nm_init) }

fn k_strata_kernel_transition_create_record_3fbdbfd9_u_kc9832050__nm_init() -> Arc<String> {
return Arc::new(String::from("default:"));
}

pub fn k_strata_kernel_transition_create_record_3fbdbfd9_u_kc9832050() -> Arc<String> { __nm_konst(10591634389677636238u64, "k_strata_kernel_transition_create_record_3fbdbfd9_u_kc9832050", k_strata_kernel_transition_create_record_3fbdbfd9_u_kc9832050__nm_init) }

fn k_strata_kernel_transition_create_record_3fbdbfd9_u_kcb18180b__nm_init() -> Tstrata_kernel_rules_Subject {
let mut t_0: Tstd_Option_f8e46209;
let mut t_1: Tstd_Option_f8e46209;
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_1 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
return Tstrata_kernel_rules_Subject { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_transition_create_record_3fbdbfd9_u_kcb18180b() -> Tstrata_kernel_rules_Subject { __nm_konst(11436823334904380810u64, "k_strata_kernel_transition_create_record_3fbdbfd9_u_kcb18180b", k_strata_kernel_transition_create_record_3fbdbfd9_u_kcb18180b__nm_init) }

fn k_strata_kernel_transition_create_record_3fbdbfd9_u_kd1386a4d__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_transition_create_record_3fbdbfd9_u_kd1386a4d() -> Arc<String> { __nm_konst(3589849643127354653u64, "k_strata_kernel_transition_create_record_3fbdbfd9_u_kd1386a4d", k_strata_kernel_transition_create_record_3fbdbfd9_u_kd1386a4d__nm_init) }

fn k_strata_kernel_transition_create_record_3fbdbfd9_u_ke0e8a85b__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_transition_create_record_3fbdbfd9_u_ke0e8a85b() -> Arc<String> { __nm_konst(18294439109860751751u64, "k_strata_kernel_transition_create_record_3fbdbfd9_u_ke0e8a85b", k_strata_kernel_transition_create_record_3fbdbfd9_u_ke0e8a85b__nm_init) }

fn k_strata_kernel_transition_create_record_3fbdbfd9_u_kfea0fd0b__nm_init() -> Arc<String> {
return Arc::new(String::from(":initial"));
}

pub fn k_strata_kernel_transition_create_record_3fbdbfd9_u_kfea0fd0b() -> Arc<String> { __nm_konst(2111476480296990785u64, "k_strata_kernel_transition_create_record_3fbdbfd9_u_kfea0fd0b", k_strata_kernel_transition_create_record_3fbdbfd9_u_kfea0fd0b__nm_init) }

pub fn k_strata_kernel_transition_create_record_3fbdbfd9_u_l_13(mut a0: Tstd_Tuple2_dbd99d95) -> u8 {
let mut t_14: u8;
t_14 = k_strata_kernel_types_Value_is_null_1f043704(a0.f_1);
return ((t_14) ^ (1u8));
}

pub fn k_strata_kernel_transition_create_record_3fbdbfd9_u_o0(mut t_1: Tstd_Tuple2_c96303f2, mut v_2: Tstrata_types_ObjectTypeDef, mut a3: Tstd_Map_53439446, mut a2: Tstrata_types_ObjectTypeId, mut a1: Tstrata_kernel_rules_Lookup) -> Tstd_Tuple2_a1f209cb {
let mut x_3: Tstrata_types_Context;
let mut x_4: Tstrata_types_Principal;
let mut x_5: Tstrata_types_Timestamp;
let mut x_6: Tstrata_types_TenantState;
let mut t_7: Tstd_Option_ac72a09a;
let mut r_214: Tstd_Tuple2_a1f209cb;
let mut r_217: Tstd_Tuple2_a1f209cb;
x_3 = t_1.f_1.f_1.clone();
x_4 = x_3.f_1;
x_5 = x_3.f_3;
x_6 = t_1.f_1.f_0.clone();
t_7 = k_strata_kernel_computed_written_4b12226a_u(v_2.clone(), a3.clone());
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_214 = k_strata_kernel_transition_create_record_3fbdbfd9_u_o1(a2, x_6, x_4, a3, v_2, t_1, a1, x_5);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_210: Arc<String>;
let mut t_211: Tstrata_types_ErrorKind;
let mut t_212: Tstrata_types_DomainError;
let mut t_213: Tstrata_types_Result_a3dd50c8;
v_210 = __f0;
t_211 = k_strata_kernel_transition_create_record_3fbdbfd9_u_k4be27f91();
t_212 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_1.f_1.clone(), t_211, v_210);
t_213 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_212)) };
r_214 = Tstd_Tuple2_a1f209cb { f_0: t_213, f_1: t_1.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_217 = r_214;
return r_217;
}

pub fn k_strata_kernel_transition_create_record_3fbdbfd9_u_o1(mut a2: Tstrata_types_ObjectTypeId, mut x_6: Tstrata_types_TenantState, mut x_4: Tstrata_types_Principal, mut a3: Tstd_Map_53439446, mut v_2: Tstrata_types_ObjectTypeDef, mut t_1: Tstd_Tuple2_c96303f2, mut a1: Tstrata_kernel_rules_Lookup, mut x_5: Tstrata_types_Timestamp) -> Tstd_Tuple2_a1f209cb {
let mut t_8: Tstrata_types_Action;
let mut t_9: Tstrata_types_Resource;
let mut t_10: u8;
let mut r_209: Tstd_Tuple2_a1f209cb;
let mut r_214: Tstd_Tuple2_a1f209cb;
t_8 = k_strata_kernel_transition_create_record_3fbdbfd9_u_k3042aa69();
t_9 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(a2.clone())) };
t_10 = k_strata_kernel_rules_may_attempt_b0c6b353_u(x_6.clone(), x_4.clone(), t_8, t_9);
if (t_10) != 0 {
r_209 = k_strata_kernel_transition_create_record_3fbdbfd9_u_o2(x_6, x_4, a3, v_2, t_1, a1, x_5, a2);
} else {
r_209 = k_strata_kernel_transition_create_record_3fbdbfd9_u_o6(a2, t_1, x_4);
}
r_214 = r_209;
return r_214;
}

pub fn k_strata_kernel_transition_create_record_3fbdbfd9_u_o2(mut x_6: Tstrata_types_TenantState, mut x_4: Tstrata_types_Principal, mut a3: Tstd_Map_53439446, mut v_2: Tstrata_types_ObjectTypeDef, mut t_1: Tstd_Tuple2_c96303f2, mut a1: Tstrata_kernel_rules_Lookup, mut x_5: Tstrata_types_Timestamp, mut a2: Tstrata_types_ObjectTypeId) -> Tstd_Tuple2_a1f209cb {
let mut x_11: Tstd_Set_a4e5261e;
let mut t_12: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_15: Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>;
let mut t_16: Arc<Vec<Tstd_Tuple2_dbd99d95>>;
let mut t_17: Arc<Vec<Tstd_Tuple2_dbd99d95>>;
let mut x_18: Tstd_Map_53439446;
let mut t_19: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_20: Tstd_Tuple2_9447b220;
let mut t_21: Tstrata_types_Result_c5f2d6d6;
let mut t_22: Tstrata_types_Result_c5f2d6d6;
let mut t_24: u64;
let mut t_25: u64;
let mut r_191: Tstd_Tuple2_a1f209cb;
let mut r_209: Tstd_Tuple2_a1f209cb;
x_11 = k_strata_kernel_rules_roles_of_b70b3808_u(x_6, x_4.clone());
t_12 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_15 = { (Arc::new(move |_a0: Tstd_Tuple2_dbd99d95| -> u8 { k_strata_kernel_transition_create_record_3fbdbfd9_u_l_13(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>) };
t_16 = k_std_map_entries_53c3aff2(a3.clone());
t_17 = k_std_array_filter_bed77d41_u(t_15, t_16);
x_18 = k_std_map_of_entries_667078dd_u(t_12, t_17);
t_19 = k_std_map_values_e3472a93(v_2.f_2.clone());
t_20 = Tstd_Tuple2_9447b220 { f_0: t_1.f_1, f_1: x_18 };
t_21 = Tstrata_types_Result_c5f2d6d6 { v: Arc::new(__nm_Tstrata_types_Result_c5f2d6d6::C0(t_20)) };
t_22 = t_21;
t_24 = 0u64;
t_25 = (t_19.len() as u64);
'l_L_26: loop {
__nm_tick("strata.kernel.transition.create_record");
let mut t_23: Tstrata_types_FieldDef;
let mut r_71: Tstrata_types_Result_c5f2d6d6;
if ((((t_24) >= (t_25)) as u8)) != 0 {
break 'l_L_26;
} else {
}
t_23 = t_19[__nm_ix(t_24)].clone();
{ let __nm_s = t_22.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_c5f2d6d6::C0(__f0) => {
let mut v_27: Tstd_Tuple2_9447b220;
v_27 = __f0.clone();
r_71 = k_strata_kernel_transition_create_record_3fbdbfd9_u_o3(a3.clone(), t_23, t_22, a1.clone(), x_5.clone(), x_4.clone(), x_11.clone(), v_27, a2.clone());
}
__nm_Tstrata_types_Result_c5f2d6d6::C1(__f0) => {
r_71 = t_22;
}
_ => {
__nm_trap();
}
}
}
t_22 = r_71;
t_24 = (t_24).wrapping_add(1u64);
}
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c5f2d6d6::C0(__f0) => {
let mut v_72: Tstd_Tuple2_9447b220;
v_72 = __f0;
r_191 = k_strata_kernel_transition_create_record_3fbdbfd9_u_o4(v_2, v_72, x_4, a2, x_5, a1, x_11);
}
__nm_Tstrata_types_Result_c5f2d6d6::C1(__f0) => {
let mut v_189: Tstd_Tuple2_d1999c5a;
let mut t_190: Tstrata_types_Result_a3dd50c8;
v_189 = __f0;
t_190 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_189.f_0)) };
r_191 = Tstd_Tuple2_a1f209cb { f_0: t_190, f_1: v_189.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_209 = r_191;
return r_209;
}

pub fn k_strata_kernel_transition_create_record_3fbdbfd9_u_o3(mut a3: Tstd_Map_53439446, mut t_23: Tstrata_types_FieldDef, mut t_22: Tstrata_types_Result_c5f2d6d6, mut a1: Tstrata_kernel_rules_Lookup, mut x_5: Tstrata_types_Timestamp, mut x_4: Tstrata_types_Principal, mut x_11: Tstd_Set_a4e5261e, mut v_27: Tstd_Tuple2_9447b220, mut a2: Tstrata_types_ObjectTypeId) -> Tstrata_types_Result_c5f2d6d6 {
let mut t_28: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_29: u8;
let mut r_69: Tstrata_types_Result_c5f2d6d6;
let mut r_71: Tstrata_types_Result_c5f2d6d6;
t_28 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_29 = k_std_map_has_2134c802_u(t_28, a3, t_23.f_0.clone());
if (t_29) != 0 {
r_69 = t_22;
} else {
let mut r_68: Tstrata_types_Result_c5f2d6d6;
{ let __nm_s = t_23.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_68 = t_22;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_30: Tstrata_types_Expr;
let mut t_31: Tstd_Option_f8e46209;
let mut t_32: Tstd_Option_f8e46209;
let mut t_33: Tstd_Option_f8e46209;
let mut t_34: Tstd_Map_7ba94ddd;
let mut t_35: Tstd_Option_af2ab5ca;
let mut t_36: Tstrata_kernel_expr_Env;
let mut t_37: Tstrata_types_Result_862bda5f;
let mut r_67: Tstrata_types_Result_c5f2d6d6;
v_30 = __f0;
t_31 = k_strata_kernel_transition_create_record_3fbdbfd9_u_k34b9ac55();
t_32 = k_strata_kernel_transition_create_record_3fbdbfd9_u_k34b9ac55();
t_33 = k_strata_kernel_transition_create_record_3fbdbfd9_u_k34b9ac55();
t_34 = k_std_map_empty_a5915e25();
t_35 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a1)) };
t_36 = Tstrata_kernel_expr_Env { f_0: t_31, f_1: t_32, f_2: t_33, f_3: t_34, f_4: x_5, f_5: x_4, f_6: x_11, f_7: t_35 };
t_37 = k_strata_kernel_expr_eval_1a19cd7b_u(v_30.clone(), t_36);
{ let __nm_s = t_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_38: Tstrata_types_Value;
let mut x_39: u8;
let mut r_55: Tstrata_types_Result_c5f2d6d6;
v_38 = __f0;
x_39 = k_strata_kernel_types_Value_is_null_1f043704(v_38.clone());
if (x_39) != 0 {
let mut t_40: Tstd_Tuple2_9447b220;
t_40 = Tstd_Tuple2_9447b220 { f_0: v_27.f_0, f_1: v_27.f_1 };
r_55 = Tstrata_types_Result_c5f2d6d6 { v: Arc::new(__nm_Tstrata_types_Result_c5f2d6d6::C0(t_40)) };
} else {
let mut t_41: Arc<Vec<Tstrata_types_Check>>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
let mut t_49: Tstrata_types_Check;
let mut t_50: Arc<Vec<Tstrata_types_Check>>;
let mut t_51: Tstrata_kernel_transition_Draft;
let mut t_52: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_53: Tstd_Map_53439446;
let mut t_54: Tstd_Tuple2_9447b220;
t_41 = v_27.f_0.f_6.clone();
t_42 = k_strata_kernel_transition_create_record_3fbdbfd9_u_kc9832050();
t_43 = k_strata_kernel_transition_create_record_3fbdbfd9_u_kd1386a4d();
t_44 = t_23.f_0.f_0.clone();
t_45 = __nm_cat(t_43, &*{t_44});
t_46 = __nm_cat(a2.f_0, &*{t_45});
t_47 = __nm_cat(t_42, &*{t_46});
t_48 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_30);
t_49 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_47, t_48);
t_50 = { let mut __t = t_41; let __v = t_49; __nm_push("strata.kernel.transition.create_record", &mut __t, __v); __t };
t_51 = Tstrata_kernel_transition_Draft { f_6: t_50, ..v_27.f_0 };
t_52 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_53 = k_std_map_insert_a112722b_u(t_52, v_27.f_1, t_23.f_0, v_38);
t_54 = Tstd_Tuple2_9447b220 { f_0: t_51, f_1: t_53 };
r_55 = Tstrata_types_Result_c5f2d6d6 { v: Arc::new(__nm_Tstrata_types_Result_c5f2d6d6::C0(t_54)) };
}
r_67 = r_55;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_56: Tstrata_types_EvalError;
let mut t_57: Tstrata_types_ErrorKind;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Tstrata_types_DomainError;
let mut t_66: Tstd_Tuple2_d1999c5a;
v_56 = __f0;
t_57 = k_strata_kernel_transition_create_record_3fbdbfd9_u_k64b460e0();
t_58 = k_strata_kernel_transition_create_record_3fbdbfd9_u_ka08d2d53();
t_59 = t_23.f_0.f_0;
t_60 = k_strata_kernel_transition_create_record_3fbdbfd9_u_k5861a2c4();
t_61 = k_strata_kernel_model_core_tenant_rule_lan_b91a9241(v_56);
t_62 = __nm_cat(t_60, &*{t_61});
t_63 = __nm_cat(t_59, &*{t_62});
t_64 = __nm_cat(t_58, &*{t_63});
t_65 = k_strata_kernel_transition_Draft_reject_11a534ca_u(v_27.f_0.clone(), t_57, t_64);
t_66 = Tstd_Tuple2_d1999c5a { f_0: t_65, f_1: v_27.f_0 };
r_67 = Tstrata_types_Result_c5f2d6d6 { v: Arc::new(__nm_Tstrata_types_Result_c5f2d6d6::C1(t_66)) };
}
_ => {
__nm_trap();
}
}
}
r_68 = r_67;
}
_ => {
__nm_trap();
}
}
}
r_69 = r_68;
}
r_71 = r_69;
return r_71;
}

pub fn k_strata_kernel_transition_create_record_3fbdbfd9_u_o4(mut v_2: Tstrata_types_ObjectTypeDef, mut v_72: Tstd_Tuple2_9447b220, mut x_4: Tstrata_types_Principal, mut a2: Tstrata_types_ObjectTypeId, mut x_5: Tstrata_types_Timestamp, mut a1: Tstrata_kernel_rules_Lookup, mut x_11: Tstd_Set_a4e5261e) -> Tstd_Tuple2_a1f209cb {
let mut x_73: Tstd_Map_53439446;
let mut x_74: u64;
let mut x_75: Tstrata_types_RecordId;
let mut r_77: Tstd_Option_1e1b3699;
let mut x_78: Tstd_Option_1e1b3699;
let mut x_79: Tstrata_types_Record;
let mut x_80: Tstrata_types_Result_9baf6166;
let mut r_188: Tstd_Tuple2_a1f209cb;
let mut r_191: Tstd_Tuple2_a1f209cb;
x_73 = k_strata_kernel_normalise_normalise_fields_03311fbe_u(v_2.clone(), v_72.f_1.clone());
x_74 = v_72.f_0.f_7.clone();
x_75 = Tstrata_types_RecordId { f_0: x_74 };
{ let __nm_s = x_4.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_76: Tstrata_types_PrincipalId;
v_76 = __f0.clone();
r_77 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_76)) };
}
_ => {
r_77 = k_strata_kernel_transition_create_record_3fbdbfd9_u_k2751df4a();
}
}
}
x_78 = r_77;
x_79 = Tstrata_types_Record { f_0: x_75.clone(), f_1: a2.clone(), f_2: 1u64, f_3: x_78, f_4: x_5.clone(), f_5: x_5.clone(), f_6: x_73 };
x_80 = k_strata_kernel_computed_values_d7eb0ede_u(a1.clone(), v_2.clone(), x_79.clone(), x_4.clone(), x_11, x_5.clone());
{ let __nm_s = x_80;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9baf6166::C0(__f0) => {
let mut v_81: Tstd_Map_53439446;
v_81 = __f0;
r_188 = k_strata_kernel_transition_create_record_3fbdbfd9_u_o5(x_79, v_81, a2, v_72, a1, v_2, x_4, x_5, x_75);
}
__nm_Tstrata_types_Result_9baf6166::C1(__f0) => {
let mut v_186: Tstrata_types_DomainError;
let mut t_187: Tstrata_types_Result_a3dd50c8;
v_186 = __f0;
t_187 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_186)) };
r_188 = Tstd_Tuple2_a1f209cb { f_0: t_187, f_1: v_72.f_0 };
}
_ => {
__nm_trap();
}
}
}
r_191 = r_188;
return r_191;
}

pub fn k_strata_kernel_transition_create_record_3fbdbfd9_u_o5(mut x_79: Tstrata_types_Record, mut v_81: Tstd_Map_53439446, mut a2: Tstrata_types_ObjectTypeId, mut v_72: Tstd_Tuple2_9447b220, mut a1: Tstrata_kernel_rules_Lookup, mut v_2: Tstrata_types_ObjectTypeDef, mut x_4: Tstrata_types_Principal, mut x_5: Tstrata_types_Timestamp, mut x_75: Tstrata_types_RecordId) -> Tstd_Tuple2_a1f209cb {
let mut x_82: Tstrata_types_Record;
let mut t_83: Tstrata_types_Action;
let mut t_84: Tstrata_types_Resource;
let mut t_85: Tstd_Option_f8e46209;
let mut t_86: Tstd_Option_f8e46209;
let mut t_87: Tstrata_kernel_rules_Subject;
let mut t_88: Tstd_Tuple2_3701589a;
let mut r_185: Tstd_Tuple2_a1f209cb;
let mut r_188: Tstd_Tuple2_a1f209cb;
x_82 = k_strata_kernel_computed_store_9b29c6db_u(x_79, v_81);
t_83 = k_strata_kernel_transition_create_record_3fbdbfd9_u_k3042aa69();
t_84 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(a2.clone())) };
t_85 = k_strata_kernel_transition_create_record_3fbdbfd9_u_k34b9ac55();
t_86 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_82.clone())) };
t_87 = Tstrata_kernel_rules_Subject { f_0: t_85, f_1: t_86 };
t_88 = k_strata_kernel_transition_Draft_require_932cbb15_u(v_72.f_0, t_83, t_84, t_87);
{ let __nm_s = t_88.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_90: Tstrata_types_TenantState;
let mut t_91: Arc<Vec<Tstrata_types_WorkflowDef>>;
let mut t_92: Tstrata_types_Result_62de3c8c;
let mut t_93: Tstrata_types_Result_62de3c8c;
let mut t_95: u64;
let mut t_96: u64;
let mut r_182: Tstd_Tuple2_a1f209cb;
t_90 = t_88.f_1.f_0.clone();
t_91 = k_strata_kernel_schema_TenantSchema_workfl_9b00cdb7_u(t_90.f_5, a2.clone());
t_92 = Tstrata_types_Result_62de3c8c { v: Arc::new(__nm_Tstrata_types_Result_62de3c8c::C0(t_88.f_1)) };
t_93 = t_92;
t_95 = 0u64;
t_96 = (t_91.len() as u64);
'l_L_97: loop {
__nm_tick("strata.kernel.transition.create_record");
let mut t_94: Tstrata_types_WorkflowDef;
let mut r_157: Tstrata_types_Result_62de3c8c;
if ((((t_95) >= (t_96)) as u8)) != 0 {
break 'l_L_97;
} else {
}
t_94 = t_91[__nm_ix(t_95)].clone();
{ let __nm_s = t_93.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_62de3c8c::C0(__f0) => {
let mut v_98: Tstrata_kernel_transition_Draft;
let mut t_99: Tstrata_types_Value;
let mut r_107: u8;
let mut r_155: Tstrata_types_Result_62de3c8c;
v_98 = __f0.clone();
t_99 = k_strata_kernel_state_Record_get_4ef205d7_u(x_82.clone(), t_94.f_2.clone());
{ let __nm_s = t_99;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_102: Arc<String>;
let mut t_103: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
v_102 = __f0;
t_103 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_107 = k_std_set_has_d3ea80de_u(t_103, t_94.f_3.clone(), v_102);
}
_ => {
r_107 = 0u8;
}
}
}
if (r_107) != 0 {
let mut t_108: Arc<String>;
let mut t_109: Arc<String>;
let mut t_110: Arc<String>;
let mut t_111: Arc<String>;
let mut t_112: Arc<String>;
let mut t_113: Arc<String>;
let mut t_114: Tstrata_types_Value;
let mut r_121: Arc<String>;
let mut t_122: Arc<String>;
let mut t_123: Tstrata_types_Check;
let mut t_124: Arc<Vec<Tstrata_types_Check>>;
let mut t_125: Tstrata_kernel_transition_Draft;
t_108 = k_strata_kernel_transition_create_record_3fbdbfd9_u_k6b3516d9();
t_109 = t_94.f_0.f_0;
t_110 = k_strata_kernel_transition_create_record_3fbdbfd9_u_kfea0fd0b();
t_111 = __nm_cat(t_109, &*{t_110});
t_112 = __nm_cat(t_108, &*{t_111});
t_113 = k_strata_kernel_transition_create_record_3fbdbfd9_u_k316844a6();
t_114 = k_strata_kernel_state_Record_get_4ef205d7_u(x_82.clone(), t_94.f_2);
{ let __nm_s = t_114;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_117: Arc<String>;
v_117 = __f0;
r_121 = v_117;
}
_ => {
r_121 = k_strata_kernel_transition_create_record_3fbdbfd9_u_ke0e8a85b();
}
}
}
t_122 = __nm_cat(t_113, &*{r_121});
t_123 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_112, t_122);
t_124 = { let mut __t = v_98.f_6; let __v = t_123; __nm_push("strata.kernel.transition.create_record", &mut __t, __v); __t };
t_125 = Tstrata_kernel_transition_Draft { f_0: v_98.f_0, f_1: v_98.f_1, f_2: v_98.f_2, f_3: v_98.f_3, f_4: v_98.f_4, f_5: v_98.f_5, f_6: t_124, f_7: v_98.f_7 };
r_155 = Tstrata_types_Result_62de3c8c { v: Arc::new(__nm_Tstrata_types_Result_62de3c8c::C0(t_125)) };
} else {
let mut t_126: Arc<String>;
let mut t_127: Arc<String>;
let mut t_128: Arc<String>;
let mut t_129: Arc<String>;
let mut t_130: Arc<String>;
let mut t_131: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_132: Arc<String>;
let mut t_133: Tstrata_types_Check;
let mut t_134: Arc<Vec<Tstrata_types_Check>>;
let mut t_135: Tstrata_kernel_transition_Draft;
let mut t_136: Tstrata_types_ErrorKind;
let mut t_137: Tstrata_types_Value;
let mut t_138: Arc<String>;
let mut t_139: Arc<String>;
let mut t_140: Arc<String>;
let mut t_141: Arc<String>;
let mut t_142: Arc<String>;
let mut t_143: Tstrata_types_DomainError;
let mut t_144: Arc<String>;
let mut t_145: Arc<String>;
let mut t_146: Arc<String>;
let mut t_147: Arc<String>;
let mut t_148: Arc<String>;
let mut t_149: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_150: Arc<String>;
let mut t_151: Tstrata_types_Check;
let mut t_152: Arc<Vec<Tstrata_types_Check>>;
let mut t_153: Tstrata_kernel_transition_Draft;
let mut t_154: Tstd_Tuple2_d1999c5a;
t_126 = k_strata_kernel_transition_create_record_3fbdbfd9_u_k6b3516d9();
t_127 = t_94.f_0.f_0.clone();
t_128 = k_strata_kernel_transition_create_record_3fbdbfd9_u_kfea0fd0b();
t_129 = __nm_cat(t_127, &*{t_128});
t_130 = __nm_cat(t_126, &*{t_129});
t_131 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_132 = k_strata_kernel_debug_set_21f093e8_u(t_131, t_94.f_3.clone());
t_133 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_130, t_132);
t_134 = { let mut __t = v_98.f_6.clone(); let __v = t_133; __nm_push("strata.kernel.transition.create_record", &mut __t, __v); __t };
t_135 = Tstrata_kernel_transition_Draft { f_0: v_98.f_0.clone(), f_1: v_98.f_1.clone(), f_2: v_98.f_2.clone(), f_3: v_98.f_3.clone(), f_4: v_98.f_4.clone(), f_5: v_98.f_5.clone(), f_6: t_134, f_7: v_98.f_7.clone() };
t_136 = k_strata_kernel_transition_create_record_3fbdbfd9_u_k60e9fb36();
t_137 = k_strata_kernel_state_Record_get_4ef205d7_u(x_82.clone(), t_94.f_2);
t_138 = k_strata_kernel_debug_types_Value_e585e563(t_137);
t_139 = k_strata_kernel_transition_create_record_3fbdbfd9_u_kbdaa7d80();
t_140 = t_94.f_0.f_0.clone();
t_141 = __nm_cat(t_139, &*{t_140});
t_142 = __nm_cat(t_138, &*{t_141});
t_143 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_135, t_136, t_142);
t_144 = k_strata_kernel_transition_create_record_3fbdbfd9_u_k6b3516d9();
t_145 = t_94.f_0.f_0;
t_146 = k_strata_kernel_transition_create_record_3fbdbfd9_u_kfea0fd0b();
t_147 = __nm_cat(t_145, &*{t_146});
t_148 = __nm_cat(t_144, &*{t_147});
t_149 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_150 = k_strata_kernel_debug_set_21f093e8_u(t_149, t_94.f_3);
t_151 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_148, t_150);
t_152 = { let mut __t = v_98.f_6; let __v = t_151; __nm_push("strata.kernel.transition.create_record", &mut __t, __v); __t };
t_153 = Tstrata_kernel_transition_Draft { f_0: v_98.f_0, f_1: v_98.f_1, f_2: v_98.f_2, f_3: v_98.f_3, f_4: v_98.f_4, f_5: v_98.f_5, f_6: t_152, f_7: v_98.f_7 };
t_154 = Tstd_Tuple2_d1999c5a { f_0: t_143, f_1: t_153 };
r_155 = Tstrata_types_Result_62de3c8c { v: Arc::new(__nm_Tstrata_types_Result_62de3c8c::C1(t_154)) };
}
r_157 = r_155;
}
__nm_Tstrata_types_Result_62de3c8c::C1(__f0) => {
r_157 = t_93;
}
_ => {
__nm_trap();
}
}
}
t_93 = r_157;
t_95 = (t_95).wrapping_add(1u64);
}
{ let __nm_s = t_93;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_62de3c8c::C0(__f0) => {
let mut v_158: Tstrata_kernel_transition_Draft;
let mut t_159: Tstrata_types_TenantSchema;
let mut t_160: Tstd_Option_f8e46209;
let mut t_161: Tstrata_types_Result_bdeb424f;
let mut r_179: Tstd_Tuple2_a1f209cb;
v_158 = __f0;
t_159 = v_158.f_0.f_5.clone();
t_160 = k_strata_kernel_transition_create_record_3fbdbfd9_u_k34b9ac55();
t_161 = k_strata_kernel_rules_validate_record_0aafab07_u(a1, t_159, v_2, x_82.clone(), t_160, x_4, x_5);
{ let __nm_s = t_161;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
let mut v_162: Tstrata_kernel_rules_Validation;
let mut t_163: Tstd_Tuple2_4e3a805f;
let mut x_164: Tstrata_kernel_transition_Draft;
let mut r_176: Tstd_Tuple2_a1f209cb;
v_162 = __f0;
t_163 = k_strata_kernel_rules_Validation_into_resu_bdd715b0_u(v_162, v_158.f_6);
x_164 = Tstrata_kernel_transition_Draft { f_0: v_158.f_0, f_1: v_158.f_1, f_2: v_158.f_2, f_3: v_158.f_3, f_4: v_158.f_4, f_5: v_158.f_5, f_6: t_163.f_1, f_7: v_158.f_7 };
{ let __nm_s = t_163.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_166: Tstrata_types_DeltaOp;
let mut t_167: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_168: Tstrata_types_EventBody;
let mut t_169: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_170: u64;
let mut x_171: Tstrata_kernel_transition_Draft;
let mut t_172: Tstrata_types_Output;
let mut t_173: Tstrata_types_Result_a3dd50c8;
t_166 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C3(x_82.clone())) };
t_167 = { let mut __t = x_164.f_3; let __v = t_166; __nm_push("strata.kernel.transition.create_record", &mut __t, __v); __t };
t_168 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C3(x_82)) };
t_169 = { let mut __t = x_164.f_4; let __v = t_168; __nm_push("strata.kernel.transition.create_record", &mut __t, __v); __t };
t_170 = (x_164.f_7).wrapping_add(1u64);
x_171 = Tstrata_kernel_transition_Draft { f_0: x_164.f_0, f_1: x_164.f_1, f_2: x_164.f_2, f_3: t_167, f_4: t_169, f_5: x_164.f_5, f_6: x_164.f_6, f_7: t_170 };
t_172 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C3(a2, x_75, 1u64)) };
t_173 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_172)) };
r_176 = Tstd_Tuple2_a1f209cb { f_0: t_173, f_1: x_171 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_174: Tstrata_types_DomainError;
let mut t_175: Tstrata_types_Result_a3dd50c8;
v_174 = __f0;
t_175 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_174)) };
r_176 = Tstd_Tuple2_a1f209cb { f_0: t_175, f_1: x_164 };
}
_ => {
__nm_trap();
}
}
}
r_179 = r_176;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
let mut v_177: Tstrata_types_DomainError;
let mut t_178: Tstrata_types_Result_a3dd50c8;
v_177 = __f0;
t_178 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_177)) };
r_179 = Tstd_Tuple2_a1f209cb { f_0: t_178, f_1: v_158 };
}
_ => {
__nm_trap();
}
}
}
r_182 = r_179;
}
__nm_Tstrata_types_Result_62de3c8c::C1(__f0) => {
let mut v_180: Tstd_Tuple2_d1999c5a;
let mut t_181: Tstrata_types_Result_a3dd50c8;
v_180 = __f0;
t_181 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_180.f_0)) };
r_182 = Tstd_Tuple2_a1f209cb { f_0: t_181, f_1: v_180.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_185 = r_182;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_183: Tstrata_types_DomainError;
let mut t_184: Tstrata_types_Result_a3dd50c8;
v_183 = __f0;
t_184 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_183)) };
r_185 = Tstd_Tuple2_a1f209cb { f_0: t_184, f_1: t_88.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_188 = r_185;
return r_188;
}

pub fn k_strata_kernel_transition_create_record_3fbdbfd9_u_o6(mut a2: Tstrata_types_ObjectTypeId, mut t_1: Tstd_Tuple2_c96303f2, mut x_4: Tstrata_types_Principal) -> Tstd_Tuple2_a1f209cb {
let mut t_192: Tstrata_types_Action;
let mut t_193: Tstrata_types_Resource;
let mut t_194: Tstrata_kernel_rules_Subject;
let mut t_195: Tstd_Tuple2_3701589a;
let mut r_208: Tstd_Tuple2_a1f209cb;
let mut r_209: Tstd_Tuple2_a1f209cb;
t_192 = k_strata_kernel_transition_create_record_3fbdbfd9_u_k3042aa69();
t_193 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(a2.clone())) };
t_194 = k_strata_kernel_transition_create_record_3fbdbfd9_u_kcb18180b();
t_195 = k_strata_kernel_transition_Draft_require_932cbb15_u(t_1.f_1, t_192, t_193, t_194);
{ let __nm_s = t_195.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_197: Tstrata_types_ErrorKind;
let mut t_198: Arc<String>;
let mut t_199: Arc<String>;
let mut t_200: Tstrata_types_Resource;
let mut t_201: Arc<String>;
let mut t_202: Arc<String>;
let mut t_203: Arc<String>;
let mut t_204: Tstrata_types_DomainError;
let mut t_205: Tstrata_types_Result_a3dd50c8;
t_197 = k_strata_kernel_transition_create_record_3fbdbfd9_u_k50b9d0eb();
t_198 = k_strata_kernel_debug_types_Principal_e782b42d(x_4);
t_199 = k_strata_kernel_transition_create_record_3fbdbfd9_u_k0801d023();
t_200 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(a2)) };
t_201 = k_strata_kernel_debug_types_Resource_2b5dfc2e(t_200);
t_202 = __nm_cat(t_199, &*{t_201});
t_203 = __nm_cat(t_198, &*{t_202});
t_204 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_195.f_1.clone(), t_197, t_203);
t_205 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_204)) };
r_208 = Tstd_Tuple2_a1f209cb { f_0: t_205, f_1: t_195.f_1 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_206: Tstrata_types_DomainError;
let mut t_207: Tstrata_types_Result_a3dd50c8;
v_206 = __f0;
t_207 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_206)) };
r_208 = Tstd_Tuple2_a1f209cb { f_0: t_207, f_1: t_195.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_209 = r_208;
return r_209;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o11(mut x_146: Tstrata_kernel_transition_Draft, mut x_145: Tstrata_kernel_rules_Lookup, mut v_150: Arc<Vec<Tstrata_types_SchemaChange>>, mut v_151: Tstd_Option_5fb31810, mut v_152: Tstrata_types_ExistingData, mut a3: Tstrata_kernel_evolution_PinBook, mut a2: Tstrata_types_Context) -> Tstrata_types_Result_0c0a3f10 {
let mut t_153: Tstd_Tuple3_181949d9;
let mut r_162: Tstrata_types_Result_0c0a3f10;
let mut r_492: Tstrata_types_Result_0c0a3f10;
t_153 = k_strata_kernel_transition_change_schema_546d09e2_u(x_146, x_145.clone(), v_150, v_151, v_152, a3);
{ let __nm_s = t_153.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
let mut v_154: Tstrata_types_Output;
let mut t_155: Tstrata_types_TransitionResult;
let mut t_156: Tstrata_types_Result_738e0f60;
let mut r_160: Tstrata_types_Result_0c0a3f10;
v_154 = __f0;
t_155 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_153.f_1, v_154);
t_156 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_155);
{ let __nm_s = t_156;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_157: Tstrata_types_TransitionResult;
let mut t_158: Tstd_Tuple2_4c634254;
v_157 = __f0;
t_158 = Tstd_Tuple2_4c634254 { f_0: v_157, f_1: t_153.f_2 };
r_160 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_158)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_159: Tstrata_types_DomainError;
v_159 = __f0;
r_160 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_159)) };
}
_ => {
__nm_trap();
}
}
}
r_162 = r_160;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
let mut v_161: Tstrata_types_DomainError;
v_161 = __f0;
r_162 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_161)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_162;
return r_492;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o12(mut x_146: Tstrata_kernel_transition_Draft, mut v_163: Tstrata_types_PrincipalId, mut v_164: Tstrata_types_RoleId, mut x_145: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut t_165: Tstd_Tuple2_a1f209cb;
let mut r_174: Tstrata_types_Result_0c0a3f10;
let mut r_492: Tstrata_types_Result_0c0a3f10;
t_165 = k_strata_kernel_transition_change_member_0a3a873d_u(x_146, v_163, v_164, 1u8);
{ let __nm_s = t_165.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
let mut v_166: Tstrata_types_Output;
let mut t_167: Tstrata_types_TransitionResult;
let mut t_168: Tstrata_types_Result_738e0f60;
let mut r_172: Tstrata_types_Result_0c0a3f10;
v_166 = __f0;
t_167 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_165.f_1, v_166);
t_168 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_167);
{ let __nm_s = t_168;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_169: Tstrata_types_TransitionResult;
let mut t_170: Tstd_Tuple2_4c634254;
v_169 = __f0;
t_170 = Tstd_Tuple2_4c634254 { f_0: v_169, f_1: a3 };
r_172 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_170)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_171: Tstrata_types_DomainError;
v_171 = __f0;
r_172 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_171)) };
}
_ => {
__nm_trap();
}
}
}
r_174 = r_172;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
let mut v_173: Tstrata_types_DomainError;
v_173 = __f0;
r_174 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_173)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_174;
return r_492;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o13(mut x_146: Tstrata_kernel_transition_Draft, mut v_175: Tstrata_types_PrincipalId, mut v_176: Tstrata_types_RoleId, mut v_177: Tstrata_types_ObjectTypeId, mut v_178: Tstrata_types_Expr, mut x_145: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut t_179: Tstd_Tuple2_a1f209cb;
let mut r_188: Tstrata_types_Result_0c0a3f10;
let mut r_492: Tstrata_types_Result_0c0a3f10;
t_179 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u(x_146, v_175, v_176, v_177, v_178);
{ let __nm_s = t_179.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
let mut v_180: Tstrata_types_Output;
let mut t_181: Tstrata_types_TransitionResult;
let mut t_182: Tstrata_types_Result_738e0f60;
let mut r_186: Tstrata_types_Result_0c0a3f10;
v_180 = __f0;
t_181 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_179.f_1, v_180);
t_182 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_181);
{ let __nm_s = t_182;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_183: Tstrata_types_TransitionResult;
let mut t_184: Tstd_Tuple2_4c634254;
v_183 = __f0;
t_184 = Tstd_Tuple2_4c634254 { f_0: v_183, f_1: a3 };
r_186 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_184)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_185: Tstrata_types_DomainError;
v_185 = __f0;
r_186 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_185)) };
}
_ => {
__nm_trap();
}
}
}
r_188 = r_186;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
let mut v_187: Tstrata_types_DomainError;
v_187 = __f0;
r_188 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_187)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_188;
return r_492;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o14(mut x_146: Tstrata_kernel_transition_Draft, mut v_189: Tstrata_types_PrincipalId, mut v_190: Tstrata_types_RoleId, mut x_145: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut t_191: Tstd_Tuple2_a1f209cb;
let mut r_200: Tstrata_types_Result_0c0a3f10;
let mut r_492: Tstrata_types_Result_0c0a3f10;
t_191 = k_strata_kernel_transition_change_member_0a3a873d_u(x_146, v_189, v_190, 0u8);
{ let __nm_s = t_191.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
let mut v_192: Tstrata_types_Output;
let mut t_193: Tstrata_types_TransitionResult;
let mut t_194: Tstrata_types_Result_738e0f60;
let mut r_198: Tstrata_types_Result_0c0a3f10;
v_192 = __f0;
t_193 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_191.f_1, v_192);
t_194 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_193);
{ let __nm_s = t_194;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_195: Tstrata_types_TransitionResult;
let mut t_196: Tstd_Tuple2_4c634254;
v_195 = __f0;
t_196 = Tstd_Tuple2_4c634254 { f_0: v_195, f_1: a3 };
r_198 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_196)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_197: Tstrata_types_DomainError;
v_197 = __f0;
r_198 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_197)) };
}
_ => {
__nm_trap();
}
}
}
r_200 = r_198;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
let mut v_199: Tstrata_types_DomainError;
v_199 = __f0;
r_200 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_199)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_200;
return r_492;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o15(mut x_146: Tstrata_kernel_transition_Draft, mut v_201: Tstrata_types_TeamId, mut v_202: Arc<String>, mut x_145: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut t_203: Tstd_Tuple2_a1f209cb;
let mut r_212: Tstrata_types_Result_0c0a3f10;
let mut r_492: Tstrata_types_Result_0c0a3f10;
t_203 = k_strata_kernel_transition_define_team_7857f300_u(x_146, v_201, v_202);
{ let __nm_s = t_203.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
let mut v_204: Tstrata_types_Output;
let mut t_205: Tstrata_types_TransitionResult;
let mut t_206: Tstrata_types_Result_738e0f60;
let mut r_210: Tstrata_types_Result_0c0a3f10;
v_204 = __f0;
t_205 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_203.f_1, v_204);
t_206 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_205);
{ let __nm_s = t_206;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_207: Tstrata_types_TransitionResult;
let mut t_208: Tstd_Tuple2_4c634254;
v_207 = __f0;
t_208 = Tstd_Tuple2_4c634254 { f_0: v_207, f_1: a3 };
r_210 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_208)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_209: Tstrata_types_DomainError;
v_209 = __f0;
r_210 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_209)) };
}
_ => {
__nm_trap();
}
}
}
r_212 = r_210;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
let mut v_211: Tstrata_types_DomainError;
v_211 = __f0;
r_212 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_211)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_212;
return r_492;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o16(mut x_146: Tstrata_kernel_transition_Draft, mut v_213: Tstrata_types_TeamId, mut v_214: Tstrata_types_RoleId, mut x_145: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut t_215: Tstd_Tuple2_a1f209cb;
let mut r_224: Tstrata_types_Result_0c0a3f10;
let mut r_492: Tstrata_types_Result_0c0a3f10;
t_215 = k_strata_kernel_transition_team_role_b7431923_u(x_146, v_213, v_214, 1u8);
{ let __nm_s = t_215.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
let mut v_216: Tstrata_types_Output;
let mut t_217: Tstrata_types_TransitionResult;
let mut t_218: Tstrata_types_Result_738e0f60;
let mut r_222: Tstrata_types_Result_0c0a3f10;
v_216 = __f0;
t_217 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_215.f_1, v_216);
t_218 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_217);
{ let __nm_s = t_218;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_219: Tstrata_types_TransitionResult;
let mut t_220: Tstd_Tuple2_4c634254;
v_219 = __f0;
t_220 = Tstd_Tuple2_4c634254 { f_0: v_219, f_1: a3 };
r_222 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_220)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_221: Tstrata_types_DomainError;
v_221 = __f0;
r_222 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_221)) };
}
_ => {
__nm_trap();
}
}
}
r_224 = r_222;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
let mut v_223: Tstrata_types_DomainError;
v_223 = __f0;
r_224 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_223)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_224;
return r_492;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o17(mut x_146: Tstrata_kernel_transition_Draft, mut v_225: Tstrata_types_TeamId, mut v_226: Tstrata_types_RoleId, mut x_145: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut t_227: Tstd_Tuple2_a1f209cb;
let mut r_236: Tstrata_types_Result_0c0a3f10;
let mut r_492: Tstrata_types_Result_0c0a3f10;
t_227 = k_strata_kernel_transition_team_role_b7431923_u(x_146, v_225, v_226, 0u8);
{ let __nm_s = t_227.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
let mut v_228: Tstrata_types_Output;
let mut t_229: Tstrata_types_TransitionResult;
let mut t_230: Tstrata_types_Result_738e0f60;
let mut r_234: Tstrata_types_Result_0c0a3f10;
v_228 = __f0;
t_229 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_227.f_1, v_228);
t_230 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_229);
{ let __nm_s = t_230;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_231: Tstrata_types_TransitionResult;
let mut t_232: Tstd_Tuple2_4c634254;
v_231 = __f0;
t_232 = Tstd_Tuple2_4c634254 { f_0: v_231, f_1: a3 };
r_234 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_232)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_233: Tstrata_types_DomainError;
v_233 = __f0;
r_234 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_233)) };
}
_ => {
__nm_trap();
}
}
}
r_236 = r_234;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
let mut v_235: Tstrata_types_DomainError;
v_235 = __f0;
r_236 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_235)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_236;
return r_492;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o18(mut x_146: Tstrata_kernel_transition_Draft, mut v_237: Tstrata_types_TeamId, mut v_238: Tstrata_types_PrincipalId, mut x_145: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut t_239: Tstd_Tuple2_a1f209cb;
let mut r_248: Tstrata_types_Result_0c0a3f10;
let mut r_492: Tstrata_types_Result_0c0a3f10;
t_239 = k_strata_kernel_transition_team_member_9506b316_u(x_146, v_237, v_238, 1u8);
{ let __nm_s = t_239.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
let mut v_240: Tstrata_types_Output;
let mut t_241: Tstrata_types_TransitionResult;
let mut t_242: Tstrata_types_Result_738e0f60;
let mut r_246: Tstrata_types_Result_0c0a3f10;
v_240 = __f0;
t_241 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_239.f_1, v_240);
t_242 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_241);
{ let __nm_s = t_242;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_243: Tstrata_types_TransitionResult;
let mut t_244: Tstd_Tuple2_4c634254;
v_243 = __f0;
t_244 = Tstd_Tuple2_4c634254 { f_0: v_243, f_1: a3 };
r_246 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_244)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_245: Tstrata_types_DomainError;
v_245 = __f0;
r_246 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_245)) };
}
_ => {
__nm_trap();
}
}
}
r_248 = r_246;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
let mut v_247: Tstrata_types_DomainError;
v_247 = __f0;
r_248 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_247)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_248;
return r_492;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o19(mut x_146: Tstrata_kernel_transition_Draft, mut v_249: Tstrata_types_TeamId, mut v_250: Tstrata_types_PrincipalId, mut x_145: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut t_251: Tstd_Tuple2_a1f209cb;
let mut r_260: Tstrata_types_Result_0c0a3f10;
let mut r_492: Tstrata_types_Result_0c0a3f10;
t_251 = k_strata_kernel_transition_team_member_9506b316_u(x_146, v_249, v_250, 0u8);
{ let __nm_s = t_251.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
let mut v_252: Tstrata_types_Output;
let mut t_253: Tstrata_types_TransitionResult;
let mut t_254: Tstrata_types_Result_738e0f60;
let mut r_258: Tstrata_types_Result_0c0a3f10;
v_252 = __f0;
t_253 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_251.f_1, v_252);
t_254 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_253);
{ let __nm_s = t_254;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_255: Tstrata_types_TransitionResult;
let mut t_256: Tstd_Tuple2_4c634254;
v_255 = __f0;
t_256 = Tstd_Tuple2_4c634254 { f_0: v_255, f_1: a3 };
r_258 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_256)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_257: Tstrata_types_DomainError;
v_257 = __f0;
r_258 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_257)) };
}
_ => {
__nm_trap();
}
}
}
r_260 = r_258;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
let mut v_259: Tstrata_types_DomainError;
v_259 = __f0;
r_260 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_259)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_260;
return r_492;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o20(mut x_146: Tstrata_kernel_transition_Draft, mut v_261: Tstrata_types_InvitationId, mut v_262: Arc<String>, mut v_263: Tstd_Set_a4e5261e, mut x_145: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut t_264: Tstd_Tuple2_a1f209cb;
let mut r_273: Tstrata_types_Result_0c0a3f10;
let mut r_492: Tstrata_types_Result_0c0a3f10;
t_264 = k_strata_kernel_transition_create_invitati_32d39bbc_u(x_146, v_261, v_262, v_263);
{ let __nm_s = t_264.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
let mut v_265: Tstrata_types_Output;
let mut t_266: Tstrata_types_TransitionResult;
let mut t_267: Tstrata_types_Result_738e0f60;
let mut r_271: Tstrata_types_Result_0c0a3f10;
v_265 = __f0;
t_266 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_264.f_1, v_265);
t_267 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_266);
{ let __nm_s = t_267;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_268: Tstrata_types_TransitionResult;
let mut t_269: Tstd_Tuple2_4c634254;
v_268 = __f0;
t_269 = Tstd_Tuple2_4c634254 { f_0: v_268, f_1: a3 };
r_271 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_269)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_270: Tstrata_types_DomainError;
v_270 = __f0;
r_271 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_270)) };
}
_ => {
__nm_trap();
}
}
}
r_273 = r_271;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
let mut v_272: Tstrata_types_DomainError;
v_272 = __f0;
r_273 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_272)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_273;
return r_492;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o21(mut x_146: Tstrata_kernel_transition_Draft, mut v_274: Tstrata_types_InvitationId, mut x_145: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut t_275: Tstd_Tuple2_a1f209cb;
let mut r_284: Tstrata_types_Result_0c0a3f10;
let mut r_492: Tstrata_types_Result_0c0a3f10;
t_275 = k_strata_kernel_transition_redeem_invitati_c8abee67_u(x_146, v_274);
{ let __nm_s = t_275.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
let mut v_276: Tstrata_types_Output;
let mut t_277: Tstrata_types_TransitionResult;
let mut t_278: Tstrata_types_Result_738e0f60;
let mut r_282: Tstrata_types_Result_0c0a3f10;
v_276 = __f0;
t_277 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_275.f_1, v_276);
t_278 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_277);
{ let __nm_s = t_278;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_279: Tstrata_types_TransitionResult;
let mut t_280: Tstd_Tuple2_4c634254;
v_279 = __f0;
t_280 = Tstd_Tuple2_4c634254 { f_0: v_279, f_1: a3 };
r_282 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_280)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_281: Tstrata_types_DomainError;
v_281 = __f0;
r_282 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_281)) };
}
_ => {
__nm_trap();
}
}
}
r_284 = r_282;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
let mut v_283: Tstrata_types_DomainError;
v_283 = __f0;
r_284 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_283)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_284;
return r_492;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o22(mut x_146: Tstrata_kernel_transition_Draft, mut v_285: Tstrata_types_InvitationId, mut x_145: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut t_286: Tstd_Tuple2_a1f209cb;
let mut r_295: Tstrata_types_Result_0c0a3f10;
let mut r_492: Tstrata_types_Result_0c0a3f10;
t_286 = k_strata_kernel_transition_revoke_invitati_de52533c_u(x_146, v_285);
{ let __nm_s = t_286.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
let mut v_287: Tstrata_types_Output;
let mut t_288: Tstrata_types_TransitionResult;
let mut t_289: Tstrata_types_Result_738e0f60;
let mut r_293: Tstrata_types_Result_0c0a3f10;
v_287 = __f0;
t_288 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_286.f_1, v_287);
t_289 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_288);
{ let __nm_s = t_289;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_290: Tstrata_types_TransitionResult;
let mut t_291: Tstd_Tuple2_4c634254;
v_290 = __f0;
t_291 = Tstd_Tuple2_4c634254 { f_0: v_290, f_1: a3 };
r_293 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_291)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_292: Tstrata_types_DomainError;
v_292 = __f0;
r_293 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_292)) };
}
_ => {
__nm_trap();
}
}
}
r_295 = r_293;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
let mut v_294: Tstrata_types_DomainError;
v_294 = __f0;
r_295 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_294)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_295;
return r_492;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o23(mut x_146: Tstrata_kernel_transition_Draft, mut x_145: Tstrata_kernel_rules_Lookup, mut v_296: Tstrata_types_ObjectTypeId, mut v_297: Tstd_Map_53439446, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut t_298: Tstd_Tuple2_a1f209cb;
let mut r_307: Tstrata_types_Result_0c0a3f10;
let mut r_492: Tstrata_types_Result_0c0a3f10;
t_298 = k_strata_kernel_transition_create_record_3fbdbfd9_u(x_146, x_145.clone(), v_296, v_297);
{ let __nm_s = t_298.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
let mut v_299: Tstrata_types_Output;
let mut t_300: Tstrata_types_TransitionResult;
let mut t_301: Tstrata_types_Result_738e0f60;
let mut r_305: Tstrata_types_Result_0c0a3f10;
v_299 = __f0;
t_300 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_298.f_1, v_299);
t_301 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_300);
{ let __nm_s = t_301;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_302: Tstrata_types_TransitionResult;
let mut t_303: Tstd_Tuple2_4c634254;
v_302 = __f0;
t_303 = Tstd_Tuple2_4c634254 { f_0: v_302, f_1: a3 };
r_305 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_303)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_304: Tstrata_types_DomainError;
v_304 = __f0;
r_305 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_304)) };
}
_ => {
__nm_trap();
}
}
}
r_307 = r_305;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
let mut v_306: Tstrata_types_DomainError;
v_306 = __f0;
r_307 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_306)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_307;
return r_492;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o24(mut x_146: Tstrata_kernel_transition_Draft, mut x_145: Tstrata_kernel_rules_Lookup, mut v_308: Tstrata_types_ObjectTypeId, mut v_309: Tstrata_types_RecordId, mut v_310: Tstd_Map_53439446, mut v_311: Tstd_Option_dc91a3d8, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut t_312: Tstd_Tuple2_a1f209cb;
let mut r_321: Tstrata_types_Result_0c0a3f10;
let mut r_492: Tstrata_types_Result_0c0a3f10;
t_312 = k_strata_kernel_transition_update_record_207d0249_u(x_146, x_145.clone(), v_308, v_309, v_310, v_311);
{ let __nm_s = t_312.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
let mut v_313: Tstrata_types_Output;
let mut t_314: Tstrata_types_TransitionResult;
let mut t_315: Tstrata_types_Result_738e0f60;
let mut r_319: Tstrata_types_Result_0c0a3f10;
v_313 = __f0;
t_314 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_312.f_1, v_313);
t_315 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_314);
{ let __nm_s = t_315;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_316: Tstrata_types_TransitionResult;
let mut t_317: Tstd_Tuple2_4c634254;
v_316 = __f0;
t_317 = Tstd_Tuple2_4c634254 { f_0: v_316, f_1: a3 };
r_319 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_317)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_318: Tstrata_types_DomainError;
v_318 = __f0;
r_319 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_318)) };
}
_ => {
__nm_trap();
}
}
}
r_321 = r_319;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
let mut v_320: Tstrata_types_DomainError;
v_320 = __f0;
r_321 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_320)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_321;
return r_492;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o25(mut x_146: Tstrata_kernel_transition_Draft, mut x_145: Tstrata_kernel_rules_Lookup, mut v_322: Tstrata_types_ObjectTypeId, mut v_323: Tstrata_types_RecordId, mut v_324: Tstd_Option_dc91a3d8, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut t_325: Tstd_Tuple2_a1f209cb;
let mut r_334: Tstrata_types_Result_0c0a3f10;
let mut r_492: Tstrata_types_Result_0c0a3f10;
t_325 = k_strata_kernel_transition_delete_record_a6b4552d_u(x_146, x_145.clone(), v_322, v_323, v_324);
{ let __nm_s = t_325.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
let mut v_326: Tstrata_types_Output;
let mut t_327: Tstrata_types_TransitionResult;
let mut t_328: Tstrata_types_Result_738e0f60;
let mut r_332: Tstrata_types_Result_0c0a3f10;
v_326 = __f0;
t_327 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_325.f_1, v_326);
t_328 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_327);
{ let __nm_s = t_328;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_329: Tstrata_types_TransitionResult;
let mut t_330: Tstd_Tuple2_4c634254;
v_329 = __f0;
t_330 = Tstd_Tuple2_4c634254 { f_0: v_329, f_1: a3 };
r_332 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_330)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_331: Tstrata_types_DomainError;
v_331 = __f0;
r_332 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_331)) };
}
_ => {
__nm_trap();
}
}
}
r_334 = r_332;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
let mut v_333: Tstrata_types_DomainError;
v_333 = __f0;
r_334 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_333)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_334;
return r_492;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o26(mut x_146: Tstrata_kernel_transition_Draft, mut x_145: Tstrata_kernel_rules_Lookup, mut v_335: Tstrata_types_PrincipalId, mut v_336: Tstd_Option_e247e6e2, mut v_337: Tstd_Option_9c2dd50d, mut v_338: Arc<Vec<Tstrata_types_ObjectTypeId>>, mut v_339: Arc<Vec<Tstrata_types_InvitationId>>, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut t_340: Tstd_Tuple2_a1f209cb;
let mut r_349: Tstrata_types_Result_0c0a3f10;
let mut r_492: Tstrata_types_Result_0c0a3f10;
t_340 = k_strata_kernel_transition_erase_subject_394e9604_u(x_146, x_145.clone(), v_335, v_336, v_337, v_338, v_339);
{ let __nm_s = t_340.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3dd50c8::C0(__f0) => {
let mut v_341: Tstrata_types_Output;
let mut t_342: Tstrata_types_TransitionResult;
let mut t_343: Tstrata_types_Result_738e0f60;
let mut r_347: Tstrata_types_Result_0c0a3f10;
v_341 = __f0;
t_342 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_340.f_1, v_341);
t_343 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_342);
{ let __nm_s = t_343;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_344: Tstrata_types_TransitionResult;
let mut t_345: Tstd_Tuple2_4c634254;
v_344 = __f0;
t_345 = Tstd_Tuple2_4c634254 { f_0: v_344, f_1: a3 };
r_347 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_345)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_346: Tstrata_types_DomainError;
v_346 = __f0;
r_347 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_346)) };
}
_ => {
__nm_trap();
}
}
}
r_349 = r_347;
}
__nm_Tstrata_types_Result_a3dd50c8::C1(__f0) => {
let mut v_348: Tstrata_types_DomainError;
v_348 = __f0;
r_349 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_348)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_349;
return r_492;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o27(mut v_101: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut v_350: Tstrata_types_SettingId, mut v_351: Tstrata_types_SettingLevel, mut v_352: Tstd_Option_55a4d743, mut v_353: Tstd_Option_c822ccc5, mut v_354: u64, mut x_146: Tstrata_kernel_transition_Draft, mut x_145: Tstrata_kernel_rules_Lookup, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut t_355: Tstrata_types_Result_f661cfd8;
let mut r_368: Tstrata_types_Result_0c0a3f10;
let mut r_492: Tstrata_types_Result_0c0a3f10;
t_355 = k_strata_kernel_settings_write_setting_0e5ebbcf_u(v_101, a2.clone(), v_350, v_351, v_352, v_353, v_354);
{ let __nm_s = t_355;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f661cfd8::C0(__f0) => {
let mut v_356: Tstrata_kernel_settings_SettingDecision;
let mut t_357: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_358: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_359: Arc<Vec<Tstrata_types_Check>>;
let mut t_360: Tstrata_kernel_transition_Draft;
let mut t_361: Tstrata_types_TransitionResult;
let mut t_362: Tstrata_types_Result_738e0f60;
let mut r_366: Tstrata_types_Result_0c0a3f10;
v_356 = __f0;
t_357 = k_std_array_concat_a6e108f0_u(x_146.f_3, v_356.f_0);
t_358 = k_std_array_concat_9aadabf5_u(x_146.f_4, v_356.f_1);
t_359 = k_std_array_concat_a022c4f7_u(x_146.f_6, v_356.f_2);
t_360 = Tstrata_kernel_transition_Draft { f_0: x_146.f_0, f_1: x_146.f_1, f_2: x_146.f_2, f_3: t_357, f_4: t_358, f_5: x_146.f_5, f_6: t_359, f_7: x_146.f_7 };
t_361 = k_strata_kernel_transition_Draft_finish_0dd371bb_u(t_360, v_356.f_3);
t_362 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, t_361);
{ let __nm_s = t_362;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_363: Tstrata_types_TransitionResult;
let mut t_364: Tstd_Tuple2_4c634254;
v_363 = __f0;
t_364 = Tstd_Tuple2_4c634254 { f_0: v_363, f_1: a3 };
r_366 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_364)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_365: Tstrata_types_DomainError;
v_365 = __f0;
r_366 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_365)) };
}
_ => {
__nm_trap();
}
}
}
r_368 = r_366;
}
__nm_Tstrata_types_Result_f661cfd8::C1(__f0) => {
let mut v_367: Tstrata_types_DomainError;
v_367 = __f0;
r_368 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_367)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_368;
return r_492;
}

pub fn k_strata_kernel_transition_define_team_7857f300_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_TeamId, mut a2: Arc<String>) -> Tstd_Tuple2_a1f209cb {
let mut t_0: Tstrata_types_Action;
let mut t_1: Tstrata_types_Resource;
let mut t_2: Tstrata_kernel_rules_Subject;
let mut t_3: Tstd_Tuple2_3701589a;
let mut r_27: Tstd_Tuple2_a1f209cb;
t_0 = k_strata_kernel_transition_define_team_7857f300_u_kabdab70c();
t_1 = k_strata_kernel_transition_define_team_7857f300_u_k04fba081();
t_2 = k_strata_kernel_transition_define_team_7857f300_u_k82a1b422();
t_3 = k_strata_kernel_transition_Draft_require_932cbb15_u(a0, t_0, t_1, t_2);
{ let __nm_s = t_3.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_5: Arc<String>;
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: u8;
let mut r_24: Tstd_Tuple2_a1f209cb;
t_5 = k_std_str_trim_f3b21b62(a2.clone());
t_6 = __nm_bofu(((__nm_sblen(&*{t_5})) as u128));
t_7 = Big::S(0i64);
t_8 = __nm_beq(t_6, t_7);
if (t_8) != 0 {
let mut t_9: Tstrata_types_ErrorKind;
let mut t_10: Arc<String>;
let mut t_11: Tstrata_types_DomainError;
let mut t_12: Tstrata_types_Result_a3dd50c8;
t_9 = k_strata_kernel_transition_define_team_7857f300_u_k9864c79a();
t_10 = k_strata_kernel_transition_define_team_7857f300_u_k2fc22221();
t_11 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_9, t_10);
t_12 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_11)) };
r_24 = Tstd_Tuple2_a1f209cb { f_0: t_12, f_1: t_3.f_1 };
} else {
let mut t_13: Tstrata_types_TenantState;
let mut x_14: Tstrata_types_TenantSchema;
let mut t_15: Tstrata_types_TenantState;
let mut t_16: Tstd_Option_f234e490;
let mut r_20: Tstrata_types_TeamDef;
let mut x_21: Tstrata_types_TeamDef;
let mut x_22: Tstrata_kernel_transition_Draft;
let mut t_23: Tstrata_types_Result_a3dd50c8;
t_13 = t_3.f_1.f_0.clone();
x_14 = t_13.f_5;
t_15 = t_3.f_1.f_0.clone();
t_16 = k_strata_kernel_schema_TenantSchema_team_03cda6cd_u(t_15.f_5, a1.clone());
{ let __nm_s = t_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f234e490::C0 => {
let mut t_17: Tstd_Set_129b97bf;
let mut t_18: Tstd_Set_a4e5261e;
t_17 = k_std_set_empty_f826041f();
t_18 = k_std_set_empty_1c7e9b02();
r_20 = Tstrata_types_TeamDef { f_0: a1, f_1: a2, f_2: t_17, f_3: t_18 };
}
__nm_Tstd_Option_f234e490::C1(__f0) => {
let mut v_19: Tstrata_types_TeamDef;
v_19 = __f0;
r_20 = Tstrata_types_TeamDef { f_0: v_19.f_0, f_1: a2, f_2: v_19.f_2, f_3: v_19.f_3 };
}
_ => {
__nm_trap();
}
}
}
x_21 = r_20;
x_22 = k_strata_kernel_transition_put_team_8d487d2d_u(t_3.f_1, x_14, x_21);
t_23 = k_strata_kernel_transition_define_team_7857f300_u_k591279d1();
r_24 = Tstd_Tuple2_a1f209cb { f_0: t_23, f_1: x_22 };
}
r_27 = r_24;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_25: Tstrata_types_DomainError;
let mut t_26: Tstrata_types_Result_a3dd50c8;
v_25 = __f0;
t_26 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_25)) };
r_27 = Tstd_Tuple2_a1f209cb { f_0: t_26, f_1: t_3.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_27;
}

fn k_strata_kernel_transition_define_team_7857f300_u_k04fba081__nm_init() -> Tstrata_types_Resource {
return Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C3) };
}

pub fn k_strata_kernel_transition_define_team_7857f300_u_k04fba081() -> Tstrata_types_Resource { __nm_konst(12983044095952326463u64, "k_strata_kernel_transition_define_team_7857f300_u_k04fba081", k_strata_kernel_transition_define_team_7857f300_u_k04fba081__nm_init) }

fn k_strata_kernel_transition_define_team_7857f300_u_k2fc22221__nm_init() -> Arc<String> {
return Arc::new(String::from("a team needs a label"));
}

pub fn k_strata_kernel_transition_define_team_7857f300_u_k2fc22221() -> Arc<String> { __nm_konst(12970353990740094199u64, "k_strata_kernel_transition_define_team_7857f300_u_k2fc22221", k_strata_kernel_transition_define_team_7857f300_u_k2fc22221__nm_init) }

fn k_strata_kernel_transition_define_team_7857f300_u_k591279d1__nm_init() -> Tstrata_types_Result_a3dd50c8 {
let mut t_0: Tstrata_types_Output;
t_0 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C2) };
return Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_0)) };
}

pub fn k_strata_kernel_transition_define_team_7857f300_u_k591279d1() -> Tstrata_types_Result_a3dd50c8 { __nm_konst(9803800058095610822u64, "k_strata_kernel_transition_define_team_7857f300_u_k591279d1", k_strata_kernel_transition_define_team_7857f300_u_k591279d1__nm_init) }

fn k_strata_kernel_transition_define_team_7857f300_u_k82a1b422__nm_init() -> Tstrata_kernel_rules_Subject {
let mut t_0: Tstd_Option_f8e46209;
let mut t_1: Tstd_Option_f8e46209;
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_1 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
return Tstrata_kernel_rules_Subject { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_transition_define_team_7857f300_u_k82a1b422() -> Tstrata_kernel_rules_Subject { __nm_konst(11301424165105248828u64, "k_strata_kernel_transition_define_team_7857f300_u_k82a1b422", k_strata_kernel_transition_define_team_7857f300_u_k82a1b422__nm_init) }

fn k_strata_kernel_transition_define_team_7857f300_u_k9864c79a__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_transition_define_team_7857f300_u_k9864c79a() -> Tstrata_types_ErrorKind { __nm_konst(1487663200742603287u64, "k_strata_kernel_transition_define_team_7857f300_u_k9864c79a", k_strata_kernel_transition_define_team_7857f300_u_k9864c79a__nm_init) }

fn k_strata_kernel_transition_define_team_7857f300_u_kabdab70c__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C4) };
}

pub fn k_strata_kernel_transition_define_team_7857f300_u_kabdab70c() -> Tstrata_types_Action { __nm_konst(6137169757142421876u64, "k_strata_kernel_transition_define_team_7857f300_u_kabdab70c", k_strata_kernel_transition_define_team_7857f300_u_kabdab70c__nm_init) }

pub fn k_strata_kernel_transition_delete_record_a6b4552d_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_RecordId, mut a4: Tstd_Option_dc91a3d8) -> Tstd_Tuple2_a1f209cb {
let mut t_0: Tstrata_types_Action;
let mut t_1: Tstd_Tuple2_c96303f2;
let mut r_266: Tstd_Tuple2_a1f209cb;
t_0 = k_strata_kernel_transition_delete_record_a6b4552d_u_ka7b82fdd();
t_1 = k_strata_kernel_transition_object_def_8a6277c5_u(a0, a2.clone(), t_0);
{ let __nm_s = t_1.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_da398f44::C0(__f0) => {
r_266 = k_strata_kernel_transition_delete_record_a6b4552d_u_o0(t_1, a1, a2, a3, a4);
}
__nm_Tstrata_types_Result_da398f44::C1(__f0) => {
let mut v_264: Tstrata_types_DomainError;
let mut t_265: Tstrata_types_Result_a3dd50c8;
v_264 = __f0.clone();
t_265 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_264)) };
r_266 = Tstd_Tuple2_a1f209cb { f_0: t_265, f_1: t_1.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_266;
}

fn k_strata_kernel_transition_delete_record_a6b4552d_u_k01e53e38__nm_init() -> Arc<String> {
return Arc::new(String::from(" would violate a constraint when "));
}

pub fn k_strata_kernel_transition_delete_record_a6b4552d_u_k01e53e38() -> Arc<String> { __nm_konst(10151351206467136191u64, "k_strata_kernel_transition_delete_record_a6b4552d_u_k01e53e38", k_strata_kernel_transition_delete_record_a6b4552d_u_k01e53e38__nm_init) }

fn k_strata_kernel_transition_delete_record_a6b4552d_u_k050aed59__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C14) };
}

pub fn k_strata_kernel_transition_delete_record_a6b4552d_u_k050aed59() -> Tstrata_types_ErrorKind { __nm_konst(10177169478001653990u64, "k_strata_kernel_transition_delete_record_a6b4552d_u_k050aed59", k_strata_kernel_transition_delete_record_a6b4552d_u_k050aed59__nm_init) }

fn k_strata_kernel_transition_delete_record_a6b4552d_u_k06d31cc2__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_transition_delete_record_a6b4552d_u_k06d31cc2() -> Arc<String> { __nm_konst(9207790693389636651u64, "k_strata_kernel_transition_delete_record_a6b4552d_u_k06d31cc2", k_strata_kernel_transition_delete_record_a6b4552d_u_k06d31cc2__nm_init) }

fn k_strata_kernel_transition_delete_record_a6b4552d_u_k0c5fbf87__nm_init() -> Arc<String> {
return Arc::new(String::from("constraint:"));
}

pub fn k_strata_kernel_transition_delete_record_a6b4552d_u_k0c5fbf87() -> Arc<String> { __nm_konst(5561316628543619525u64, "k_strata_kernel_transition_delete_record_a6b4552d_u_k0c5fbf87", k_strata_kernel_transition_delete_record_a6b4552d_u_k0c5fbf87__nm_init) }

fn k_strata_kernel_transition_delete_record_a6b4552d_u_k127a6c54__nm_init() -> Tstd_Option_ccceeea5 {
return Tstd_Option_ccceeea5 { v: Arc::new(__nm_Tstd_Option_ccceeea5::C0) };
}

pub fn k_strata_kernel_transition_delete_record_a6b4552d_u_k127a6c54() -> Tstd_Option_ccceeea5 { __nm_konst(3950719319514702773u64, "k_strata_kernel_transition_delete_record_a6b4552d_u_k127a6c54", k_strata_kernel_transition_delete_record_a6b4552d_u_k127a6c54__nm_init) }

fn k_strata_kernel_transition_delete_record_a6b4552d_u_k1b05e0a7__nm_init() -> Arc<String> {
return Arc::new(String::from(" "));
}

pub fn k_strata_kernel_transition_delete_record_a6b4552d_u_k1b05e0a7() -> Arc<String> { __nm_konst(178731853868965431u64, "k_strata_kernel_transition_delete_record_a6b4552d_u_k1b05e0a7", k_strata_kernel_transition_delete_record_a6b4552d_u_k1b05e0a7__nm_init) }

fn k_strata_kernel_transition_delete_record_a6b4552d_u_k39e15d4c__nm_init() -> Arc<String> {
return Arc::new(String::from(" is deleted"));
}

pub fn k_strata_kernel_transition_delete_record_a6b4552d_u_k39e15d4c() -> Arc<String> { __nm_konst(6863326001145598002u64, "k_strata_kernel_transition_delete_record_a6b4552d_u_k39e15d4c", k_strata_kernel_transition_delete_record_a6b4552d_u_k39e15d4c__nm_init) }

fn k_strata_kernel_transition_delete_record_a6b4552d_u_k6dbe1fe4__nm_init() -> Arc<String> {
return Arc::new(String::from(" refers to "));
}

pub fn k_strata_kernel_transition_delete_record_a6b4552d_u_k6dbe1fe4() -> Arc<String> { __nm_konst(18022219777120101238u64, "k_strata_kernel_transition_delete_record_a6b4552d_u_k6dbe1fe4", k_strata_kernel_transition_delete_record_a6b4552d_u_k6dbe1fe4__nm_init) }

fn k_strata_kernel_transition_delete_record_a6b4552d_u_k6e900de9__nm_init() -> Arc<String> {
return Arc::new(String::from(" would violate a constraint once cleared"));
}

pub fn k_strata_kernel_transition_delete_record_a6b4552d_u_k6e900de9() -> Arc<String> { __nm_konst(390314740928688834u64, "k_strata_kernel_transition_delete_record_a6b4552d_u_k6e900de9", k_strata_kernel_transition_delete_record_a6b4552d_u_k6e900de9__nm_init) }

fn k_strata_kernel_transition_delete_record_a6b4552d_u_ka436f59c__nm_init() -> Arc<String> {
return Arc::new(String::from("cleared on "));
}

pub fn k_strata_kernel_transition_delete_record_a6b4552d_u_ka436f59c() -> Arc<String> { __nm_konst(473502985689285693u64, "k_strata_kernel_transition_delete_record_a6b4552d_u_ka436f59c", k_strata_kernel_transition_delete_record_a6b4552d_u_ka436f59c__nm_init) }

fn k_strata_kernel_transition_delete_record_a6b4552d_u_ka7b82fdd__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C3) };
}

pub fn k_strata_kernel_transition_delete_record_a6b4552d_u_ka7b82fdd() -> Tstrata_types_Action { __nm_konst(11344576488197799147u64, "k_strata_kernel_transition_delete_record_a6b4552d_u_ka7b82fdd", k_strata_kernel_transition_delete_record_a6b4552d_u_ka7b82fdd__nm_init) }

fn k_strata_kernel_transition_delete_record_a6b4552d_u_kaa017acc__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
}

pub fn k_strata_kernel_transition_delete_record_a6b4552d_u_kaa017acc() -> Tstrata_types_ErrorKind { __nm_konst(4512699013682137770u64, "k_strata_kernel_transition_delete_record_a6b4552d_u_kaa017acc", k_strata_kernel_transition_delete_record_a6b4552d_u_kaa017acc__nm_init) }

fn k_strata_kernel_transition_delete_record_a6b4552d_u_kb3543db9__nm_init() -> Arc<String> {
return Arc::new(String::from(" still refers to this record"));
}

pub fn k_strata_kernel_transition_delete_record_a6b4552d_u_kb3543db9() -> Arc<String> { __nm_konst(12861458182237495244u64, "k_strata_kernel_transition_delete_record_a6b4552d_u_kb3543db9", k_strata_kernel_transition_delete_record_a6b4552d_u_kb3543db9__nm_init) }

fn k_strata_kernel_transition_delete_record_a6b4552d_u_kcf25392f__nm_init() -> Arc<String> {
return Arc::new(String::from("reference:"));
}

pub fn k_strata_kernel_transition_delete_record_a6b4552d_u_kcf25392f() -> Arc<String> { __nm_konst(9573253180493991790u64, "k_strata_kernel_transition_delete_record_a6b4552d_u_kcf25392f", k_strata_kernel_transition_delete_record_a6b4552d_u_kcf25392f__nm_init) }

pub fn k_strata_kernel_transition_delete_record_a6b4552d_u_l_116(mut cp_117: Tstrata_types_RecordId, mut a0: Tstrata_types_Value) -> u8 {
let mut t_118: Tstrata_types_Value;
let mut t_119: u8;
t_118 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(cp_117)) };
t_119 = k_strata_types_Value_eq_f48447d0_u(a0, t_118);
return ((t_119) ^ (1u8));
}

pub fn k_strata_kernel_transition_delete_record_a6b4552d_u_o0(mut t_1: Tstd_Tuple2_c96303f2, mut a1: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_RecordId, mut a4: Tstd_Option_dc91a3d8) -> Tstd_Tuple2_a1f209cb {
let mut t_3: Tstrata_types_Action;
let mut t_4: Tstd_Tuple2_53075dca;
let mut r_263: Tstd_Tuple2_a1f209cb;
let mut r_266: Tstd_Tuple2_a1f209cb;
t_3 = k_strata_kernel_transition_delete_record_a6b4552d_u_ka7b82fdd();
t_4 = k_strata_kernel_transition_stored_92b5147f_u(t_1.f_1, a1.clone(), a2.clone(), a3.clone(), t_3);
{ let __nm_s = t_4.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_41d419d2::C0(__f0) => {
let mut v_5: Tstrata_types_Record;
v_5 = __f0.clone();
r_263 = k_strata_kernel_transition_delete_record_a6b4552d_u_o1(a2, v_5, t_4, a4, a3, a1);
}
__nm_Tstrata_types_Result_41d419d2::C1(__f0) => {
let mut v_261: Tstrata_types_DomainError;
let mut t_262: Tstrata_types_Result_a3dd50c8;
v_261 = __f0.clone();
t_262 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_261)) };
r_263 = Tstd_Tuple2_a1f209cb { f_0: t_262, f_1: t_4.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_266 = r_263;
return r_266;
}

pub fn k_strata_kernel_transition_delete_record_a6b4552d_u_o1(mut a2: Tstrata_types_ObjectTypeId, mut v_5: Tstrata_types_Record, mut t_4: Tstd_Tuple2_53075dca, mut a4: Tstd_Option_dc91a3d8, mut a3: Tstrata_types_RecordId, mut a1: Tstrata_kernel_rules_Lookup) -> Tstd_Tuple2_a1f209cb {
let mut t_6: Tstrata_types_Action;
let mut t_7: Tstrata_types_Resource;
let mut t_8: Tstrata_kernel_rules_Subject;
let mut t_9: Tstd_Tuple2_3701589a;
let mut r_260: Tstd_Tuple2_a1f209cb;
let mut r_263: Tstd_Tuple2_a1f209cb;
t_6 = k_strata_kernel_transition_delete_record_a6b4552d_u_ka7b82fdd();
t_7 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(a2.clone())) };
t_8 = k_strata_kernel_rules_Subject_stored_2b30de6e(v_5.clone());
t_9 = k_strata_kernel_transition_Draft_require_932cbb15_u(t_4.f_1, t_6, t_7, t_8);
{ let __nm_s = t_9.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_260 = k_strata_kernel_transition_delete_record_a6b4552d_u_o2(t_9, v_5, a4, a2, a3, a1);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_258: Tstrata_types_DomainError;
let mut t_259: Tstrata_types_Result_a3dd50c8;
v_258 = __f0.clone();
t_259 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_258)) };
r_260 = Tstd_Tuple2_a1f209cb { f_0: t_259, f_1: t_9.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_263 = r_260;
return r_263;
}

pub fn k_strata_kernel_transition_delete_record_a6b4552d_u_o2(mut t_9: Tstd_Tuple2_3701589a, mut v_5: Tstrata_types_Record, mut a4: Tstd_Option_dc91a3d8, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_RecordId, mut a1: Tstrata_kernel_rules_Lookup) -> Tstd_Tuple2_a1f209cb {
let mut t_11: Tstrata_types_Result_bf6b37d9;
let mut r_257: Tstd_Tuple2_a1f209cb;
let mut r_260: Tstd_Tuple2_a1f209cb;
t_11 = k_strata_kernel_transition_check_version_a6b09e28_u(t_9.f_1.clone(), v_5.clone(), a4);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_257 = k_strata_kernel_transition_delete_record_a6b4552d_u_o3(t_9, a2, a3, a1, v_5);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_255: Tstrata_types_DomainError;
let mut t_256: Tstrata_types_Result_a3dd50c8;
v_255 = __f0;
t_256 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_255)) };
r_257 = Tstd_Tuple2_a1f209cb { f_0: t_256, f_1: t_9.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_260 = r_257;
return r_260;
}

pub fn k_strata_kernel_transition_delete_record_a6b4552d_u_o3(mut t_9: Tstd_Tuple2_3701589a, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_RecordId, mut a1: Tstrata_kernel_rules_Lookup, mut v_5: Tstrata_types_Record) -> Tstd_Tuple2_a1f209cb {
let mut t_13: Tstrata_types_TenantState;
let mut t_14: Arc<Vec<Tstd_Tuple3_1c1ab26c>>;
let mut t_15: Tstd_Map_398dc52b;
let mut t_16: Tstd_Tuple2_2d7167ec;
let mut t_17: Tstrata_types_Result_de912c95;
let mut t_18: Tstrata_types_Result_de912c95;
let mut t_20: u64;
let mut t_21: u64;
let mut r_254: Tstd_Tuple2_a1f209cb;
let mut r_257: Tstd_Tuple2_a1f209cb;
t_13 = t_9.f_1.f_0.clone();
t_14 = k_strata_kernel_schema_TenantSchema_referr_3cb62d2c_u(t_13.f_5, a2.clone());
t_15 = k_std_map_empty_bb8edb68();
t_16 = Tstd_Tuple2_2d7167ec { f_0: t_9.f_1, f_1: t_15 };
t_17 = Tstrata_types_Result_de912c95 { v: Arc::new(__nm_Tstrata_types_Result_de912c95::C0(t_16)) };
t_18 = t_17;
t_20 = 0u64;
t_21 = (t_14.len() as u64);
'l_L_22: loop {
__nm_tick("strata.kernel.transition.delete_record");
let mut t_19: Tstd_Tuple3_1c1ab26c;
let mut r_154: Tstrata_types_Result_de912c95;
if ((((t_20) >= (t_21)) as u8)) != 0 {
break 'l_L_22;
} else {
}
t_19 = t_14[__nm_ix(t_20)].clone();
{ let __nm_s = t_18.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_de912c95::C0(__f0) => {
let mut v_23: Tstd_Tuple2_2d7167ec;
v_23 = __f0.clone();
r_154 = k_strata_kernel_transition_delete_record_a6b4552d_u_o4(t_19, a3.clone(), a1.clone(), v_23, a2.clone());
}
__nm_Tstrata_types_Result_de912c95::C1(__f0) => {
r_154 = t_18;
}
_ => {
__nm_trap();
}
}
}
t_18 = r_154;
t_20 = (t_20).wrapping_add(1u64);
}
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_de912c95::C0(__f0) => {
let mut v_155: Tstd_Tuple2_2d7167ec;
v_155 = __f0;
r_254 = k_strata_kernel_transition_delete_record_a6b4552d_u_o6(v_155, a1, a3, a2, v_5);
}
__nm_Tstrata_types_Result_de912c95::C1(__f0) => {
let mut v_252: Tstd_Tuple2_d1999c5a;
let mut t_253: Tstrata_types_Result_a3dd50c8;
v_252 = __f0;
t_253 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_252.f_0)) };
r_254 = Tstd_Tuple2_a1f209cb { f_0: t_253, f_1: v_252.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_257 = r_254;
return r_257;
}

pub fn k_strata_kernel_transition_delete_record_a6b4552d_u_o4(mut t_19: Tstd_Tuple3_1c1ab26c, mut a3: Tstrata_types_RecordId, mut a1: Tstrata_kernel_rules_Lookup, mut v_23: Tstd_Tuple2_2d7167ec, mut a2: Tstrata_types_ObjectTypeId) -> Tstrata_types_Result_de912c95 {
let mut t_24: Tstrata_types_FieldType;
let mut t_25: Tstd_Option_7c596d00;
let mut r_28: Tstd_Tuple3_80823475;
let mut x_29: Tstd_Tuple3_80823475;
let mut x_30: Tstrata_types_OnDelete;
let mut r_31: u8;
let mut x_32: u8;
let mut x_33: Tstrata_types_ObjectTypeId;
let mut x_34: Tstrata_types_FieldId;
let mut x_35: u8;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut x_40: Arc<String>;
let mut t_41: Tstrata_types_Value;
let mut x_42: Tstrata_types_Result_ead41353;
let mut r_152: Tstrata_types_Result_de912c95;
let mut r_154: Tstrata_types_Result_de912c95;
t_24 = t_19.f_1.f_2.clone();
t_25 = k_strata_kernel_types_FieldType_ref_target_01044950(t_24);
{ let __nm_s = t_25;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
let mut r_26: Tstd_Tuple3_80823475;
__nm_fail("strata.kernel.transition.delete_record", &*{Arc::new(String::from("referrers are reference fields"))});
r_28 = r_26;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_27: Tstd_Tuple3_80823475;
v_27 = __f0;
r_28 = v_27;
}
_ => {
__nm_trap();
}
}
}
x_29 = r_28;
x_30 = x_29.f_1;
{ let __nm_s = x_30;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_OnDelete::C0 => {
r_31 = 1u8;
}
__nm_Tstrata_types_OnDelete::C1 => {
r_31 = 0u8;
}
_ => {
__nm_trap();
}
}
}
x_32 = r_31;
x_33 = t_19.f_0.f_0.clone();
x_34 = t_19.f_1.f_0.clone();
x_35 = t_19.f_1.f_3.clone();
t_36 = k_strata_kernel_transition_delete_record_a6b4552d_u_kcf25392f();
t_37 = k_strata_kernel_transition_delete_record_a6b4552d_u_k06d31cc2();
t_38 = __nm_cat(t_37, &*{x_34.f_0.clone()});
t_39 = __nm_cat(x_33.f_0.clone(), &*{t_38});
x_40 = __nm_cat(t_36, &*{t_39});
t_41 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(a3.clone())) };
x_42 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u(a1, x_33.clone(), x_34.clone(), t_41);
{ let __nm_s = x_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_43: Arc<Vec<Tstrata_types_Record>>;
v_43 = __f0;
r_152 = k_strata_kernel_transition_delete_record_a6b4552d_u_o5(v_23, v_43, a3, x_33, a2, t_19, x_35, x_32, x_40, x_34);
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_150: Tstrata_types_DomainError;
let mut t_151: Tstd_Tuple2_d1999c5a;
v_150 = __f0;
t_151 = Tstd_Tuple2_d1999c5a { f_0: v_150, f_1: v_23.f_0 };
r_152 = Tstrata_types_Result_de912c95 { v: Arc::new(__nm_Tstrata_types_Result_de912c95::C1(t_151)) };
}
_ => {
__nm_trap();
}
}
}
r_154 = r_152;
return r_154;
}

pub fn k_strata_kernel_transition_delete_record_a6b4552d_u_o5(mut v_23: Tstd_Tuple2_2d7167ec, mut v_43: Arc<Vec<Tstrata_types_Record>>, mut a3: Tstrata_types_RecordId, mut x_33: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_ObjectTypeId, mut t_19: Tstd_Tuple3_1c1ab26c, mut x_35: u8, mut x_32: u8, mut x_40: Arc<String>, mut x_34: Tstrata_types_FieldId) -> Tstrata_types_Result_de912c95 {
let mut t_44: Tstd_Tuple2_2d7167ec;
let mut t_45: Tstrata_types_Result_de912c95;
let mut t_46: Tstrata_types_Result_de912c95;
let mut t_48: u64;
let mut t_49: u64;
let mut r_152: Tstrata_types_Result_de912c95;
t_44 = Tstd_Tuple2_2d7167ec { f_0: v_23.f_0, f_1: v_23.f_1 };
t_45 = Tstrata_types_Result_de912c95 { v: Arc::new(__nm_Tstrata_types_Result_de912c95::C0(t_44)) };
t_46 = t_45;
t_48 = 0u64;
t_49 = (v_43.len() as u64);
'l_L_50: loop {
__nm_tick("strata.kernel.transition.delete_record");
let mut t_47: Tstrata_types_Record;
let mut r_149: Tstrata_types_Result_de912c95;
if ((((t_48) >= (t_49)) as u8)) != 0 {
break 'l_L_50;
} else {
}
t_47 = v_43[__nm_ix(t_48)].clone();
{ let __nm_s = t_46.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_de912c95::C0(__f0) => {
let mut v_51: Tstd_Tuple2_2d7167ec;
let mut t_52: u8;
let mut t_53: u8;
let mut t_54: u8;
let mut r_147: Tstrata_types_Result_de912c95;
v_51 = __f0.clone();
t_52 = k_strata_types_RecordId_eq_5262f089_u(t_47.f_0.clone(), a3.clone());
t_53 = k_strata_types_ObjectTypeId_eq_ee014195_u(x_33.clone(), a2.clone());
t_54 = ((t_52) & (t_53));
if (t_54) != 0 {
r_147 = t_46;
} else {
let mut t_55: u8;
let mut t_56: u8;
let mut t_57: u8;
let mut r_146: Tstrata_types_Result_de912c95;
t_55 = ((t_19.f_2.clone()) ^ (1u8));
t_56 = ((x_35) & (t_55));
t_57 = ((x_32) | (t_56));
if (t_57) != 0 {
let mut t_58: Arc<Vec<Tstrata_types_Check>>;
let mut t_59: Arc<String>;
let mut t_60: u64;
let mut t_61: Big;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Tstrata_types_Check;
let mut t_68: Arc<Vec<Tstrata_types_Check>>;
let mut x_69: Tstrata_kernel_transition_Draft;
let mut t_70: Tstrata_types_ErrorKind;
let mut t_71: Arc<String>;
let mut t_72: u64;
let mut t_73: Big;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Big;
let mut t_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Arc<String>;
let mut t_85: Tstrata_types_DomainError;
let mut t_86: Tstd_Tuple2_d1999c5a;
t_58 = v_51.f_0.f_6.clone();
t_59 = k_strata_kernel_transition_delete_record_a6b4552d_u_k1b05e0a7();
t_60 = t_47.f_0.f_0.clone();
t_61 = __nm_bofu(((t_60) as u128));
t_62 = __nm_bdec(t_61);
t_63 = k_strata_kernel_transition_delete_record_a6b4552d_u_kb3543db9();
t_64 = __nm_cat(t_62, &*{t_63});
t_65 = __nm_cat(t_59, &*{t_64});
t_66 = __nm_cat(x_33.f_0.clone(), &*{t_65});
t_67 = k_strata_kernel_intent_Check_fail_a37ca752_u(x_40.clone(), t_66);
t_68 = { let mut __t = t_58; let __v = t_67; __nm_push("strata.kernel.transition.delete_record", &mut __t, __v); __t };
x_69 = Tstrata_kernel_transition_Draft { f_6: t_68, ..v_51.f_0 };
t_70 = k_strata_kernel_transition_delete_record_a6b4552d_u_k050aed59();
t_71 = k_strata_kernel_transition_delete_record_a6b4552d_u_k1b05e0a7();
t_72 = t_47.f_0.f_0;
t_73 = __nm_bofu(((t_72) as u128));
t_74 = __nm_bdec(t_73);
t_75 = k_strata_kernel_transition_delete_record_a6b4552d_u_k6dbe1fe4();
t_76 = k_strata_kernel_transition_delete_record_a6b4552d_u_k1b05e0a7();
t_77 = __nm_bofu(((a3.f_0.clone()) as u128));
t_78 = __nm_bdec(t_77);
t_79 = __nm_cat(t_76, &*{t_78});
t_80 = __nm_cat(a2.f_0.clone(), &*{t_79});
t_81 = __nm_cat(t_75, &*{t_80});
t_82 = __nm_cat(t_74, &*{t_81});
t_83 = __nm_cat(t_71, &*{t_82});
t_84 = __nm_cat(x_33.f_0.clone(), &*{t_83});
t_85 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_69.clone(), t_70, t_84);
t_86 = Tstd_Tuple2_d1999c5a { f_0: t_85, f_1: x_69 };
r_146 = Tstrata_types_Result_de912c95 { v: Arc::new(__nm_Tstrata_types_Result_de912c95::C1(t_86)) };
} else {
let mut x_87: Tstd_Tuple2_da862ef4;
let mut t_88: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_89: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>;
let mut t_90: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_91: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>;
let mut t_92: Tstd_Option_9b9e48e7;
let mut r_94: Tstd_Tuple2_2095af4f;
let mut x_95: Tstd_Tuple2_2095af4f;
let mut x_96: Tstrata_types_Record;
let mut x_97: Tstrata_types_Record;
let mut x_98: Tstd_Map_53439446;
let mut t_99: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut x_100: Tstd_Option_c822ccc5;
let mut r_124: Tstd_Map_53439446;
let mut x_125: Tstd_Map_53439446;
let mut x_126: Tstrata_types_Record;
let mut t_127: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_128: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>;
let mut t_129: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_130: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>;
let mut t_131: Tstd_Tuple2_2095af4f;
let mut x_132: Tstd_Map_398dc52b;
let mut t_133: Arc<Vec<Tstrata_types_Check>>;
let mut t_134: Arc<String>;
let mut t_135: Arc<String>;
let mut t_136: u64;
let mut t_137: Big;
let mut t_138: Arc<String>;
let mut t_139: Arc<String>;
let mut t_140: Arc<String>;
let mut t_141: Arc<String>;
let mut t_142: Tstrata_types_Check;
let mut t_143: Arc<Vec<Tstrata_types_Check>>;
let mut t_144: Tstrata_kernel_transition_Draft;
let mut t_145: Tstd_Tuple2_2d7167ec;
x_87 = Tstd_Tuple2_da862ef4 { f_0: x_33.clone(), f_1: t_47.f_0.clone() };
t_88 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_89 = k_std_Tuple2_cmp_5f72b2af(t_88);
t_90 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_91 = (&*(t_89))(t_90);
t_92 = k_std_map_get_20cbbf7e_u(t_91, v_51.f_1.clone(), x_87.clone());
{ let __nm_s = t_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9b9e48e7::C0 => {
r_94 = Tstd_Tuple2_2095af4f { f_0: t_47.clone(), f_1: t_47.clone() };
}
__nm_Tstd_Option_9b9e48e7::C1(__f0) => {
let mut v_93: Tstd_Tuple2_2095af4f;
v_93 = __f0;
r_94 = v_93;
}
_ => {
__nm_trap();
}
}
}
x_95 = r_94;
x_96 = x_95.f_0;
x_97 = x_95.f_1;
x_98 = x_97.f_6;
t_99 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_100 = k_std_map_get_3d9cea3a_u(t_99, x_98.clone(), x_34.clone());
{ let __nm_s = x_100;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
let mut t_101: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
t_101 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_124 = k_std_map_remove_2e3a8cee_u(t_101, x_98, x_34.clone());
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_102: Tstrata_types_Value;
let mut r_123: Tstd_Map_53439446;
v_102 = __f0;
{ let __nm_s = v_102;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_114: Arc<Vec<Tstrata_types_Value>>;
let mut t_115: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_120: Arc<dyn Fn(Tstrata_types_Value) -> u8>;
let mut t_121: Arc<Vec<Tstrata_types_Value>>;
let mut t_122: Tstrata_types_Value;
v_114 = __f0;
t_115 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_120 = { let __c0 = a3.clone(); (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_transition_delete_record_a6b4552d_u_l_116(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
t_121 = k_std_array_filter_f017a75d_u(t_120, v_114);
t_122 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C6(t_121)) };
r_123 = k_std_map_insert_a112722b_u(t_115, x_98, x_34.clone(), t_122);
}
_ => {
let mut t_103: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
t_103 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_123 = k_std_map_remove_2e3a8cee_u(t_103, x_98, x_34.clone());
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
x_125 = r_124;
x_126 = Tstrata_types_Record { f_0: x_97.f_0, f_1: x_97.f_1, f_2: x_97.f_2, f_3: x_97.f_3, f_4: x_97.f_4, f_5: x_97.f_5, f_6: x_125 };
t_127 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_128 = k_std_Tuple2_cmp_5f72b2af(t_127);
t_129 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_130 = (&*(t_128))(t_129);
t_131 = Tstd_Tuple2_2095af4f { f_0: x_96, f_1: x_126 };
x_132 = k_std_map_insert_f6068566_u(t_130, v_51.f_1, x_87, t_131);
t_133 = v_51.f_0.f_6.clone();
t_134 = k_strata_kernel_transition_delete_record_a6b4552d_u_ka436f59c();
t_135 = k_strata_kernel_transition_delete_record_a6b4552d_u_k1b05e0a7();
t_136 = t_47.f_0.f_0;
t_137 = __nm_bofu(((t_136) as u128));
t_138 = __nm_bdec(t_137);
t_139 = __nm_cat(t_135, &*{t_138});
t_140 = __nm_cat(x_33.f_0.clone(), &*{t_139});
t_141 = __nm_cat(t_134, &*{t_140});
t_142 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(x_40.clone(), t_141);
t_143 = { let mut __t = t_133; let __v = t_142; __nm_push("strata.kernel.transition.delete_record", &mut __t, __v); __t };
t_144 = Tstrata_kernel_transition_Draft { f_6: t_143, ..v_51.f_0 };
t_145 = Tstd_Tuple2_2d7167ec { f_0: t_144, f_1: x_132 };
r_146 = Tstrata_types_Result_de912c95 { v: Arc::new(__nm_Tstrata_types_Result_de912c95::C0(t_145)) };
}
r_147 = r_146;
}
r_149 = r_147;
}
__nm_Tstrata_types_Result_de912c95::C1(__f0) => {
r_149 = t_46;
}
_ => {
__nm_trap();
}
}
}
t_46 = r_149;
t_48 = (t_48).wrapping_add(1u64);
}
r_152 = t_46;
return r_152;
}

pub fn k_strata_kernel_transition_delete_record_a6b4552d_u_o6(mut v_155: Tstd_Tuple2_2d7167ec, mut a1: Tstrata_kernel_rules_Lookup, mut a3: Tstrata_types_RecordId, mut a2: Tstrata_types_ObjectTypeId, mut v_5: Tstrata_types_Record) -> Tstd_Tuple2_a1f209cb {
let mut t_156: Arc<Vec<Tstd_Tuple2_2095af4f>>;
let mut t_157: Tstrata_types_Result_62de3c8c;
let mut t_158: Tstrata_types_Result_62de3c8c;
let mut t_160: u64;
let mut t_161: u64;
let mut r_251: Tstd_Tuple2_a1f209cb;
let mut r_254: Tstd_Tuple2_a1f209cb;
t_156 = k_std_map_values_e3a0eb98(v_155.f_1);
t_157 = Tstrata_types_Result_62de3c8c { v: Arc::new(__nm_Tstrata_types_Result_62de3c8c::C0(v_155.f_0)) };
t_158 = t_157;
t_160 = 0u64;
t_161 = (t_156.len() as u64);
'l_L_162: loop {
__nm_tick("strata.kernel.transition.delete_record");
let mut t_159: Tstd_Tuple2_2095af4f;
let mut r_240: Tstrata_types_Result_62de3c8c;
if ((((t_160) >= (t_161)) as u8)) != 0 {
break 'l_L_162;
} else {
}
t_159 = t_156[__nm_ix(t_160)].clone();
{ let __nm_s = t_158.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_62de3c8c::C0(__f0) => {
let mut v_163: Tstrata_kernel_transition_Draft;
let mut x_164: Tstrata_types_ObjectTypeId;
let mut x_165: Tstrata_types_RecordId;
let mut x_166: Tstrata_types_Timestamp;
let mut x_167: Tstrata_types_Principal;
let mut t_168: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_169: Tstrata_types_TenantSchema;
let mut x_170: Tstd_Option_c840c1c2;
let mut r_238: Tstrata_types_Result_62de3c8c;
v_163 = __f0.clone();
x_164 = t_159.f_0.f_1.clone();
x_165 = t_159.f_1.f_0.clone();
x_166 = v_163.f_1.f_3.clone();
x_167 = v_163.f_1.f_1.clone();
t_168 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_169 = v_163.f_0.f_5.clone();
x_170 = k_std_map_get_72d7be2b_u(t_168, t_169.f_1, x_164.clone());
{ let __nm_s = x_170;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
let mut t_171: u64;
let mut t_172: u64;
let mut x_173: Tstrata_types_Record;
let mut t_174: Tstrata_types_DeltaOp;
let mut t_175: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_176: Tstd_Option_ccceeea5;
let mut t_177: Tstrata_types_EventBody;
let mut t_178: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_179: Tstrata_kernel_transition_Draft;
t_171 = t_159.f_1.f_2.clone();
t_172 = (t_171).wrapping_add(1u64);
x_173 = Tstrata_types_Record { f_2: t_172, f_5: x_166, ..t_159.f_1 };
t_174 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C3(x_173.clone())) };
t_175 = { let mut __t = v_163.f_3; let __v = t_174; __nm_push("strata.kernel.transition.delete_record", &mut __t, __v); __t };
t_176 = k_strata_kernel_transition_delete_record_a6b4552d_u_k127a6c54();
t_177 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C4(t_159.f_0, x_173, t_176)) };
t_178 = { let mut __t = v_163.f_4; let __v = t_177; __nm_push("strata.kernel.transition.delete_record", &mut __t, __v); __t };
t_179 = Tstrata_kernel_transition_Draft { f_0: v_163.f_0, f_1: v_163.f_1, f_2: v_163.f_2, f_3: t_175, f_4: t_178, f_5: v_163.f_5, f_6: v_163.f_6, f_7: v_163.f_7 };
r_238 = Tstrata_types_Result_62de3c8c { v: Arc::new(__nm_Tstrata_types_Result_62de3c8c::C0(t_179)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_180: Tstrata_types_ObjectTypeDef;
let mut t_181: Tstrata_types_Result_c4a3b3f7;
let mut r_237: Tstrata_types_Result_62de3c8c;
v_180 = __f0;
t_181 = k_strata_kernel_rules_constraint_breaks_6382ccc4_u(a1.clone(), v_180, t_159.f_1.clone(), x_167, x_166.clone());
{ let __nm_s = t_181;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_182: u8;
let mut r_234: Tstrata_types_Result_62de3c8c;
v_182 = __f0;
if (v_182) != 0 {
let mut t_183: Arc<String>;
let mut t_184: Arc<String>;
let mut t_185: Arc<String>;
let mut t_186: Big;
let mut t_187: Arc<String>;
let mut t_188: Arc<String>;
let mut t_189: Arc<String>;
let mut t_190: Arc<String>;
let mut t_191: Arc<String>;
let mut t_192: Tstrata_types_Check;
let mut t_193: Arc<Vec<Tstrata_types_Check>>;
let mut t_194: Tstrata_kernel_transition_Draft;
let mut t_195: Tstrata_types_ErrorKind;
let mut t_196: Arc<String>;
let mut t_197: Big;
let mut t_198: Arc<String>;
let mut t_199: Arc<String>;
let mut t_200: Arc<String>;
let mut t_201: Big;
let mut t_202: Arc<String>;
let mut t_203: Arc<String>;
let mut t_204: Arc<String>;
let mut t_205: Arc<String>;
let mut t_206: Arc<String>;
let mut t_207: Arc<String>;
let mut t_208: Arc<String>;
let mut t_209: Arc<String>;
let mut t_210: Arc<String>;
let mut t_211: Tstrata_types_DomainError;
let mut t_212: Arc<String>;
let mut t_213: Arc<String>;
let mut t_214: Arc<String>;
let mut t_215: Big;
let mut t_216: Arc<String>;
let mut t_217: Arc<String>;
let mut t_218: Arc<String>;
let mut t_219: Arc<String>;
let mut t_220: Arc<String>;
let mut t_221: Tstrata_types_Check;
let mut t_222: Arc<Vec<Tstrata_types_Check>>;
let mut t_223: Tstrata_kernel_transition_Draft;
let mut t_224: Tstd_Tuple2_d1999c5a;
t_183 = k_strata_kernel_transition_delete_record_a6b4552d_u_k0c5fbf87();
t_184 = __nm_cat(t_183, &*{x_164.f_0.clone()});
t_185 = k_strata_kernel_transition_delete_record_a6b4552d_u_k1b05e0a7();
t_186 = __nm_bofu(((x_165.f_0.clone()) as u128));
t_187 = __nm_bdec(t_186);
t_188 = k_strata_kernel_transition_delete_record_a6b4552d_u_k6e900de9();
t_189 = __nm_cat(t_187, &*{t_188});
t_190 = __nm_cat(t_185, &*{t_189});
t_191 = __nm_cat(x_164.f_0.clone(), &*{t_190});
t_192 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_184, t_191);
t_193 = { let mut __t = v_163.f_6.clone(); let __v = t_192; __nm_push("strata.kernel.transition.delete_record", &mut __t, __v); __t };
t_194 = Tstrata_kernel_transition_Draft { f_0: v_163.f_0.clone(), f_1: v_163.f_1.clone(), f_2: v_163.f_2.clone(), f_3: v_163.f_3.clone(), f_4: v_163.f_4.clone(), f_5: v_163.f_5.clone(), f_6: t_193, f_7: v_163.f_7.clone() };
t_195 = k_strata_kernel_transition_delete_record_a6b4552d_u_kaa017acc();
t_196 = k_strata_kernel_transition_delete_record_a6b4552d_u_k1b05e0a7();
t_197 = __nm_bofu(((x_165.f_0.clone()) as u128));
t_198 = __nm_bdec(t_197);
t_199 = k_strata_kernel_transition_delete_record_a6b4552d_u_k01e53e38();
t_200 = k_strata_kernel_transition_delete_record_a6b4552d_u_k1b05e0a7();
t_201 = __nm_bofu(((a3.f_0.clone()) as u128));
t_202 = __nm_bdec(t_201);
t_203 = k_strata_kernel_transition_delete_record_a6b4552d_u_k39e15d4c();
t_204 = __nm_cat(t_202, &*{t_203});
t_205 = __nm_cat(t_200, &*{t_204});
t_206 = __nm_cat(a2.f_0.clone(), &*{t_205});
t_207 = __nm_cat(t_199, &*{t_206});
t_208 = __nm_cat(t_198, &*{t_207});
t_209 = __nm_cat(t_196, &*{t_208});
t_210 = __nm_cat(x_164.f_0.clone(), &*{t_209});
t_211 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_194, t_195, t_210);
t_212 = k_strata_kernel_transition_delete_record_a6b4552d_u_k0c5fbf87();
t_213 = __nm_cat(t_212, &*{x_164.f_0.clone()});
t_214 = k_strata_kernel_transition_delete_record_a6b4552d_u_k1b05e0a7();
t_215 = __nm_bofu(((x_165.f_0) as u128));
t_216 = __nm_bdec(t_215);
t_217 = k_strata_kernel_transition_delete_record_a6b4552d_u_k6e900de9();
t_218 = __nm_cat(t_216, &*{t_217});
t_219 = __nm_cat(t_214, &*{t_218});
t_220 = __nm_cat(x_164.f_0, &*{t_219});
t_221 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_213, t_220);
t_222 = { let mut __t = v_163.f_6; let __v = t_221; __nm_push("strata.kernel.transition.delete_record", &mut __t, __v); __t };
t_223 = Tstrata_kernel_transition_Draft { f_0: v_163.f_0, f_1: v_163.f_1, f_2: v_163.f_2, f_3: v_163.f_3, f_4: v_163.f_4, f_5: v_163.f_5, f_6: t_222, f_7: v_163.f_7 };
t_224 = Tstd_Tuple2_d1999c5a { f_0: t_211, f_1: t_223 };
r_234 = Tstrata_types_Result_62de3c8c { v: Arc::new(__nm_Tstrata_types_Result_62de3c8c::C1(t_224)) };
} else {
let mut t_225: u64;
let mut t_226: u64;
let mut x_227: Tstrata_types_Record;
let mut t_228: Tstrata_types_DeltaOp;
let mut t_229: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_230: Tstd_Option_ccceeea5;
let mut t_231: Tstrata_types_EventBody;
let mut t_232: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_233: Tstrata_kernel_transition_Draft;
t_225 = t_159.f_1.f_2.clone();
t_226 = (t_225).wrapping_add(1u64);
x_227 = Tstrata_types_Record { f_2: t_226, f_5: x_166, ..t_159.f_1 };
t_228 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C3(x_227.clone())) };
t_229 = { let mut __t = v_163.f_3; let __v = t_228; __nm_push("strata.kernel.transition.delete_record", &mut __t, __v); __t };
t_230 = k_strata_kernel_transition_delete_record_a6b4552d_u_k127a6c54();
t_231 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C4(t_159.f_0, x_227, t_230)) };
t_232 = { let mut __t = v_163.f_4; let __v = t_231; __nm_push("strata.kernel.transition.delete_record", &mut __t, __v); __t };
t_233 = Tstrata_kernel_transition_Draft { f_0: v_163.f_0, f_1: v_163.f_1, f_2: v_163.f_2, f_3: t_229, f_4: t_232, f_5: v_163.f_5, f_6: v_163.f_6, f_7: v_163.f_7 };
r_234 = Tstrata_types_Result_62de3c8c { v: Arc::new(__nm_Tstrata_types_Result_62de3c8c::C0(t_233)) };
}
r_237 = r_234;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
let mut v_235: Tstrata_types_DomainError;
let mut t_236: Tstd_Tuple2_d1999c5a;
v_235 = __f0;
t_236 = Tstd_Tuple2_d1999c5a { f_0: v_235, f_1: v_163 };
r_237 = Tstrata_types_Result_62de3c8c { v: Arc::new(__nm_Tstrata_types_Result_62de3c8c::C1(t_236)) };
}
_ => {
__nm_trap();
}
}
}
r_238 = r_237;
}
_ => {
__nm_trap();
}
}
}
r_240 = r_238;
}
__nm_Tstrata_types_Result_62de3c8c::C1(__f0) => {
r_240 = t_158;
}
_ => {
__nm_trap();
}
}
}
t_158 = r_240;
t_160 = (t_160).wrapping_add(1u64);
}
{ let __nm_s = t_158;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_62de3c8c::C0(__f0) => {
let mut v_241: Tstrata_kernel_transition_Draft;
let mut t_242: Tstrata_types_DeltaOp;
let mut t_243: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_244: Tstrata_types_EventBody;
let mut t_245: Arc<Vec<Tstrata_types_EventBody>>;
let mut x_246: Tstrata_kernel_transition_Draft;
let mut t_247: Tstrata_types_Output;
let mut t_248: Tstrata_types_Result_a3dd50c8;
v_241 = __f0;
t_242 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C4(a2.clone(), a3.clone())) };
t_243 = { let mut __t = v_241.f_3; let __v = t_242; __nm_push("strata.kernel.transition.delete_record", &mut __t, __v); __t };
t_244 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C5(v_5)) };
t_245 = { let mut __t = v_241.f_4; let __v = t_244; __nm_push("strata.kernel.transition.delete_record", &mut __t, __v); __t };
x_246 = Tstrata_kernel_transition_Draft { f_0: v_241.f_0, f_1: v_241.f_1, f_2: v_241.f_2, f_3: t_243, f_4: t_245, f_5: v_241.f_5, f_6: v_241.f_6, f_7: v_241.f_7 };
t_247 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C4(a2, a3)) };
t_248 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_247)) };
r_251 = Tstd_Tuple2_a1f209cb { f_0: t_248, f_1: x_246 };
}
__nm_Tstrata_types_Result_62de3c8c::C1(__f0) => {
let mut v_249: Tstd_Tuple2_d1999c5a;
let mut t_250: Tstrata_types_Result_a3dd50c8;
v_249 = __f0;
t_250 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_249.f_0)) };
r_251 = Tstd_Tuple2_a1f209cb { f_0: t_250, f_1: v_249.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_254 = r_251;
return r_254;
}

pub fn k_strata_kernel_transition_erase_subject_394e9604_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_PrincipalId, mut a3: Tstd_Option_e247e6e2, mut a4: Tstd_Option_9c2dd50d, mut a5: Arc<Vec<Tstrata_types_ObjectTypeId>>, mut a6: Arc<Vec<Tstrata_types_InvitationId>>) -> Tstd_Tuple2_a1f209cb {
let mut t_0: Tstrata_types_Result_af80b2a2;
let mut r_13: Tstd_Tuple2_a1f209cb;
t_0 = k_strata_kernel_erasure_decide_9c35ae9c_u(a1, a0.f_1.clone(), a2, a3, a4, a5, a6);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af80b2a2::C0(__f0) => {
let mut v_1: Tstrata_kernel_erasure_Erasure;
let mut t_2: Tstrata_types_Result_a3dd50c8;
let mut t_3: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_4: Tstrata_kernel_transition_Draft;
let mut t_5: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_6: Tstrata_kernel_transition_Draft;
let mut t_7: Arc<Vec<Tstrata_types_Effect>>;
let mut t_8: Tstrata_kernel_transition_Draft;
let mut t_9: Arc<Vec<Tstrata_types_Check>>;
let mut t_10: Tstrata_kernel_transition_Draft;
v_1 = __f0;
t_2 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(v_1.f_4)) };
t_3 = k_std_array_concat_a6e108f0_u(a0.f_3, v_1.f_0);
t_4 = Tstrata_kernel_transition_Draft { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: t_3, f_4: a0.f_4.clone(), f_5: a0.f_5.clone(), f_6: a0.f_6.clone(), f_7: a0.f_7 };
t_5 = k_std_array_concat_9aadabf5_u(a0.f_4, v_1.f_1);
t_6 = Tstrata_kernel_transition_Draft { f_0: t_4.f_0, f_1: t_4.f_1, f_2: t_4.f_2, f_3: t_4.f_3, f_4: t_5, f_5: t_4.f_5, f_6: t_4.f_6, f_7: t_4.f_7 };
t_7 = k_std_array_concat_2bf125dc_u(a0.f_5, v_1.f_2);
t_8 = Tstrata_kernel_transition_Draft { f_0: t_6.f_0, f_1: t_6.f_1, f_2: t_6.f_2, f_3: t_6.f_3, f_4: t_6.f_4, f_5: t_7, f_6: t_6.f_6, f_7: t_6.f_7 };
t_9 = k_std_array_concat_a022c4f7_u(a0.f_6, v_1.f_3);
t_10 = Tstrata_kernel_transition_Draft { f_0: t_8.f_0, f_1: t_8.f_1, f_2: t_8.f_2, f_3: t_8.f_3, f_4: t_8.f_4, f_5: t_8.f_5, f_6: t_9, f_7: t_8.f_7 };
r_13 = Tstd_Tuple2_a1f209cb { f_0: t_2, f_1: t_10 };
}
__nm_Tstrata_types_Result_af80b2a2::C1(__f0) => {
let mut v_11: Tstrata_types_DomainError;
let mut t_12: Tstrata_types_Result_a3dd50c8;
v_11 = __f0;
t_12 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_11)) };
r_13 = Tstd_Tuple2_a1f209cb { f_0: t_12, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_13;
}

pub fn k_strata_kernel_transition_object_def_8a6277c5_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_Action) -> Tstd_Tuple2_c96303f2 {
let mut t_0: Tstrata_types_TenantSchema;
let mut t_1: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_2: Tstd_Option_c840c1c2;
let mut r_45: Tstd_Tuple2_c96303f2;
t_0 = a0.f_0.f_5.clone();
t_1 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_2 = k_std_map_get_72d7be2b_u(t_1, t_0.f_1, a1.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: u8;
let mut r_20: u8;
let mut t_21: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>;
let mut t_22: Tstrata_types_ViewId;
let mut t_23: u8;
let mut t_24: u8;
let mut r_42: Tstd_Tuple2_c96303f2;
t_3 = k_std_str_char_len_96e96389(a1.f_0.clone());
t_4 = Big::S(64i64);
t_5 = __nm_ble(t_3, t_4);
if (t_5) != 0 {
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: u8;
let mut r_19: u8;
t_6 = Big::S(1i64);
t_7 = k_std_str_char_len_96e96389(a1.f_0.clone());
t_8 = __nm_ble(t_6, t_7);
if (t_8) != 0 {
let mut t_9: Big;
let mut t_10: u32;
let mut t_11: u8;
let mut t_17: Arc<dyn Fn(u32) -> u8>;
let mut t_18: u8;
t_9 = Big::S(0i64);
t_10 = k_std_str_char_at_1cb2f1fd_u(a1.f_0.clone(), t_9);
t_11 = k_std_char_is_ascii_lower_bf9a6c9e(t_10);
t_17 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_transition_object_def_8a6277c5_u_l_12(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
t_18 = k_std_str_all_chars_2cab6ee1_u(a1.f_0.clone(), t_17);
r_19 = ((t_11) & (t_18));
} else {
r_19 = 0u8;
}
r_20 = r_19;
} else {
r_20 = 0u8;
}
t_21 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_22 = Tstrata_types_ViewId { f_0: a1.f_0.clone() };
t_23 = k_std_map_has_eacd6021_u(t_21, t_0.f_9, t_22);
t_24 = ((r_20) & (t_23));
if (t_24) != 0 {
let mut t_25: Tstrata_types_ErrorKind;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Tstrata_types_DomainError;
let mut t_29: Tstrata_types_Result_da398f44;
t_25 = k_strata_kernel_transition_object_def_8a6277c5_u_k7a812f06();
t_26 = k_strata_kernel_transition_object_def_8a6277c5_u_kc34310f7();
t_27 = __nm_cat(a1.f_0, &*{t_26});
t_28 = k_strata_kernel_transition_Draft_reject_11a534ca_u(a0.clone(), t_25, t_27);
t_29 = Tstrata_types_Result_da398f44 { v: Arc::new(__nm_Tstrata_types_Result_da398f44::C1(t_28)) };
r_42 = Tstd_Tuple2_c96303f2 { f_0: t_29, f_1: a0 };
} else {
let mut t_30: Tstrata_types_Resource;
let mut t_31: Tstrata_kernel_rules_Subject;
let mut t_32: Tstd_Tuple2_3701589a;
let mut r_41: Tstd_Tuple2_c96303f2;
t_30 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(a1.clone())) };
t_31 = k_strata_kernel_transition_object_def_8a6277c5_u_k501052ed();
t_32 = k_strata_kernel_transition_Draft_require_932cbb15_u(a0, a2, t_30, t_31);
{ let __nm_s = t_32.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_34: Tstrata_types_ErrorKind;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Tstrata_types_DomainError;
let mut t_38: Tstrata_types_Result_da398f44;
t_34 = k_strata_kernel_transition_object_def_8a6277c5_u_k6492418e();
t_35 = k_strata_kernel_transition_object_def_8a6277c5_u_ke9c923fd();
t_36 = __nm_cat(t_35, &*{a1.f_0});
t_37 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_32.f_1.clone(), t_34, t_36);
t_38 = Tstrata_types_Result_da398f44 { v: Arc::new(__nm_Tstrata_types_Result_da398f44::C1(t_37)) };
r_41 = Tstd_Tuple2_c96303f2 { f_0: t_38, f_1: t_32.f_1 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_39: Tstrata_types_DomainError;
let mut t_40: Tstrata_types_Result_da398f44;
v_39 = __f0;
t_40 = Tstrata_types_Result_da398f44 { v: Arc::new(__nm_Tstrata_types_Result_da398f44::C1(v_39)) };
r_41 = Tstd_Tuple2_c96303f2 { f_0: t_40, f_1: t_32.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_42 = r_41;
}
r_45 = r_42;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_43: Tstrata_types_ObjectTypeDef;
let mut t_44: Tstrata_types_Result_da398f44;
v_43 = __f0;
t_44 = Tstrata_types_Result_da398f44 { v: Arc::new(__nm_Tstrata_types_Result_da398f44::C0(v_43)) };
r_45 = Tstd_Tuple2_c96303f2 { f_0: t_44, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_45;
}

fn k_strata_kernel_transition_object_def_8a6277c5_u_k501052ed__nm_init() -> Tstrata_kernel_rules_Subject {
let mut t_0: Tstd_Option_f8e46209;
let mut t_1: Tstd_Option_f8e46209;
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_1 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
return Tstrata_kernel_rules_Subject { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_transition_object_def_8a6277c5_u_k501052ed() -> Tstrata_kernel_rules_Subject { __nm_konst(17387885535782936796u64, "k_strata_kernel_transition_object_def_8a6277c5_u_k501052ed", k_strata_kernel_transition_object_def_8a6277c5_u_k501052ed__nm_init) }

fn k_strata_kernel_transition_object_def_8a6277c5_u_k6492418e__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
}

pub fn k_strata_kernel_transition_object_def_8a6277c5_u_k6492418e() -> Tstrata_types_ErrorKind { __nm_konst(5975007723837501612u64, "k_strata_kernel_transition_object_def_8a6277c5_u_k6492418e", k_strata_kernel_transition_object_def_8a6277c5_u_k6492418e__nm_init) }

fn k_strata_kernel_transition_object_def_8a6277c5_u_k7a812f06__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C29) };
}

pub fn k_strata_kernel_transition_object_def_8a6277c5_u_k7a812f06() -> Tstrata_types_ErrorKind { __nm_konst(9211221872054054465u64, "k_strata_kernel_transition_object_def_8a6277c5_u_k7a812f06", k_strata_kernel_transition_object_def_8a6277c5_u_k7a812f06__nm_init) }

fn k_strata_kernel_transition_object_def_8a6277c5_u_kc34310f7__nm_init() -> Arc<String> {
return Arc::new(String::from(" is a view, which is read-only and cannot be written"));
}

pub fn k_strata_kernel_transition_object_def_8a6277c5_u_kc34310f7() -> Arc<String> { __nm_konst(1832101755479117890u64, "k_strata_kernel_transition_object_def_8a6277c5_u_kc34310f7", k_strata_kernel_transition_object_def_8a6277c5_u_kc34310f7__nm_init) }

fn k_strata_kernel_transition_object_def_8a6277c5_u_ke9c923fd__nm_init() -> Arc<String> {
return Arc::new(String::from("no object type "));
}

pub fn k_strata_kernel_transition_object_def_8a6277c5_u_ke9c923fd() -> Arc<String> { __nm_konst(5595363579510126895u64, "k_strata_kernel_transition_object_def_8a6277c5_u_ke9c923fd", k_strata_kernel_transition_object_def_8a6277c5_u_ke9c923fd__nm_init) }

pub fn k_strata_kernel_transition_object_def_8a6277c5_u_l_12(mut a0: u32) -> u8 {
let mut t_13: u8;
let mut t_14: u8;
let mut t_15: u8;
let mut t_16: u8;
t_13 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
t_14 = k_std_char_is_ascii_digit_17c11b4a(a0);
t_15 = (((a0) == (95u32)) as u8);
t_16 = ((t_14) | (t_15));
return ((t_13) | (t_16));
}

pub fn k_strata_kernel_transition_put_team_8d487d2d_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_TeamDef) -> Tstrata_kernel_transition_Draft {
let mut x_0: Tstrata_types_TenantSchema;
let mut t_1: Tstrata_types_PrincipalId;
let mut t_2: Tstrata_types_EventBody;
let mut t_3: Arc<Vec<Tstrata_types_EventBody>>;
let mut x_4: Tstrata_kernel_transition_Draft;
let mut t_5: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_6: Tstrata_kernel_transition_Draft;
let mut t_8: u64;
let mut t_9: u64;
let mut x_15: Tstrata_kernel_transition_Draft;
let mut t_16: Tstrata_types_DeltaOp;
let mut t_17: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut x_18: Tstrata_kernel_transition_Draft;
x_0 = k_strata_kernel_schema_TenantSchema_put_te_b4ec7810_u(a1, a2.clone());
t_1 = k_strata_kernel_transition_team_principal_7f05087d(a2.f_0);
t_2 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C2(t_1, a2.f_3)) };
t_3 = { let mut __t = a0.f_4; let __v = t_2; __nm_push("strata.kernel.transition.put_team", &mut __t, __v); __t };
x_4 = Tstrata_kernel_transition_Draft { f_0: a0.f_0.clone(), f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: t_3, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7 };
t_5 = k_std_set_elements_46e3272e(a2.f_2);
t_6 = x_4;
t_8 = 0u64;
t_9 = (t_5.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.transition.put_team");
let mut t_7: Tstrata_types_PrincipalId;
let mut t_11: Tstd_Map_b4c7e4e8;
let mut t_12: Tstd_Set_a4e5261e;
let mut t_13: Tstrata_types_EventBody;
let mut t_14: Arc<Vec<Tstrata_types_EventBody>>;
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = t_5[__nm_ix(t_8)].clone();
t_11 = a0.f_0.f_6.clone();
t_12 = k_strata_kernel_rules_assigned_roles_a8e09eeb_u(t_11, x_0.clone(), t_7.clone());
t_13 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C2(t_7, t_12)) };
t_14 = { let mut __t = t_6.f_4; let __v = t_13; __nm_push("strata.kernel.transition.put_team", &mut __t, __v); __t };
t_6 = Tstrata_kernel_transition_Draft { f_0: t_6.f_0, f_1: t_6.f_1, f_2: t_6.f_2, f_3: t_6.f_3, f_4: t_14, f_5: t_6.f_5, f_6: t_6.f_6, f_7: t_6.f_7 };
t_8 = (t_8).wrapping_add(1u64);
}
x_15 = t_6;
t_16 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(x_0)) };
t_17 = { let mut __t = x_15.f_3; let __v = t_16; __nm_push("strata.kernel.transition.put_team", &mut __t, __v); __t };
x_18 = Tstrata_kernel_transition_Draft { f_0: x_15.f_0, f_1: x_15.f_1, f_2: x_15.f_2, f_3: t_17, f_4: x_15.f_4, f_5: x_15.f_5, f_6: x_15.f_6, f_7: x_15.f_7 };
return x_18;
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_InvitationId) -> Tstd_Tuple2_a1f209cb {
let mut t_0: Tstrata_types_Principal;
let mut r_267: Tstd_Tuple2_a1f209cb;
t_0 = a0.f_1.f_1.clone();
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_19: Tstrata_types_PrincipalId;
v_19 = __f0;
r_267 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_o0(a0, a1, v_19);
}
_ => {
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_Check;
let mut t_4: Arc<Vec<Tstrata_types_Check>>;
let mut x_5: Tstrata_kernel_transition_Draft;
let mut t_6: Tstrata_types_ErrorKind;
let mut t_7: Arc<String>;
let mut t_8: Tstrata_types_DomainError;
let mut t_9: Tstrata_types_Result_a3dd50c8;
t_1 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k5d5a15ce();
t_2 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k327f8a14();
t_3 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_1, t_2);
t_4 = { let mut __t = a0.f_6; let __v = t_3; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
x_5 = Tstrata_kernel_transition_Draft { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: t_4, f_7: a0.f_7 };
t_6 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_kd0068ee3();
t_7 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k327f8a14();
t_8 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_5.clone(), t_6, t_7);
t_9 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_8)) };
r_267 = Tstd_Tuple2_a1f209cb { f_0: t_9, f_1: x_5 };
}
}
}
return r_267;
}

fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_k0a11dd3d__nm_init() -> Arc<String> {
return Arc::new(String::from("the invitation has expired"));
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_k0a11dd3d() -> Arc<String> { __nm_konst(4453748446736903411u64, "k_strata_kernel_transition_redeem_invitati_c8abee67_u_k0a11dd3d", k_strata_kernel_transition_redeem_invitati_c8abee67_u_k0a11dd3d__nm_init) }

fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_k0c2472ad__nm_init() -> Arc<String> {
return Arc::new(String::from("already redeemed by "));
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_k0c2472ad() -> Arc<String> { __nm_konst(9150298371567460839u64, "k_strata_kernel_transition_redeem_invitati_c8abee67_u_k0c2472ad", k_strata_kernel_transition_redeem_invitati_c8abee67_u_k0c2472ad__nm_init) }

fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_k16419281__nm_init() -> Arc<String> {
return Arc::new(String::from("the invitation was revoked"));
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_k16419281() -> Arc<String> { __nm_konst(906781923778581035u64, "k_strata_kernel_transition_redeem_invitati_c8abee67_u_k16419281", k_strata_kernel_transition_redeem_invitati_c8abee67_u_k16419281__nm_init) }

fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_k16f4cf2e__nm_init() -> Arc<String> {
return Arc::new(String::from("the invitation's issuer no longer holds the authority to issue it"));
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_k16f4cf2e() -> Arc<String> { __nm_konst(1935442906312998374u64, "k_strata_kernel_transition_redeem_invitati_c8abee67_u_k16f4cf2e", k_strata_kernel_transition_redeem_invitati_c8abee67_u_k16f4cf2e__nm_init) }

fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_k2cd50f74__nm_init() -> Tstd_Option_af2ab5ca {
return Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) };
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_k2cd50f74() -> Tstd_Option_af2ab5ca { __nm_konst(5813915948574199244u64, "k_strata_kernel_transition_redeem_invitati_c8abee67_u_k2cd50f74", k_strata_kernel_transition_redeem_invitati_c8abee67_u_k2cd50f74__nm_init) }

fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_k327f8a14__nm_init() -> Arc<String> {
return Arc::new(String::from("only a signed-in person redeems an invitation"));
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_k327f8a14() -> Arc<String> { __nm_konst(9094044229498041390u64, "k_strata_kernel_transition_redeem_invitati_c8abee67_u_k327f8a14", k_strata_kernel_transition_redeem_invitati_c8abee67_u_k327f8a14__nm_init) }

fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_k3622a856__nm_init() -> Arc<String> {
return Arc::new(String::from("invitation:issuer_authority"));
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_k3622a856() -> Arc<String> { __nm_konst(10527150783084805562u64, "k_strata_kernel_transition_redeem_invitati_c8abee67_u_k3622a856", k_strata_kernel_transition_redeem_invitati_c8abee67_u_k3622a856__nm_init) }

fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_k37158ce2__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_k37158ce2() -> Tstrata_types_ErrorKind { __nm_konst(10529397207476405731u64, "k_strata_kernel_transition_redeem_invitati_c8abee67_u_k37158ce2", k_strata_kernel_transition_redeem_invitati_c8abee67_u_k37158ce2__nm_init) }

fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_k3f180f30__nm_init() -> Arc<String> {
return Arc::new(String::from("the issuer may no longer manage members"));
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_k3f180f30() -> Arc<String> { __nm_konst(237218374951117709u64, "k_strata_kernel_transition_redeem_invitati_c8abee67_u_k3f180f30", k_strata_kernel_transition_redeem_invitati_c8abee67_u_k3f180f30__nm_init) }

fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_k4b0325c0__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_k4b0325c0() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(12118524335059240713u64, "k_strata_kernel_transition_redeem_invitati_c8abee67_u_k4b0325c0", k_strata_kernel_transition_redeem_invitati_c8abee67_u_k4b0325c0__nm_init) }

fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_k528ff002__nm_init() -> Arc<String> {
return Arc::new(String::from("the issuer still holds the authority to issue it"));
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_k528ff002() -> Arc<String> { __nm_konst(340470518740472611u64, "k_strata_kernel_transition_redeem_invitati_c8abee67_u_k528ff002", k_strata_kernel_transition_redeem_invitati_c8abee67_u_k528ff002__nm_init) }

fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_k53bf020b__nm_init() -> Arc<String> {
return Arc::new(String::from("not revoked"));
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_k53bf020b() -> Arc<String> { __nm_konst(4969454903865480716u64, "k_strata_kernel_transition_redeem_invitati_c8abee67_u_k53bf020b", k_strata_kernel_transition_redeem_invitati_c8abee67_u_k53bf020b__nm_init) }

fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_k5d5a15ce__nm_init() -> Arc<String> {
return Arc::new(String::from("invitation:redeemer_is_person"));
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_k5d5a15ce() -> Arc<String> { __nm_konst(12720281679740946104u64, "k_strata_kernel_transition_redeem_invitati_c8abee67_u_k5d5a15ce", k_strata_kernel_transition_redeem_invitati_c8abee67_u_k5d5a15ce__nm_init) }

fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_k6b6163f8__nm_init() -> Arc<String> {
return Arc::new(String::from("invitation:not_expired"));
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_k6b6163f8() -> Arc<String> { __nm_konst(11000089206264635530u64, "k_strata_kernel_transition_redeem_invitati_c8abee67_u_k6b6163f8", k_strata_kernel_transition_redeem_invitati_c8abee67_u_k6b6163f8__nm_init) }

fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_k7084f3da__nm_init() -> Arc<String> {
return Arc::new(String::from("no invitation "));
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_k7084f3da() -> Arc<String> { __nm_konst(2908452746927156589u64, "k_strata_kernel_transition_redeem_invitati_c8abee67_u_k7084f3da", k_strata_kernel_transition_redeem_invitati_c8abee67_u_k7084f3da__nm_init) }

fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_k7877fd66__nm_init() -> Arc<String> {
return Arc::new(String::from("invitation:address_matches"));
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_k7877fd66() -> Arc<String> { __nm_konst(8380642505374166106u64, "k_strata_kernel_transition_redeem_invitati_c8abee67_u_k7877fd66", k_strata_kernel_transition_redeem_invitati_c8abee67_u_k7877fd66__nm_init) }

fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_ka24de51d__nm_init() -> Arc<String> {
return Arc::new(String::from("the verified address is the one the invitation names"));
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_ka24de51d() -> Arc<String> { __nm_konst(9781480593195429008u64, "k_strata_kernel_transition_redeem_invitati_c8abee67_u_ka24de51d", k_strata_kernel_transition_redeem_invitati_c8abee67_u_ka24de51d__nm_init) }

fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_ka34a5146__nm_init() -> Arc<String> {
return Arc::new(String::from("the issuer may no longer confer "));
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_ka34a5146() -> Arc<String> { __nm_konst(8096755968131153391u64, "k_strata_kernel_transition_redeem_invitati_c8abee67_u_ka34a5146", k_strata_kernel_transition_redeem_invitati_c8abee67_u_ka34a5146__nm_init) }

fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_kae67fdaa__nm_init() -> Tstrata_kernel_rules_Subject {
let mut t_0: Tstd_Option_f8e46209;
let mut t_1: Tstd_Option_f8e46209;
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_1 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
return Tstrata_kernel_rules_Subject { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_kae67fdaa() -> Tstrata_kernel_rules_Subject { __nm_konst(18183888880915361185u64, "k_strata_kernel_transition_redeem_invitati_c8abee67_u_kae67fdaa", k_strata_kernel_transition_redeem_invitati_c8abee67_u_kae67fdaa__nm_init) }

fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_kb924390b__nm_init() -> Arc<String> {
return Arc::new(String::from("invitation:redeemed_once"));
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_kb924390b() -> Arc<String> { __nm_konst(6128624317349074885u64, "k_strata_kernel_transition_redeem_invitati_c8abee67_u_kb924390b", k_strata_kernel_transition_redeem_invitati_c8abee67_u_kb924390b__nm_init) }

fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_kbdc670a3__nm_init() -> Arc<String> {
return Arc::new(String::from("the invitation needs a verified address"));
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_kbdc670a3() -> Arc<String> { __nm_konst(9481136344373476860u64, "k_strata_kernel_transition_redeem_invitati_c8abee67_u_kbdc670a3", k_strata_kernel_transition_redeem_invitati_c8abee67_u_kbdc670a3__nm_init) }

fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_kbf8ea377__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C4) };
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_kbf8ea377() -> Tstrata_types_Action { __nm_konst(2608056041108130381u64, "k_strata_kernel_transition_redeem_invitati_c8abee67_u_kbf8ea377", k_strata_kernel_transition_redeem_invitati_c8abee67_u_kbf8ea377__nm_init) }

fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_kc1c078c1__nm_init() -> Tstrata_types_Resource {
return Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C3) };
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_kc1c078c1() -> Tstrata_types_Resource { __nm_konst(7147903919250812361u64, "k_strata_kernel_transition_redeem_invitati_c8abee67_u_kc1c078c1", k_strata_kernel_transition_redeem_invitati_c8abee67_u_kc1c078c1__nm_init) }

fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_kc5f98e30__nm_init() -> Arc<String> {
return Arc::new(String::from("not expired"));
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_kc5f98e30() -> Arc<String> { __nm_konst(17064444412887742095u64, "k_strata_kernel_transition_redeem_invitati_c8abee67_u_kc5f98e30", k_strata_kernel_transition_redeem_invitati_c8abee67_u_kc5f98e30__nm_init) }

fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_kc75ad625__nm_init() -> Arc<String> {
return Arc::new(String::from("not redeemed before"));
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_kc75ad625() -> Arc<String> { __nm_konst(6785157917858699448u64, "k_strata_kernel_transition_redeem_invitati_c8abee67_u_kc75ad625", k_strata_kernel_transition_redeem_invitati_c8abee67_u_kc75ad625__nm_init) }

fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_kc8f57b40__nm_init() -> Arc<String> {
return Arc::new(String::from("the redeemer has no verified address"));
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_kc8f57b40() -> Arc<String> { __nm_konst(12325853313091961473u64, "k_strata_kernel_transition_redeem_invitati_c8abee67_u_kc8f57b40", k_strata_kernel_transition_redeem_invitati_c8abee67_u_kc8f57b40__nm_init) }

fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_kd0068ee3__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_kd0068ee3() -> Tstrata_types_ErrorKind { __nm_konst(17959906044083535800u64, "k_strata_kernel_transition_redeem_invitati_c8abee67_u_kd0068ee3", k_strata_kernel_transition_redeem_invitati_c8abee67_u_kd0068ee3__nm_init) }

fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_kd00df0eb__nm_init() -> Tstrata_types_Result_a3dd50c8 {
let mut t_0: Tstrata_types_Output;
t_0 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C2) };
return Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_0)) };
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_kd00df0eb() -> Tstrata_types_Result_a3dd50c8 { __nm_konst(4383338739711219946u64, "k_strata_kernel_transition_redeem_invitati_c8abee67_u_kd00df0eb", k_strata_kernel_transition_redeem_invitati_c8abee67_u_kd00df0eb__nm_init) }

fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_kdc5cfed2__nm_init() -> Arc<String> {
return Arc::new(String::from("the invitation names another address"));
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_kdc5cfed2() -> Arc<String> { __nm_konst(15953121465437200071u64, "k_strata_kernel_transition_redeem_invitati_c8abee67_u_kdc5cfed2", k_strata_kernel_transition_redeem_invitati_c8abee67_u_kdc5cfed2__nm_init) }

fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_kde6cc106__nm_init() -> Arc<String> {
return Arc::new(String::from("the redeemer's verified address is not the address the invitation names"));
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_kde6cc106() -> Arc<String> { __nm_konst(12403817258975725073u64, "k_strata_kernel_transition_redeem_invitati_c8abee67_u_kde6cc106", k_strata_kernel_transition_redeem_invitati_c8abee67_u_kde6cc106__nm_init) }

fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_ke9dcdfea__nm_init() -> Arc<String> {
return Arc::new(String::from("revoked by "));
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_ke9dcdfea() -> Arc<String> { __nm_konst(17506345492939298789u64, "k_strata_kernel_transition_redeem_invitati_c8abee67_u_ke9dcdfea", k_strata_kernel_transition_redeem_invitati_c8abee67_u_ke9dcdfea__nm_init) }

fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_keae2fdb9__nm_init() -> Arc<String> {
return Arc::new(String::from("invitation:not_revoked"));
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_keae2fdb9() -> Arc<String> { __nm_konst(13360762236837398718u64, "k_strata_kernel_transition_redeem_invitati_c8abee67_u_keae2fdb9", k_strata_kernel_transition_redeem_invitati_c8abee67_u_keae2fdb9__nm_init) }

fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_kf3cad812__nm_init() -> Arc<String> {
return Arc::new(String::from("the invitation was already redeemed"));
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_kf3cad812() -> Arc<String> { __nm_konst(5170369931059676275u64, "k_strata_kernel_transition_redeem_invitati_c8abee67_u_kf3cad812", k_strata_kernel_transition_redeem_invitati_c8abee67_u_kf3cad812__nm_init) }

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_o0(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_InvitationId, mut v_19: Tstrata_types_PrincipalId) -> Tstd_Tuple2_a1f209cb {
let mut t_20: Tstrata_types_TenantSchema;
let mut x_21: Tstd_Option_03224bf2;
let mut r_266: Tstd_Tuple2_a1f209cb;
let mut r_267: Tstd_Tuple2_a1f209cb;
t_20 = a0.f_0.f_5.clone();
x_21 = k_strata_kernel_schema_TenantSchema_invita_4d0bd579_u(t_20, a1.clone());
{ let __nm_s = x_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_03224bf2::C0 => {
let mut t_22: Tstrata_types_ErrorKind;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Tstrata_types_DomainError;
let mut t_26: Tstrata_types_Result_a3dd50c8;
t_22 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k37158ce2();
t_23 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k7084f3da();
t_24 = __nm_cat(t_23, &*{a1.f_0});
t_25 = k_strata_kernel_transition_Draft_reject_11a534ca_u(a0.clone(), t_22, t_24);
t_26 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_25)) };
r_266 = Tstd_Tuple2_a1f209cb { f_0: t_26, f_1: a0 };
}
__nm_Tstd_Option_03224bf2::C1(__f0) => {
let mut v_27: Tstrata_types_InvitationDef;
v_27 = __f0;
r_266 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_o1(v_27, a0, v_19, a1);
}
_ => {
__nm_trap();
}
}
}
r_267 = r_266;
return r_267;
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_o1(mut v_27: Tstrata_types_InvitationDef, mut a0: Tstrata_kernel_transition_Draft, mut v_19: Tstrata_types_PrincipalId, mut a1: Tstrata_types_InvitationId) -> Tstd_Tuple2_a1f209cb {
let mut x_28: Tstrata_types_Principal;
let mut t_29: Tstd_Option_ac72a09a;
let mut r_58: Tstd_Tuple2_3701589a;
let mut r_265: Tstd_Tuple2_a1f209cb;
let mut r_266: Tstd_Tuple2_a1f209cb;
x_28 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(v_27.f_3.clone())) };
t_29 = a0.f_1.f_5.clone();
{ let __nm_s = t_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Tstrata_types_Check;
let mut t_33: Arc<Vec<Tstrata_types_Check>>;
let mut x_34: Tstrata_kernel_transition_Draft;
let mut t_35: Tstrata_types_ErrorKind;
let mut t_36: Arc<String>;
let mut t_37: Tstrata_types_DomainError;
let mut t_38: Tstrata_types_Result_bf6b37d9;
t_30 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k7877fd66();
t_31 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_kc8f57b40();
t_32 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_30, t_31);
t_33 = { let mut __t = a0.f_6; let __v = t_32; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
x_34 = Tstrata_kernel_transition_Draft { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: t_33, f_7: a0.f_7 };
t_35 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_kd0068ee3();
t_36 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_kbdc670a3();
t_37 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_34.clone(), t_35, t_36);
t_38 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_37)) };
r_58 = Tstd_Tuple2_3701589a { f_0: t_38, f_1: x_34 };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_39: Arc<String>;
v_39 = __f0;
r_58 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_o2(v_39, v_27.clone(), a0);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_58.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_265 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_o3(v_27, r_58, x_28, v_19, a1);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_263: Tstrata_types_DomainError;
let mut t_264: Tstrata_types_Result_a3dd50c8;
v_263 = __f0.clone();
t_264 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_263)) };
r_265 = Tstd_Tuple2_a1f209cb { f_0: t_264, f_1: r_58.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_266 = r_265;
return r_266;
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_o10(mut v_27: Tstrata_types_InvitationDef, mut r_157: Tstd_Tuple2_3701589a, mut x_28: Tstrata_types_Principal, mut v_19: Tstrata_types_PrincipalId, mut a1: Tstrata_types_InvitationId) -> Tstd_Tuple2_a1f209cb {
let mut t_159: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_160: Tstrata_types_Result_bf6b37d9;
let mut t_161: Tstd_Tuple2_3701589a;
let mut t_162: Tstd_Tuple2_3701589a;
let mut t_164: u64;
let mut t_165: u64;
let mut r_250: Tstd_Tuple2_a1f209cb;
let mut r_253: Tstd_Tuple2_a1f209cb;
t_159 = k_std_set_elements_7ed4fff1(v_27.f_2.clone());
t_160 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k4b0325c0();
t_161 = Tstd_Tuple2_3701589a { f_0: t_160, f_1: r_157.f_1 };
t_162 = t_161;
t_164 = 0u64;
t_165 = (t_159.len() as u64);
'l_L_166: loop {
__nm_tick("strata.kernel.transition.redeem_invitation");
let mut t_163: Tstrata_types_RoleId;
let mut r_187: Tstd_Tuple2_3701589a;
if ((((t_164) >= (t_165)) as u8)) != 0 {
break 'l_L_166;
} else {
}
t_163 = t_159[__nm_ix(t_164)].clone();
{ let __nm_s = t_162.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_168: Tstrata_types_TenantState;
let mut x_169: Tstrata_types_Check;
let mut r_184: Tstd_Tuple2_3701589a;
t_168 = t_162.f_1.f_0.clone();
x_169 = k_strata_kernel_rules_may_confer_3bddaea8_u(t_168, x_28.clone(), t_163.clone());
if (x_169.f_1.clone()) != 0 {
let mut t_170: Tstrata_types_Result_bf6b37d9;
t_170 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k4b0325c0();
r_184 = Tstd_Tuple2_3701589a { f_0: t_170, f_1: t_162.f_1 };
} else {
let mut t_171: Arc<Vec<Tstrata_types_Check>>;
let mut t_172: Arc<Vec<Tstrata_types_Check>>;
let mut x_173: Tstrata_kernel_transition_Draft;
let mut t_174: Arc<String>;
let mut t_175: Arc<String>;
let mut t_176: Arc<String>;
let mut t_177: Tstrata_types_Check;
let mut t_178: Arc<Vec<Tstrata_types_Check>>;
let mut x_179: Tstrata_kernel_transition_Draft;
let mut t_180: Tstrata_types_ErrorKind;
let mut t_181: Arc<String>;
let mut t_182: Tstrata_types_DomainError;
let mut t_183: Tstrata_types_Result_bf6b37d9;
t_171 = t_162.f_1.f_6.clone();
t_172 = { let mut __t = t_171; let __v = x_169; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
x_173 = Tstrata_kernel_transition_Draft { f_6: t_172, ..t_162.f_1 };
t_174 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k3622a856();
t_175 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_ka34a5146();
t_176 = __nm_cat(t_175, &*{t_163.f_0});
t_177 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_174, t_176);
t_178 = { let mut __t = x_173.f_6; let __v = t_177; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
x_179 = Tstrata_kernel_transition_Draft { f_0: x_173.f_0, f_1: x_173.f_1, f_2: x_173.f_2, f_3: x_173.f_3, f_4: x_173.f_4, f_5: x_173.f_5, f_6: t_178, f_7: x_173.f_7 };
t_180 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_kd0068ee3();
t_181 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k16f4cf2e();
t_182 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_179.clone(), t_180, t_181);
t_183 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_182)) };
r_184 = Tstd_Tuple2_3701589a { f_0: t_183, f_1: x_179 };
}
r_187 = r_184;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_185: Tstrata_types_DomainError;
let mut t_186: Tstrata_types_Result_bf6b37d9;
v_185 = __f0;
t_186 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_185)) };
r_187 = Tstd_Tuple2_3701589a { f_0: t_186, f_1: t_162.f_1 };
}
_ => {
__nm_trap();
}
}
}
t_162 = r_187;
t_164 = (t_164).wrapping_add(1u64);
}
{ let __nm_s = t_162.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_189: Tstrata_types_Result_bf6b37d9;
let mut t_190: Arc<Vec<Tstrata_types_Check>>;
let mut t_191: Arc<String>;
let mut t_192: Arc<String>;
let mut t_193: Tstrata_types_Check;
let mut t_194: Arc<Vec<Tstrata_types_Check>>;
let mut t_195: Tstrata_kernel_transition_Draft;
let mut t_196: Tstd_Tuple2_3701589a;
let mut r_247: Tstd_Tuple2_a1f209cb;
t_189 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k4b0325c0();
t_190 = t_162.f_1.f_6.clone();
t_191 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k3622a856();
t_192 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k528ff002();
t_193 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_191, t_192);
t_194 = { let mut __t = t_190; let __v = t_193; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
t_195 = Tstrata_kernel_transition_Draft { f_6: t_194, ..t_162.f_1 };
t_196 = Tstd_Tuple2_3701589a { f_0: t_189, f_1: t_195 };
{ let __nm_s = t_196.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_198: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_199: Tstrata_types_TenantState;
let mut t_200: Tstd_Option_c3522f9c;
let mut r_202: Tstd_Set_a4e5261e;
let mut x_203: Tstd_Set_a4e5261e;
let mut t_204: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_205: Tstd_Set_a4e5261e;
let mut t_207: u64;
let mut t_208: u64;
let mut x_211: Tstd_Set_a4e5261e;
let mut t_212: Tstrata_types_TenantState;
let mut x_213: Tstrata_types_TenantSchema;
let mut x_214: Tstd_Option_03224bf2;
let mut r_218: Tstrata_types_TenantSchema;
let mut x_219: Tstrata_types_TenantSchema;
let mut t_220: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_221: Tstrata_types_TenantState;
let mut x_222: Tstd_Map_b4c7e4e8;
let mut t_223: Tstrata_types_Result_bf6b37d9;
let mut r_244: Tstd_Tuple2_a1f209cb;
t_198 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_199 = t_196.f_1.f_0.clone();
t_200 = k_std_map_get_30473c54_u(t_198, t_199.f_6, v_19.clone());
{ let __nm_s = t_200;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c3522f9c::C0 => {
r_202 = k_std_set_empty_1c7e9b02();
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
let mut v_201: Tstd_Set_a4e5261e;
v_201 = __f0;
r_202 = v_201;
}
_ => {
__nm_trap();
}
}
}
x_203 = r_202;
t_204 = k_std_set_elements_7ed4fff1(v_27.f_2);
t_205 = x_203;
t_207 = 0u64;
t_208 = (t_204.len() as u64);
'l_L_209: loop {
__nm_tick("strata.kernel.transition.redeem_invitation");
let mut t_206: Tstrata_types_RoleId;
let mut t_210: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
if ((((t_207) >= (t_208)) as u8)) != 0 {
break 'l_L_209;
} else {
}
t_206 = t_204[__nm_ix(t_207)].clone();
t_210 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_205 = k_std_set_insert_d807bca6_u(t_210, t_205, t_206);
t_207 = (t_207).wrapping_add(1u64);
}
x_211 = t_205;
t_212 = t_196.f_1.f_0.clone();
x_213 = t_212.f_5;
x_214 = k_strata_kernel_schema_TenantSchema_invita_d937a4e4_u(x_213.clone(), a1.clone());
{ let __nm_s = x_214;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_03224bf2::C0 => {
r_218 = x_213;
}
__nm_Tstd_Option_03224bf2::C1(__f0) => {
let mut v_215: Tstrata_types_InvitationDef;
let mut t_216: Tstd_Option_1e1b3699;
let mut t_217: Tstrata_types_InvitationDef;
v_215 = __f0;
t_216 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_19.clone())) };
t_217 = Tstrata_types_InvitationDef { f_0: v_215.f_0, f_1: v_215.f_1, f_2: v_215.f_2, f_3: v_215.f_3, f_4: t_216, f_5: v_215.f_5, f_6: v_215.f_6 };
r_218 = k_strata_kernel_schema_TenantSchema_invita_241ceb39_u(x_213, a1, t_217);
}
_ => {
__nm_trap();
}
}
}
x_219 = r_218;
t_220 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_221 = t_196.f_1.f_0.clone();
x_222 = k_std_map_insert_ab8055dc_u(t_220, t_221.f_6, v_19.clone(), x_211.clone());
t_223 = k_strata_kernel_transition_require_duties__361bdafa_u(t_196.f_1.clone(), x_222.clone(), x_219.clone());
{ let __nm_s = t_223;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_225: Tstrata_types_Result_bf6b37d9;
let mut r_241: Tstd_Tuple2_a1f209cb;
t_225 = k_strata_kernel_transition_require_an_owne_0cfe2d36_u(t_196.f_1.clone(), x_222.clone(), x_219.clone());
{ let __nm_s = t_225;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut x_227: Tstd_Set_a4e5261e;
let mut t_228: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_229: Tstrata_types_DeltaOp;
let mut t_230: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut x_231: Tstrata_kernel_transition_Draft;
let mut t_232: Tstrata_types_DeltaOp;
let mut t_233: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut x_234: Tstrata_kernel_transition_Draft;
let mut t_235: Tstrata_types_EventBody;
let mut t_236: Arc<Vec<Tstrata_types_EventBody>>;
let mut x_237: Tstrata_kernel_transition_Draft;
let mut t_238: Tstrata_types_Result_a3dd50c8;
x_227 = k_strata_kernel_rules_assigned_roles_a8e09eeb_u(x_222, x_219.clone(), v_19.clone());
t_228 = t_196.f_1.f_3.clone();
t_229 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(x_219)) };
t_230 = { let mut __t = t_228; let __v = t_229; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
x_231 = Tstrata_kernel_transition_Draft { f_3: t_230, ..t_196.f_1 };
t_232 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C2(v_19.clone(), x_211)) };
t_233 = { let mut __t = x_231.f_3; let __v = t_232; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
x_234 = Tstrata_kernel_transition_Draft { f_0: x_231.f_0, f_1: x_231.f_1, f_2: x_231.f_2, f_3: t_233, f_4: x_231.f_4, f_5: x_231.f_5, f_6: x_231.f_6, f_7: x_231.f_7 };
t_235 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C2(v_19, x_227)) };
t_236 = { let mut __t = x_234.f_4; let __v = t_235; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
x_237 = Tstrata_kernel_transition_Draft { f_0: x_234.f_0, f_1: x_234.f_1, f_2: x_234.f_2, f_3: x_234.f_3, f_4: t_236, f_5: x_234.f_5, f_6: x_234.f_6, f_7: x_234.f_7 };
t_238 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_kd00df0eb();
r_241 = Tstd_Tuple2_a1f209cb { f_0: t_238, f_1: x_237 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_239: Tstrata_types_DomainError;
let mut t_240: Tstrata_types_Result_a3dd50c8;
v_239 = __f0;
t_240 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_239)) };
r_241 = Tstd_Tuple2_a1f209cb { f_0: t_240, f_1: t_196.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_244 = r_241;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_242: Tstrata_types_DomainError;
let mut t_243: Tstrata_types_Result_a3dd50c8;
v_242 = __f0;
t_243 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_242)) };
r_244 = Tstd_Tuple2_a1f209cb { f_0: t_243, f_1: t_196.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_247 = r_244;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_245: Tstrata_types_DomainError;
let mut t_246: Tstrata_types_Result_a3dd50c8;
v_245 = __f0;
t_246 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_245)) };
r_247 = Tstd_Tuple2_a1f209cb { f_0: t_246, f_1: t_196.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_250 = r_247;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_248: Tstrata_types_DomainError;
let mut t_249: Tstrata_types_Result_a3dd50c8;
v_248 = __f0;
t_249 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_248)) };
r_250 = Tstd_Tuple2_a1f209cb { f_0: t_249, f_1: t_162.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_253 = r_250;
return r_253;
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_o2(mut v_39: Arc<String>, mut v_27: Tstrata_types_InvitationDef, mut a0: Tstrata_kernel_transition_Draft) -> Tstd_Tuple2_3701589a {
let mut t_40: Arc<String>;
let mut t_41: u8;
let mut r_57: Tstd_Tuple2_3701589a;
let mut r_58: Tstd_Tuple2_3701589a;
t_40 = k_strata_kernel_schema_normalise_address_cdfb9eaa(v_39);
t_41 = __nm_seq(&*{t_40}, &*{v_27.f_1});
if (t_41) != 0 {
let mut t_42: Tstrata_types_Result_bf6b37d9;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Tstrata_types_Check;
let mut t_46: Arc<Vec<Tstrata_types_Check>>;
let mut t_47: Tstrata_kernel_transition_Draft;
t_42 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k4b0325c0();
t_43 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k7877fd66();
t_44 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_ka24de51d();
t_45 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_43, t_44);
t_46 = { let mut __t = a0.f_6; let __v = t_45; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
t_47 = Tstrata_kernel_transition_Draft { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: t_46, f_7: a0.f_7 };
r_57 = Tstd_Tuple2_3701589a { f_0: t_42, f_1: t_47 };
} else {
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Tstrata_types_Check;
let mut t_51: Arc<Vec<Tstrata_types_Check>>;
let mut x_52: Tstrata_kernel_transition_Draft;
let mut t_53: Tstrata_types_ErrorKind;
let mut t_54: Arc<String>;
let mut t_55: Tstrata_types_DomainError;
let mut t_56: Tstrata_types_Result_bf6b37d9;
t_48 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k7877fd66();
t_49 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_kde6cc106();
t_50 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_48, t_49);
t_51 = { let mut __t = a0.f_6; let __v = t_50; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
x_52 = Tstrata_kernel_transition_Draft { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: t_51, f_7: a0.f_7 };
t_53 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_kd0068ee3();
t_54 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_kdc5cfed2();
t_55 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_52.clone(), t_53, t_54);
t_56 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_55)) };
r_57 = Tstd_Tuple2_3701589a { f_0: t_56, f_1: x_52 };
}
r_58 = r_57;
return r_58;
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_o3(mut v_27: Tstrata_types_InvitationDef, mut r_58: Tstd_Tuple2_3701589a, mut x_28: Tstrata_types_Principal, mut v_19: Tstrata_types_PrincipalId, mut a1: Tstrata_types_InvitationId) -> Tstd_Tuple2_a1f209cb {
let mut r_79: Tstd_Tuple2_3701589a;
let mut r_262: Tstd_Tuple2_a1f209cb;
let mut r_265: Tstd_Tuple2_a1f209cb;
{ let __nm_s = v_27.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
let mut t_60: Tstrata_types_Result_bf6b37d9;
let mut t_61: Arc<Vec<Tstrata_types_Check>>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Tstrata_types_Check;
let mut t_65: Arc<Vec<Tstrata_types_Check>>;
let mut t_66: Tstrata_kernel_transition_Draft;
t_60 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k4b0325c0();
t_61 = r_58.f_1.f_6.clone();
t_62 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_kb924390b();
t_63 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_kc75ad625();
t_64 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_62, t_63);
t_65 = { let mut __t = t_61; let __v = t_64; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
t_66 = Tstrata_kernel_transition_Draft { f_6: t_65, ..r_58.f_1 };
r_79 = Tstd_Tuple2_3701589a { f_0: t_60, f_1: t_66 };
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_67: Tstrata_types_PrincipalId;
v_67 = __f0.clone();
r_79 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_o4(r_58, v_67);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_79.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_262 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_o5(v_27, r_79, x_28, v_19, a1);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_260: Tstrata_types_DomainError;
let mut t_261: Tstrata_types_Result_a3dd50c8;
v_260 = __f0.clone();
t_261 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_260)) };
r_262 = Tstd_Tuple2_a1f209cb { f_0: t_261, f_1: r_79.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_265 = r_262;
return r_265;
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_o4(mut r_58: Tstd_Tuple2_3701589a, mut v_67: Tstrata_types_PrincipalId) -> Tstd_Tuple2_3701589a {
let mut t_68: Arc<Vec<Tstrata_types_Check>>;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Tstrata_types_Check;
let mut t_73: Arc<Vec<Tstrata_types_Check>>;
let mut x_74: Tstrata_kernel_transition_Draft;
let mut t_75: Tstrata_types_ErrorKind;
let mut t_76: Arc<String>;
let mut t_77: Tstrata_types_DomainError;
let mut t_78: Tstrata_types_Result_bf6b37d9;
let mut r_79: Tstd_Tuple2_3701589a;
t_68 = r_58.f_1.f_6.clone();
t_69 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_kb924390b();
t_70 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k0c2472ad();
t_71 = __nm_cat(t_70, &*{v_67.f_0});
t_72 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_69, t_71);
t_73 = { let mut __t = t_68; let __v = t_72; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
x_74 = Tstrata_kernel_transition_Draft { f_6: t_73, ..r_58.f_1 };
t_75 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k37158ce2();
t_76 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_kf3cad812();
t_77 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_74.clone(), t_75, t_76);
t_78 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_77)) };
r_79 = Tstd_Tuple2_3701589a { f_0: t_78, f_1: x_74 };
return r_79;
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_o5(mut v_27: Tstrata_types_InvitationDef, mut r_79: Tstd_Tuple2_3701589a, mut x_28: Tstrata_types_Principal, mut v_19: Tstrata_types_PrincipalId, mut a1: Tstrata_types_InvitationId) -> Tstd_Tuple2_a1f209cb {
let mut r_100: Tstd_Tuple2_3701589a;
let mut r_259: Tstd_Tuple2_a1f209cb;
let mut r_262: Tstd_Tuple2_a1f209cb;
{ let __nm_s = v_27.f_6.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
let mut t_81: Tstrata_types_Result_bf6b37d9;
let mut t_82: Arc<Vec<Tstrata_types_Check>>;
let mut t_83: Arc<String>;
let mut t_84: Arc<String>;
let mut t_85: Tstrata_types_Check;
let mut t_86: Arc<Vec<Tstrata_types_Check>>;
let mut t_87: Tstrata_kernel_transition_Draft;
t_81 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k4b0325c0();
t_82 = r_79.f_1.f_6.clone();
t_83 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_keae2fdb9();
t_84 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k53bf020b();
t_85 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_83, t_84);
t_86 = { let mut __t = t_82; let __v = t_85; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
t_87 = Tstrata_kernel_transition_Draft { f_6: t_86, ..r_79.f_1 };
r_100 = Tstd_Tuple2_3701589a { f_0: t_81, f_1: t_87 };
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_88: Tstrata_types_PrincipalId;
v_88 = __f0.clone();
r_100 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_o6(r_79, v_88);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_100.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_259 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_o7(v_27, r_100, x_28, v_19, a1);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_257: Tstrata_types_DomainError;
let mut t_258: Tstrata_types_Result_a3dd50c8;
v_257 = __f0.clone();
t_258 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_257)) };
r_259 = Tstd_Tuple2_a1f209cb { f_0: t_258, f_1: r_100.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_262 = r_259;
return r_262;
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_o6(mut r_79: Tstd_Tuple2_3701589a, mut v_88: Tstrata_types_PrincipalId) -> Tstd_Tuple2_3701589a {
let mut t_89: Arc<Vec<Tstrata_types_Check>>;
let mut t_90: Arc<String>;
let mut t_91: Arc<String>;
let mut t_92: Arc<String>;
let mut t_93: Tstrata_types_Check;
let mut t_94: Arc<Vec<Tstrata_types_Check>>;
let mut x_95: Tstrata_kernel_transition_Draft;
let mut t_96: Tstrata_types_ErrorKind;
let mut t_97: Arc<String>;
let mut t_98: Tstrata_types_DomainError;
let mut t_99: Tstrata_types_Result_bf6b37d9;
let mut r_100: Tstd_Tuple2_3701589a;
t_89 = r_79.f_1.f_6.clone();
t_90 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_keae2fdb9();
t_91 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_ke9dcdfea();
t_92 = __nm_cat(t_91, &*{v_88.f_0});
t_93 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_90, t_92);
t_94 = { let mut __t = t_89; let __v = t_93; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
x_95 = Tstrata_kernel_transition_Draft { f_6: t_94, ..r_79.f_1 };
t_96 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k37158ce2();
t_97 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k16419281();
t_98 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_95.clone(), t_96, t_97);
t_99 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_98)) };
r_100 = Tstd_Tuple2_3701589a { f_0: t_99, f_1: x_95 };
return r_100;
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_o7(mut v_27: Tstrata_types_InvitationDef, mut r_100: Tstd_Tuple2_3701589a, mut x_28: Tstrata_types_Principal, mut v_19: Tstrata_types_PrincipalId, mut a1: Tstrata_types_InvitationId) -> Tstd_Tuple2_a1f209cb {
let mut r_136: Tstd_Tuple2_3701589a;
let mut r_256: Tstd_Tuple2_a1f209cb;
let mut r_259: Tstd_Tuple2_a1f209cb;
{ let __nm_s = v_27.f_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
let mut t_102: Arc<Vec<Tstrata_types_Check>>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Tstrata_types_Check;
let mut t_106: Arc<Vec<Tstrata_types_Check>>;
let mut x_107: Tstrata_kernel_transition_Draft;
let mut t_108: Tstrata_types_ErrorKind;
let mut t_109: Arc<String>;
let mut t_110: Tstrata_types_DomainError;
let mut t_111: Tstrata_types_Result_bf6b37d9;
t_102 = r_100.f_1.f_6.clone();
t_103 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k6b6163f8();
t_104 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k0a11dd3d();
t_105 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_103, t_104);
t_106 = { let mut __t = t_102; let __v = t_105; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
x_107 = Tstrata_kernel_transition_Draft { f_6: t_106, ..r_100.f_1 };
t_108 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k37158ce2();
t_109 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k0a11dd3d();
t_110 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_107.clone(), t_108, t_109);
t_111 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_110)) };
r_136 = Tstd_Tuple2_3701589a { f_0: t_111, f_1: x_107 };
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
let mut v_112: Tstrata_types_Timestamp;
v_112 = __f0.clone();
r_136 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_o8(r_100, v_112);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_136.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_256 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_o9(r_136, x_28, v_27, v_19, a1);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_254: Tstrata_types_DomainError;
let mut t_255: Tstrata_types_Result_a3dd50c8;
v_254 = __f0.clone();
t_255 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_254)) };
r_256 = Tstd_Tuple2_a1f209cb { f_0: t_255, f_1: r_136.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_259 = r_256;
return r_259;
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_o8(mut r_100: Tstd_Tuple2_3701589a, mut v_112: Tstrata_types_Timestamp) -> Tstd_Tuple2_3701589a {
let mut t_113: Tstrata_types_Context;
let mut t_114: i64;
let mut t_115: Big;
let mut t_116: Big;
let mut t_117: u8;
let mut r_135: Tstd_Tuple2_3701589a;
let mut r_136: Tstd_Tuple2_3701589a;
t_113 = r_100.f_1.f_1.clone();
t_114 = t_113.f_3.f_0;
t_115 = __nm_bofs(((t_114) as i128));
t_116 = __nm_bofs(((v_112.f_0) as i128));
t_117 = __nm_blt(t_115, t_116);
if (t_117) != 0 {
let mut t_118: Tstrata_types_Result_bf6b37d9;
let mut t_119: Arc<Vec<Tstrata_types_Check>>;
let mut t_120: Arc<String>;
let mut t_121: Arc<String>;
let mut t_122: Tstrata_types_Check;
let mut t_123: Arc<Vec<Tstrata_types_Check>>;
let mut t_124: Tstrata_kernel_transition_Draft;
t_118 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k4b0325c0();
t_119 = r_100.f_1.f_6.clone();
t_120 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k6b6163f8();
t_121 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_kc5f98e30();
t_122 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_120, t_121);
t_123 = { let mut __t = t_119; let __v = t_122; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
t_124 = Tstrata_kernel_transition_Draft { f_6: t_123, ..r_100.f_1 };
r_135 = Tstd_Tuple2_3701589a { f_0: t_118, f_1: t_124 };
} else {
let mut t_125: Arc<Vec<Tstrata_types_Check>>;
let mut t_126: Arc<String>;
let mut t_127: Arc<String>;
let mut t_128: Tstrata_types_Check;
let mut t_129: Arc<Vec<Tstrata_types_Check>>;
let mut x_130: Tstrata_kernel_transition_Draft;
let mut t_131: Tstrata_types_ErrorKind;
let mut t_132: Arc<String>;
let mut t_133: Tstrata_types_DomainError;
let mut t_134: Tstrata_types_Result_bf6b37d9;
t_125 = r_100.f_1.f_6.clone();
t_126 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k6b6163f8();
t_127 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k0a11dd3d();
t_128 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_126, t_127);
t_129 = { let mut __t = t_125; let __v = t_128; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
x_130 = Tstrata_kernel_transition_Draft { f_6: t_129, ..r_100.f_1 };
t_131 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k37158ce2();
t_132 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k0a11dd3d();
t_133 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_130.clone(), t_131, t_132);
t_134 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_133)) };
r_135 = Tstd_Tuple2_3701589a { f_0: t_134, f_1: x_130 };
}
r_136 = r_135;
return r_136;
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u_o9(mut r_136: Tstd_Tuple2_3701589a, mut x_28: Tstrata_types_Principal, mut v_27: Tstrata_types_InvitationDef, mut v_19: Tstrata_types_PrincipalId, mut a1: Tstrata_types_InvitationId) -> Tstd_Tuple2_a1f209cb {
let mut t_138: Tstrata_types_TenantState;
let mut t_139: Tstrata_types_TenantState;
let mut t_140: Tstrata_types_Context;
let mut t_141: Tstrata_types_Action;
let mut t_142: Tstrata_types_Resource;
let mut t_143: Tstrata_kernel_rules_Subject;
let mut t_144: Tstd_Option_af2ab5ca;
let mut t_145: Tstd_Tuple2_2c640bef;
let mut r_157: Tstd_Tuple2_3701589a;
let mut r_253: Tstd_Tuple2_a1f209cb;
let mut r_256: Tstd_Tuple2_a1f209cb;
t_138 = r_136.f_1.f_0.clone();
t_139 = r_136.f_1.f_0.clone();
t_140 = r_136.f_1.f_1.clone();
t_141 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_kbf8ea377();
t_142 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_kc1c078c1();
t_143 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_kae67fdaa();
t_144 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k2cd50f74();
t_145 = k_strata_kernel_rules_authorize_6067ffab_u(t_138, t_139.f_5, x_28.clone(), t_140.f_3, t_141, t_142, t_143, t_144);
if (t_145.f_0) != 0 {
let mut t_146: Tstrata_types_Result_bf6b37d9;
t_146 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k4b0325c0();
r_157 = Tstd_Tuple2_3701589a { f_0: t_146, f_1: r_136.f_1 };
} else {
let mut t_147: Arc<Vec<Tstrata_types_Check>>;
let mut t_148: Arc<String>;
let mut t_149: Arc<String>;
let mut t_150: Tstrata_types_Check;
let mut t_151: Arc<Vec<Tstrata_types_Check>>;
let mut x_152: Tstrata_kernel_transition_Draft;
let mut t_153: Tstrata_types_ErrorKind;
let mut t_154: Arc<String>;
let mut t_155: Tstrata_types_DomainError;
let mut t_156: Tstrata_types_Result_bf6b37d9;
t_147 = r_136.f_1.f_6.clone();
t_148 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k3622a856();
t_149 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k3f180f30();
t_150 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_148, t_149);
t_151 = { let mut __t = t_147; let __v = t_150; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
x_152 = Tstrata_kernel_transition_Draft { f_6: t_151, ..r_136.f_1 };
t_153 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_kd0068ee3();
t_154 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k16f4cf2e();
t_155 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_152.clone(), t_153, t_154);
t_156 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_155)) };
r_157 = Tstd_Tuple2_3701589a { f_0: t_156, f_1: x_152 };
}
{ let __nm_s = r_157.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_253 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_o10(v_27, r_157, x_28, v_19, a1);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_251: Tstrata_types_DomainError;
let mut t_252: Tstrata_types_Result_a3dd50c8;
v_251 = __f0.clone();
t_252 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_251)) };
r_253 = Tstd_Tuple2_a1f209cb { f_0: t_252, f_1: r_157.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_256 = r_253;
return r_256;
}

pub fn k_strata_kernel_transition_revoke_invitati_de52533c_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_InvitationId) -> Tstd_Tuple2_a1f209cb {
let mut t_0: Tstrata_types_Action;
let mut t_1: Tstrata_types_Resource;
let mut t_2: Tstrata_kernel_rules_Subject;
let mut t_3: Tstd_Tuple2_3701589a;
let mut r_60: Tstd_Tuple2_a1f209cb;
t_0 = k_strata_kernel_transition_revoke_invitati_de52533c_u_k844fb45d();
t_1 = k_strata_kernel_transition_revoke_invitati_de52533c_u_ka655b08a();
t_2 = k_strata_kernel_transition_revoke_invitati_de52533c_u_k73ebe6af();
t_3 = k_strata_kernel_transition_Draft_require_932cbb15_u(a0, t_0, t_1, t_2);
{ let __nm_s = t_3.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_5: Tstrata_types_Context;
let mut r_57: Tstd_Tuple2_a1f209cb;
t_5 = t_3.f_1.f_1.clone();
{ let __nm_s = t_5.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_14: Tstrata_types_PrincipalId;
let mut t_15: Tstrata_types_TenantState;
let mut x_16: Tstd_Option_03224bf2;
let mut r_56: Tstd_Tuple2_a1f209cb;
v_14 = __f0;
t_15 = t_3.f_1.f_0.clone();
x_16 = k_strata_kernel_schema_TenantSchema_invita_4d0bd579_u(t_15.f_5, a1.clone());
{ let __nm_s = x_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_03224bf2::C0 => {
let mut t_17: Tstrata_types_ErrorKind;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Tstrata_types_DomainError;
let mut t_21: Tstrata_types_Result_a3dd50c8;
t_17 = k_strata_kernel_transition_revoke_invitati_de52533c_u_kece13fb7();
t_18 = k_strata_kernel_transition_revoke_invitati_de52533c_u_k825de0bc();
t_19 = __nm_cat(t_18, &*{a1.f_0});
t_20 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_17, t_19);
t_21 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_20)) };
r_56 = Tstd_Tuple2_a1f209cb { f_0: t_21, f_1: t_3.f_1 };
}
__nm_Tstd_Option_03224bf2::C1(__f0) => {
let mut v_22: Tstrata_types_InvitationDef;
let mut r_24: u8;
let mut r_55: Tstd_Tuple2_a1f209cb;
v_22 = __f0;
{ let __nm_s = v_22.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_24 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
r_24 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_24) != 0 {
let mut t_25: Tstrata_types_ErrorKind;
let mut t_26: Arc<String>;
let mut t_27: Tstrata_types_DomainError;
let mut t_28: Tstrata_types_Result_a3dd50c8;
t_25 = k_strata_kernel_transition_revoke_invitati_de52533c_u_kece13fb7();
t_26 = k_strata_kernel_transition_revoke_invitati_de52533c_u_k2de1c076();
t_27 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_25, t_26);
t_28 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_27)) };
r_55 = Tstd_Tuple2_a1f209cb { f_0: t_28, f_1: t_3.f_1 };
} else {
let mut r_30: u8;
let mut r_54: Tstd_Tuple2_a1f209cb;
{ let __nm_s = v_22.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_30 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
r_30 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_30) != 0 {
let mut t_31: Tstrata_types_ErrorKind;
let mut t_32: Arc<String>;
let mut t_33: Tstrata_types_DomainError;
let mut t_34: Tstrata_types_Result_a3dd50c8;
t_31 = k_strata_kernel_transition_revoke_invitati_de52533c_u_kece13fb7();
t_32 = k_strata_kernel_transition_revoke_invitati_de52533c_u_ke7c60874();
t_33 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_31, t_32);
t_34 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_33)) };
r_54 = Tstd_Tuple2_a1f209cb { f_0: t_34, f_1: t_3.f_1 };
} else {
let mut t_35: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_36: Tstd_Tuple2_3701589a;
let mut r_53: Tstd_Tuple2_a1f209cb;
t_35 = k_std_set_elements_7ed4fff1(v_22.f_2);
t_36 = k_strata_kernel_transition_require_conferr_c2af8fb6_u(t_3.f_1, t_35);
{ let __nm_s = t_36.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_38: Tstrata_types_TenantState;
let mut x_39: Tstrata_types_TenantSchema;
let mut x_40: Tstd_Option_03224bf2;
let mut r_44: Tstrata_types_TenantSchema;
let mut x_45: Tstrata_types_TenantSchema;
let mut t_46: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_47: Tstrata_types_DeltaOp;
let mut t_48: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut x_49: Tstrata_kernel_transition_Draft;
let mut t_50: Tstrata_types_Result_a3dd50c8;
t_38 = t_36.f_1.f_0.clone();
x_39 = t_38.f_5;
x_40 = k_strata_kernel_schema_TenantSchema_invita_d937a4e4_u(x_39.clone(), a1.clone());
{ let __nm_s = x_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_03224bf2::C0 => {
r_44 = x_39;
}
__nm_Tstd_Option_03224bf2::C1(__f0) => {
let mut v_41: Tstrata_types_InvitationDef;
let mut t_42: Tstd_Option_1e1b3699;
let mut t_43: Tstrata_types_InvitationDef;
v_41 = __f0;
t_42 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_14)) };
t_43 = Tstrata_types_InvitationDef { f_0: v_41.f_0, f_1: v_41.f_1, f_2: v_41.f_2, f_3: v_41.f_3, f_4: v_41.f_4, f_5: v_41.f_5, f_6: t_42 };
r_44 = k_strata_kernel_schema_TenantSchema_invita_241ceb39_u(x_39, a1, t_43);
}
_ => {
__nm_trap();
}
}
}
x_45 = r_44;
t_46 = t_36.f_1.f_3.clone();
t_47 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(x_45)) };
t_48 = { let mut __t = t_46; let __v = t_47; __nm_push("strata.kernel.transition.revoke_invitation", &mut __t, __v); __t };
x_49 = Tstrata_kernel_transition_Draft { f_3: t_48, ..t_36.f_1 };
t_50 = k_strata_kernel_transition_revoke_invitati_de52533c_u_k3c4c3c98();
r_53 = Tstd_Tuple2_a1f209cb { f_0: t_50, f_1: x_49 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_51: Tstrata_types_DomainError;
let mut t_52: Tstrata_types_Result_a3dd50c8;
v_51 = __f0;
t_52 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_51)) };
r_53 = Tstd_Tuple2_a1f209cb { f_0: t_52, f_1: t_36.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_54 = r_53;
}
r_55 = r_54;
}
r_56 = r_55;
}
_ => {
__nm_trap();
}
}
}
r_57 = r_56;
}
_ => {
let mut t_6: Tstrata_types_ErrorKind;
let mut t_7: Arc<String>;
let mut t_8: Tstrata_types_DomainError;
let mut t_9: Tstrata_types_Result_a3dd50c8;
t_6 = k_strata_kernel_transition_revoke_invitati_de52533c_u_kece13fb7();
t_7 = k_strata_kernel_transition_revoke_invitati_de52533c_u_ke7cc5f55();
t_8 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_6, t_7);
t_9 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_8)) };
r_57 = Tstd_Tuple2_a1f209cb { f_0: t_9, f_1: t_3.f_1 };
}
}
}
r_60 = r_57;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_58: Tstrata_types_DomainError;
let mut t_59: Tstrata_types_Result_a3dd50c8;
v_58 = __f0;
t_59 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_58)) };
r_60 = Tstd_Tuple2_a1f209cb { f_0: t_59, f_1: t_3.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_60;
}

fn k_strata_kernel_transition_revoke_invitati_de52533c_u_k2de1c076__nm_init() -> Arc<String> {
return Arc::new(String::from("the invitation was already redeemed"));
}

pub fn k_strata_kernel_transition_revoke_invitati_de52533c_u_k2de1c076() -> Arc<String> { __nm_konst(15915598565143159989u64, "k_strata_kernel_transition_revoke_invitati_de52533c_u_k2de1c076", k_strata_kernel_transition_revoke_invitati_de52533c_u_k2de1c076__nm_init) }

fn k_strata_kernel_transition_revoke_invitati_de52533c_u_k3c4c3c98__nm_init() -> Tstrata_types_Result_a3dd50c8 {
let mut t_0: Tstrata_types_Output;
t_0 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C2) };
return Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_0)) };
}

pub fn k_strata_kernel_transition_revoke_invitati_de52533c_u_k3c4c3c98() -> Tstrata_types_Result_a3dd50c8 { __nm_konst(4748245252554786551u64, "k_strata_kernel_transition_revoke_invitati_de52533c_u_k3c4c3c98", k_strata_kernel_transition_revoke_invitati_de52533c_u_k3c4c3c98__nm_init) }

fn k_strata_kernel_transition_revoke_invitati_de52533c_u_k73ebe6af__nm_init() -> Tstrata_kernel_rules_Subject {
let mut t_0: Tstd_Option_f8e46209;
let mut t_1: Tstd_Option_f8e46209;
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_1 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
return Tstrata_kernel_rules_Subject { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_transition_revoke_invitati_de52533c_u_k73ebe6af() -> Tstrata_kernel_rules_Subject { __nm_konst(7154365108971591381u64, "k_strata_kernel_transition_revoke_invitati_de52533c_u_k73ebe6af", k_strata_kernel_transition_revoke_invitati_de52533c_u_k73ebe6af__nm_init) }

fn k_strata_kernel_transition_revoke_invitati_de52533c_u_k825de0bc__nm_init() -> Arc<String> {
return Arc::new(String::from("no invitation "));
}

pub fn k_strata_kernel_transition_revoke_invitati_de52533c_u_k825de0bc() -> Arc<String> { __nm_konst(6776319686875338238u64, "k_strata_kernel_transition_revoke_invitati_de52533c_u_k825de0bc", k_strata_kernel_transition_revoke_invitati_de52533c_u_k825de0bc__nm_init) }

fn k_strata_kernel_transition_revoke_invitati_de52533c_u_k844fb45d__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C4) };
}

pub fn k_strata_kernel_transition_revoke_invitati_de52533c_u_k844fb45d() -> Tstrata_types_Action { __nm_konst(1799348376691540902u64, "k_strata_kernel_transition_revoke_invitati_de52533c_u_k844fb45d", k_strata_kernel_transition_revoke_invitati_de52533c_u_k844fb45d__nm_init) }

fn k_strata_kernel_transition_revoke_invitati_de52533c_u_ka655b08a__nm_init() -> Tstrata_types_Resource {
return Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C3) };
}

pub fn k_strata_kernel_transition_revoke_invitati_de52533c_u_ka655b08a() -> Tstrata_types_Resource { __nm_konst(9070207538664997747u64, "k_strata_kernel_transition_revoke_invitati_de52533c_u_ka655b08a", k_strata_kernel_transition_revoke_invitati_de52533c_u_ka655b08a__nm_init) }

fn k_strata_kernel_transition_revoke_invitati_de52533c_u_ke7c60874__nm_init() -> Arc<String> {
return Arc::new(String::from("the invitation was already revoked"));
}

pub fn k_strata_kernel_transition_revoke_invitati_de52533c_u_ke7c60874() -> Arc<String> { __nm_konst(9754214571839743279u64, "k_strata_kernel_transition_revoke_invitati_de52533c_u_ke7c60874", k_strata_kernel_transition_revoke_invitati_de52533c_u_ke7c60874__nm_init) }

fn k_strata_kernel_transition_revoke_invitati_de52533c_u_ke7cc5f55__nm_init() -> Arc<String> {
return Arc::new(String::from("a person revokes an invitation"));
}

pub fn k_strata_kernel_transition_revoke_invitati_de52533c_u_ke7cc5f55() -> Arc<String> { __nm_konst(6435397147098225594u64, "k_strata_kernel_transition_revoke_invitati_de52533c_u_ke7cc5f55", k_strata_kernel_transition_revoke_invitati_de52533c_u_ke7cc5f55__nm_init) }

fn k_strata_kernel_transition_revoke_invitati_de52533c_u_kece13fb7__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_transition_revoke_invitati_de52533c_u_kece13fb7() -> Tstrata_types_ErrorKind { __nm_konst(8914968387993813639u64, "k_strata_kernel_transition_revoke_invitati_de52533c_u_kece13fb7", k_strata_kernel_transition_revoke_invitati_de52533c_u_kece13fb7__nm_init) }

pub fn k_strata_kernel_transition_stored_92b5147f_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_RecordId, mut a4: Tstrata_types_Action) -> Tstd_Tuple2_53075dca {
let mut t_0: Tstrata_types_Result_0fb4ac60;
let mut r_24: Tstd_Tuple2_53075dca;
t_0 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a1, a2.clone(), a3.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
let mut v_1: Tstd_Option_f8e46209;
let mut r_21: Tstd_Tuple2_53075dca;
v_1 = __f0;
{ let __nm_s = v_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
let mut t_2: Tstrata_types_Resource;
let mut t_3: Tstrata_kernel_rules_Subject;
let mut t_4: Tstd_Tuple2_3701589a;
let mut r_18: Tstd_Tuple2_53075dca;
t_2 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(a2.clone())) };
t_3 = k_strata_kernel_transition_stored_92b5147f_u_k9ae88540();
t_4 = k_strata_kernel_transition_Draft_require_932cbb15_u(a0, a4, t_2, t_3);
{ let __nm_s = t_4.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_6: Tstrata_types_ErrorKind;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Big;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Tstrata_types_DomainError;
let mut t_15: Tstrata_types_Result_41d419d2;
t_6 = k_strata_kernel_transition_stored_92b5147f_u_k35118b17();
t_7 = k_strata_kernel_transition_stored_92b5147f_u_k4cd7272d();
t_8 = k_strata_kernel_transition_stored_92b5147f_u_k092dd7f5();
t_9 = __nm_bofu(((a3.f_0) as u128));
t_10 = __nm_bdec(t_9);
t_11 = __nm_cat(t_8, &*{t_10});
t_12 = __nm_cat(a2.f_0, &*{t_11});
t_13 = __nm_cat(t_7, &*{t_12});
t_14 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_4.f_1.clone(), t_6, t_13);
t_15 = Tstrata_types_Result_41d419d2 { v: Arc::new(__nm_Tstrata_types_Result_41d419d2::C1(t_14)) };
r_18 = Tstd_Tuple2_53075dca { f_0: t_15, f_1: t_4.f_1 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_16: Tstrata_types_DomainError;
let mut t_17: Tstrata_types_Result_41d419d2;
v_16 = __f0;
t_17 = Tstrata_types_Result_41d419d2 { v: Arc::new(__nm_Tstrata_types_Result_41d419d2::C1(v_16)) };
r_18 = Tstd_Tuple2_53075dca { f_0: t_17, f_1: t_4.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_18;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_19: Tstrata_types_Record;
let mut t_20: Tstrata_types_Result_41d419d2;
v_19 = __f0;
t_20 = Tstrata_types_Result_41d419d2 { v: Arc::new(__nm_Tstrata_types_Result_41d419d2::C0(v_19)) };
r_21 = Tstd_Tuple2_53075dca { f_0: t_20, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_24 = r_21;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
let mut v_22: Tstrata_types_DomainError;
let mut t_23: Tstrata_types_Result_41d419d2;
v_22 = __f0;
t_23 = Tstrata_types_Result_41d419d2 { v: Arc::new(__nm_Tstrata_types_Result_41d419d2::C1(v_22)) };
r_24 = Tstd_Tuple2_53075dca { f_0: t_23, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_24;
}

fn k_strata_kernel_transition_stored_92b5147f_u_k092dd7f5__nm_init() -> Arc<String> {
return Arc::new(String::from(" "));
}

pub fn k_strata_kernel_transition_stored_92b5147f_u_k092dd7f5() -> Arc<String> { __nm_konst(1990380777950780477u64, "k_strata_kernel_transition_stored_92b5147f_u_k092dd7f5", k_strata_kernel_transition_stored_92b5147f_u_k092dd7f5__nm_init) }

fn k_strata_kernel_transition_stored_92b5147f_u_k35118b17__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
}

pub fn k_strata_kernel_transition_stored_92b5147f_u_k35118b17() -> Tstrata_types_ErrorKind { __nm_konst(1504346432386198678u64, "k_strata_kernel_transition_stored_92b5147f_u_k35118b17", k_strata_kernel_transition_stored_92b5147f_u_k35118b17__nm_init) }

fn k_strata_kernel_transition_stored_92b5147f_u_k4cd7272d__nm_init() -> Arc<String> {
return Arc::new(String::from("no "));
}

pub fn k_strata_kernel_transition_stored_92b5147f_u_k4cd7272d() -> Arc<String> { __nm_konst(1496534561129896612u64, "k_strata_kernel_transition_stored_92b5147f_u_k4cd7272d", k_strata_kernel_transition_stored_92b5147f_u_k4cd7272d__nm_init) }

fn k_strata_kernel_transition_stored_92b5147f_u_k9ae88540__nm_init() -> Tstrata_kernel_rules_Subject {
let mut t_0: Tstd_Option_f8e46209;
let mut t_1: Tstd_Option_f8e46209;
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_1 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
return Tstrata_kernel_rules_Subject { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_transition_stored_92b5147f_u_k9ae88540() -> Tstrata_kernel_rules_Subject { __nm_konst(8186703438852470020u64, "k_strata_kernel_transition_stored_92b5147f_u_k9ae88540", k_strata_kernel_transition_stored_92b5147f_u_k9ae88540__nm_init) }

pub fn k_strata_kernel_transition_team_member_9506b316_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_TeamId, mut a2: Tstrata_types_PrincipalId, mut a3: u8) -> Tstd_Tuple2_a1f209cb {
let mut t_0: Tstrata_types_Action;
let mut t_1: Tstrata_types_Resource;
let mut t_2: Tstrata_kernel_rules_Subject;
let mut t_3: Tstd_Tuple2_3701589a;
let mut r_71: Tstd_Tuple2_a1f209cb;
t_0 = k_strata_kernel_transition_team_member_9506b316_u_k99cf1bdc();
t_1 = k_strata_kernel_transition_team_member_9506b316_u_kc51164b3();
t_2 = k_strata_kernel_transition_team_member_9506b316_u_kf05fa2c9();
t_3 = k_strata_kernel_transition_Draft_require_932cbb15_u(a0, t_0, t_1, t_2);
{ let __nm_s = t_3.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_5: Tstrata_types_Result_1c10e43d;
let mut r_68: Tstd_Tuple2_a1f209cb;
t_5 = k_strata_kernel_transition_team_of_9e81689b_u(t_3.f_1.clone(), a1);
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c10e43d::C0(__f0) => {
let mut v_6: Tstrata_types_TeamDef;
let mut t_7: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_8: Tstd_Tuple2_3701589a;
let mut r_65: Tstd_Tuple2_a1f209cb;
v_6 = __f0;
t_7 = k_std_set_elements_7ed4fff1(v_6.f_3.clone());
t_8 = k_strata_kernel_transition_require_conferr_c2af8fb6_u(t_3.f_1, t_7);
{ let __nm_s = t_8.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut r_12: Tstd_Set_129b97bf;
let mut x_13: Tstd_Set_129b97bf;
let mut x_14: Tstrata_types_TeamDef;
let mut t_15: Tstrata_types_TenantState;
let mut x_16: Tstrata_types_TenantSchema;
let mut x_17: Tstrata_types_TenantSchema;
let mut r_62: Tstd_Tuple2_a1f209cb;
if (a3) != 0 {
let mut t_10: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
t_10 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
r_12 = k_std_set_insert_76d61f50_u(t_10, v_6.f_2, a2.clone());
} else {
let mut t_11: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
t_11 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
r_12 = k_std_set_remove_f37f5f55_u(t_11, v_6.f_2, a2.clone());
}
x_13 = r_12;
x_14 = Tstrata_types_TeamDef { f_0: v_6.f_0, f_1: v_6.f_1, f_2: x_13, f_3: v_6.f_3 };
t_15 = t_8.f_1.f_0.clone();
x_16 = t_15.f_5;
x_17 = k_strata_kernel_schema_TenantSchema_put_te_b4ec7810_u(x_16.clone(), x_14.clone());
if (a3) != 0 {
let mut t_18: Tstrata_types_TenantState;
let mut t_19: Tstrata_types_Result_bf6b37d9;
let mut r_39: Tstd_Tuple2_a1f209cb;
t_18 = t_8.f_1.f_0.clone();
t_19 = k_strata_kernel_transition_require_duties__361bdafa_u(t_8.f_1.clone(), t_18.f_6, x_17.clone());
{ let __nm_s = t_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_21: Tstrata_types_TenantState;
let mut x_22: Tstd_Set_a4e5261e;
let mut r_33: Tstrata_kernel_transition_Draft;
let mut x_34: Tstrata_kernel_transition_Draft;
let mut x_35: Tstrata_kernel_transition_Draft;
let mut t_36: Tstrata_types_Result_a3dd50c8;
t_21 = t_8.f_1.f_0.clone();
x_22 = k_strata_kernel_rules_assigned_roles_a8e09eeb_u(t_21.f_6, x_17, a2.clone());
if (a3) != 0 {
r_33 = t_8.f_1;
} else {
let mut t_23: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_24: Tstrata_types_EventBody;
let mut t_25: Arc<Vec<Tstrata_types_EventBody>>;
let mut x_26: Tstrata_kernel_transition_Draft;
let mut t_27: Big;
let mut t_28: Big;
let mut t_29: u8;
let mut r_32: Tstrata_kernel_transition_Draft;
t_23 = t_8.f_1.f_4.clone();
t_24 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C2(a2.clone(), x_22.clone())) };
t_25 = { let mut __t = t_23; let __v = t_24; __nm_push("strata.kernel.transition.team_member", &mut __t, __v); __t };
x_26 = Tstrata_kernel_transition_Draft { f_4: t_25, ..t_8.f_1 };
t_27 = k_std_set_size_906a4d9b(x_22);
t_28 = Big::S(0i64);
t_29 = __nm_beq(t_27, t_28);
if (t_29) != 0 {
let mut t_30: Tstrata_types_Effect;
let mut t_31: Arc<Vec<Tstrata_types_Effect>>;
t_30 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C1(a2)) };
t_31 = { let mut __t = x_26.f_5; let __v = t_30; __nm_push("strata.kernel.transition.team_member", &mut __t, __v); __t };
r_32 = Tstrata_kernel_transition_Draft { f_0: x_26.f_0, f_1: x_26.f_1, f_2: x_26.f_2, f_3: x_26.f_3, f_4: x_26.f_4, f_5: t_31, f_6: x_26.f_6, f_7: x_26.f_7 };
} else {
r_32 = x_26;
}
r_33 = r_32;
}
x_34 = r_33;
x_35 = k_strata_kernel_transition_put_team_8d487d2d_u(x_34, x_16, x_14);
t_36 = k_strata_kernel_transition_team_member_9506b316_u_kcb7ee0f1();
r_39 = Tstd_Tuple2_a1f209cb { f_0: t_36, f_1: x_35 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_37: Tstrata_types_DomainError;
let mut t_38: Tstrata_types_Result_a3dd50c8;
v_37 = __f0;
t_38 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_37)) };
r_39 = Tstd_Tuple2_a1f209cb { f_0: t_38, f_1: t_8.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_62 = r_39;
} else {
let mut t_40: Tstrata_types_TenantState;
let mut t_41: Tstrata_types_Result_bf6b37d9;
let mut r_61: Tstd_Tuple2_a1f209cb;
t_40 = t_8.f_1.f_0.clone();
t_41 = k_strata_kernel_transition_require_an_owne_0cfe2d36_u(t_8.f_1.clone(), t_40.f_6, x_17.clone());
{ let __nm_s = t_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_43: Tstrata_types_TenantState;
let mut x_44: Tstd_Set_a4e5261e;
let mut r_55: Tstrata_kernel_transition_Draft;
let mut x_56: Tstrata_kernel_transition_Draft;
let mut x_57: Tstrata_kernel_transition_Draft;
let mut t_58: Tstrata_types_Result_a3dd50c8;
t_43 = t_8.f_1.f_0.clone();
x_44 = k_strata_kernel_rules_assigned_roles_a8e09eeb_u(t_43.f_6, x_17, a2.clone());
if (a3) != 0 {
r_55 = t_8.f_1;
} else {
let mut t_45: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_46: Tstrata_types_EventBody;
let mut t_47: Arc<Vec<Tstrata_types_EventBody>>;
let mut x_48: Tstrata_kernel_transition_Draft;
let mut t_49: Big;
let mut t_50: Big;
let mut t_51: u8;
let mut r_54: Tstrata_kernel_transition_Draft;
t_45 = t_8.f_1.f_4.clone();
t_46 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C2(a2.clone(), x_44.clone())) };
t_47 = { let mut __t = t_45; let __v = t_46; __nm_push("strata.kernel.transition.team_member", &mut __t, __v); __t };
x_48 = Tstrata_kernel_transition_Draft { f_4: t_47, ..t_8.f_1 };
t_49 = k_std_set_size_906a4d9b(x_44);
t_50 = Big::S(0i64);
t_51 = __nm_beq(t_49, t_50);
if (t_51) != 0 {
let mut t_52: Tstrata_types_Effect;
let mut t_53: Arc<Vec<Tstrata_types_Effect>>;
t_52 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C1(a2)) };
t_53 = { let mut __t = x_48.f_5; let __v = t_52; __nm_push("strata.kernel.transition.team_member", &mut __t, __v); __t };
r_54 = Tstrata_kernel_transition_Draft { f_0: x_48.f_0, f_1: x_48.f_1, f_2: x_48.f_2, f_3: x_48.f_3, f_4: x_48.f_4, f_5: t_53, f_6: x_48.f_6, f_7: x_48.f_7 };
} else {
r_54 = x_48;
}
r_55 = r_54;
}
x_56 = r_55;
x_57 = k_strata_kernel_transition_put_team_8d487d2d_u(x_56, x_16, x_14);
t_58 = k_strata_kernel_transition_team_member_9506b316_u_kcb7ee0f1();
r_61 = Tstd_Tuple2_a1f209cb { f_0: t_58, f_1: x_57 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_59: Tstrata_types_DomainError;
let mut t_60: Tstrata_types_Result_a3dd50c8;
v_59 = __f0;
t_60 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_59)) };
r_61 = Tstd_Tuple2_a1f209cb { f_0: t_60, f_1: t_8.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_62 = r_61;
}
r_65 = r_62;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_63: Tstrata_types_DomainError;
let mut t_64: Tstrata_types_Result_a3dd50c8;
v_63 = __f0;
t_64 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_63)) };
r_65 = Tstd_Tuple2_a1f209cb { f_0: t_64, f_1: t_8.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_68 = r_65;
}
__nm_Tstrata_types_Result_1c10e43d::C1(__f0) => {
let mut v_66: Tstrata_types_DomainError;
let mut t_67: Tstrata_types_Result_a3dd50c8;
v_66 = __f0;
t_67 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_66)) };
r_68 = Tstd_Tuple2_a1f209cb { f_0: t_67, f_1: t_3.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_71 = r_68;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_69: Tstrata_types_DomainError;
let mut t_70: Tstrata_types_Result_a3dd50c8;
v_69 = __f0;
t_70 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_69)) };
r_71 = Tstd_Tuple2_a1f209cb { f_0: t_70, f_1: t_3.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_71;
}

fn k_strata_kernel_transition_team_member_9506b316_u_k99cf1bdc__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C4) };
}

pub fn k_strata_kernel_transition_team_member_9506b316_u_k99cf1bdc() -> Tstrata_types_Action { __nm_konst(16951299823714707276u64, "k_strata_kernel_transition_team_member_9506b316_u_k99cf1bdc", k_strata_kernel_transition_team_member_9506b316_u_k99cf1bdc__nm_init) }

fn k_strata_kernel_transition_team_member_9506b316_u_kc51164b3__nm_init() -> Tstrata_types_Resource {
return Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C3) };
}

pub fn k_strata_kernel_transition_team_member_9506b316_u_kc51164b3() -> Tstrata_types_Resource { __nm_konst(7223934439885146766u64, "k_strata_kernel_transition_team_member_9506b316_u_kc51164b3", k_strata_kernel_transition_team_member_9506b316_u_kc51164b3__nm_init) }

fn k_strata_kernel_transition_team_member_9506b316_u_kcb7ee0f1__nm_init() -> Tstrata_types_Result_a3dd50c8 {
let mut t_0: Tstrata_types_Output;
t_0 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C2) };
return Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_0)) };
}

pub fn k_strata_kernel_transition_team_member_9506b316_u_kcb7ee0f1() -> Tstrata_types_Result_a3dd50c8 { __nm_konst(15754350653652097241u64, "k_strata_kernel_transition_team_member_9506b316_u_kcb7ee0f1", k_strata_kernel_transition_team_member_9506b316_u_kcb7ee0f1__nm_init) }

fn k_strata_kernel_transition_team_member_9506b316_u_kf05fa2c9__nm_init() -> Tstrata_kernel_rules_Subject {
let mut t_0: Tstd_Option_f8e46209;
let mut t_1: Tstd_Option_f8e46209;
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_1 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
return Tstrata_kernel_rules_Subject { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_transition_team_member_9506b316_u_kf05fa2c9() -> Tstrata_kernel_rules_Subject { __nm_konst(15606761139056161798u64, "k_strata_kernel_transition_team_member_9506b316_u_kf05fa2c9", k_strata_kernel_transition_team_member_9506b316_u_kf05fa2c9__nm_init) }

pub fn k_strata_kernel_transition_team_of_9e81689b_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_TeamId) -> Tstrata_types_Result_1c10e43d {
let mut t_0: Tstrata_types_TenantSchema;
let mut t_1: Tstd_Option_f234e490;
let mut r_7: Tstrata_types_Result_1c10e43d;
t_0 = a0.f_0.f_5.clone();
t_1 = k_strata_kernel_schema_TenantSchema_team_03cda6cd_u(t_0, a1.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f234e490::C0 => {
let mut t_2: Tstrata_types_ErrorKind;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Tstrata_types_DomainError;
t_2 = k_strata_kernel_transition_team_of_9e81689b_u_k1403807c();
t_3 = k_strata_kernel_transition_team_of_9e81689b_u_k05c1620a();
t_4 = __nm_cat(t_3, &*{a1.f_0});
t_5 = k_strata_kernel_transition_Draft_reject_11a534ca_u(a0, t_2, t_4);
r_7 = Tstrata_types_Result_1c10e43d { v: Arc::new(__nm_Tstrata_types_Result_1c10e43d::C1(t_5)) };
}
__nm_Tstd_Option_f234e490::C1(__f0) => {
let mut v_6: Tstrata_types_TeamDef;
v_6 = __f0;
r_7 = Tstrata_types_Result_1c10e43d { v: Arc::new(__nm_Tstrata_types_Result_1c10e43d::C0(v_6)) };
}
_ => {
__nm_trap();
}
}
}
return r_7;
}

fn k_strata_kernel_transition_team_of_9e81689b_u_k05c1620a__nm_init() -> Arc<String> {
return Arc::new(String::from("no team "));
}

pub fn k_strata_kernel_transition_team_of_9e81689b_u_k05c1620a() -> Arc<String> { __nm_konst(4437791297414639633u64, "k_strata_kernel_transition_team_of_9e81689b_u_k05c1620a", k_strata_kernel_transition_team_of_9e81689b_u_k05c1620a__nm_init) }

fn k_strata_kernel_transition_team_of_9e81689b_u_k1403807c__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_transition_team_of_9e81689b_u_k1403807c() -> Tstrata_types_ErrorKind { __nm_konst(13224611809030156635u64, "k_strata_kernel_transition_team_of_9e81689b_u_k1403807c", k_strata_kernel_transition_team_of_9e81689b_u_k1403807c__nm_init) }

pub fn k_strata_kernel_transition_team_principal_7f05087d(mut a0: Tstrata_types_TeamId) -> Tstrata_types_PrincipalId {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
t_0 = k_strata_kernel_transition_team_principal_7f05087d_kc693b011();
t_1 = __nm_cat(t_0, &*{a0.f_0});
return Tstrata_types_PrincipalId { f_0: t_1 };
}

fn k_strata_kernel_transition_team_principal_7f05087d_kc693b011__nm_init() -> Arc<String> {
return Arc::new(String::from("team:"));
}

pub fn k_strata_kernel_transition_team_principal_7f05087d_kc693b011() -> Arc<String> { __nm_konst(18222970134993084341u64, "k_strata_kernel_transition_team_principal_7f05087d_kc693b011", k_strata_kernel_transition_team_principal_7f05087d_kc693b011__nm_init) }

pub fn k_strata_kernel_transition_team_role_b7431923_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_TeamId, mut a2: Tstrata_types_RoleId, mut a3: u8) -> Tstd_Tuple2_a1f209cb {
let mut t_0: Tstrata_types_Action;
let mut t_1: Tstrata_types_Resource;
let mut t_2: Tstrata_kernel_rules_Subject;
let mut t_3: Tstd_Tuple2_3701589a;
let mut r_113: Tstd_Tuple2_a1f209cb;
t_0 = k_strata_kernel_transition_team_role_b7431923_u_ke18236d0();
t_1 = k_strata_kernel_transition_team_role_b7431923_u_k32dbaeac();
t_2 = k_strata_kernel_transition_team_role_b7431923_u_k2e53e5ce();
t_3 = k_strata_kernel_transition_Draft_require_932cbb15_u(a0, t_0, t_1, t_2);
{ let __nm_s = t_3.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_113 = k_strata_kernel_transition_team_role_b7431923_u_o0(t_3, a1, a2, a3);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_111: Tstrata_types_DomainError;
let mut t_112: Tstrata_types_Result_a3dd50c8;
v_111 = __f0.clone();
t_112 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_111)) };
r_113 = Tstd_Tuple2_a1f209cb { f_0: t_112, f_1: t_3.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_113;
}

fn k_strata_kernel_transition_team_role_b7431923_u_k2e53e5ce__nm_init() -> Tstrata_kernel_rules_Subject {
let mut t_0: Tstd_Option_f8e46209;
let mut t_1: Tstd_Option_f8e46209;
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_1 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
return Tstrata_kernel_rules_Subject { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_transition_team_role_b7431923_u_k2e53e5ce() -> Tstrata_kernel_rules_Subject { __nm_konst(13339601054429849768u64, "k_strata_kernel_transition_team_role_b7431923_u_k2e53e5ce", k_strata_kernel_transition_team_role_b7431923_u_k2e53e5ce__nm_init) }

fn k_strata_kernel_transition_team_role_b7431923_u_k32dbaeac__nm_init() -> Tstrata_types_Resource {
return Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C3) };
}

pub fn k_strata_kernel_transition_team_role_b7431923_u_k32dbaeac() -> Tstrata_types_Resource { __nm_konst(6309182502056007191u64, "k_strata_kernel_transition_team_role_b7431923_u_k32dbaeac", k_strata_kernel_transition_team_role_b7431923_u_k32dbaeac__nm_init) }

fn k_strata_kernel_transition_team_role_b7431923_u_k773522de__nm_init() -> Tstrata_types_Result_a3dd50c8 {
let mut t_0: Tstrata_types_Output;
t_0 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C2) };
return Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_0)) };
}

pub fn k_strata_kernel_transition_team_role_b7431923_u_k773522de() -> Tstrata_types_Result_a3dd50c8 { __nm_konst(3745153787380100839u64, "k_strata_kernel_transition_team_role_b7431923_u_k773522de", k_strata_kernel_transition_team_role_b7431923_u_k773522de__nm_init) }

fn k_strata_kernel_transition_team_role_b7431923_u_k8f7a5200__nm_init() -> Arc<String> {
return Arc::new(String::from("no role "));
}

pub fn k_strata_kernel_transition_team_role_b7431923_u_k8f7a5200() -> Arc<String> { __nm_konst(55298880466416489u64, "k_strata_kernel_transition_team_role_b7431923_u_k8f7a5200", k_strata_kernel_transition_team_role_b7431923_u_k8f7a5200__nm_init) }

fn k_strata_kernel_transition_team_role_b7431923_u_k959332ce__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_transition_team_role_b7431923_u_k959332ce() -> Tstrata_types_ErrorKind { __nm_konst(7683001898918391212u64, "k_strata_kernel_transition_team_role_b7431923_u_k959332ce", k_strata_kernel_transition_team_role_b7431923_u_k959332ce__nm_init) }

fn k_strata_kernel_transition_team_role_b7431923_u_kb3c8966e__nm_init() -> Arc<String> {
return Arc::new(String::from("everyone already holds public"));
}

pub fn k_strata_kernel_transition_team_role_b7431923_u_kb3c8966e() -> Arc<String> { __nm_konst(2714750348716482058u64, "k_strata_kernel_transition_team_role_b7431923_u_kb3c8966e", k_strata_kernel_transition_team_role_b7431923_u_kb3c8966e__nm_init) }

fn k_strata_kernel_transition_team_role_b7431923_u_kb3f4757f__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C7) };
}

pub fn k_strata_kernel_transition_team_role_b7431923_u_kb3f4757f() -> Tstrata_types_ErrorKind { __nm_konst(16562364081491189252u64, "k_strata_kernel_transition_team_role_b7431923_u_kb3f4757f", k_strata_kernel_transition_team_role_b7431923_u_kb3f4757f__nm_init) }

fn k_strata_kernel_transition_team_role_b7431923_u_ke18236d0__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C4) };
}

pub fn k_strata_kernel_transition_team_role_b7431923_u_ke18236d0() -> Tstrata_types_Action { __nm_konst(13954117945507191561u64, "k_strata_kernel_transition_team_role_b7431923_u_ke18236d0", k_strata_kernel_transition_team_role_b7431923_u_ke18236d0__nm_init) }

fn k_strata_kernel_transition_team_role_b7431923_u_ke80288ef__nm_init() -> Arc<Vec<Tstrata_types_RoleId>> {
return Arc::new(Vec::<Tstrata_types_RoleId>::new());
}

pub fn k_strata_kernel_transition_team_role_b7431923_u_ke80288ef() -> Arc<Vec<Tstrata_types_RoleId>> { __nm_konst(3775344333606310817u64, "k_strata_kernel_transition_team_role_b7431923_u_ke80288ef", k_strata_kernel_transition_team_role_b7431923_u_ke80288ef__nm_init) }

pub fn k_strata_kernel_transition_team_role_b7431923_u_o0(mut t_3: Tstd_Tuple2_3701589a, mut a1: Tstrata_types_TeamId, mut a2: Tstrata_types_RoleId, mut a3: u8) -> Tstd_Tuple2_a1f209cb {
let mut t_5: Tstrata_types_Result_1c10e43d;
let mut r_110: Tstd_Tuple2_a1f209cb;
let mut r_113: Tstd_Tuple2_a1f209cb;
t_5 = k_strata_kernel_transition_team_of_9e81689b_u(t_3.f_1.clone(), a1);
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c10e43d::C0(__f0) => {
let mut v_6: Tstrata_types_TeamDef;
v_6 = __f0;
r_110 = k_strata_kernel_transition_team_role_b7431923_u_o1(t_3, a2, v_6, a3);
}
__nm_Tstrata_types_Result_1c10e43d::C1(__f0) => {
let mut v_108: Tstrata_types_DomainError;
let mut t_109: Tstrata_types_Result_a3dd50c8;
v_108 = __f0;
t_109 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_108)) };
r_110 = Tstd_Tuple2_a1f209cb { f_0: t_109, f_1: t_3.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_113 = r_110;
return r_113;
}

pub fn k_strata_kernel_transition_team_role_b7431923_u_o1(mut t_3: Tstd_Tuple2_3701589a, mut a2: Tstrata_types_RoleId, mut v_6: Tstrata_types_TeamDef, mut a3: u8) -> Tstd_Tuple2_a1f209cb {
let mut t_7: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_8: Tstrata_types_TenantState;
let mut t_9: Tstd_Map_d57eb5a3;
let mut t_10: u8;
let mut t_11: u8;
let mut r_107: Tstd_Tuple2_a1f209cb;
let mut r_110: Tstd_Tuple2_a1f209cb;
t_7 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_8 = t_3.f_1.f_0.clone();
t_9 = t_8.f_5.f_2;
t_10 = k_std_map_has_17017063_u(t_7, t_9, a2.clone());
t_11 = ((t_10) ^ (1u8));
if (t_11) != 0 {
let mut t_12: Tstrata_types_ErrorKind;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Tstrata_types_DomainError;
let mut t_16: Tstrata_types_Result_a3dd50c8;
t_12 = k_strata_kernel_transition_team_role_b7431923_u_kb3f4757f();
t_13 = k_strata_kernel_transition_team_role_b7431923_u_k8f7a5200();
t_14 = __nm_cat(t_13, &*{a2.f_0});
t_15 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_12, t_14);
t_16 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_15)) };
r_107 = Tstd_Tuple2_a1f209cb { f_0: t_16, f_1: t_3.f_1 };
} else {
r_107 = k_strata_kernel_transition_team_role_b7431923_u_o2(a2, t_3, v_6, a3);
}
r_110 = r_107;
return r_110;
}

pub fn k_strata_kernel_transition_team_role_b7431923_u_o2(mut a2: Tstrata_types_RoleId, mut t_3: Tstd_Tuple2_3701589a, mut v_6: Tstrata_types_TeamDef, mut a3: u8) -> Tstd_Tuple2_a1f209cb {
let mut t_17: Tstrata_types_RoleId;
let mut t_18: u8;
let mut r_106: Tstd_Tuple2_a1f209cb;
let mut r_107: Tstd_Tuple2_a1f209cb;
t_17 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_18 = k_strata_types_RoleId_eq_72a603d0_u(a2.clone(), t_17);
if (t_18) != 0 {
let mut t_19: Tstrata_types_ErrorKind;
let mut t_20: Arc<String>;
let mut t_21: Tstrata_types_DomainError;
let mut t_22: Tstrata_types_Result_a3dd50c8;
t_19 = k_strata_kernel_transition_team_role_b7431923_u_k959332ce();
t_20 = k_strata_kernel_transition_team_role_b7431923_u_kb3c8966e();
t_21 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_19, t_20);
t_22 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_21)) };
r_106 = Tstd_Tuple2_a1f209cb { f_0: t_22, f_1: t_3.f_1 };
} else {
let mut t_23: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_24: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_25: Tstd_Tuple2_3701589a;
let mut r_105: Tstd_Tuple2_a1f209cb;
t_23 = k_strata_kernel_transition_team_role_b7431923_u_ke80288ef();
t_24 = { let mut __t = t_23; let __v = a2.clone(); __nm_push("strata.kernel.transition.team_role", &mut __t, __v); __t };
t_25 = k_strata_kernel_transition_require_conferr_c2af8fb6_u(t_3.f_1, t_24);
{ let __nm_s = t_25.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut x_27: Tstd_Set_a4e5261e;
let mut r_30: Tstd_Set_a4e5261e;
let mut x_31: Tstd_Set_a4e5261e;
let mut x_32: Tstrata_types_TeamDef;
let mut t_33: Tstrata_types_TenantState;
let mut x_34: Tstrata_types_TenantSchema;
let mut x_35: Tstrata_types_TenantSchema;
let mut r_102: Tstd_Tuple2_a1f209cb;
x_27 = v_6.f_3;
if (a3) != 0 {
let mut t_28: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
t_28 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
r_30 = k_std_set_insert_d807bca6_u(t_28, x_27, a2);
} else {
let mut t_29: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
t_29 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
r_30 = k_std_set_remove_4e204902_u(t_29, x_27, a2);
}
x_31 = r_30;
x_32 = Tstrata_types_TeamDef { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2.clone(), f_3: x_31 };
t_33 = t_25.f_1.f_0.clone();
x_34 = t_33.f_5;
x_35 = k_strata_kernel_schema_TenantSchema_put_te_b4ec7810_u(x_34.clone(), x_32.clone());
if (a3) != 0 {
let mut t_36: Tstrata_types_TenantState;
let mut t_37: Tstrata_types_Result_bf6b37d9;
let mut r_68: Tstd_Tuple2_a1f209cb;
t_36 = t_25.f_1.f_0.clone();
t_37 = k_strata_kernel_transition_require_duties__361bdafa_u(t_25.f_1.clone(), t_36.f_6, x_35.clone());
{ let __nm_s = t_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_39: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_40: Tstrata_kernel_transition_Draft;
let mut t_42: u64;
let mut t_43: u64;
let mut x_63: Tstrata_kernel_transition_Draft;
let mut x_64: Tstrata_kernel_transition_Draft;
let mut t_65: Tstrata_types_Result_a3dd50c8;
t_39 = k_std_set_elements_46e3272e(v_6.f_2);
t_40 = t_25.f_1.clone();
t_42 = 0u64;
t_43 = (t_39.len() as u64);
'l_L_44: loop {
__nm_tick("strata.kernel.transition.team_role");
let mut t_41: Tstrata_types_PrincipalId;
let mut t_45: u8;
let mut t_46: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_47: Tstrata_types_TenantState;
let mut t_48: Tstd_Option_c3522f9c;
let mut r_52: u8;
let mut t_53: Tstd_Map_b4c7e4e8;
let mut t_54: Tstd_Set_a4e5261e;
let mut t_55: Big;
let mut t_56: Big;
let mut t_57: u8;
let mut t_58: u8;
let mut t_59: u8;
let mut r_62: Tstrata_kernel_transition_Draft;
if ((((t_42) >= (t_43)) as u8)) != 0 {
break 'l_L_44;
} else {
}
t_41 = t_39[__nm_ix(t_42)].clone();
t_45 = ((a3) ^ (1u8));
t_46 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_47 = t_25.f_1.f_0.clone();
t_48 = k_std_map_get_30473c54_u(t_46, t_47.f_6, t_41.clone());
{ let __nm_s = t_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c3522f9c::C0 => {
r_52 = 1u8;
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
let mut v_49: Tstd_Set_a4e5261e;
let mut t_50: Big;
let mut t_51: Big;
v_49 = __f0;
t_50 = k_std_set_size_906a4d9b(v_49);
t_51 = Big::S(0i64);
r_52 = __nm_beq(t_50, t_51);
}
_ => {
__nm_trap();
}
}
}
t_53 = k_std_map_empty_de116854();
t_54 = k_strata_kernel_rules_assigned_roles_a8e09eeb_u(t_53, x_35.clone(), t_41.clone());
t_55 = k_std_set_size_906a4d9b(t_54);
t_56 = Big::S(0i64);
t_57 = __nm_beq(t_55, t_56);
t_58 = ((r_52) & (t_57));
t_59 = ((t_45) & (t_58));
if (t_59) != 0 {
let mut t_60: Tstrata_types_Effect;
let mut t_61: Arc<Vec<Tstrata_types_Effect>>;
t_60 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C1(t_41)) };
t_61 = { let mut __t = t_40.f_5; let __v = t_60; __nm_push("strata.kernel.transition.team_role", &mut __t, __v); __t };
r_62 = Tstrata_kernel_transition_Draft { f_0: t_40.f_0, f_1: t_40.f_1, f_2: t_40.f_2, f_3: t_40.f_3, f_4: t_40.f_4, f_5: t_61, f_6: t_40.f_6, f_7: t_40.f_7 };
} else {
r_62 = t_40;
}
t_40 = r_62;
t_42 = (t_42).wrapping_add(1u64);
}
x_63 = t_40;
x_64 = k_strata_kernel_transition_put_team_8d487d2d_u(x_63, x_34, x_32);
t_65 = k_strata_kernel_transition_team_role_b7431923_u_k773522de();
r_68 = Tstd_Tuple2_a1f209cb { f_0: t_65, f_1: x_64 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_66: Tstrata_types_DomainError;
let mut t_67: Tstrata_types_Result_a3dd50c8;
v_66 = __f0;
t_67 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_66)) };
r_68 = Tstd_Tuple2_a1f209cb { f_0: t_67, f_1: t_25.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_102 = r_68;
} else {
let mut t_69: Tstrata_types_TenantState;
let mut t_70: Tstrata_types_Result_bf6b37d9;
let mut r_101: Tstd_Tuple2_a1f209cb;
t_69 = t_25.f_1.f_0.clone();
t_70 = k_strata_kernel_transition_require_an_owne_0cfe2d36_u(t_25.f_1.clone(), t_69.f_6, x_35.clone());
{ let __nm_s = t_70;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_72: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_73: Tstrata_kernel_transition_Draft;
let mut t_75: u64;
let mut t_76: u64;
let mut x_96: Tstrata_kernel_transition_Draft;
let mut x_97: Tstrata_kernel_transition_Draft;
let mut t_98: Tstrata_types_Result_a3dd50c8;
t_72 = k_std_set_elements_46e3272e(v_6.f_2);
t_73 = t_25.f_1.clone();
t_75 = 0u64;
t_76 = (t_72.len() as u64);
'l_L_77: loop {
__nm_tick("strata.kernel.transition.team_role");
let mut t_74: Tstrata_types_PrincipalId;
let mut t_78: u8;
let mut t_79: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_80: Tstrata_types_TenantState;
let mut t_81: Tstd_Option_c3522f9c;
let mut r_85: u8;
let mut t_86: Tstd_Map_b4c7e4e8;
let mut t_87: Tstd_Set_a4e5261e;
let mut t_88: Big;
let mut t_89: Big;
let mut t_90: u8;
let mut t_91: u8;
let mut t_92: u8;
let mut r_95: Tstrata_kernel_transition_Draft;
if ((((t_75) >= (t_76)) as u8)) != 0 {
break 'l_L_77;
} else {
}
t_74 = t_72[__nm_ix(t_75)].clone();
t_78 = ((a3) ^ (1u8));
t_79 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_80 = t_25.f_1.f_0.clone();
t_81 = k_std_map_get_30473c54_u(t_79, t_80.f_6, t_74.clone());
{ let __nm_s = t_81;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c3522f9c::C0 => {
r_85 = 1u8;
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
let mut v_82: Tstd_Set_a4e5261e;
let mut t_83: Big;
let mut t_84: Big;
v_82 = __f0;
t_83 = k_std_set_size_906a4d9b(v_82);
t_84 = Big::S(0i64);
r_85 = __nm_beq(t_83, t_84);
}
_ => {
__nm_trap();
}
}
}
t_86 = k_std_map_empty_de116854();
t_87 = k_strata_kernel_rules_assigned_roles_a8e09eeb_u(t_86, x_35.clone(), t_74.clone());
t_88 = k_std_set_size_906a4d9b(t_87);
t_89 = Big::S(0i64);
t_90 = __nm_beq(t_88, t_89);
t_91 = ((r_85) & (t_90));
t_92 = ((t_78) & (t_91));
if (t_92) != 0 {
let mut t_93: Tstrata_types_Effect;
let mut t_94: Arc<Vec<Tstrata_types_Effect>>;
t_93 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C1(t_74)) };
t_94 = { let mut __t = t_73.f_5; let __v = t_93; __nm_push("strata.kernel.transition.team_role", &mut __t, __v); __t };
r_95 = Tstrata_kernel_transition_Draft { f_0: t_73.f_0, f_1: t_73.f_1, f_2: t_73.f_2, f_3: t_73.f_3, f_4: t_73.f_4, f_5: t_94, f_6: t_73.f_6, f_7: t_73.f_7 };
} else {
r_95 = t_73;
}
t_73 = r_95;
t_75 = (t_75).wrapping_add(1u64);
}
x_96 = t_73;
x_97 = k_strata_kernel_transition_put_team_8d487d2d_u(x_96, x_34, x_32);
t_98 = k_strata_kernel_transition_team_role_b7431923_u_k773522de();
r_101 = Tstd_Tuple2_a1f209cb { f_0: t_98, f_1: x_97 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_99: Tstrata_types_DomainError;
let mut t_100: Tstrata_types_Result_a3dd50c8;
v_99 = __f0;
t_100 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_99)) };
r_101 = Tstd_Tuple2_a1f209cb { f_0: t_100, f_1: t_25.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_102 = r_101;
}
r_105 = r_102;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_103: Tstrata_types_DomainError;
let mut t_104: Tstrata_types_Result_a3dd50c8;
v_103 = __f0;
t_104 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_103)) };
r_105 = Tstd_Tuple2_a1f209cb { f_0: t_104, f_1: t_25.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_106 = r_105;
}
r_107 = r_106;
return r_107;
}

pub fn k_strata_kernel_transition_update_record_207d0249_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_RecordId, mut a4: Tstd_Map_53439446, mut a5: Tstd_Option_dc91a3d8) -> Tstd_Tuple2_a1f209cb {
let mut t_0: Tstrata_types_Action;
let mut t_1: Tstd_Tuple2_c96303f2;
let mut r_159: Tstd_Tuple2_a1f209cb;
t_0 = k_strata_kernel_transition_update_record_207d0249_u_k23d8f242();
t_1 = k_strata_kernel_transition_object_def_8a6277c5_u(a0, a2.clone(), t_0);
{ let __nm_s = t_1.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_da398f44::C0(__f0) => {
let mut v_2: Tstrata_types_ObjectTypeDef;
v_2 = __f0.clone();
r_159 = k_strata_kernel_transition_update_record_207d0249_u_o0(t_1, a1, a2, a3, a4, v_2, a5);
}
__nm_Tstrata_types_Result_da398f44::C1(__f0) => {
let mut v_157: Tstrata_types_DomainError;
let mut t_158: Tstrata_types_Result_a3dd50c8;
v_157 = __f0.clone();
t_158 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_157)) };
r_159 = Tstd_Tuple2_a1f209cb { f_0: t_158, f_1: t_1.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_159;
}

fn k_strata_kernel_transition_update_record_207d0249_u_k23d8f242__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C2) };
}

pub fn k_strata_kernel_transition_update_record_207d0249_u_k23d8f242() -> Tstrata_types_Action { __nm_konst(12964505869844664770u64, "k_strata_kernel_transition_update_record_207d0249_u_k23d8f242", k_strata_kernel_transition_update_record_207d0249_u_k23d8f242__nm_init) }

fn k_strata_kernel_transition_update_record_207d0249_u_kc6dcd30e__nm_init() -> Tstd_Option_ccceeea5 {
return Tstd_Option_ccceeea5 { v: Arc::new(__nm_Tstd_Option_ccceeea5::C0) };
}

pub fn k_strata_kernel_transition_update_record_207d0249_u_kc6dcd30e() -> Tstd_Option_ccceeea5 { __nm_konst(8007139326028612159u64, "k_strata_kernel_transition_update_record_207d0249_u_kc6dcd30e", k_strata_kernel_transition_update_record_207d0249_u_kc6dcd30e__nm_init) }

pub fn k_strata_kernel_transition_update_record_207d0249_u_o0(mut t_1: Tstd_Tuple2_c96303f2, mut a1: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_RecordId, mut a4: Tstd_Map_53439446, mut v_2: Tstrata_types_ObjectTypeDef, mut a5: Tstd_Option_dc91a3d8) -> Tstd_Tuple2_a1f209cb {
let mut x_3: Tstrata_types_Context;
let mut x_4: Tstrata_types_Principal;
let mut x_5: Tstrata_types_Timestamp;
let mut t_6: Tstrata_types_Action;
let mut t_7: Tstd_Tuple2_53075dca;
let mut r_156: Tstd_Tuple2_a1f209cb;
let mut r_159: Tstd_Tuple2_a1f209cb;
x_3 = t_1.f_1.f_1.clone();
x_4 = x_3.f_1;
x_5 = x_3.f_3;
t_6 = k_strata_kernel_transition_update_record_207d0249_u_k23d8f242();
t_7 = k_strata_kernel_transition_stored_92b5147f_u(t_1.f_1, a1.clone(), a2.clone(), a3.clone(), t_6);
{ let __nm_s = t_7.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_41d419d2::C0(__f0) => {
let mut v_8: Tstrata_types_Record;
v_8 = __f0.clone();
r_156 = k_strata_kernel_transition_update_record_207d0249_u_o1(a4, v_8, x_5, t_7, x_4, a1, v_2, a2, a5, a3);
}
__nm_Tstrata_types_Result_41d419d2::C1(__f0) => {
let mut v_154: Tstrata_types_DomainError;
let mut t_155: Tstrata_types_Result_a3dd50c8;
v_154 = __f0.clone();
t_155 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_154)) };
r_156 = Tstd_Tuple2_a1f209cb { f_0: t_155, f_1: t_7.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_159 = r_156;
return r_159;
}

pub fn k_strata_kernel_transition_update_record_207d0249_u_o1(mut a4: Tstd_Map_53439446, mut v_8: Tstrata_types_Record, mut x_5: Tstrata_types_Timestamp, mut t_7: Tstd_Tuple2_53075dca, mut x_4: Tstrata_types_Principal, mut a1: Tstrata_kernel_rules_Lookup, mut v_2: Tstrata_types_ObjectTypeDef, mut a2: Tstrata_types_ObjectTypeId, mut a5: Tstd_Option_dc91a3d8, mut a3: Tstrata_types_RecordId) -> Tstd_Tuple2_a1f209cb {
let mut t_9: Arc<Vec<Tstd_Tuple2_dbd99d95>>;
let mut t_10: Tstd_Map_53439446;
let mut t_12: u64;
let mut t_13: u64;
let mut x_19: Tstd_Map_53439446;
let mut t_20: u64;
let mut x_21: Tstrata_types_Record;
let mut t_22: Tstrata_types_TenantState;
let mut x_23: Tstd_Set_a4e5261e;
let mut t_24: Tstrata_types_Result_9baf6166;
let mut r_153: Tstd_Tuple2_a1f209cb;
let mut r_156: Tstd_Tuple2_a1f209cb;
t_9 = k_std_map_entries_53c3aff2(a4);
t_10 = v_8.f_6.clone();
t_12 = 0u64;
t_13 = (t_9.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.transition.update_record");
let mut t_11: Tstd_Tuple2_dbd99d95;
let mut t_15: u8;
let mut r_18: Tstd_Map_53439446;
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_9[__nm_ix(t_12)].clone();
t_15 = k_strata_kernel_types_Value_is_null_1f043704(t_11.f_1.clone());
if (t_15) != 0 {
let mut t_16: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
t_16 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_18 = k_std_map_remove_2e3a8cee_u(t_16, t_10, t_11.f_0);
} else {
let mut t_17: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
t_17 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_18 = k_std_map_insert_a112722b_u(t_17, t_10, t_11.f_0, t_11.f_1);
}
t_10 = r_18;
t_12 = (t_12).wrapping_add(1u64);
}
x_19 = t_10;
t_20 = (v_8.f_2.clone()).wrapping_add(1u64);
x_21 = Tstrata_types_Record { f_0: v_8.f_0.clone(), f_1: v_8.f_1.clone(), f_2: t_20, f_3: v_8.f_3.clone(), f_4: v_8.f_4.clone(), f_5: x_5.clone(), f_6: x_19 };
t_22 = t_7.f_1.f_0.clone();
x_23 = k_strata_kernel_rules_roles_of_b70b3808_u(t_22, x_4.clone());
t_24 = k_strata_kernel_computed_values_d7eb0ede_u(a1.clone(), v_2.clone(), x_21.clone(), x_4.clone(), x_23.clone(), x_5.clone());
{ let __nm_s = t_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9baf6166::C0(__f0) => {
let mut v_25: Tstd_Map_53439446;
v_25 = __f0;
r_153 = k_strata_kernel_transition_update_record_207d0249_u_o2(x_21, v_25, a2, v_8, t_7, a5, x_23, x_5, x_4, a1, v_2, a3);
}
__nm_Tstrata_types_Result_9baf6166::C1(__f0) => {
let mut v_151: Tstrata_types_DomainError;
let mut t_152: Tstrata_types_Result_a3dd50c8;
v_151 = __f0;
t_152 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_151)) };
r_153 = Tstd_Tuple2_a1f209cb { f_0: t_152, f_1: t_7.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_156 = r_153;
return r_156;
}

pub fn k_strata_kernel_transition_update_record_207d0249_u_o2(mut x_21: Tstrata_types_Record, mut v_25: Tstd_Map_53439446, mut a2: Tstrata_types_ObjectTypeId, mut v_8: Tstrata_types_Record, mut t_7: Tstd_Tuple2_53075dca, mut a5: Tstd_Option_dc91a3d8, mut x_23: Tstd_Set_a4e5261e, mut x_5: Tstrata_types_Timestamp, mut x_4: Tstrata_types_Principal, mut a1: Tstrata_kernel_rules_Lookup, mut v_2: Tstrata_types_ObjectTypeDef, mut a3: Tstrata_types_RecordId) -> Tstd_Tuple2_a1f209cb {
let mut x_26: Tstrata_types_Record;
let mut t_27: Tstrata_types_Action;
let mut t_28: Tstrata_types_Resource;
let mut t_29: Tstd_Option_f8e46209;
let mut t_30: Tstd_Option_f8e46209;
let mut t_31: Tstrata_kernel_rules_Subject;
let mut t_32: Tstd_Tuple2_3701589a;
let mut r_150: Tstd_Tuple2_a1f209cb;
let mut r_153: Tstd_Tuple2_a1f209cb;
x_26 = k_strata_kernel_computed_store_9b29c6db_u(x_21, v_25);
t_27 = k_strata_kernel_transition_update_record_207d0249_u_k23d8f242();
t_28 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(a2.clone())) };
t_29 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_8.clone())) };
t_30 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_26.clone())) };
t_31 = Tstrata_kernel_rules_Subject { f_0: t_29, f_1: t_30 };
t_32 = k_strata_kernel_transition_Draft_require_932cbb15_u(t_7.f_1, t_27, t_28, t_31);
{ let __nm_s = t_32.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_150 = k_strata_kernel_transition_update_record_207d0249_u_o3(t_32, v_8, a5, a2, x_26, x_23, x_5, x_4, a1, v_2, a3);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_148: Tstrata_types_DomainError;
let mut t_149: Tstrata_types_Result_a3dd50c8;
v_148 = __f0.clone();
t_149 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_148)) };
r_150 = Tstd_Tuple2_a1f209cb { f_0: t_149, f_1: t_32.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_153 = r_150;
return r_153;
}

pub fn k_strata_kernel_transition_update_record_207d0249_u_o3(mut t_32: Tstd_Tuple2_3701589a, mut v_8: Tstrata_types_Record, mut a5: Tstd_Option_dc91a3d8, mut a2: Tstrata_types_ObjectTypeId, mut x_26: Tstrata_types_Record, mut x_23: Tstd_Set_a4e5261e, mut x_5: Tstrata_types_Timestamp, mut x_4: Tstrata_types_Principal, mut a1: Tstrata_kernel_rules_Lookup, mut v_2: Tstrata_types_ObjectTypeDef, mut a3: Tstrata_types_RecordId) -> Tstd_Tuple2_a1f209cb {
let mut t_34: Tstrata_types_Result_bf6b37d9;
let mut r_147: Tstd_Tuple2_a1f209cb;
let mut r_150: Tstd_Tuple2_a1f209cb;
t_34 = k_strata_kernel_transition_check_version_a6b09e28_u(t_32.f_1.clone(), v_8.clone(), a5);
{ let __nm_s = t_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_147 = k_strata_kernel_transition_update_record_207d0249_u_o4(t_32, a2, x_26, x_23, v_8, x_5, x_4, a1, v_2, a3);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_145: Tstrata_types_DomainError;
let mut t_146: Tstrata_types_Result_a3dd50c8;
v_145 = __f0;
t_146 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_145)) };
r_147 = Tstd_Tuple2_a1f209cb { f_0: t_146, f_1: t_32.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_150 = r_147;
return r_150;
}

pub fn k_strata_kernel_transition_update_record_207d0249_u_o4(mut t_32: Tstd_Tuple2_3701589a, mut a2: Tstrata_types_ObjectTypeId, mut x_26: Tstrata_types_Record, mut x_23: Tstd_Set_a4e5261e, mut v_8: Tstrata_types_Record, mut x_5: Tstrata_types_Timestamp, mut x_4: Tstrata_types_Principal, mut a1: Tstrata_kernel_rules_Lookup, mut v_2: Tstrata_types_ObjectTypeDef, mut a3: Tstrata_types_RecordId) -> Tstd_Tuple2_a1f209cb {
let mut t_36: Tstrata_types_TenantState;
let mut x_37: Arc<Vec<Tstrata_types_WorkflowDef>>;
let mut t_38: Big;
let mut t_39: Tstd_Map_8ccc5199;
let mut t_40: Tstd_Tuple4_f68b2802;
let mut t_41: Tstd_Tuple2_3e8245b2;
let mut r_144: Tstd_Tuple2_a1f209cb;
let mut r_147: Tstd_Tuple2_a1f209cb;
t_36 = t_32.f_1.f_0.clone();
x_37 = k_strata_kernel_schema_TenantSchema_workfl_9b00cdb7_u(t_36.f_5, a2.clone());
t_38 = Big::S(0i64);
t_39 = k_std_map_empty_2a184246();
t_40 = Tstd_Tuple4_f68b2802 { f_0: t_38, f_1: t_32.f_1, f_2: x_26.clone(), f_3: t_39 };
t_41 = k_strata_kernel_transition_update_record_l_981b729d_u(x_37, x_23.clone(), v_8.clone(), x_5.clone(), x_4.clone(), a1.clone(), t_40);
{ let __nm_s = t_41.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_c0ca0c52::C0(__f0) => {
let mut v_42: Tstd_Tuple2_020fa183;
v_42 = __f0.clone();
r_144 = k_strata_kernel_transition_update_record_207d0249_u_o5(a1, v_2, v_42, x_4, x_23, x_5, x_26, a2, v_8, t_41, a3);
}
__nm_Tstrata_types_Result_c0ca0c52::C1(__f0) => {
let mut v_142: Tstrata_types_DomainError;
let mut t_143: Tstrata_types_Result_a3dd50c8;
v_142 = __f0.clone();
t_143 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_142)) };
r_144 = Tstd_Tuple2_a1f209cb { f_0: t_143, f_1: t_41.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_147 = r_144;
return r_147;
}

pub fn k_strata_kernel_transition_update_record_207d0249_u_o5(mut a1: Tstrata_kernel_rules_Lookup, mut v_2: Tstrata_types_ObjectTypeDef, mut v_42: Tstd_Tuple2_020fa183, mut x_4: Tstrata_types_Principal, mut x_23: Tstd_Set_a4e5261e, mut x_5: Tstrata_types_Timestamp, mut x_26: Tstrata_types_Record, mut a2: Tstrata_types_ObjectTypeId, mut v_8: Tstrata_types_Record, mut t_41: Tstd_Tuple2_3e8245b2, mut a3: Tstrata_types_RecordId) -> Tstd_Tuple2_a1f209cb {
let mut t_43: Tstrata_types_Result_9baf6166;
let mut r_141: Tstd_Tuple2_a1f209cb;
let mut r_144: Tstd_Tuple2_a1f209cb;
t_43 = k_strata_kernel_computed_values_d7eb0ede_u(a1.clone(), v_2.clone(), v_42.f_0.clone(), x_4.clone(), x_23.clone(), x_5.clone());
{ let __nm_s = t_43;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9baf6166::C0(__f0) => {
let mut v_44: Tstd_Map_53439446;
let mut x_45: Tstrata_types_Record;
let mut t_46: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>;
let mut t_47: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>;
let mut t_48: u8;
let mut t_49: u8;
let mut r_138: Tstd_Tuple2_a1f209cb;
v_44 = __f0;
x_45 = k_strata_kernel_computed_store_9b29c6db_u(v_42.f_0, v_44);
t_46 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_47 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> u8> { k_strata_types_Value_eq_f48447d0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>) };
t_48 = k_std_Map_eq_827d1900_u(t_46, t_47, x_45.f_6.clone(), x_26.f_6);
t_49 = ((t_48) ^ (1u8));
if (t_49) != 0 {
let mut t_50: Tstrata_types_Action;
let mut t_51: Tstrata_types_Resource;
let mut t_52: Tstd_Option_f8e46209;
let mut t_53: Tstd_Option_f8e46209;
let mut t_54: Tstrata_kernel_rules_Subject;
let mut t_55: Tstd_Tuple2_3701589a;
let mut r_98: Tstd_Tuple2_a1f209cb;
t_50 = k_strata_kernel_transition_update_record_207d0249_u_k23d8f242();
t_51 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(a2.clone())) };
t_52 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_8.clone())) };
t_53 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_45.clone())) };
t_54 = Tstrata_kernel_rules_Subject { f_0: t_52, f_1: t_53 };
t_55 = k_strata_kernel_transition_Draft_require_932cbb15_u(t_41.f_1, t_50, t_51, t_54);
{ let __nm_s = t_55.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut x_57: Tstd_Map_53439446;
let mut x_58: Tstrata_types_Record;
let mut t_59: Tstrata_types_TenantState;
let mut t_60: Tstd_Option_f8e46209;
let mut t_61: Tstrata_types_Result_bdeb424f;
let mut r_95: Tstd_Tuple2_a1f209cb;
x_57 = k_strata_kernel_normalise_normalise_fields_03311fbe_u(v_2.clone(), x_45.f_6);
x_58 = Tstrata_types_Record { f_0: x_45.f_0, f_1: x_45.f_1, f_2: x_45.f_2, f_3: x_45.f_3, f_4: x_45.f_4, f_5: x_45.f_5, f_6: x_57 };
t_59 = t_55.f_1.f_0.clone();
t_60 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_8.clone())) };
t_61 = k_strata_kernel_rules_validate_record_0aafab07_u(a1.clone(), t_59.f_5, v_2, x_58.clone(), t_60, x_4.clone(), x_5.clone());
{ let __nm_s = t_61;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
let mut v_62: Tstrata_kernel_rules_Validation;
let mut t_63: Arc<Vec<Tstrata_types_Check>>;
let mut t_64: Tstd_Tuple2_4e3a805f;
let mut x_65: Tstrata_kernel_transition_Draft;
let mut r_92: Tstd_Tuple2_a1f209cb;
v_62 = __f0;
t_63 = t_55.f_1.f_6.clone();
t_64 = k_strata_kernel_rules_Validation_into_resu_bdd715b0_u(v_62, t_63);
x_65 = Tstrata_kernel_transition_Draft { f_6: t_64.f_1, ..t_55.f_1 };
{ let __nm_s = t_64.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_67: Tstrata_types_TenantSchema;
let mut t_68: Tstrata_types_Result_17930b3c;
let mut r_89: Tstd_Tuple2_a1f209cb;
t_67 = x_65.f_0.f_5.clone();
t_68 = k_strata_kernel_computed_refer_9b2d4aeb_u(t_67, a1, a2.clone(), v_8.clone(), x_58.clone(), x_4, x_23, x_5);
{ let __nm_s = t_68;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_17930b3c::C0(__f0) => {
let mut v_69: Tstrata_kernel_computed_Recomputed;
let mut t_70: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_71: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_72: Arc<Vec<Tstrata_types_Check>>;
let mut x_73: Tstrata_kernel_transition_Draft;
let mut t_74: Tstrata_types_DeltaOp;
let mut t_75: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut x_76: Tstrata_kernel_transition_Draft;
let mut t_77: Big;
let mut t_78: Big;
let mut t_79: u8;
let mut r_80: Tstd_Option_ccceeea5;
let mut x_81: Tstd_Option_ccceeea5;
let mut t_82: Tstrata_types_EventBody;
let mut t_83: Arc<Vec<Tstrata_types_EventBody>>;
let mut x_84: Tstrata_kernel_transition_Draft;
let mut t_85: Tstrata_types_Output;
let mut t_86: Tstrata_types_Result_a3dd50c8;
v_69 = __f0;
t_70 = k_std_array_concat_a6e108f0_u(x_65.f_3, v_69.f_0);
t_71 = k_std_array_concat_9aadabf5_u(x_65.f_4, v_69.f_1);
t_72 = k_std_array_concat_a022c4f7_u(x_65.f_6, v_69.f_2);
x_73 = Tstrata_kernel_transition_Draft { f_0: x_65.f_0, f_1: x_65.f_1, f_2: x_65.f_2, f_3: t_70, f_4: t_71, f_5: x_65.f_5, f_6: t_72, f_7: x_65.f_7 };
t_74 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C3(x_58.clone())) };
t_75 = { let mut __t = x_73.f_3; let __v = t_74; __nm_push("strata.kernel.transition.update_record", &mut __t, __v); __t };
x_76 = Tstrata_kernel_transition_Draft { f_0: x_73.f_0, f_1: x_73.f_1, f_2: x_73.f_2, f_3: t_75, f_4: x_73.f_4, f_5: x_73.f_5, f_6: x_73.f_6, f_7: x_73.f_7 };
t_77 = k_std_map_size_1cb8330d(v_42.f_1.clone());
t_78 = Big::S(0i64);
t_79 = __nm_beq(t_77, t_78);
if (t_79) != 0 {
r_80 = k_strata_kernel_transition_update_record_207d0249_u_kc6dcd30e();
} else {
r_80 = Tstd_Option_ccceeea5 { v: Arc::new(__nm_Tstd_Option_ccceeea5::C1(v_42.f_1)) };
}
x_81 = r_80;
t_82 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C4(v_8, x_58.clone(), x_81)) };
t_83 = { let mut __t = x_76.f_4; let __v = t_82; __nm_push("strata.kernel.transition.update_record", &mut __t, __v); __t };
x_84 = Tstrata_kernel_transition_Draft { f_0: x_76.f_0, f_1: x_76.f_1, f_2: x_76.f_2, f_3: x_76.f_3, f_4: t_83, f_5: x_76.f_5, f_6: x_76.f_6, f_7: x_76.f_7 };
t_85 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C3(a2, a3, x_58.f_2)) };
t_86 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_85)) };
r_89 = Tstd_Tuple2_a1f209cb { f_0: t_86, f_1: x_84 };
}
__nm_Tstrata_types_Result_17930b3c::C1(__f0) => {
let mut v_87: Tstrata_types_DomainError;
let mut t_88: Tstrata_types_Result_a3dd50c8;
v_87 = __f0;
t_88 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_87)) };
r_89 = Tstd_Tuple2_a1f209cb { f_0: t_88, f_1: x_65 };
}
_ => {
__nm_trap();
}
}
}
r_92 = r_89;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_90: Tstrata_types_DomainError;
let mut t_91: Tstrata_types_Result_a3dd50c8;
v_90 = __f0;
t_91 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_90)) };
r_92 = Tstd_Tuple2_a1f209cb { f_0: t_91, f_1: x_65 };
}
_ => {
__nm_trap();
}
}
}
r_95 = r_92;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
let mut v_93: Tstrata_types_DomainError;
let mut t_94: Tstrata_types_Result_a3dd50c8;
v_93 = __f0;
t_94 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_93)) };
r_95 = Tstd_Tuple2_a1f209cb { f_0: t_94, f_1: t_55.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_98 = r_95;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_96: Tstrata_types_DomainError;
let mut t_97: Tstrata_types_Result_a3dd50c8;
v_96 = __f0;
t_97 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_96)) };
r_98 = Tstd_Tuple2_a1f209cb { f_0: t_97, f_1: t_55.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_138 = r_98;
} else {
let mut x_99: Tstd_Map_53439446;
let mut x_100: Tstrata_types_Record;
let mut t_101: Tstrata_types_TenantState;
let mut t_102: Tstd_Option_f8e46209;
let mut t_103: Tstrata_types_Result_bdeb424f;
let mut r_137: Tstd_Tuple2_a1f209cb;
x_99 = k_strata_kernel_normalise_normalise_fields_03311fbe_u(v_2.clone(), x_45.f_6);
x_100 = Tstrata_types_Record { f_0: x_45.f_0, f_1: x_45.f_1, f_2: x_45.f_2, f_3: x_45.f_3, f_4: x_45.f_4, f_5: x_45.f_5, f_6: x_99 };
t_101 = t_41.f_1.f_0.clone();
t_102 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_8.clone())) };
t_103 = k_strata_kernel_rules_validate_record_0aafab07_u(a1.clone(), t_101.f_5, v_2, x_100.clone(), t_102, x_4.clone(), x_5.clone());
{ let __nm_s = t_103;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
let mut v_104: Tstrata_kernel_rules_Validation;
let mut t_105: Arc<Vec<Tstrata_types_Check>>;
let mut t_106: Tstd_Tuple2_4e3a805f;
let mut x_107: Tstrata_kernel_transition_Draft;
let mut r_134: Tstd_Tuple2_a1f209cb;
v_104 = __f0;
t_105 = t_41.f_1.f_6.clone();
t_106 = k_strata_kernel_rules_Validation_into_resu_bdd715b0_u(v_104, t_105);
x_107 = Tstrata_kernel_transition_Draft { f_6: t_106.f_1, ..t_41.f_1 };
{ let __nm_s = t_106.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_109: Tstrata_types_TenantSchema;
let mut t_110: Tstrata_types_Result_17930b3c;
let mut r_131: Tstd_Tuple2_a1f209cb;
t_109 = x_107.f_0.f_5.clone();
t_110 = k_strata_kernel_computed_refer_9b2d4aeb_u(t_109, a1, a2.clone(), v_8.clone(), x_100.clone(), x_4, x_23, x_5);
{ let __nm_s = t_110;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_17930b3c::C0(__f0) => {
let mut v_111: Tstrata_kernel_computed_Recomputed;
let mut t_112: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_113: Arc<Vec<Tstrata_types_EventBody>>;
let mut t_114: Arc<Vec<Tstrata_types_Check>>;
let mut x_115: Tstrata_kernel_transition_Draft;
let mut t_116: Tstrata_types_DeltaOp;
let mut t_117: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut x_118: Tstrata_kernel_transition_Draft;
let mut t_119: Big;
let mut t_120: Big;
let mut t_121: u8;
let mut r_122: Tstd_Option_ccceeea5;
let mut x_123: Tstd_Option_ccceeea5;
let mut t_124: Tstrata_types_EventBody;
let mut t_125: Arc<Vec<Tstrata_types_EventBody>>;
let mut x_126: Tstrata_kernel_transition_Draft;
let mut t_127: Tstrata_types_Output;
let mut t_128: Tstrata_types_Result_a3dd50c8;
v_111 = __f0;
t_112 = k_std_array_concat_a6e108f0_u(x_107.f_3, v_111.f_0);
t_113 = k_std_array_concat_9aadabf5_u(x_107.f_4, v_111.f_1);
t_114 = k_std_array_concat_a022c4f7_u(x_107.f_6, v_111.f_2);
x_115 = Tstrata_kernel_transition_Draft { f_0: x_107.f_0, f_1: x_107.f_1, f_2: x_107.f_2, f_3: t_112, f_4: t_113, f_5: x_107.f_5, f_6: t_114, f_7: x_107.f_7 };
t_116 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C3(x_100.clone())) };
t_117 = { let mut __t = x_115.f_3; let __v = t_116; __nm_push("strata.kernel.transition.update_record", &mut __t, __v); __t };
x_118 = Tstrata_kernel_transition_Draft { f_0: x_115.f_0, f_1: x_115.f_1, f_2: x_115.f_2, f_3: t_117, f_4: x_115.f_4, f_5: x_115.f_5, f_6: x_115.f_6, f_7: x_115.f_7 };
t_119 = k_std_map_size_1cb8330d(v_42.f_1.clone());
t_120 = Big::S(0i64);
t_121 = __nm_beq(t_119, t_120);
if (t_121) != 0 {
r_122 = k_strata_kernel_transition_update_record_207d0249_u_kc6dcd30e();
} else {
r_122 = Tstd_Option_ccceeea5 { v: Arc::new(__nm_Tstd_Option_ccceeea5::C1(v_42.f_1)) };
}
x_123 = r_122;
t_124 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C4(v_8, x_100.clone(), x_123)) };
t_125 = { let mut __t = x_118.f_4; let __v = t_124; __nm_push("strata.kernel.transition.update_record", &mut __t, __v); __t };
x_126 = Tstrata_kernel_transition_Draft { f_0: x_118.f_0, f_1: x_118.f_1, f_2: x_118.f_2, f_3: x_118.f_3, f_4: t_125, f_5: x_118.f_5, f_6: x_118.f_6, f_7: x_118.f_7 };
t_127 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C3(a2, a3, x_100.f_2)) };
t_128 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_127)) };
r_131 = Tstd_Tuple2_a1f209cb { f_0: t_128, f_1: x_126 };
}
__nm_Tstrata_types_Result_17930b3c::C1(__f0) => {
let mut v_129: Tstrata_types_DomainError;
let mut t_130: Tstrata_types_Result_a3dd50c8;
v_129 = __f0;
t_130 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_129)) };
r_131 = Tstd_Tuple2_a1f209cb { f_0: t_130, f_1: x_107 };
}
_ => {
__nm_trap();
}
}
}
r_134 = r_131;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_132: Tstrata_types_DomainError;
let mut t_133: Tstrata_types_Result_a3dd50c8;
v_132 = __f0;
t_133 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_132)) };
r_134 = Tstd_Tuple2_a1f209cb { f_0: t_133, f_1: x_107 };
}
_ => {
__nm_trap();
}
}
}
r_137 = r_134;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
let mut v_135: Tstrata_types_DomainError;
let mut t_136: Tstrata_types_Result_a3dd50c8;
v_135 = __f0;
t_136 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_135)) };
r_137 = Tstd_Tuple2_a1f209cb { f_0: t_136, f_1: t_41.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_138 = r_137;
}
r_141 = r_138;
}
__nm_Tstrata_types_Result_9baf6166::C1(__f0) => {
let mut v_139: Tstrata_types_DomainError;
let mut t_140: Tstrata_types_Result_a3dd50c8;
v_139 = __f0;
t_140 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_139)) };
r_141 = Tstd_Tuple2_a1f209cb { f_0: t_140, f_1: t_41.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_144 = r_141;
return r_144;
}

pub fn k_strata_kernel_transition_update_record_l_981b729d_u(mut a0: Arc<Vec<Tstrata_types_WorkflowDef>>, mut a1: Tstd_Set_a4e5261e, mut a2: Tstrata_types_Record, mut a3: Tstrata_types_Timestamp, mut a4: Tstrata_types_Principal, mut a5: Tstrata_kernel_rules_Lookup, mut a6: Tstd_Tuple4_f68b2802) -> Tstd_Tuple2_3e8245b2 {
'l_tail: loop {
__nm_tick("strata.kernel.transition.update_record/loop0");
let mut t_0: Big;
let mut t_1: u8;
let mut r_96: Tstd_Tuple2_3e8245b2;
t_0 = __nm_bofu((((a0.len() as u64)) as u128));
t_1 = __nm_ble(t_0, a6.f_0.clone());
if (t_1) != 0 {
let mut t_2: Tstd_Tuple2_020fa183;
let mut t_3: Tstrata_types_Result_c0ca0c52;
t_2 = Tstd_Tuple2_020fa183 { f_0: a6.f_2, f_1: a6.f_3 };
t_3 = Tstrata_types_Result_c0ca0c52 { v: Arc::new(__nm_Tstrata_types_Result_c0ca0c52::C0(t_2)) };
r_96 = Tstd_Tuple2_3e8245b2 { f_0: t_3, f_1: a6.f_1 };
} else {
let mut t_4: Big;
let mut x_5: Tstrata_types_WorkflowDef;
let mut x_6: Tstrata_types_WorkflowId;
let mut x_7: Tstrata_types_FieldId;
let mut x_8: Arc<Vec<Tstrata_types_WorkflowTransition>>;
let mut x_9: Tstrata_types_Value;
let mut x_10: Tstrata_types_Value;
let mut t_11: u8;
let mut r_95: Tstd_Tuple2_3e8245b2;
let mut tcp_a0: Arc<Vec<Tstrata_types_WorkflowDef>>;
let mut tcp_a1: Tstd_Set_a4e5261e;
let mut tcp_a2: Tstrata_types_Record;
let mut tcp_a3: Tstrata_types_Timestamp;
let mut tcp_a4: Tstrata_types_Principal;
let mut tcp_a5: Tstrata_kernel_rules_Lookup;
let mut tcp_a6: Tstd_Tuple4_f68b2802;
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a6.f_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, a6.f_0.clone())))) != 0 {
__nm_fail("strata.kernel.transition.update_record/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_5 = a0[__nm_ix(((__nm_btos(a6.f_0.clone())) as u64))].clone();
x_6 = x_5.f_0;
x_7 = x_5.f_2;
x_8 = x_5.f_4;
x_9 = k_strata_kernel_state_Record_get_4ef205d7_u(a2.clone(), x_7.clone());
x_10 = k_strata_kernel_state_Record_get_4ef205d7_u(a6.f_2.clone(), x_7);
t_11 = k_strata_types_Value_eq_f48447d0_u(x_9.clone(), x_10.clone());
if (t_11) != 0 {
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: Tstd_Tuple4_f68b2802;
t_12 = Big::S(1i64);
t_13 = __nm_badd(a6.f_0, t_12);
t_14 = Tstd_Tuple4_f68b2802 { f_0: t_13, f_1: a6.f_1, f_2: a6.f_2, f_3: a6.f_3 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = a5;
tcp_a6 = t_14;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
a6 = tcp_a6;
continue 'l_tail;
} else {
let mut t_15: Arc<String>;
let mut x_16: Arc<String>;
let mut t_17: Tstd_Option_f8e46209;
let mut t_18: Tstd_Option_f8e46209;
let mut t_19: Tstd_Option_f8e46209;
let mut t_20: Tstd_Map_7ba94ddd;
let mut t_21: Tstd_Option_af2ab5ca;
let mut x_22: Tstrata_kernel_expr_Env;
let mut t_23: Tstd_Tuple3_4ee3b64b;
let mut x_24: Tstrata_types_Result_8a7c19ee;
let mut r_94: Tstd_Tuple2_3e8245b2;
t_15 = k_strata_kernel_transition_update_record_l_981b729d_u_kd2a103e2();
x_16 = __nm_cat(t_15, &*{x_6.f_0.clone()});
t_17 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a2.clone())) };
t_18 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a2.clone())) };
t_19 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a6.f_2.clone())) };
t_20 = k_std_map_empty_a5915e25();
t_21 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a5.clone())) };
x_22 = Tstrata_kernel_expr_Env { f_0: t_17, f_1: t_18, f_2: t_19, f_3: t_20, f_4: a3.clone(), f_5: a4.clone(), f_6: a1.clone(), f_7: t_21 };
t_23 = k_strata_kernel_transition_update_record_l_981b729d_u_k32fa0fba();
x_24 = k_strata_kernel_transition_update_record_l_c19f7220_u(x_22.clone(), x_10.clone(), x_9.clone(), x_8, t_23);
{ let __nm_s = x_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8a7c19ee::C0(__f0) => {
let mut v_25: Tstd_Tuple2_f84b82fa;
let mut r_91: Tstd_Tuple2_3e8245b2;
v_25 = __f0;
{ let __nm_s = v_25.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2911ac7::C0 => {
r_91 = k_strata_kernel_transition_update_record_l_981b729d_u_o0(v_25, x_9, x_10, a6, x_16);
}
__nm_Tstd_Option_f2911ac7::C1(__f0) => {
let mut v_57: Tstrata_types_WorkflowTransition;
let mut t_58: Tstd_Tuple2_29092c41;
let mut x_59: Tstrata_types_Result_b424fc29;
let mut r_90: Tstd_Tuple2_3e8245b2;
v_57 = __f0.clone();
t_58 = k_strata_kernel_transition_update_record_l_981b729d_u_k27aa8b11();
x_59 = k_strata_kernel_transition_update_record_l_f6c2f177_u(v_57.clone(), x_22, a6.f_1.clone(), t_58);
{ let __nm_s = x_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b424fc29::C0(__f0) => {
let mut v_60: Arc<Vec<Tstd_Tuple2_dbd99d95>>;
let mut t_61: Tstd_Map_53439446;
let mut t_62: Tstd_Map_53439446;
let mut t_64: u64;
let mut t_65: u64;
let mut x_71: Tstd_Map_53439446;
let mut x_72: Tstrata_types_Record;
let mut t_73: Arc<Vec<Tstrata_types_Check>>;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Tstrata_types_Check;
let mut t_81: Arc<Vec<Tstrata_types_Check>>;
let mut x_82: Tstrata_kernel_transition_Draft;
let mut t_83: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>;
let mut x_84: Tstd_Map_8ccc5199;
let mut t_85: Big;
let mut t_86: Big;
let mut t_87: Tstd_Tuple4_f68b2802;
v_60 = __f0;
t_61 = a6.f_2.f_6.clone();
t_62 = t_61;
t_64 = 0u64;
t_65 = (v_60.len() as u64);
'l_L_66: loop {
__nm_tick("strata.kernel.transition.update_record/loop0");
let mut t_63: Tstd_Tuple2_dbd99d95;
let mut t_67: u8;
let mut r_70: Tstd_Map_53439446;
if ((((t_64) >= (t_65)) as u8)) != 0 {
break 'l_L_66;
} else {
}
t_63 = v_60[__nm_ix(t_64)].clone();
t_67 = k_strata_kernel_types_Value_is_null_1f043704(t_63.f_1.clone());
if (t_67) != 0 {
let mut t_68: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
t_68 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_70 = k_std_map_remove_2e3a8cee_u(t_68, t_62, t_63.f_0);
} else {
let mut t_69: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
t_69 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_70 = k_std_map_insert_a112722b_u(t_69, t_62, t_63.f_0, t_63.f_1);
}
t_62 = r_70;
t_64 = (t_64).wrapping_add(1u64);
}
x_71 = t_62;
x_72 = Tstrata_types_Record { f_6: x_71, ..a6.f_2 };
t_73 = a6.f_1.f_6.clone();
t_74 = k_strata_kernel_transition_update_record_l_981b729d_u_k1b396bfb();
t_75 = __nm_cat(x_16, &*{t_74});
t_76 = __nm_cat(t_75, &*{v_57.f_0.clone()});
t_77 = k_strata_kernel_transition_update_record_l_981b729d_u_k0ea7ad0b();
t_78 = __nm_cat(v_57.f_1, &*{t_77});
t_79 = __nm_cat(t_78, &*{v_57.f_2});
t_80 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_76, t_79);
t_81 = { let mut __t = t_73; let __v = t_80; __nm_push("strata.kernel.transition.update_record/loop0", &mut __t, __v); __t };
x_82 = Tstrata_kernel_transition_Draft { f_6: t_81, ..a6.f_1 };
t_83 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
x_84 = k_std_map_insert_02cf1193_u(t_83, a6.f_3, x_6, v_57.f_0);
t_85 = Big::S(1i64);
t_86 = __nm_badd(a6.f_0, t_85);
t_87 = Tstd_Tuple4_f68b2802 { f_0: t_86, f_1: x_82, f_2: x_72, f_3: x_84 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = a5;
tcp_a6 = t_87;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
a6 = tcp_a6;
continue 'l_tail;
}
__nm_Tstrata_types_Result_b424fc29::C1(__f0) => {
let mut v_88: Tstrata_types_DomainError;
let mut t_89: Tstrata_types_Result_c0ca0c52;
v_88 = __f0;
t_89 = Tstrata_types_Result_c0ca0c52 { v: Arc::new(__nm_Tstrata_types_Result_c0ca0c52::C1(v_88)) };
r_90 = Tstd_Tuple2_3e8245b2 { f_0: t_89, f_1: a6.f_1 };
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
r_94 = r_91;
}
__nm_Tstrata_types_Result_8a7c19ee::C1(__f0) => {
let mut v_92: Tstrata_types_DomainError;
let mut t_93: Tstrata_types_Result_c0ca0c52;
v_92 = __f0;
t_93 = Tstrata_types_Result_c0ca0c52 { v: Arc::new(__nm_Tstrata_types_Result_c0ca0c52::C1(v_92)) };
r_94 = Tstd_Tuple2_3e8245b2 { f_0: t_93, f_1: a6.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_95 = r_94;
}
r_96 = r_95;
}
return r_96;
}
}

fn k_strata_kernel_transition_update_record_l_981b729d_u_k0ea7ad0b__nm_init() -> Arc<String> {
return Arc::new(String::from(" -> "));
}

pub fn k_strata_kernel_transition_update_record_l_981b729d_u_k0ea7ad0b() -> Arc<String> { __nm_konst(5238733297191697475u64, "k_strata_kernel_transition_update_record_l_981b729d_u_k0ea7ad0b", k_strata_kernel_transition_update_record_l_981b729d_u_k0ea7ad0b__nm_init) }

fn k_strata_kernel_transition_update_record_l_981b729d_u_k1b396bfb__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_kernel_transition_update_record_l_981b729d_u_k1b396bfb() -> Arc<String> { __nm_konst(1662239674079471902u64, "k_strata_kernel_transition_update_record_l_981b729d_u_k1b396bfb", k_strata_kernel_transition_update_record_l_981b729d_u_k1b396bfb__nm_init) }

fn k_strata_kernel_transition_update_record_l_981b729d_u_k27aa8b11__nm_init() -> Tstd_Tuple2_29092c41 {
let mut t_0: Big;
let mut t_1: Arc<Vec<Tstd_Tuple2_dbd99d95>>;
t_0 = Big::S(0i64);
t_1 = Arc::new(Vec::<Tstd_Tuple2_dbd99d95>::new());
return Tstd_Tuple2_29092c41 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_transition_update_record_l_981b729d_u_k27aa8b11() -> Tstd_Tuple2_29092c41 { __nm_konst(8493081005891049031u64, "k_strata_kernel_transition_update_record_l_981b729d_u_k27aa8b11", k_strata_kernel_transition_update_record_l_981b729d_u_k27aa8b11__nm_init) }

fn k_strata_kernel_transition_update_record_l_981b729d_u_k32fa0fba__nm_init() -> Tstd_Tuple3_4ee3b64b {
let mut t_0: Big;
let mut t_1: Tstd_Option_f2911ac7;
let mut t_2: Arc<Vec<Arc<String>>>;
t_0 = Big::S(0i64);
t_1 = Tstd_Option_f2911ac7 { v: Arc::new(__nm_Tstd_Option_f2911ac7::C0) };
t_2 = Arc::new(Vec::<Arc<String>>::new());
return Tstd_Tuple3_4ee3b64b { f_0: t_0, f_1: t_1, f_2: t_2 };
}

pub fn k_strata_kernel_transition_update_record_l_981b729d_u_k32fa0fba() -> Tstd_Tuple3_4ee3b64b { __nm_konst(5057069185274169170u64, "k_strata_kernel_transition_update_record_l_981b729d_u_k32fa0fba", k_strata_kernel_transition_update_record_l_981b729d_u_k32fa0fba__nm_init) }

fn k_strata_kernel_transition_update_record_l_981b729d_u_k37e22af1__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_transition_update_record_l_981b729d_u_k37e22af1() -> Tstd_Option_ac72a09a { __nm_konst(10613942390683100891u64, "k_strata_kernel_transition_update_record_l_981b729d_u_k37e22af1", k_strata_kernel_transition_update_record_l_981b729d_u_k37e22af1__nm_init) }

fn k_strata_kernel_transition_update_record_l_981b729d_u_k39aa5012__nm_init() -> Arc<String> {
return Arc::new(String::from("; "));
}

pub fn k_strata_kernel_transition_update_record_l_981b729d_u_k39aa5012() -> Arc<String> { __nm_konst(481101060947463037u64, "k_strata_kernel_transition_update_record_l_981b729d_u_k39aa5012", k_strata_kernel_transition_update_record_l_981b729d_u_k39aa5012__nm_init) }

fn k_strata_kernel_transition_update_record_l_981b729d_u_k4134a71f__nm_init() -> Arc<String> {
return Arc::new(String::from("no transition from "));
}

pub fn k_strata_kernel_transition_update_record_l_981b729d_u_k4134a71f() -> Arc<String> { __nm_konst(44448183676135702u64, "k_strata_kernel_transition_update_record_l_981b729d_u_k4134a71f", k_strata_kernel_transition_update_record_l_981b729d_u_k4134a71f__nm_init) }

fn k_strata_kernel_transition_update_record_l_981b729d_u_k91847ab7__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C15) };
}

pub fn k_strata_kernel_transition_update_record_l_981b729d_u_k91847ab7() -> Tstrata_types_ErrorKind { __nm_konst(3777769415623317057u64, "k_strata_kernel_transition_update_record_l_981b729d_u_k91847ab7", k_strata_kernel_transition_update_record_l_981b729d_u_k91847ab7__nm_init) }

fn k_strata_kernel_transition_update_record_l_981b729d_u_kc8d59ff4__nm_init() -> Arc<String> {
return Arc::new(String::from(" to "));
}

pub fn k_strata_kernel_transition_update_record_l_981b729d_u_kc8d59ff4() -> Arc<String> { __nm_konst(6101846792665522121u64, "k_strata_kernel_transition_update_record_l_981b729d_u_kc8d59ff4", k_strata_kernel_transition_update_record_l_981b729d_u_kc8d59ff4__nm_init) }

fn k_strata_kernel_transition_update_record_l_981b729d_u_kd2a103e2__nm_init() -> Arc<String> {
return Arc::new(String::from("workflow:"));
}

pub fn k_strata_kernel_transition_update_record_l_981b729d_u_kd2a103e2() -> Arc<String> { __nm_konst(16430262115233992756u64, "k_strata_kernel_transition_update_record_l_981b729d_u_kd2a103e2", k_strata_kernel_transition_update_record_l_981b729d_u_kd2a103e2__nm_init) }

fn k_strata_kernel_transition_update_record_l_981b729d_u_ke089c54f__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_transition_update_record_l_981b729d_u_ke089c54f() -> Arc<String> { __nm_konst(5302681634606013234u64, "k_strata_kernel_transition_update_record_l_981b729d_u_ke089c54f", k_strata_kernel_transition_update_record_l_981b729d_u_ke089c54f__nm_init) }

pub fn k_strata_kernel_transition_update_record_l_981b729d_u_o0(mut v_25: Tstd_Tuple2_f84b82fa, mut x_9: Tstrata_types_Value, mut x_10: Tstrata_types_Value, mut a6: Tstd_Tuple4_f68b2802, mut x_16: Arc<String>) -> Tstd_Tuple2_3e8245b2 {
let mut t_26: Big;
let mut t_27: Big;
let mut t_28: u8;
let mut r_48: Arc<String>;
let mut x_49: Arc<String>;
let mut t_50: Arc<Vec<Tstrata_types_Check>>;
let mut t_51: Tstrata_types_Check;
let mut t_52: Arc<Vec<Tstrata_types_Check>>;
let mut x_53: Tstrata_kernel_transition_Draft;
let mut t_54: Tstrata_types_ErrorKind;
let mut t_55: Tstrata_types_DomainError;
let mut t_56: Tstrata_types_Result_c0ca0c52;
let mut r_91: Tstd_Tuple2_3e8245b2;
t_26 = __nm_bofu((((v_25.f_1.len() as u64)) as u128));
t_27 = Big::S(0i64);
t_28 = __nm_beq(t_26, t_27);
if (t_28) != 0 {
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
t_29 = k_strata_kernel_transition_update_record_l_981b729d_u_k4134a71f();
t_30 = k_strata_kernel_debug_types_Value_e585e563(x_9);
t_31 = __nm_cat(t_29, &*{t_30});
t_32 = k_strata_kernel_transition_update_record_l_981b729d_u_kc8d59ff4();
t_33 = __nm_cat(t_31, &*{t_32});
t_34 = k_strata_kernel_debug_types_Value_e585e563(x_10);
r_48 = __nm_cat(t_33, &*{t_34});
} else {
let mut t_35: Tstd_Option_ac72a09a;
let mut t_36: Tstd_Option_ac72a09a;
let mut t_38: u64;
let mut t_39: u64;
let mut r_47: Arc<String>;
t_35 = k_strata_kernel_transition_update_record_l_981b729d_u_k37e22af1();
t_36 = t_35;
t_38 = 0u64;
t_39 = (v_25.f_1.len() as u64);
'l_L_40: loop {
__nm_tick("strata.kernel.transition.update_record/loop0");
let mut t_37: Arc<String>;
let mut r_45: Tstd_Option_ac72a09a;
if ((((t_38) >= (t_39)) as u8)) != 0 {
break 'l_L_40;
} else {
}
t_37 = v_25.f_1[__nm_ix(t_38)].clone();
{ let __nm_s = t_36;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_45 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_37)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
v_41 = __f0;
t_42 = k_strata_kernel_transition_update_record_l_981b729d_u_k39aa5012();
t_43 = __nm_cat(t_42, &*{t_37});
t_44 = __nm_cat(v_41, &*{t_43});
r_45 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_44)) };
}
_ => {
__nm_trap();
}
}
}
t_36 = r_45;
t_38 = (t_38).wrapping_add(1u64);
}
{ let __nm_s = t_36;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_47 = k_strata_kernel_transition_update_record_l_981b729d_u_ke089c54f();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_46: Arc<String>;
v_46 = __f0;
r_47 = v_46;
}
_ => {
__nm_trap();
}
}
}
r_48 = r_47;
}
x_49 = r_48;
t_50 = a6.f_1.f_6.clone();
t_51 = k_strata_kernel_intent_Check_fail_a37ca752_u(x_16, x_49.clone());
t_52 = { let mut __t = t_50; let __v = t_51; __nm_push("strata.kernel.transition.update_record/loop0", &mut __t, __v); __t };
x_53 = Tstrata_kernel_transition_Draft { f_6: t_52, ..a6.f_1 };
t_54 = k_strata_kernel_transition_update_record_l_981b729d_u_k91847ab7();
t_55 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_53.clone(), t_54, x_49);
t_56 = Tstrata_types_Result_c0ca0c52 { v: Arc::new(__nm_Tstrata_types_Result_c0ca0c52::C1(t_55)) };
r_91 = Tstd_Tuple2_3e8245b2 { f_0: t_56, f_1: x_53 };
return r_91;
}

pub fn k_strata_kernel_transition_update_record_l_c19f7220_u(mut a0: Tstrata_kernel_expr_Env, mut a1: Tstrata_types_Value, mut a2: Tstrata_types_Value, mut a3: Arc<Vec<Tstrata_types_WorkflowTransition>>, mut a4: Tstd_Tuple3_4ee3b64b) -> Tstrata_types_Result_8a7c19ee {
'l_tail: loop {
__nm_tick("strata.kernel.transition.update_record/loop0/loop0");
let mut t_0: Big;
let mut t_1: u8;
let mut r_3: u8;
let mut t_4: u8;
let mut r_51: Tstrata_types_Result_8a7c19ee;
t_0 = __nm_bofu((((a3.len() as u64)) as u128));
t_1 = __nm_ble(t_0, a4.f_0.clone());
{ let __nm_s = a4.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2911ac7::C0 => {
r_3 = 0u8;
}
__nm_Tstd_Option_f2911ac7::C1(__f0) => {
r_3 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_4 = ((t_1) | (r_3));
if (t_4) != 0 {
let mut t_5: Tstd_Tuple2_f84b82fa;
t_5 = Tstd_Tuple2_f84b82fa { f_0: a4.f_1, f_1: a4.f_2 };
r_51 = Tstrata_types_Result_8a7c19ee { v: Arc::new(__nm_Tstrata_types_Result_8a7c19ee::C0(t_5)) };
} else {
let mut t_6: Big;
let mut x_7: Tstrata_types_WorkflowTransition;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>;
let mut t_9: Tstd_Option_ac72a09a;
let mut t_10: Tstd_Option_ac72a09a;
let mut t_11: u8;
let mut t_12: u8;
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>;
let mut t_14: Tstd_Option_ac72a09a;
let mut t_15: Tstd_Option_ac72a09a;
let mut t_16: u8;
let mut t_17: u8;
let mut t_18: u8;
let mut r_50: Tstrata_types_Result_8a7c19ee;
let mut tcp_a0: Tstrata_kernel_expr_Env;
let mut tcp_a1: Tstrata_types_Value;
let mut tcp_a2: Tstrata_types_Value;
let mut tcp_a3: Arc<Vec<Tstrata_types_WorkflowTransition>>;
let mut tcp_a4: Tstd_Tuple3_4ee3b64b;
t_6 = __nm_bofu((((a3.len() as u64)) as u128));
if (((__nm_blt(a4.f_0.clone(), Big::S(0i64))) | (__nm_ble(t_6, a4.f_0.clone())))) != 0 {
__nm_fail("strata.kernel.transition.update_record/loop0/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_7 = a3[__nm_ix(((__nm_btos(a4.f_0.clone())) as u64))].clone();
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>) };
t_9 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_7.f_1.clone())) };
t_10 = k_strata_kernel_types_Value_as_str_0cf6370d(a2.clone());
t_11 = k_std_Option_eq_63c8ca36_u(t_8, t_9, t_10);
t_12 = ((t_11) ^ (1u8));
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>) };
t_14 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_7.f_2.clone())) };
t_15 = k_strata_kernel_types_Value_as_str_0cf6370d(a1.clone());
t_16 = k_std_Option_eq_63c8ca36_u(t_13, t_14, t_15);
t_17 = ((t_16) ^ (1u8));
t_18 = ((t_12) | (t_17));
if (t_18) != 0 {
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: Tstd_Tuple3_4ee3b64b;
t_19 = Big::S(1i64);
t_20 = __nm_badd(a4.f_0, t_19);
t_21 = Tstd_Tuple3_4ee3b64b { f_0: t_20, f_1: a4.f_1, f_2: a4.f_2 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_21;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
continue 'l_tail;
} else {
let mut r_49: Tstrata_types_Result_8a7c19ee;
{ let __nm_s = x_7.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
let mut t_22: Tstd_Option_f2911ac7;
let mut t_23: Tstd_Tuple2_f84b82fa;
t_22 = Tstd_Option_f2911ac7 { v: Arc::new(__nm_Tstd_Option_f2911ac7::C1(x_7)) };
t_23 = Tstd_Tuple2_f84b82fa { f_0: t_22, f_1: a4.f_2 };
r_49 = Tstrata_types_Result_8a7c19ee { v: Arc::new(__nm_Tstrata_types_Result_8a7c19ee::C0(t_23)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_24: Tstrata_types_Expr;
let mut t_25: Tstrata_types_Result_f9bc265d;
let mut r_48: Tstrata_types_Result_8a7c19ee;
v_24 = __f0.clone();
t_25 = k_strata_kernel_expr_holds_7b3c8b1f_u(v_24.clone(), a0.clone());
{ let __nm_s = t_25;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
let mut v_26: u8;
let mut r_35: Tstrata_types_Result_8a7c19ee;
v_26 = __f0;
if (v_26) != 0 {
let mut t_27: Tstd_Option_f2911ac7;
let mut t_28: Tstd_Tuple2_f84b82fa;
t_27 = Tstd_Option_f2911ac7 { v: Arc::new(__nm_Tstd_Option_f2911ac7::C1(x_7)) };
t_28 = Tstd_Tuple2_f84b82fa { f_0: t_27, f_1: a4.f_2 };
r_35 = Tstrata_types_Result_8a7c19ee { v: Arc::new(__nm_Tstrata_types_Result_8a7c19ee::C0(t_28)) };
} else {
let mut t_29: Big;
let mut t_30: Big;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<Vec<Arc<String>>>;
let mut t_34: Tstd_Tuple3_4ee3b64b;
t_29 = Big::S(1i64);
t_30 = __nm_badd(a4.f_0, t_29);
t_31 = k_strata_kernel_transition_update_record_l_c19f7220_u_k00c2514d();
t_32 = __nm_cat(x_7.f_0, &*{t_31});
t_33 = { let mut __t = a4.f_2; let __v = t_32; __nm_push("strata.kernel.transition.update_record/loop0/loop0", &mut __t, __v); __t };
t_34 = Tstd_Tuple3_4ee3b64b { f_0: t_30, f_1: a4.f_1, f_2: t_33 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_34;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
continue 'l_tail;
}
r_48 = r_35;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
let mut v_36: Tstrata_types_EvalError;
let mut t_37: Tstd_Option_6699705b;
let mut r_47: Tstrata_types_Result_8a7c19ee;
v_36 = __f0;
t_37 = k_strata_kernel_rules_missing_error_4c4b271b_u(v_24, a0.clone());
{ let __nm_s = t_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
let mut t_38: Big;
let mut t_39: Big;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<Vec<Arc<String>>>;
let mut t_45: Tstd_Tuple3_4ee3b64b;
t_38 = Big::S(1i64);
t_39 = __nm_badd(a4.f_0, t_38);
t_40 = k_strata_kernel_transition_update_record_l_c19f7220_u_k964f2c3a();
t_41 = __nm_cat(x_7.f_0, &*{t_40});
t_42 = k_strata_kernel_model_core_tenant_rule_lan_b91a9241(v_36);
t_43 = __nm_cat(t_41, &*{t_42});
t_44 = { let mut __t = a4.f_2; let __v = t_43; __nm_push("strata.kernel.transition.update_record/loop0/loop0", &mut __t, __v); __t };
t_45 = Tstd_Tuple3_4ee3b64b { f_0: t_39, f_1: a4.f_1, f_2: t_44 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_45;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
continue 'l_tail;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
let mut v_46: Tstrata_types_DomainError;
v_46 = __f0;
r_47 = Tstrata_types_Result_8a7c19ee { v: Arc::new(__nm_Tstrata_types_Result_8a7c19ee::C1(v_46)) };
}
_ => {
__nm_trap();
}
}
}
r_48 = r_47;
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
r_50 = r_49;
}
r_51 = r_50;
}
return r_51;
}
}

fn k_strata_kernel_transition_update_record_l_c19f7220_u_k00c2514d__nm_init() -> Arc<String> {
return Arc::new(String::from(": guard is not true"));
}

pub fn k_strata_kernel_transition_update_record_l_c19f7220_u_k00c2514d() -> Arc<String> { __nm_konst(15965780677680507865u64, "k_strata_kernel_transition_update_record_l_c19f7220_u_k00c2514d", k_strata_kernel_transition_update_record_l_c19f7220_u_k00c2514d__nm_init) }

fn k_strata_kernel_transition_update_record_l_c19f7220_u_k964f2c3a__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_transition_update_record_l_c19f7220_u_k964f2c3a() -> Arc<String> { __nm_konst(2357940360958260768u64, "k_strata_kernel_transition_update_record_l_c19f7220_u_k964f2c3a", k_strata_kernel_transition_update_record_l_c19f7220_u_k964f2c3a__nm_init) }

pub fn k_strata_kernel_transition_update_record_l_f6c2f177_u(mut a0: Tstrata_types_WorkflowTransition, mut a1: Tstrata_kernel_expr_Env, mut a2: Tstrata_kernel_transition_Draft, mut a3: Tstd_Tuple2_29092c41) -> Tstrata_types_Result_b424fc29 {
'l_tail: loop {
__nm_tick("strata.kernel.transition.update_record/loop0/loop1");
let mut t_0: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>;
let mut t_1: Big;
let mut t_2: u8;
let mut r_28: Tstrata_types_Result_b424fc29;
t_0 = k_std_map_entries_72a575c4(a0.f_4.clone());
t_1 = __nm_bofu(((({t_0}.len() as u64)) as u128));
t_2 = __nm_ble(t_1, a3.f_0.clone());
if (t_2) != 0 {
r_28 = Tstrata_types_Result_b424fc29 { v: Arc::new(__nm_Tstrata_types_Result_b424fc29::C0(a3.f_1)) };
} else {
let mut t_3: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>;
let mut t_4: Big;
let mut x_5: Tstd_Tuple2_a2ca5eaf;
let mut x_6: Tstrata_types_Result_862bda5f;
let mut r_27: Tstrata_types_Result_b424fc29;
t_3 = k_std_map_entries_72a575c4(a0.f_4.clone());
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(a3.f_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, a3.f_0.clone())))) != 0 {
__nm_fail("strata.kernel.transition.update_record/loop0/loop1", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_5 = {t_3}[__nm_ix(((__nm_btos(a3.f_0.clone())) as u64))].clone();
x_6 = k_strata_kernel_expr_eval_1a19cd7b_u(x_5.f_1.clone(), a1.clone());
{ let __nm_s = x_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_7: Tstrata_types_Value;
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: Tstd_Tuple2_dbd99d95;
let mut t_11: Arc<Vec<Tstd_Tuple2_dbd99d95>>;
let mut t_12: Tstd_Tuple2_29092c41;
let mut tcp_a0: Tstrata_types_WorkflowTransition;
let mut tcp_a1: Tstrata_kernel_expr_Env;
let mut tcp_a2: Tstrata_kernel_transition_Draft;
let mut tcp_a3: Tstd_Tuple2_29092c41;
v_7 = __f0;
t_8 = Big::S(1i64);
t_9 = __nm_badd(a3.f_0, t_8);
t_10 = Tstd_Tuple2_dbd99d95 { f_0: x_5.f_0, f_1: v_7 };
t_11 = { let mut __t = a3.f_1; let __v = t_10; __nm_push("strata.kernel.transition.update_record/loop0/loop1", &mut __t, __v); __t };
t_12 = Tstd_Tuple2_29092c41 { f_0: t_9, f_1: t_11 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = t_12;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut v_13: Tstrata_types_EvalError;
let mut t_14: Tstd_Option_6699705b;
let mut r_26: Tstrata_types_Result_b424fc29;
v_13 = __f0;
t_14 = k_strata_kernel_rules_missing_error_4c4b271b_u(x_5.f_1, a1);
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
let mut t_15: Tstrata_types_ErrorKind;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Tstrata_types_DomainError;
t_15 = k_strata_kernel_transition_update_record_l_f6c2f177_u_k33dbb5ac();
t_16 = k_strata_kernel_transition_update_record_l_f6c2f177_u_k4f73cf40();
t_17 = __nm_cat(a0.f_0, &*{t_16});
t_18 = x_5.f_0.f_0;
t_19 = __nm_cat(t_17, &*{t_18});
t_20 = k_strata_kernel_transition_update_record_l_f6c2f177_u_k90f132ca();
t_21 = __nm_cat(t_19, &*{t_20});
t_22 = k_strata_kernel_model_core_tenant_rule_lan_b91a9241(v_13);
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = k_strata_kernel_transition_Draft_reject_11a534ca_u(a2, t_15, t_23);
r_26 = Tstrata_types_Result_b424fc29 { v: Arc::new(__nm_Tstrata_types_Result_b424fc29::C1(t_24)) };
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
let mut v_25: Tstrata_types_DomainError;
v_25 = __f0;
r_26 = Tstrata_types_Result_b424fc29 { v: Arc::new(__nm_Tstrata_types_Result_b424fc29::C1(v_25)) };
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
return r_28;
}
}

fn k_strata_kernel_transition_update_record_l_f6c2f177_u_k33dbb5ac__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
}

pub fn k_strata_kernel_transition_update_record_l_f6c2f177_u_k33dbb5ac() -> Tstrata_types_ErrorKind { __nm_konst(5941242156743221381u64, "k_strata_kernel_transition_update_record_l_f6c2f177_u_k33dbb5ac", k_strata_kernel_transition_update_record_l_f6c2f177_u_k33dbb5ac__nm_init) }

fn k_strata_kernel_transition_update_record_l_f6c2f177_u_k4f73cf40__nm_init() -> Arc<String> {
return Arc::new(String::from(": set "));
}

pub fn k_strata_kernel_transition_update_record_l_f6c2f177_u_k4f73cf40() -> Arc<String> { __nm_konst(9969920293144626575u64, "k_strata_kernel_transition_update_record_l_f6c2f177_u_k4f73cf40", k_strata_kernel_transition_update_record_l_f6c2f177_u_k4f73cf40__nm_init) }

fn k_strata_kernel_transition_update_record_l_f6c2f177_u_k90f132ca__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_transition_update_record_l_f6c2f177_u_k90f132ca() -> Arc<String> { __nm_konst(13274794910746575005u64, "k_strata_kernel_transition_update_record_l_f6c2f177_u_k90f132ca", k_strata_kernel_transition_update_record_l_f6c2f177_u_k90f132ca__nm_init) }

pub fn k_strata_kernel_triggers_after_decision_22e27e8d_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_TransitionResult) -> Tstrata_types_Result_738e0f60 {
let mut t_17: Arc<dyn Fn(Tstrata_types_DeltaOp) -> u8>;
let mut t_18: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_19: u8;
let mut t_20: u8;
let mut t_30: Arc<dyn Fn(Tstrata_types_TriggerDef) -> u8>;
let mut t_31: Tstrata_types_TenantSchema;
let mut r_33: Arc<Vec<Tstrata_types_TriggerDef>>;
let mut t_34: u8;
let mut t_35: u8;
let mut t_36: u8;
let mut r_111: Tstrata_types_Result_738e0f60;
t_17 = { (Arc::new(move |_a0: Tstrata_types_DeltaOp| -> u8 { k_strata_kernel_triggers_after_decision_22e27e8d_u_l_0(_a0) }) as Arc<dyn Fn(Tstrata_types_DeltaOp) -> u8>) };
t_18 = a2.f_0.f_5.clone();
t_19 = k_std_array_any_69b704ff_u(t_17, t_18);
t_20 = ((t_19) ^ (1u8));
t_30 = { let __c0 = a2.clone(); (Arc::new(move |_a0: Tstrata_types_TriggerDef| -> u8 { k_strata_kernel_triggers_after_decision_22e27e8d_u_l_21(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TriggerDef) -> u8>) };
t_31 = a0.f_0.f_5.clone();
{ let __nm_s = t_31.f_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_33 = k_strata_kernel_triggers_after_decision_22e27e8d_u_k87790b37();
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
let mut v_32: Tstd_Map_a25d6b91;
v_32 = __f0;
r_33 = k_std_map_values_bef05adb(v_32);
}
_ => {
__nm_trap();
}
}
}
t_34 = k_std_array_any_ce61b426_u(t_30, r_33);
t_35 = ((t_34) ^ (1u8));
t_36 = ((t_20) & (t_35));
if (t_36) != 0 {
r_111 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(a2)) };
} else {
let mut t_37: Tstd_Option_6085bea9;
let mut t_38: Tstrata_types_Result_11ae3666;
let mut r_110: Tstrata_types_Result_738e0f60;
t_37 = Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C1(a0.f_0)) };
t_38 = k_strata_kernel_transition_apply_delta_42a1018f_u(t_37, a2.f_0.clone());
{ let __nm_s = t_38;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
let mut v_39: Tstrata_types_TenantState;
let mut t_57: Arc<dyn Fn(Tstrata_types_DeltaOp) -> u8>;
let mut t_58: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_59: u8;
let mut r_60: Tstd_Tuple2_5bad734d;
let mut x_61: Tstd_Tuple2_5bad734d;
let mut t_62: Tstrata_types_TenantSchema;
let mut r_108: Tstrata_types_Result_738e0f60;
v_39 = __f0;
t_57 = { (Arc::new(move |_a0: Tstrata_types_DeltaOp| -> u8 { k_strata_kernel_triggers_after_decision_22e27e8d_u_l_40(_a0) }) as Arc<dyn Fn(Tstrata_types_DeltaOp) -> u8>) };
t_58 = a2.f_0.f_5.clone();
t_59 = k_std_array_any_69b704ff_u(t_57, t_58);
if (t_59) != 0 {
r_60 = k_strata_kernel_triggers_suspend_lost_c4a241bb_u(v_39, a1.clone(), a2);
} else {
r_60 = Tstd_Tuple2_5bad734d { f_0: v_39, f_1: a2 };
}
x_61 = r_60;
t_62 = x_61.f_0.f_5.clone();
{ let __nm_s = t_62.f_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_108 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(x_61.f_1)) };
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
let mut v_63: Tstd_Map_a25d6b91;
let mut r_65: u32;
let mut x_66: u32;
let mut t_67: Arc<Vec<Tstrata_types_DomainEvent>>;
let mut t_68: Tstrata_types_Result_90c6d74e;
let mut t_69: Tstrata_types_Result_90c6d74e;
let mut t_71: u64;
let mut t_72: u64;
let mut r_107: Tstrata_types_Result_738e0f60;
v_63 = __f0;
{ let __nm_s = a1.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
r_65 = 0u32;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
let mut v_64: u32;
v_64 = __f0.clone();
r_65 = v_64;
}
_ => {
__nm_trap();
}
}
}
x_66 = r_65;
t_67 = x_61.f_1.f_1.clone();
t_68 = k_strata_kernel_triggers_after_decision_22e27e8d_u_k708489ca();
t_69 = t_68;
t_71 = 0u64;
t_72 = (t_67.len() as u64);
'l_L_73: loop {
__nm_tick("strata.kernel.triggers.after_decision");
let mut t_70: Tstrata_types_DomainEvent;
let mut r_101: Tstrata_types_Result_90c6d74e;
if ((((t_71) >= (t_72)) as u8)) != 0 {
break 'l_L_73;
} else {
}
t_70 = t_67[__nm_ix(t_71)].clone();
{ let __nm_s = t_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_90c6d74e::C0(__f0) => {
let mut v_74: Arc<Vec<Tstrata_types_Effect>>;
let mut t_75: Tstrata_types_TenantId;
let mut t_76: u8;
let mut t_77: u8;
let mut r_99: Tstrata_types_Result_90c6d74e;
v_74 = __f0;
t_75 = x_61.f_0.f_0.clone();
t_76 = k_strata_types_TenantId_eq_dc38ce95_u(t_70.f_0.clone(), t_75);
t_77 = ((t_76) ^ (1u8));
if (t_77) != 0 {
r_99 = Tstrata_types_Result_90c6d74e { v: Arc::new(__nm_Tstrata_types_Result_90c6d74e::C0(v_74)) };
} else {
let mut t_78: Arc<Vec<Tstrata_types_TriggerDef>>;
let mut t_79: Tstrata_types_Result_90c6d74e;
let mut t_80: Tstrata_types_Result_90c6d74e;
let mut t_82: u64;
let mut t_83: u64;
t_78 = k_std_map_values_bef05adb(v_63.clone());
t_79 = Tstrata_types_Result_90c6d74e { v: Arc::new(__nm_Tstrata_types_Result_90c6d74e::C0(v_74)) };
t_80 = t_79;
t_82 = 0u64;
t_83 = (t_78.len() as u64);
'l_L_84: loop {
__nm_tick("strata.kernel.triggers.after_decision");
let mut t_81: Tstrata_types_TriggerDef;
let mut r_98: Tstrata_types_Result_90c6d74e;
if ((((t_82) >= (t_83)) as u8)) != 0 {
break 'l_L_84;
} else {
}
t_81 = t_78[__nm_ix(t_82)].clone();
{ let __nm_s = t_80;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_90c6d74e::C0(__f0) => {
let mut v_85: Arc<Vec<Tstrata_types_Effect>>;
let mut t_86: u8;
let mut r_96: Tstrata_types_Result_90c6d74e;
v_85 = __f0;
t_86 = k_strata_kernel_triggers_matches_32fba31e_u(t_81.f_1.clone(), t_70.f_6.clone());
if (t_86) != 0 {
let mut t_87: Tstrata_kernel_rules_Lookup;
let mut t_88: Tstrata_types_TenantSchema;
let mut t_89: Tstrata_types_Result_435492ef;
let mut r_95: Tstrata_types_Result_90c6d74e;
t_87 = Tstrata_kernel_rules_Lookup { f_0: x_61.f_0.clone(), f_1: a0.f_1.clone() };
t_88 = x_61.f_0.f_5.clone();
t_89 = k_strata_kernel_triggers_decide_ed5e35e5_u(t_87, t_88, a1.clone(), x_66, t_70.clone(), t_81);
{ let __nm_s = t_89;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_435492ef::C0(__f0) => {
let mut v_90: Tstd_Option_2353a9db;
let mut r_93: Tstrata_types_Result_90c6d74e;
v_90 = __f0;
{ let __nm_s = v_90;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2353a9db::C0 => {
r_93 = Tstrata_types_Result_90c6d74e { v: Arc::new(__nm_Tstrata_types_Result_90c6d74e::C0(v_85)) };
}
__nm_Tstd_Option_2353a9db::C1(__f0) => {
let mut v_91: Tstrata_types_Effect;
let mut t_92: Arc<Vec<Tstrata_types_Effect>>;
v_91 = __f0;
t_92 = { let mut __t = v_85; let __v = v_91; __nm_push("strata.kernel.triggers.after_decision", &mut __t, __v); __t };
r_93 = Tstrata_types_Result_90c6d74e { v: Arc::new(__nm_Tstrata_types_Result_90c6d74e::C0(t_92)) };
}
_ => {
__nm_trap();
}
}
}
r_95 = r_93;
}
__nm_Tstrata_types_Result_435492ef::C1(__f0) => {
let mut v_94: Tstrata_types_DomainError;
v_94 = __f0;
r_95 = Tstrata_types_Result_90c6d74e { v: Arc::new(__nm_Tstrata_types_Result_90c6d74e::C1(v_94)) };
}
_ => {
__nm_trap();
}
}
}
r_96 = r_95;
} else {
r_96 = Tstrata_types_Result_90c6d74e { v: Arc::new(__nm_Tstrata_types_Result_90c6d74e::C0(v_85)) };
}
r_98 = r_96;
}
__nm_Tstrata_types_Result_90c6d74e::C1(__f0) => {
let mut v_97: Tstrata_types_DomainError;
v_97 = __f0;
r_98 = Tstrata_types_Result_90c6d74e { v: Arc::new(__nm_Tstrata_types_Result_90c6d74e::C1(v_97)) };
}
_ => {
__nm_trap();
}
}
}
t_80 = r_98;
t_82 = (t_82).wrapping_add(1u64);
}
r_99 = t_80;
}
r_101 = r_99;
}
__nm_Tstrata_types_Result_90c6d74e::C1(__f0) => {
let mut v_100: Tstrata_types_DomainError;
v_100 = __f0;
r_101 = Tstrata_types_Result_90c6d74e { v: Arc::new(__nm_Tstrata_types_Result_90c6d74e::C1(v_100)) };
}
_ => {
__nm_trap();
}
}
}
t_69 = r_101;
t_71 = (t_71).wrapping_add(1u64);
}
{ let __nm_s = t_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_90c6d74e::C0(__f0) => {
let mut v_102: Arc<Vec<Tstrata_types_Effect>>;
let mut t_103: Arc<Vec<Tstrata_types_Effect>>;
let mut t_104: Arc<Vec<Tstrata_types_Effect>>;
let mut t_105: Tstrata_types_TransitionResult;
v_102 = __f0;
t_103 = x_61.f_1.f_2.clone();
t_104 = k_std_array_concat_2bf125dc_u(t_103, v_102);
t_105 = Tstrata_types_TransitionResult { f_2: t_104, ..x_61.f_1 };
r_107 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(t_105)) };
}
__nm_Tstrata_types_Result_90c6d74e::C1(__f0) => {
let mut v_106: Tstrata_types_DomainError;
v_106 = __f0;
r_107 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_106)) };
}
_ => {
__nm_trap();
}
}
}
r_108 = r_107;
}
_ => {
__nm_trap();
}
}
}
r_110 = r_108;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
let mut v_109: Tstrata_types_DomainError;
v_109 = __f0;
r_110 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_109)) };
}
_ => {
__nm_trap();
}
}
}
r_111 = r_110;
}
return r_111;
}

pub fn k_strata_kernel_triggers_decide_ed5e35e5_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_Context, mut a3: u32, mut a4: Tstrata_types_DomainEvent, mut a5: Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef {
let mut x_0: Tstrata_types_Timestamp;
let mut r_2: u8;
let mut x_3: u8;
let mut r_248: Tstrata_types_Result_435492ef;
x_0 = a2.f_3;
{ let __nm_s = a5.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_2 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
let mut v_1: u8;
v_1 = __f0.clone();
r_2 = v_1;
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
if (x_3) != 0 {
r_248 = k_strata_kernel_triggers_decide_ed5e35e5_u_kfc687bec();
} else {
r_248 = k_strata_kernel_triggers_decide_ed5e35e5_u_o0(a1, a5, a4, a3, a0, x_0);
}
return r_248;
}

fn k_strata_kernel_triggers_decide_ed5e35e5_u_k277b47ac__nm_init() -> Tstrata_types_AutomationExceptionReason {
return Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C2) };
}

pub fn k_strata_kernel_triggers_decide_ed5e35e5_u_k277b47ac() -> Tstrata_types_AutomationExceptionReason { __nm_konst(1168345077564706715u64, "k_strata_kernel_triggers_decide_ed5e35e5_u_k277b47ac", k_strata_kernel_triggers_decide_ed5e35e5_u_k277b47ac__nm_init) }

fn k_strata_kernel_triggers_decide_ed5e35e5_u_k49eda3af__nm_init() -> Arc<String> {
return Arc::new(String::from(" is suspended: its definer may not confer role "));
}

pub fn k_strata_kernel_triggers_decide_ed5e35e5_u_k49eda3af() -> Arc<String> { __nm_konst(15693677499835290606u64, "k_strata_kernel_triggers_decide_ed5e35e5_u_k49eda3af", k_strata_kernel_triggers_decide_ed5e35e5_u_k49eda3af__nm_init) }

pub fn k_strata_kernel_triggers_decide_ed5e35e5_u_o0(mut a1: Tstrata_types_TenantSchema, mut a5: Tstrata_types_TriggerDef, mut a4: Tstrata_types_DomainEvent, mut a3: u32, mut a0: Tstrata_kernel_rules_Lookup, mut x_0: Tstrata_types_Timestamp) -> Tstrata_types_Result_435492ef {
let mut r_6: Tstd_Option_83b42bd5;
let mut r_247: Tstrata_types_Result_435492ef;
let mut r_248: Tstrata_types_Result_435492ef;
{ let __nm_s = a1.f_11.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_6 = k_strata_kernel_triggers_decide_ed5e35e5_u_k13ca7381();
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
let mut v_4: Tstd_Map_2d8a65c3;
let mut t_5: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>;
v_4 = __f0.clone();
t_5 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
r_6 = k_std_map_get_6bbdd595_u(t_5, v_4, a5.f_3.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_83b42bd5::C0 => {
let mut t_7: Tstrata_types_AutomationExceptionReason;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Tstrata_types_AutomationDecline;
let mut t_15: Tstrata_types_Effect;
let mut t_16: Tstd_Option_2353a9db;
t_7 = k_strata_kernel_triggers_decide_ed5e35e5_u_ka44f2cec();
t_8 = k_strata_kernel_triggers_decide_ed5e35e5_u_k080c7cd4();
t_9 = a5.f_3.f_0.clone();
t_10 = k_strata_kernel_triggers_decide_ed5e35e5_u_ka4f259b7();
t_11 = __nm_cat(t_9, &*{t_10});
t_12 = __nm_cat(t_8, &*{t_11});
t_13 = k_strata_kernel_triggers_detail_7631d0fc(t_12);
t_14 = Tstrata_types_AutomationDecline { f_0: a5.f_0, f_1: a5.f_3, f_2: a4.f_1, f_3: a3, f_4: t_7, f_5: t_13 };
t_15 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_14)) };
t_16 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_15)) };
r_247 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_16)) };
}
__nm_Tstd_Option_83b42bd5::C1(__f0) => {
let mut v_17: Tstrata_types_AutomationDef;
v_17 = __f0;
r_247 = k_strata_kernel_triggers_decide_ed5e35e5_u_o1(v_17, a0, x_0, a4, a3, a5, a1);
}
_ => {
__nm_trap();
}
}
}
r_248 = r_247;
return r_248;
}

pub fn k_strata_kernel_triggers_decide_ed5e35e5_u_o1(mut v_17: Tstrata_types_AutomationDef, mut a0: Tstrata_kernel_rules_Lookup, mut x_0: Tstrata_types_Timestamp, mut a4: Tstrata_types_DomainEvent, mut a3: u32, mut a5: Tstrata_types_TriggerDef, mut a1: Tstrata_types_TenantSchema) -> Tstrata_types_Result_435492ef {
let mut r_246: Tstrata_types_Result_435492ef;
let mut r_247: Tstrata_types_Result_435492ef;
{ let __nm_s = v_17.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_9106fc70::C0 => {
r_246 = k_strata_kernel_triggers_decide_ed5e35e5_u_o2(v_17, a0, x_0, a4, a3, a5, a1);
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
let mut v_234: Tstrata_types_RoleId;
v_234 = __f0.clone();
r_246 = k_strata_kernel_triggers_decide_ed5e35e5_u_o11(v_17, v_234, a5, a4, a3);
}
_ => {
__nm_trap();
}
}
}
r_247 = r_246;
return r_247;
}

pub fn k_strata_kernel_triggers_decide_ed5e35e5_u_o11(mut v_17: Tstrata_types_AutomationDef, mut v_234: Tstrata_types_RoleId, mut a5: Tstrata_types_TriggerDef, mut a4: Tstrata_types_DomainEvent, mut a3: u32) -> Tstrata_types_Result_435492ef {
let mut t_235: Tstrata_types_AutomationExceptionReason;
let mut t_236: Arc<String>;
let mut t_237: Arc<String>;
let mut t_238: Arc<String>;
let mut t_239: Arc<String>;
let mut t_240: Arc<String>;
let mut t_241: Arc<String>;
let mut t_242: Arc<String>;
let mut t_243: Tstrata_types_AutomationDecline;
let mut t_244: Tstrata_types_Effect;
let mut t_245: Tstd_Option_2353a9db;
let mut r_246: Tstrata_types_Result_435492ef;
t_235 = k_strata_kernel_triggers_decide_ed5e35e5_u_k277b47ac();
t_236 = k_strata_kernel_triggers_decide_ed5e35e5_u_k080c7cd4();
t_237 = v_17.f_0.f_0;
t_238 = k_strata_kernel_triggers_decide_ed5e35e5_u_k49eda3af();
t_239 = __nm_cat(t_238, &*{v_234.f_0});
t_240 = __nm_cat(t_237, &*{t_239});
t_241 = __nm_cat(t_236, &*{t_240});
t_242 = k_strata_kernel_triggers_detail_7631d0fc(t_241);
t_243 = Tstrata_types_AutomationDecline { f_0: a5.f_0, f_1: a5.f_3, f_2: a4.f_1, f_3: a3, f_4: t_235, f_5: t_242 };
t_244 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_243)) };
t_245 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_244)) };
r_246 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_245)) };
return r_246;
}

pub fn k_strata_kernel_triggers_decide_ed5e35e5_u_o2(mut v_17: Tstrata_types_AutomationDef, mut a0: Tstrata_kernel_rules_Lookup, mut x_0: Tstrata_types_Timestamp, mut a4: Tstrata_types_DomainEvent, mut a3: u32, mut a5: Tstrata_types_TriggerDef, mut a1: Tstrata_types_TenantSchema) -> Tstrata_types_Result_435492ef {
let mut t_18: u8;
let mut r_233: Tstrata_types_Result_435492ef;
let mut r_246: Tstrata_types_Result_435492ef;
t_18 = k_strata_kernel_activation_is_active_34143fdf(v_17.clone());
if (t_18) != 0 {
r_233 = k_strata_kernel_triggers_decide_ed5e35e5_u_o3(v_17, a0, x_0, a4, a3, a5, a1);
} else {
let mut t_227: Tstrata_types_AutomationExceptionReason;
let mut t_228: Arc<String>;
let mut t_229: Arc<String>;
let mut t_230: Tstrata_types_AutomationDecline;
let mut t_231: Tstrata_types_Effect;
let mut t_232: Tstd_Option_2353a9db;
t_227 = k_strata_kernel_triggers_decide_ed5e35e5_u_k294afc9f();
t_228 = k_strata_kernel_activation_inactive_detail_6fd0121a(v_17);
t_229 = k_strata_kernel_triggers_detail_7631d0fc(t_228);
t_230 = Tstrata_types_AutomationDecline { f_0: a5.f_0, f_1: a5.f_3, f_2: a4.f_1, f_3: a3, f_4: t_227, f_5: t_229 };
t_231 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_230)) };
t_232 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_231)) };
r_233 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_232)) };
}
r_246 = r_233;
return r_246;
}

pub fn k_strata_kernel_triggers_decide_ed5e35e5_u_o3(mut v_17: Tstrata_types_AutomationDef, mut a0: Tstrata_kernel_rules_Lookup, mut x_0: Tstrata_types_Timestamp, mut a4: Tstrata_types_DomainEvent, mut a3: u32, mut a5: Tstrata_types_TriggerDef, mut a1: Tstrata_types_TenantSchema) -> Tstrata_types_Result_435492ef {
let mut t_19: Tstrata_types_PrincipalId;
let mut x_20: Tstrata_types_Principal;
let mut x_21: Tstd_Set_a4e5261e;
let mut t_22: Tstrata_types_Result_cd1932ba;
let mut r_226: Tstrata_types_Result_435492ef;
let mut r_233: Tstrata_types_Result_435492ef;
t_19 = k_strata_kernel_automation_automation_prin_d898dc0a(v_17.f_0.clone());
x_20 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(t_19)) };
x_21 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.f_0.clone(), x_20.clone());
t_22 = k_strata_kernel_triggers_scopes_1ea1b1f9_u(a0.clone(), x_20.clone(), x_0.clone(), a4.f_6.clone());
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cd1932ba::C0(__f0) => {
let mut v_23: Tstd_Option_552c482f;
v_23 = __f0;
r_226 = k_strata_kernel_triggers_decide_ed5e35e5_u_o4(v_23, a4, a3, a5, a0, x_0, x_20, x_21, v_17, a1);
}
__nm_Tstrata_types_Result_cd1932ba::C1(__f0) => {
let mut v_225: Tstrata_types_DomainError;
v_225 = __f0;
r_226 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(v_225)) };
}
_ => {
__nm_trap();
}
}
}
r_233 = r_226;
return r_233;
}

pub fn k_strata_kernel_triggers_decide_ed5e35e5_u_o4(mut v_23: Tstd_Option_552c482f, mut a4: Tstrata_types_DomainEvent, mut a3: u32, mut a5: Tstrata_types_TriggerDef, mut a0: Tstrata_kernel_rules_Lookup, mut x_0: Tstrata_types_Timestamp, mut x_20: Tstrata_types_Principal, mut x_21: Tstd_Set_a4e5261e, mut v_17: Tstrata_types_AutomationDef, mut a1: Tstrata_types_TenantSchema) -> Tstrata_types_Result_435492ef {
let mut r_224: Tstrata_types_Result_435492ef;
let mut r_226: Tstrata_types_Result_435492ef;
{ let __nm_s = v_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_552c482f::C0 => {
r_224 = k_strata_kernel_triggers_decide_ed5e35e5_u_kfc687bec();
}
__nm_Tstd_Option_552c482f::C1(__f0) => {
let mut v_24: Tstrata_kernel_triggers_Scopes;
v_24 = __f0;
r_224 = k_strata_kernel_triggers_decide_ed5e35e5_u_o5(a4, a3, a5, a0, v_24, x_0, x_20, x_21, v_17, a1);
}
_ => {
__nm_trap();
}
}
}
r_226 = r_224;
return r_226;
}

pub fn k_strata_kernel_triggers_decide_ed5e35e5_u_o5(mut a4: Tstrata_types_DomainEvent, mut a3: u32, mut a5: Tstrata_types_TriggerDef, mut a0: Tstrata_kernel_rules_Lookup, mut v_24: Tstrata_kernel_triggers_Scopes, mut x_0: Tstrata_types_Timestamp, mut x_20: Tstrata_types_Principal, mut x_21: Tstd_Set_a4e5261e, mut v_17: Tstrata_types_AutomationDef, mut a1: Tstrata_types_TenantSchema) -> Tstrata_types_Result_435492ef {
let mut x_25: Tstd_Map_7ba94ddd;
let mut t_26: Tstd_Option_af2ab5ca;
let mut x_27: Tstrata_kernel_expr_Env;
let mut r_223: Tstrata_types_Result_435492ef;
let mut r_224: Tstrata_types_Result_435492ef;
x_25 = k_strata_kernel_triggers_event_params_f9461f6b_u(a4.clone(), a3, a5.f_1.clone());
t_26 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a0.clone())) };
x_27 = Tstrata_kernel_expr_Env { f_0: v_24.f_0.clone(), f_1: v_24.f_1.clone(), f_2: v_24.f_2.clone(), f_3: x_25.clone(), f_4: x_0.clone(), f_5: x_20.clone(), f_6: x_21.clone(), f_7: t_26 };
{ let __nm_s = a5.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_223 = k_strata_kernel_triggers_decide_ed5e35e5_u_o6(a3, a5, a4, v_17, a1, x_25, a0, x_20, x_21, x_0, v_24, x_27);
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_107: Tstrata_types_Expr;
v_107 = __f0.clone();
r_223 = k_strata_kernel_triggers_decide_ed5e35e5_u_o7(a0, x_20, x_21, x_0, v_107, v_24, x_27, a3, a5, a4, v_17, a1, x_25);
}
_ => {
__nm_trap();
}
}
}
r_224 = r_223;
return r_224;
}

pub fn k_strata_kernel_triggers_event_params_f9461f6b_u(mut a0: Tstrata_types_DomainEvent, mut a1: u32, mut a2: Tstrata_types_TriggerEvent) -> Tstd_Map_7ba94ddd {
let mut r_332: Tstd_Map_7ba94ddd;
{ let __nm_s = a0.f_6.clone();
match &*__nm_s.v {
__nm_Tstrata_types_EventBody::C4(__f0, __f1, __f2) => {
let mut v_89: Tstd_Option_ccceeea5;
v_89 = __f2.clone();
r_332 = k_strata_kernel_triggers_event_params_f9461f6b_u_o0(v_89, a0, a1, a2);
}
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
let mut v_268: Tstrata_types_LedgerOwner;
let mut v_269: Tstrata_types_LedgerUnit;
let mut v_271: Tstrata_types_LedgerAmount;
let mut v_272: Tstrata_types_LedgerAmount;
let mut v_273: Tstrata_types_LedgerAmount;
let mut v_274: u64;
let mut v_275: Arc<String>;
v_268 = __f1.clone();
v_269 = __f2.clone();
v_271 = __f4.clone();
v_272 = __f5.clone();
v_273 = __f6.clone();
v_274 = __f7.clone();
v_275 = __f8.clone();
r_332 = k_strata_kernel_triggers_event_params_f9461f6b_u_o1(a0, a1, v_268, v_269, v_271, v_272, v_273, v_274, v_275);
}
_ => {
r_332 = k_strata_kernel_triggers_event_params_f9461f6b_u_o2(a0, a1);
}
}
}
return r_332;
}

fn k_strata_kernel_triggers_event_params_f9461f6b_u_k91964dd7__nm_init() -> Arc<String> {
return Arc::new(String::from("amount"));
}

pub fn k_strata_kernel_triggers_event_params_f9461f6b_u_k91964dd7() -> Arc<String> { __nm_konst(5867195697210157392u64, "k_strata_kernel_triggers_event_params_f9461f6b_u_k91964dd7", k_strata_kernel_triggers_event_params_f9461f6b_u_k91964dd7__nm_init) }

fn k_strata_kernel_triggers_event_params_f9461f6b_u_ka206bbbd__nm_init() -> Arc<String> {
return Arc::new(String::from("entry_sequence"));
}

pub fn k_strata_kernel_triggers_event_params_f9461f6b_u_ka206bbbd() -> Arc<String> { __nm_konst(13102770414322405373u64, "k_strata_kernel_triggers_event_params_f9461f6b_u_ka206bbbd", k_strata_kernel_triggers_event_params_f9461f6b_u_ka206bbbd__nm_init) }

fn k_strata_kernel_triggers_event_params_f9461f6b_u_ka91dd20a__nm_init() -> Arc<String> {
return Arc::new(String::from("balance_before"));
}

pub fn k_strata_kernel_triggers_event_params_f9461f6b_u_ka91dd20a() -> Arc<String> { __nm_konst(8088504631384921380u64, "k_strata_kernel_triggers_event_params_f9461f6b_u_ka91dd20a", k_strata_kernel_triggers_event_params_f9461f6b_u_ka91dd20a__nm_init) }

fn k_strata_kernel_triggers_event_params_f9461f6b_u_kc61e589b__nm_init() -> Arc<String> {
return Arc::new(String::from("reason"));
}

pub fn k_strata_kernel_triggers_event_params_f9461f6b_u_kc61e589b() -> Arc<String> { __nm_konst(14242637469645322550u64, "k_strata_kernel_triggers_event_params_f9461f6b_u_kc61e589b", k_strata_kernel_triggers_event_params_f9461f6b_u_kc61e589b__nm_init) }

fn k_strata_kernel_triggers_event_params_f9461f6b_u_kfba95456__nm_init() -> Arc<String> {
return Arc::new(String::from("balance"));
}

pub fn k_strata_kernel_triggers_event_params_f9461f6b_u_kfba95456() -> Arc<String> { __nm_konst(2507778877167062266u64, "k_strata_kernel_triggers_event_params_f9461f6b_u_kfba95456", k_strata_kernel_triggers_event_params_f9461f6b_u_kfba95456__nm_init) }

pub fn k_strata_kernel_triggers_event_params_f9461f6b_u_o1(mut a0: Tstrata_types_DomainEvent, mut a1: u32, mut v_268: Tstrata_types_LedgerOwner, mut v_269: Tstrata_types_LedgerUnit, mut v_271: Tstrata_types_LedgerAmount, mut v_272: Tstrata_types_LedgerAmount, mut v_273: Tstrata_types_LedgerAmount, mut v_274: u64, mut v_275: Arc<String>) -> Tstd_Map_7ba94ddd {
let mut t_276: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_277: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_278: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_279: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_280: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_281: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_282: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_283: i64;
let mut t_284: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_285: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_286: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_287: Tstd_Map_7ba94ddd;
let mut t_288: Arc<String>;
let mut t_289: Big;
let mut t_290: Big;
let mut t_291: u8;
let mut r_294: i64;
let mut t_295: Tstrata_types_Value;
let mut t_296: Tstd_Map_7ba94ddd;
let mut t_297: Arc<String>;
let mut t_298: Tstrata_types_Value;
let mut t_299: Tstd_Map_7ba94ddd;
let mut t_300: Arc<String>;
let mut t_301: i64;
let mut t_302: Tstrata_types_Value;
let mut t_303: Tstd_Map_7ba94ddd;
let mut t_304: Arc<String>;
let mut r_307: Tstrata_types_Value;
let mut t_308: Tstd_Map_7ba94ddd;
let mut t_309: Arc<String>;
let mut t_310: Tstrata_types_Value;
let mut t_311: Tstd_Map_7ba94ddd;
let mut t_312: Arc<String>;
let mut t_313: Tstrata_types_Value;
let mut t_314: Tstd_Map_7ba94ddd;
let mut t_315: Arc<String>;
let mut t_316: Tstrata_types_Value;
let mut t_317: Tstd_Map_7ba94ddd;
let mut t_318: Arc<String>;
let mut t_319: Tstrata_types_Value;
let mut t_320: Tstd_Map_7ba94ddd;
let mut t_321: Arc<String>;
let mut t_322: Big;
let mut t_323: Big;
let mut t_324: u8;
let mut r_327: i64;
let mut t_328: Tstrata_types_Value;
let mut t_329: Tstd_Map_7ba94ddd;
let mut t_330: Arc<String>;
let mut t_331: Tstrata_types_Value;
let mut r_332: Tstd_Map_7ba94ddd;
t_276 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_277 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_278 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_279 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_280 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_281 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_282 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_283 = a0.f_3.f_0;
t_284 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_285 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_286 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_287 = k_std_map_empty_a5915e25();
t_288 = k_strata_kernel_triggers_event_params_f9461f6b_u_kc9276acd();
t_289 = __nm_bofu(((a0.f_1.clone()) as u128));
t_290 = Big::S(9223372036854775807i64);
t_291 = __nm_ble(t_289, t_290);
if (t_291) != 0 {
let mut t_292: Big;
t_292 = __nm_bofu(((a0.f_1) as u128));
if (((__nm_blt(t_292.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_292.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_294 = ((__nm_btos(t_292)) as i64);
} else {
let mut t_293: Big;
t_293 = Big::S(9223372036854775807i64);
if (((__nm_blt(t_293.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_293.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_294 = ((__nm_btos(t_293)) as i64);
}
t_295 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(r_294)) };
t_296 = k_std_map_insert_6f72ce72_u(t_286, t_287, t_288, t_295);
t_297 = k_strata_kernel_triggers_event_params_f9461f6b_u_kdd049404();
t_298 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(x_283)) };
t_299 = k_std_map_insert_6f72ce72_u(t_285, t_296, t_297, t_298);
t_300 = k_strata_kernel_triggers_event_params_f9461f6b_u_k210057b4();
t_301 = ((a1) as i64);
t_302 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_301)) };
t_303 = k_std_map_insert_6f72ce72_u(t_284, t_299, t_300, t_302);
t_304 = k_strata_kernel_triggers_event_params_f9461f6b_u_k3c5a27d0();
{ let __nm_s = v_268;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
let mut v_305: Tstrata_types_PrincipalId;
v_305 = __f0;
r_307 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_305.f_0)) };
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
r_307 = k_strata_kernel_triggers_event_params_f9461f6b_u_k82347a52();
}
_ => {
__nm_trap();
}
}
}
t_308 = k_std_map_insert_6f72ce72_u(t_282, t_303, t_304, r_307);
t_309 = k_strata_kernel_triggers_event_params_f9461f6b_u_kbc71ce60();
t_310 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_269.f_0)) };
t_311 = k_std_map_insert_6f72ce72_u(t_281, t_308, t_309, t_310);
t_312 = k_strata_kernel_triggers_event_params_f9461f6b_u_k91964dd7();
t_313 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_271.f_0)) };
t_314 = k_std_map_insert_6f72ce72_u(t_280, t_311, t_312, t_313);
t_315 = k_strata_kernel_triggers_event_params_f9461f6b_u_kfba95456();
t_316 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_272.f_0)) };
t_317 = k_std_map_insert_6f72ce72_u(t_279, t_314, t_315, t_316);
t_318 = k_strata_kernel_triggers_event_params_f9461f6b_u_ka91dd20a();
t_319 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(v_273.f_0)) };
t_320 = k_std_map_insert_6f72ce72_u(t_278, t_317, t_318, t_319);
t_321 = k_strata_kernel_triggers_event_params_f9461f6b_u_ka206bbbd();
t_322 = __nm_bofu(((v_274) as u128));
t_323 = Big::S(9223372036854775807i64);
t_324 = __nm_ble(t_322, t_323);
if (t_324) != 0 {
let mut t_325: Big;
t_325 = __nm_bofu(((v_274) as u128));
if (((__nm_blt(t_325.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_325.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_327 = ((__nm_btos(t_325)) as i64);
} else {
let mut t_326: Big;
t_326 = Big::S(9223372036854775807i64);
if (((__nm_blt(t_326.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_326.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_327 = ((__nm_btos(t_326)) as i64);
}
t_328 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(r_327)) };
t_329 = k_std_map_insert_6f72ce72_u(t_277, t_320, t_321, t_328);
t_330 = k_strata_kernel_triggers_event_params_f9461f6b_u_kc61e589b();
t_331 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_275)) };
r_332 = k_std_map_insert_6f72ce72_u(t_276, t_329, t_330, t_331);
return r_332;
}

pub fn k_strata_kernel_triggers_event_params_f9461f6b_u_o2(mut a0: Tstrata_types_DomainEvent, mut a1: u32) -> Tstd_Map_7ba94ddd {
let mut x_1: i64;
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_5: Tstd_Map_7ba94ddd;
let mut t_6: Arc<String>;
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: u8;
let mut r_12: i64;
let mut t_13: Tstrata_types_Value;
let mut t_14: Tstd_Map_7ba94ddd;
let mut t_15: Arc<String>;
let mut t_16: Tstrata_types_Value;
let mut t_17: Tstd_Map_7ba94ddd;
let mut t_18: Arc<String>;
let mut t_19: i64;
let mut t_20: Tstrata_types_Value;
let mut r_332: Tstd_Map_7ba94ddd;
x_1 = a0.f_3.f_0;
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_3 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_4 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_5 = k_std_map_empty_a5915e25();
t_6 = k_strata_kernel_triggers_event_params_f9461f6b_u_kc9276acd();
t_7 = __nm_bofu(((a0.f_1.clone()) as u128));
t_8 = Big::S(9223372036854775807i64);
t_9 = __nm_ble(t_7, t_8);
if (t_9) != 0 {
let mut t_10: Big;
t_10 = __nm_bofu(((a0.f_1) as u128));
if (((__nm_blt(t_10.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_10.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_12 = ((__nm_btos(t_10)) as i64);
} else {
let mut t_11: Big;
t_11 = Big::S(9223372036854775807i64);
if (((__nm_blt(t_11.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_11.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_12 = ((__nm_btos(t_11)) as i64);
}
t_13 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(r_12)) };
t_14 = k_std_map_insert_6f72ce72_u(t_4, t_5, t_6, t_13);
t_15 = k_strata_kernel_triggers_event_params_f9461f6b_u_kdd049404();
t_16 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(x_1)) };
t_17 = k_std_map_insert_6f72ce72_u(t_3, t_14, t_15, t_16);
t_18 = k_strata_kernel_triggers_event_params_f9461f6b_u_k210057b4();
t_19 = ((a1) as i64);
t_20 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_19)) };
r_332 = k_std_map_insert_6f72ce72_u(t_2, t_17, t_18, t_20);
return r_332;
}

pub fn k_strata_kernel_triggers_scopes_1ea1b1f9_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Timestamp, mut a3: Tstrata_types_EventBody) -> Tstrata_types_Result_cd1932ba {
let mut r_58: Tstrata_types_Result_cd1932ba;
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_EventBody::C3(__f0) => {
let mut v_6: Tstrata_types_Record;
let mut t_7: Tstrata_types_Result_c4a3b3f7;
let mut r_15: Tstrata_types_Result_cd1932ba;
v_6 = __f0;
t_7 = k_strata_kernel_read_visible_in_a16c2a52_u(a0, a1, v_6.clone(), a2);
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_8: u8;
let mut r_13: Tstd_Option_552c482f;
v_8 = __f0;
if (v_8) != 0 {
let mut t_9: Tstd_Option_f8e46209;
let mut t_10: Tstd_Option_f8e46209;
let mut t_11: Tstd_Option_f8e46209;
let mut t_12: Tstrata_kernel_triggers_Scopes;
t_9 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_6.clone())) };
t_10 = k_strata_kernel_triggers_scopes_1ea1b1f9_u_k41ad3250();
t_11 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_6)) };
t_12 = Tstrata_kernel_triggers_Scopes { f_0: t_9, f_1: t_10, f_2: t_11 };
r_13 = Tstd_Option_552c482f { v: Arc::new(__nm_Tstd_Option_552c482f::C1(t_12)) };
} else {
r_13 = k_strata_kernel_triggers_scopes_1ea1b1f9_u_kb5056358();
}
r_15 = Tstrata_types_Result_cd1932ba { v: Arc::new(__nm_Tstrata_types_Result_cd1932ba::C0(r_13)) };
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
let mut v_14: Tstrata_types_DomainError;
v_14 = __f0;
r_15 = Tstrata_types_Result_cd1932ba { v: Arc::new(__nm_Tstrata_types_Result_cd1932ba::C1(v_14)) };
}
_ => {
__nm_trap();
}
}
}
r_58 = r_15;
}
__nm_Tstrata_types_EventBody::C4(__f0, __f1, __f2) => {
let mut v_16: Tstrata_types_Record;
let mut v_17: Tstrata_types_Record;
let mut t_19: Tstrata_types_Result_c4a3b3f7;
let mut r_32: Tstrata_types_Result_cd1932ba;
v_16 = __f0;
v_17 = __f1;
t_19 = k_strata_kernel_read_visible_in_a16c2a52_u(a0.clone(), a1.clone(), v_17.clone(), a2.clone());
{ let __nm_s = t_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_20: u8;
let mut r_30: Tstrata_types_Result_cd1932ba;
v_20 = __f0;
if (v_20) != 0 {
let mut t_21: Tstrata_types_Result_c4a3b3f7;
let mut r_29: Tstrata_types_Result_cd1932ba;
t_21 = k_strata_kernel_read_visible_in_a16c2a52_u(a0, a1, v_16.clone(), a2);
{ let __nm_s = t_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_22: u8;
let mut t_23: Tstd_Option_f8e46209;
let mut r_24: Tstd_Option_f8e46209;
let mut t_25: Tstd_Option_f8e46209;
let mut t_26: Tstrata_kernel_triggers_Scopes;
let mut t_27: Tstd_Option_552c482f;
v_22 = __f0;
t_23 = k_strata_kernel_triggers_scopes_1ea1b1f9_u_k41ad3250();
if (v_22) != 0 {
r_24 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_16)) };
} else {
r_24 = k_strata_kernel_triggers_scopes_1ea1b1f9_u_k41ad3250();
}
t_25 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_17)) };
t_26 = Tstrata_kernel_triggers_Scopes { f_0: t_23, f_1: r_24, f_2: t_25 };
t_27 = Tstd_Option_552c482f { v: Arc::new(__nm_Tstd_Option_552c482f::C1(t_26)) };
r_29 = Tstrata_types_Result_cd1932ba { v: Arc::new(__nm_Tstrata_types_Result_cd1932ba::C0(t_27)) };
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
let mut v_28: Tstrata_types_DomainError;
v_28 = __f0;
r_29 = Tstrata_types_Result_cd1932ba { v: Arc::new(__nm_Tstrata_types_Result_cd1932ba::C1(v_28)) };
}
_ => {
__nm_trap();
}
}
}
r_30 = r_29;
} else {
r_30 = k_strata_kernel_triggers_scopes_1ea1b1f9_u_k7a5e0dac();
}
r_32 = r_30;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
let mut v_31: Tstrata_types_DomainError;
v_31 = __f0;
r_32 = Tstrata_types_Result_cd1932ba { v: Arc::new(__nm_Tstrata_types_Result_cd1932ba::C1(v_31)) };
}
_ => {
__nm_trap();
}
}
}
r_58 = r_32;
}
__nm_Tstrata_types_EventBody::C5(__f0) => {
let mut v_33: Tstrata_types_Record;
let mut t_34: Tstrata_types_Result_c4a3b3f7;
let mut r_42: Tstrata_types_Result_cd1932ba;
v_33 = __f0;
t_34 = k_strata_kernel_read_visible_in_a16c2a52_u(a0, a1, v_33.clone(), a2);
{ let __nm_s = t_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_35: u8;
let mut r_40: Tstd_Option_552c482f;
v_35 = __f0;
if (v_35) != 0 {
let mut t_36: Tstd_Option_f8e46209;
let mut t_37: Tstd_Option_f8e46209;
let mut t_38: Tstd_Option_f8e46209;
let mut t_39: Tstrata_kernel_triggers_Scopes;
t_36 = k_strata_kernel_triggers_scopes_1ea1b1f9_u_k41ad3250();
t_37 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_33)) };
t_38 = k_strata_kernel_triggers_scopes_1ea1b1f9_u_k41ad3250();
t_39 = Tstrata_kernel_triggers_Scopes { f_0: t_36, f_1: t_37, f_2: t_38 };
r_40 = Tstd_Option_552c482f { v: Arc::new(__nm_Tstd_Option_552c482f::C1(t_39)) };
} else {
r_40 = k_strata_kernel_triggers_scopes_1ea1b1f9_u_kb5056358();
}
r_42 = Tstrata_types_Result_cd1932ba { v: Arc::new(__nm_Tstrata_types_Result_cd1932ba::C0(r_40)) };
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
let mut v_41: Tstrata_types_DomainError;
v_41 = __f0;
r_42 = Tstrata_types_Result_cd1932ba { v: Arc::new(__nm_Tstrata_types_Result_cd1932ba::C1(v_41)) };
}
_ => {
__nm_trap();
}
}
}
r_58 = r_42;
}
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
r_58 = k_strata_kernel_triggers_scopes_1ea1b1f9_u_ke7f62800();
}
_ => {
r_58 = k_strata_kernel_triggers_scopes_1ea1b1f9_u_k7a5e0dac();
}
}
}
return r_58;
}

fn k_strata_kernel_triggers_scopes_1ea1b1f9_u_k41ad3250__nm_init() -> Tstd_Option_f8e46209 {
return Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}

pub fn k_strata_kernel_triggers_scopes_1ea1b1f9_u_k41ad3250() -> Tstd_Option_f8e46209 { __nm_konst(15302691783766012043u64, "k_strata_kernel_triggers_scopes_1ea1b1f9_u_k41ad3250", k_strata_kernel_triggers_scopes_1ea1b1f9_u_k41ad3250__nm_init) }

fn k_strata_kernel_triggers_scopes_1ea1b1f9_u_k7a5e0dac__nm_init() -> Tstrata_types_Result_cd1932ba {
let mut t_0: Tstd_Option_552c482f;
t_0 = Tstd_Option_552c482f { v: Arc::new(__nm_Tstd_Option_552c482f::C0) };
return Tstrata_types_Result_cd1932ba { v: Arc::new(__nm_Tstrata_types_Result_cd1932ba::C0(t_0)) };
}

pub fn k_strata_kernel_triggers_scopes_1ea1b1f9_u_k7a5e0dac() -> Tstrata_types_Result_cd1932ba { __nm_konst(7444178983172499470u64, "k_strata_kernel_triggers_scopes_1ea1b1f9_u_k7a5e0dac", k_strata_kernel_triggers_scopes_1ea1b1f9_u_k7a5e0dac__nm_init) }

fn k_strata_kernel_triggers_scopes_1ea1b1f9_u_kb5056358__nm_init() -> Tstd_Option_552c482f {
return Tstd_Option_552c482f { v: Arc::new(__nm_Tstd_Option_552c482f::C0) };
}

pub fn k_strata_kernel_triggers_scopes_1ea1b1f9_u_kb5056358() -> Tstd_Option_552c482f { __nm_konst(10780842820639685046u64, "k_strata_kernel_triggers_scopes_1ea1b1f9_u_kb5056358", k_strata_kernel_triggers_scopes_1ea1b1f9_u_kb5056358__nm_init) }

fn k_strata_kernel_triggers_scopes_1ea1b1f9_u_ke7f62800__nm_init() -> Tstrata_types_Result_cd1932ba {
let mut t_0: Tstd_Option_f8e46209;
let mut t_1: Tstd_Option_f8e46209;
let mut t_2: Tstd_Option_f8e46209;
let mut t_3: Tstrata_kernel_triggers_Scopes;
let mut t_4: Tstd_Option_552c482f;
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_1 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_2 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_3 = Tstrata_kernel_triggers_Scopes { f_0: t_0, f_1: t_1, f_2: t_2 };
t_4 = Tstd_Option_552c482f { v: Arc::new(__nm_Tstd_Option_552c482f::C1(t_3)) };
return Tstrata_types_Result_cd1932ba { v: Arc::new(__nm_Tstrata_types_Result_cd1932ba::C0(t_4)) };
}

pub fn k_strata_kernel_triggers_scopes_1ea1b1f9_u_ke7f62800() -> Tstrata_types_Result_cd1932ba { __nm_konst(11339724438636795673u64, "k_strata_kernel_triggers_scopes_1ea1b1f9_u_ke7f62800", k_strata_kernel_triggers_scopes_1ea1b1f9_u_ke7f62800__nm_init) }

