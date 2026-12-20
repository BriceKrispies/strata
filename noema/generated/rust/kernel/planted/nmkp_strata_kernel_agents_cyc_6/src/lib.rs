#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char_cyc_1::*;
use nmkp_std_char_cyc_2::*;
use nmkp_std_char_cyc_3::*;
use nmkp_std_char_cyc_4::*;
use nmkp_std_char_cyc_5::*;
use nmkp_std_char_cyc_6::*;
use nmkp_std_char_cyc_7::*;
use nmkp_std_char_cyc_8::*;
use nmkp_std_cmp::*;
use nmkp_std_crypto::*;
use nmkp_std_eq::*;
use nmkp_std_f64::*;
use nmkp_std_int::*;
use nmkp_std_json::*;
use nmkp_std_set::*;
use nmkp_std_utf8::*;
use nmkp_strata_fn::*;
use nmkp_strata_kernel_activation::*;
use nmkp_strata_kernel_agents_cyc_1::*;
use nmkp_strata_kernel_agents_cyc_2::*;
use nmkp_strata_kernel_agents_cyc_3::*;
use nmkp_strata_kernel_agents_cyc_4::*;
use nmkp_strata_kernel_agents_cyc_5::*;
use nmkp_strata_kernel_approvals::*;
use nmkp_strata_kernel_automation::*;
use nmkp_strata_kernel_blocks::*;
use nmkp_strata_kernel_canon::*;
use nmkp_strata_kernel_capabilities::*;
use nmkp_strata_kernel_debug_cyc_1::*;
use nmkp_strata_kernel_debug_cyc_2::*;
use nmkp_strata_kernel_declared_types::*;
use nmkp_strata_kernel_intent::*;
use nmkp_strata_kernel_json::*;
use nmkp_strata_kernel_ledger_policy::*;
use nmkp_strata_kernel_limits::*;
use nmkp_strata_kernel_model::*;
use nmkp_strata_kernel_normalise::*;
use nmkp_strata_kernel_products::*;
use nmkp_strata_kernel_query_plan::*;
use nmkp_strata_kernel_search::*;
use nmkp_strata_kernel_segments::*;
use nmkp_strata_kernel_state::*;
use nmkp_strata_kernel_templates::*;
use nmkp_strata_kernel_types::*;
use nmkp_strata_kernel_ui::*;
use nmkp_strata_types_1::*;
use nmkp_strata_types_2::*;
use nmkp_strata_types_3::*;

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
pub f_1: Arc<Vec<Arc<str>>>,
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
pub fn __nm_zero() -> Self { Tstd_Tuple2_2d7167ec { f_0: Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 }, f_1: Tstd_Map_398dc52b { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_3e8245b2 {
pub f_0: Tstrata_types_Result_c0ca0c52,
pub f_1: Tstrata_kernel_transition_Draft,
}

impl Tstd_Tuple2_3e8245b2 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_3e8245b2 { f_0: Tstrata_types_Result_c0ca0c52 { v: Arc::new(__nm_Tstrata_types_Result_c0ca0c52::C0(Tstd_Tuple2_020fa183 { f_0: Tstrata_types_Record { f_0: Tstrata_types_RecordId { f_0: 0u64 }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_2: 0u64, f_3: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Timestamp { f_0: 0i64 }, f_6: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } }, f_1: Tstd_Map_8ccc5199 { f_0: Arc::new(Vec::new()) } })) }, f_1: Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_53075dca {
pub f_0: Tstrata_types_Result_41d419d2,
pub f_1: Tstrata_kernel_transition_Draft,
}

impl Tstd_Tuple2_53075dca {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_53075dca { f_0: Tstrata_types_Result_41d419d2 { v: Arc::new(__nm_Tstrata_types_Result_41d419d2::C0(Tstrata_types_Record { f_0: Tstrata_types_RecordId { f_0: 0u64 }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_2: 0u64, f_3: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Timestamp { f_0: 0i64 }, f_6: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } })) }, f_1: Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_5c75fa23 {
pub f_0: Tstrata_types_Result_bf6b37d9,
pub f_1: Tstrata_kernel_operations_Run,
}

impl Tstd_Tuple2_5c75fa23 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_5c75fa23 { f_0: Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) }, f_1: Tstrata_kernel_operations_Run { f_0: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_1: Tstrata_types_TenantOperationDef { f_0: Tstrata_types_TenantOperationId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Arc::new(Vec::new()), f_3: Tstrata_types_TenantOperationInvokers { f_0: 0u8, f_1: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) } }, f_4: Tstd_Option_36a743c9 { v: Arc::new(__nm_Tstd_Option_36a743c9::C0) }, f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: Tstd_Option_f2a84d40 { v: Arc::new(__nm_Tstd_Option_f2a84d40::C0) } }, f_2: Tstrata_types_TenantOperationId { f_0: Arc::<str>::from("") }, f_3: Tstrata_types_PrincipalId { f_0: Arc::<str>::from("") }, f_4: Arc::<str>::from(""), f_5: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_6: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_7: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_8: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_9: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) }, f_10: Arc::new(Vec::new()), f_11: Arc::new(Vec::new()), f_12: Arc::new(Vec::new()), f_13: Arc::new(Vec::new()), f_14: Arc::new(Vec::new()), f_15: Arc::new(Vec::new()), f_16: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_6c0bfeaa {
pub f_0: Tstrata_kernel_operations_Run,
pub f_1: Tstd_Map_53439446,
}

impl Tstd_Tuple2_6c0bfeaa {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_6c0bfeaa { f_0: Tstrata_kernel_operations_Run { f_0: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_1: Tstrata_types_TenantOperationDef { f_0: Tstrata_types_TenantOperationId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Arc::new(Vec::new()), f_3: Tstrata_types_TenantOperationInvokers { f_0: 0u8, f_1: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) } }, f_4: Tstd_Option_36a743c9 { v: Arc::new(__nm_Tstd_Option_36a743c9::C0) }, f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: Tstd_Option_f2a84d40 { v: Arc::new(__nm_Tstd_Option_f2a84d40::C0) } }, f_2: Tstrata_types_TenantOperationId { f_0: Arc::<str>::from("") }, f_3: Tstrata_types_PrincipalId { f_0: Arc::<str>::from("") }, f_4: Arc::<str>::from(""), f_5: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_6: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_7: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_8: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_9: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) }, f_10: Arc::new(Vec::new()), f_11: Arc::new(Vec::new()), f_12: Arc::new(Vec::new()), f_13: Arc::new(Vec::new()), f_14: Arc::new(Vec::new()), f_15: Arc::new(Vec::new()), f_16: Arc::new(Vec::new()) }, f_1: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_9447b220 {
pub f_0: Tstrata_kernel_transition_Draft,
pub f_1: Tstd_Map_53439446,
}

impl Tstd_Tuple2_9447b220 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_9447b220 { f_0: Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 }, f_1: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_c0967632 {
pub f_0: Tstrata_types_Result_6e16587e,
pub f_1: Arc<Vec<Tstrata_types_Check>>,
}

impl Tstd_Tuple2_c0967632 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_c0967632 { f_0: Tstrata_types_Result_6e16587e { v: Arc::new(__nm_Tstrata_types_Result_6e16587e::C0(Tstrata_kernel_operations_Invoker { f_0: Tstrata_types_PrincipalId { f_0: Arc::<str>::from("") }, f_1: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) } })) }, f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_c96303f2 {
pub f_0: Tstrata_types_Result_da398f44,
pub f_1: Tstrata_kernel_transition_Draft,
}

impl Tstd_Tuple2_c96303f2 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_c96303f2 { f_0: Tstrata_types_Result_da398f44 { v: Arc::new(__nm_Tstrata_types_Result_da398f44::C0(Tstrata_types_ObjectTypeDef { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstd_Map_32c06dab { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_59763ed2 { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Option_477ee66a { v: Arc::new(__nm_Tstd_Option_477ee66a::C0) }, f_5: Tstd_Option_e79a6ca2 { v: Arc::new(__nm_Tstd_Option_e79a6ca2::C0) }, f_6: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_7: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_8: Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C0) }, f_9: Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) }, f_10: Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) } })) }, f_1: Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_d1999c5a {
pub f_0: Tstrata_types_DomainError,
pub f_1: Tstrata_kernel_transition_Draft,
}

impl Tstd_Tuple2_d1999c5a {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_d1999c5a { f_0: Tstrata_types_DomainError { f_0: Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) }, f_1: Arc::<str>::from(""), f_2: Arc::new(Vec::new()), f_3: Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) } }, f_1: Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_d9448f4b {
pub f_0: Tstrata_types_ObjectTypeId,
pub f_1: Tstrata_kernel_erasure_Erased,
}

impl Tstd_Tuple2_d9448f4b {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_d9448f4b { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_1: Tstrata_kernel_erasure_Erased { f_0: Tstrata_types_Record { f_0: Tstrata_types_RecordId { f_0: 0u64 }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_2: 0u64, f_3: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Timestamp { f_0: 0i64 }, f_6: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } }, f_1: Tstrata_types_Record { f_0: Tstrata_types_RecordId { f_0: 0u64 }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_2: 0u64, f_3: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Timestamp { f_0: 0i64 }, f_6: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } }, f_2: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple3_7bf338f9 {
pub f_0: Tstrata_types_Result_bf6b37d9,
pub f_1: Tstrata_kernel_operations_Run,
pub f_2: Tstrata_types_Record,
}

impl Tstd_Tuple3_7bf338f9 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple3_7bf338f9 { f_0: Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) }, f_1: Tstrata_kernel_operations_Run { f_0: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_1: Tstrata_types_TenantOperationDef { f_0: Tstrata_types_TenantOperationId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Arc::new(Vec::new()), f_3: Tstrata_types_TenantOperationInvokers { f_0: 0u8, f_1: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) } }, f_4: Tstd_Option_36a743c9 { v: Arc::new(__nm_Tstd_Option_36a743c9::C0) }, f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: Tstd_Option_f2a84d40 { v: Arc::new(__nm_Tstd_Option_f2a84d40::C0) } }, f_2: Tstrata_types_TenantOperationId { f_0: Arc::<str>::from("") }, f_3: Tstrata_types_PrincipalId { f_0: Arc::<str>::from("") }, f_4: Arc::<str>::from(""), f_5: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_6: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_7: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_8: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_9: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) }, f_10: Arc::new(Vec::new()), f_11: Arc::new(Vec::new()), f_12: Arc::new(Vec::new()), f_13: Arc::new(Vec::new()), f_14: Arc::new(Vec::new()), f_15: Arc::new(Vec::new()), f_16: Arc::new(Vec::new()) }, f_2: Tstrata_types_Record { f_0: Tstrata_types_RecordId { f_0: 0u64 }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_2: 0u64, f_3: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Timestamp { f_0: 0i64 }, f_6: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple3_7cba03d2 {
pub f_0: Tstrata_types_Result_bf6b37d9,
pub f_1: Tstrata_kernel_operations_Run,
pub f_2: Tstd_Map_398dc52b,
}

impl Tstd_Tuple3_7cba03d2 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple3_7cba03d2 { f_0: Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) }, f_1: Tstrata_kernel_operations_Run { f_0: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_1: Tstrata_types_TenantOperationDef { f_0: Tstrata_types_TenantOperationId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Arc::new(Vec::new()), f_3: Tstrata_types_TenantOperationInvokers { f_0: 0u8, f_1: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) } }, f_4: Tstd_Option_36a743c9 { v: Arc::new(__nm_Tstd_Option_36a743c9::C0) }, f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: Tstd_Option_f2a84d40 { v: Arc::new(__nm_Tstd_Option_f2a84d40::C0) } }, f_2: Tstrata_types_TenantOperationId { f_0: Arc::<str>::from("") }, f_3: Tstrata_types_PrincipalId { f_0: Arc::<str>::from("") }, f_4: Arc::<str>::from(""), f_5: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_6: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_7: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_8: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_9: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) }, f_10: Arc::new(Vec::new()), f_11: Arc::new(Vec::new()), f_12: Arc::new(Vec::new()), f_13: Arc::new(Vec::new()), f_14: Arc::new(Vec::new()), f_15: Arc::new(Vec::new()), f_16: Arc::new(Vec::new()) }, f_2: Tstd_Map_398dc52b { f_0: Arc::new(Vec::new()) } } }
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
pub fn __nm_zero() -> Self { Tstd_Tuple4_f68b2802 { f_0: Big::default(), f_1: Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 }, f_2: Tstrata_types_Record { f_0: Tstrata_types_RecordId { f_0: 0u64 }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_2: 0u64, f_3: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Timestamp { f_0: 0i64 }, f_6: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } }, f_3: Tstd_Map_8ccc5199 { f_0: Arc::new(Vec::new()) } } }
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
pub fn __nm_zero() -> Self { Tstrata_kernel_computed_Dependent { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_FieldId { f_0: Arc::<str>::from("") }, f_2: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) } } }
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
pub fn __nm_zero() -> Self { Tstrata_kernel_erasure_Declared { f_0: Tstrata_types_ObjectTypeDef { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstd_Map_32c06dab { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_59763ed2 { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Option_477ee66a { v: Arc::new(__nm_Tstd_Option_477ee66a::C0) }, f_5: Tstd_Option_e79a6ca2 { v: Arc::new(__nm_Tstd_Option_e79a6ca2::C0) }, f_6: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_7: Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) }, f_8: Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C0) }, f_9: Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) }, f_10: Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) } }, f_1: Tstd_Set_9f8c6afd { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Set_9f8c6afd { f_0: Arc::new(Vec::new()) }, f_3: 0u8 } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_erasure_Erased {
pub f_0: Tstrata_types_Record,
pub f_1: Tstrata_types_Record,
pub f_2: Arc<Vec<Tstrata_types_FieldId>>,
}

impl Tstrata_kernel_erasure_Erased {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_erasure_Erased { f_0: Tstrata_types_Record { f_0: Tstrata_types_RecordId { f_0: 0u64 }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_2: 0u64, f_3: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Timestamp { f_0: 0i64 }, f_6: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } }, f_1: Tstrata_types_Record { f_0: Tstrata_types_RecordId { f_0: 0u64 }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_2: 0u64, f_3: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Timestamp { f_0: 0i64 }, f_6: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } }, f_2: Arc::new(Vec::new()) } }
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
pub fn __nm_zero() -> Self { Tstrata_kernel_ledger_Posted { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()), f_2: Tstrata_types_LedgerPostingResult { f_0: Tstrata_types_LedgerEntry { f_0: Tstrata_types_LedgerAccountId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: 0u64, f_2: Tstrata_types_LedgerAmount { f_0: 0i64 }, f_3: Arc::<str>::from(""), f_4: Arc::<str>::from(""), f_5: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_6: Tstrata_types_Timestamp { f_0: 0i64 }, f_7: Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) }, f_8: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_9: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_10: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) } }, f_1: Tstrata_types_LedgerBalance { f_0: Tstrata_types_LedgerAccountId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Tstrata_types_LedgerUnit { f_0: Arc::<str>::from("") }, f_2: Tstrata_types_LedgerAmount { f_0: 0i64 }, f_3: 0u64, f_4: Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) } }, f_2: 0u8 }, f_3: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_operations_Invoker {
pub f_0: Tstrata_types_PrincipalId,
pub f_1: Tstd_Set_a4e5261e,
}

impl Tstrata_kernel_operations_Invoker {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_operations_Invoker { f_0: Tstrata_types_PrincipalId { f_0: Arc::<str>::from("") }, f_1: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_operations_Run {
pub f_0: Tstrata_types_Context,
pub f_1: Tstrata_types_TenantOperationDef,
pub f_2: Tstrata_types_TenantOperationId,
pub f_3: Tstrata_types_PrincipalId,
pub f_4: Arc<str>,
pub f_5: Tstd_Set_a4e5261e,
pub f_6: Tstd_Option_f8e46209,
pub f_7: Tstd_Map_7ba94ddd,
pub f_8: Tstrata_types_TenantState,
pub f_9: Tstrata_types_Coverage,
pub f_10: Arc<Vec<Tstrata_types_DeltaOp>>,
pub f_11: Arc<Vec<Tstrata_types_EventBody>>,
pub f_12: Arc<Vec<Tstrata_types_Check>>,
pub f_13: Arc<Vec<Tstrata_types_RecordId>>,
pub f_14: Arc<Vec<Tstrata_types_RecordId>>,
pub f_15: Arc<Vec<Tstrata_types_RecordId>>,
pub f_16: Arc<Vec<Tstrata_types_LedgerEntry>>,
}

impl Tstrata_kernel_operations_Run {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_operations_Run { f_0: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_1: Tstrata_types_TenantOperationDef { f_0: Tstrata_types_TenantOperationId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Arc::new(Vec::new()), f_3: Tstrata_types_TenantOperationInvokers { f_0: 0u8, f_1: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) } }, f_4: Tstd_Option_36a743c9 { v: Arc::new(__nm_Tstd_Option_36a743c9::C0) }, f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: Tstd_Option_f2a84d40 { v: Arc::new(__nm_Tstd_Option_f2a84d40::C0) } }, f_2: Tstrata_types_TenantOperationId { f_0: Arc::<str>::from("") }, f_3: Tstrata_types_PrincipalId { f_0: Arc::<str>::from("") }, f_4: Arc::<str>::from(""), f_5: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_6: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_7: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_8: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_9: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) }, f_10: Arc::new(Vec::new()), f_11: Arc::new(Vec::new()), f_12: Arc::new(Vec::new()), f_13: Arc::new(Vec::new()), f_14: Arc::new(Vec::new()), f_15: Arc::new(Vec::new()), f_16: Arc::new(Vec::new()) } }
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
pub fn __nm_zero() -> Self { Tstrata_types_Result_62de3c8c { v: Arc::new(__nm_Tstrata_types_Result_62de3c8c::C0(Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_6e16587e {
C0(Tstrata_kernel_operations_Invoker),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_6e16587e { pub v: Arc<__nm_Tstrata_types_Result_6e16587e> }

impl Tstrata_types_Result_6e16587e {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_6e16587e { v: Arc::new(__nm_Tstrata_types_Result_6e16587e::C0(Tstrata_kernel_operations_Invoker { f_0: Tstrata_types_PrincipalId { f_0: Arc::<str>::from("") }, f_1: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) } })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_8bc0bff1 {
C0(Tstrata_kernel_operations_Run),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_8bc0bff1 { pub v: Arc<__nm_Tstrata_types_Result_8bc0bff1> }

impl Tstrata_types_Result_8bc0bff1 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_8bc0bff1 { v: Arc::new(__nm_Tstrata_types_Result_8bc0bff1::C0(Tstrata_kernel_operations_Run { f_0: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_1: Tstrata_types_TenantOperationDef { f_0: Tstrata_types_TenantOperationId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Arc::new(Vec::new()), f_3: Tstrata_types_TenantOperationInvokers { f_0: 0u8, f_1: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) } }, f_4: Tstd_Option_36a743c9 { v: Arc::new(__nm_Tstd_Option_36a743c9::C0) }, f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: Tstd_Option_f2a84d40 { v: Arc::new(__nm_Tstd_Option_f2a84d40::C0) } }, f_2: Tstrata_types_TenantOperationId { f_0: Arc::<str>::from("") }, f_3: Tstrata_types_PrincipalId { f_0: Arc::<str>::from("") }, f_4: Arc::<str>::from(""), f_5: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_6: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_7: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_8: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_9: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) }, f_10: Arc::new(Vec::new()), f_11: Arc::new(Vec::new()), f_12: Arc::new(Vec::new()), f_13: Arc::new(Vec::new()), f_14: Arc::new(Vec::new()), f_15: Arc::new(Vec::new()), f_16: Arc::new(Vec::new()) })) } }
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
pub fn __nm_zero() -> Self { Tstrata_types_Result_c5f2d6d6 { v: Arc::new(__nm_Tstrata_types_Result_c5f2d6d6::C0(Tstd_Tuple2_9447b220 { f_0: Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 }, f_1: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } })) } }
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
pub fn __nm_zero() -> Self { Tstrata_types_Result_de912c95 { v: Arc::new(__nm_Tstrata_types_Result_de912c95::C0(Tstd_Tuple2_2d7167ec { f_0: Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 }, f_1: Tstd_Map_398dc52b { f_0: Arc::new(Vec::new()) } })) } }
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
pub fn __nm_zero() -> Self { Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C0(Tstrata_kernel_ledger_Posted { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()), f_2: Tstrata_types_LedgerPostingResult { f_0: Tstrata_types_LedgerEntry { f_0: Tstrata_types_LedgerAccountId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: 0u64, f_2: Tstrata_types_LedgerAmount { f_0: 0i64 }, f_3: Arc::<str>::from(""), f_4: Arc::<str>::from(""), f_5: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_6: Tstrata_types_Timestamp { f_0: 0i64 }, f_7: Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) }, f_8: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_9: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_10: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) } }, f_1: Tstrata_types_LedgerBalance { f_0: Tstrata_types_LedgerAccountId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Tstrata_types_LedgerUnit { f_0: Arc::<str>::from("") }, f_2: Tstrata_types_LedgerAmount { f_0: 0i64 }, f_3: 0u64, f_4: Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) } }, f_2: 0u8 }, f_3: Arc::new(Vec::new()) })) } }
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
let mut t_0: Arc<Vec<Tstrata_kernel_computed_Dependent>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_kernel_computed_Dependent>> = Arc::new(Vec::new());
let mut t_2: Tstrata_kernel_computed_Dependent = Tstrata_kernel_computed_Dependent::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut r_7: Arc<Vec<Tstrata_kernel_computed_Dependent>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_kernel_computed_Dependent>::new());
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("std.array.filter");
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

pub fn k_strata_kernel_computed_dependents_75365040_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId) -> Arc<Vec<Tstrata_kernel_computed_Dependent>> {
let mut t_0: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_ObjectTypeDef>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_kernel_computed_Dependent>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_kernel_computed_Dependent>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Tstrata_kernel_computed_Dependent>> = Arc::new(Vec::new());
let mut t_11: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_15: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_16: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_17: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_18: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_19: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_20: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_21: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_22: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_23: u64 = 0u64;
let mut t_24: u64 = 0u64;
let mut t_26: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_27: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_28: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_29: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_30: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_31: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_32: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_33: u8 = 0u8;
let mut t_34: u8 = 0u8;
let mut t_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_36: u8 = 0u8;
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: u8 = 0u8;
let mut t_40: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_41: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_42: Tstrata_kernel_computed_Dependent = Tstrata_kernel_computed_Dependent::__nm_zero();
let mut r_43: Arc<Vec<Tstrata_kernel_computed_Dependent>> = Arc::new(Vec::new());
let mut r_44: Arc<Vec<Tstrata_kernel_computed_Dependent>> = Arc::new(Vec::new());
let mut r_45: Arc<Vec<Tstrata_kernel_computed_Dependent>> = Arc::new(Vec::new());
let mut r_46: Arc<Vec<Tstrata_kernel_computed_Dependent>> = Arc::new(Vec::new());
t_0 = a0.f_1.clone();
t_1 = k_std_map_values_0e7cc881(t_0);
t_2 = Arc::new(Vec::<Tstrata_kernel_computed_Dependent>::new());
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.computed.dependents");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = t_4.f_2.clone();
t_9 = k_std_map_values_e3472a93(t_8);
t_10 = t_3;
t_12 = 0u64;
t_13 = (t_9.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.computed.dependents");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_9[__nm_ix(t_12)].clone();
t_15 = t_11.f_2.clone();
t_16 = k_strata_kernel_types_FieldType_ref_target_01044950(t_15);
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_46 = t_10;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_17 = __f0.clone();
t_18 = t_4.f_2.clone();
t_19 = k_std_map_values_e3472a93(t_18);
t_20 = k_std_set_empty_f00da84b();
t_21 = t_20;
t_23 = 0u64;
t_24 = (t_19.len() as u64);
'l_L_25: loop {
__nm_tick("strata.kernel.computed.dependents");
if ((((t_23) >= (t_24)) as u8)) != 0 {
break 'l_L_25;
} else {
}
t_22 = t_19[__nm_ix(t_23)].clone();
t_26 = t_22.f_9.clone();
{ let __nm_s = t_26;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_31 = t_21;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_27 = __f0.clone();
t_28 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_29 = t_11.f_0.clone();
t_30 = k_strata_kernel_computed_through_names_7ccd5451_u(v_27, t_29);
r_31 = k_std_set_union_d531662b_u(t_28, t_21, t_30);
}
_ => {
__nm_trap();
}
}
}
t_21 = r_31;
t_23 = (t_23).wrapping_add(1u64);
}
x_32 = t_21;
t_33 = v_17.f_2.clone();
t_34 = ((t_33) ^ (1u8));
if (t_34) != 0 {
t_35 = v_17.f_0.clone();
t_36 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_35, a1.clone());
if (t_36) != 0 {
t_37 = Big::S(0i64);
t_38 = k_std_set_size_09cafd70(x_32.clone());
t_39 = __nm_blt(t_37, t_38);
if (t_39) != 0 {
t_40 = t_4.f_0.clone();
t_41 = t_11.f_0.clone();
t_42 = Tstrata_kernel_computed_Dependent { f_0: t_40, f_1: t_41, f_2: x_32 };
r_43 = { let mut __t = t_10; let __v = t_42; __nm_push("strata.kernel.computed.dependents", &mut __t, __v); __t };
} else {
r_43 = t_10;
}
r_44 = r_43;
} else {
r_44 = t_10;
}
r_45 = r_44;
} else {
r_45 = t_10;
}
r_46 = r_45;
}
_ => {
__nm_trap();
}
}
}
t_10 = r_46;
t_12 = (t_12).wrapping_add(1u64);
}
t_3 = t_10;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_kernel_computed_refer_9b2d4aeb_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_Record, mut a4: Tstrata_types_Record, mut a5: Tstrata_types_Principal, mut a6: Tstd_Set_a4e5261e, mut a7: Tstrata_types_Timestamp) -> Tstrata_types_Result_17930b3c {
let mut t_3: Arc<dyn Fn(Tstrata_kernel_computed_Dependent) -> u8> = (Arc::new(|_p0: Tstrata_kernel_computed_Dependent| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_computed_Dependent) -> u8>);
let mut t_4: Arc<Vec<Tstrata_kernel_computed_Dependent>> = Arc::new(Vec::new());
let mut x_5: Arc<Vec<Tstrata_kernel_computed_Dependent>> = Arc::new(Vec::new());
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_11: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_12: Tstrata_kernel_computed_Recomputed = Tstrata_kernel_computed_Recomputed::__nm_zero();
let mut t_13: Tstd_Set_b3bc1daf = Tstd_Set_b3bc1daf::__nm_zero();
let mut t_14: Tstrata_types_Result_770d466f = Tstrata_types_Result_770d466f::__nm_zero();
let mut t_15: Tstrata_types_Result_770d466f = Tstrata_types_Result_770d466f::__nm_zero();
let mut t_16: Tstrata_kernel_computed_Dependent = Tstrata_kernel_computed_Dependent::__nm_zero();
let mut t_17: u64 = 0u64;
let mut t_18: u64 = 0u64;
let mut v_20: Tstd_Set_b3bc1daf = Tstd_Set_b3bc1daf::__nm_zero();
let mut t_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_22: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_23: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_24: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_25: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_26: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_27: Tstd_Set_b3bc1daf = Tstd_Set_b3bc1daf::__nm_zero();
let mut t_28: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_29: u64 = 0u64;
let mut t_30: u64 = 0u64;
let mut t_32: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_33: u8 = 0u8;
let mut t_34: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_35: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_36: u8 = 0u8;
let mut t_37: u8 = 0u8;
let mut t_38: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_39: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_40: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_41: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_42: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_43: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_44: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut r_45: Tstd_Set_b3bc1daf = Tstd_Set_b3bc1daf::__nm_zero();
let mut v_46: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_47: Tstrata_types_Result_770d466f = Tstrata_types_Result_770d466f::__nm_zero();
let mut v_48: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_49: Tstrata_types_Result_770d466f = Tstrata_types_Result_770d466f::__nm_zero();
let mut v_50: Tstd_Set_b3bc1daf = Tstd_Set_b3bc1daf::__nm_zero();
let mut t_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: u8 = 0u8;
let mut t_54: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_55: Big = Big::default();
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Big = Big::default();
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_63: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_64: Big = Big::default();
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Big = Big::default();
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_71: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_72: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_73: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_74: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_75: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_76: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_77: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_78: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_79: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_80: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_81: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_82: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_83: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_84: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_85: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut x_86: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_87: Arc<Vec<Tstd_Tuple2_da862ef4>> = Arc::new(Vec::new());
let mut t_88: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_89: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_90: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_91: Tstrata_kernel_computed_Recomputed = Tstrata_kernel_computed_Recomputed::__nm_zero();
let mut t_92: Tstrata_types_Result_17930b3c = Tstrata_types_Result_17930b3c::__nm_zero();
let mut t_93: Tstrata_types_Result_17930b3c = Tstrata_types_Result_17930b3c::__nm_zero();
let mut t_94: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_95: u64 = 0u64;
let mut t_96: u64 = 0u64;
let mut v_98: Tstrata_kernel_computed_Recomputed = Tstrata_kernel_computed_Recomputed::__nm_zero();
let mut t_99: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_100: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_101: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_102: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_103: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_104: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_105: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_106: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_107: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_108: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_109: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut v_110: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_116: Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_dbd99d95| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>);
let mut t_117: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_118: u8 = 0u8;
let mut x_119: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_120: u64 = 0u64;
let mut t_121: u64 = 0u64;
let mut x_122: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_123: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_124: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_125: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_126: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_127: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut t_128: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_129: u8 = 0u8;
let mut t_130: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_131: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_132: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_133: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_134: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut t_135: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_136: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_137: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_138: Tstrata_kernel_computed_Recomputed = Tstrata_kernel_computed_Recomputed::__nm_zero();
let mut v_139: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_140: Tstrata_types_Result_17930b3c = Tstrata_types_Result_17930b3c::__nm_zero();
let mut v_141: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_142: Tstrata_types_Result_17930b3c = Tstrata_types_Result_17930b3c::__nm_zero();
let mut r_143: Tstrata_types_Result_17930b3c = Tstrata_types_Result_17930b3c::__nm_zero();
let mut v_144: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_145: Tstrata_types_Result_17930b3c = Tstrata_types_Result_17930b3c::__nm_zero();
let mut r_146: Tstrata_types_Result_17930b3c = Tstrata_types_Result_17930b3c::__nm_zero();
let mut r_147: Tstrata_types_Result_17930b3c = Tstrata_types_Result_17930b3c::__nm_zero();
let mut v_148: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_149: Tstrata_types_Result_17930b3c = Tstrata_types_Result_17930b3c::__nm_zero();
let mut r_150: Tstrata_types_Result_17930b3c = Tstrata_types_Result_17930b3c::__nm_zero();
let mut v_151: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_152: Tstrata_types_Result_17930b3c = Tstrata_types_Result_17930b3c::__nm_zero();
let mut r_153: Tstrata_types_Result_17930b3c = Tstrata_types_Result_17930b3c::__nm_zero();
t_3 = { let __c0 = a3; let __c1 = a4.clone(); (Arc::new(move |_a0: Tstrata_kernel_computed_Dependent| -> u8 { k_strata_kernel_computed_refer_9b2d4aeb_u_l_0(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_computed_Dependent) -> u8>) };
t_4 = k_strata_kernel_computed_dependents_75365040_u(a0.clone(), a2.clone());
x_5 = k_std_array_filter_47e910cb_u(t_3, t_4);
t_6 = __nm_bofu((((x_5.len() as u64)) as u128));
t_7 = Big::S(0i64);
t_8 = __nm_beq(t_6, t_7);
if (t_8) != 0 {
t_9 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_10 = Arc::new(Vec::<Tstrata_types_EventBody>::new());
t_11 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_12 = Tstrata_kernel_computed_Recomputed { f_0: t_9, f_1: t_10, f_2: t_11 };
r_153 = Tstrata_types_Result_17930b3c { v: Arc::new(__nm_Tstrata_types_Result_17930b3c::C0(t_12)) };
} else {
t_13 = k_std_set_empty_550011d9();
t_14 = Tstrata_types_Result_770d466f { v: Arc::new(__nm_Tstrata_types_Result_770d466f::C0(t_13)) };
t_15 = t_14;
t_17 = 0u64;
t_18 = (x_5.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.computed.refer");
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
t_16 = x_5[__nm_ix(t_17)].clone();
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstrata_types_Result_770d466f::C0(__f0) => {
v_20 = __f0.clone();
t_21 = t_16.f_0.clone();
t_22 = t_16.f_1.clone();
t_23 = a4.f_0.clone();
t_24 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(t_23)) };
t_25 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u(a1.clone(), t_21, t_22, t_24);
{ let __nm_s = t_25;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_26 = __f0.clone();
t_27 = v_20;
t_29 = 0u64;
t_30 = (v_26.len() as u64);
'l_L_31: loop {
__nm_tick("strata.kernel.computed.refer");
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = v_26[__nm_ix(t_29)].clone();
t_32 = t_16.f_0.clone();
t_33 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_32, a2.clone());
t_34 = t_28.f_0.clone();
t_35 = a4.f_0.clone();
t_36 = k_strata_types_RecordId_eq_5262f089_u(t_34, t_35);
t_37 = ((t_33) & (t_36));
if (t_37) != 0 {
r_45 = t_27;
} else {
t_38 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_39 = k_std_Tuple2_cmp_5f72b2af(t_38);
t_40 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_41 = (&*(t_39))(t_40);
t_42 = t_16.f_0.clone();
t_43 = t_28.f_0.clone();
t_44 = Tstd_Tuple2_da862ef4 { f_0: t_42, f_1: t_43 };
r_45 = k_std_set_insert_98c9aa16_u(t_41, t_27, t_44);
}
t_27 = r_45;
t_29 = (t_29).wrapping_add(1u64);
}
r_47 = Tstrata_types_Result_770d466f { v: Arc::new(__nm_Tstrata_types_Result_770d466f::C0(t_27)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_46 = __f0.clone();
r_47 = Tstrata_types_Result_770d466f { v: Arc::new(__nm_Tstrata_types_Result_770d466f::C1(v_46)) };
}
_ => {
__nm_trap();
}
}
}
r_49 = r_47;
}
__nm_Tstrata_types_Result_770d466f::C1(__f0) => {
v_48 = __f0.clone();
r_49 = Tstrata_types_Result_770d466f { v: Arc::new(__nm_Tstrata_types_Result_770d466f::C1(v_48)) };
}
_ => {
__nm_trap();
}
}
}
t_15 = r_49;
t_17 = (t_17).wrapping_add(1u64);
}
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstrata_types_Result_770d466f::C0(__f0) => {
v_50 = __f0.clone();
t_51 = k_strata_kernel_limits_MAX_COMPUTED_FANOUT_73bb1daa(0u8);
t_52 = k_std_set_size_2cbcf477(v_50.clone());
t_53 = __nm_blt(t_51, t_52);
if (t_53) != 0 {
t_54 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_55 = k_std_set_size_2cbcf477(v_50.clone());
t_56 = __nm_bdec(t_55);
t_57 = k_strata_kernel_limits_MAX_COMPUTED_FANOUT_73bb1daa(0u8);
t_58 = __nm_bdec(t_57);
t_59 = __nm_cat(&*(Arc::<str>::from(" referring records through computed fields, more than the maximum of ")), &*(t_58));
t_60 = __nm_cat(&*(t_56), &*(t_59));
t_61 = __nm_cat(&*(Arc::<str>::from("the write would recompute ")), &*(t_60));
t_62 = k_strata_kernel_intent_DomainError_new_996df661_u(t_54, t_61);
t_63 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_64 = k_std_set_size_2cbcf477(v_50);
t_65 = __nm_bdec(t_64);
t_66 = k_strata_kernel_limits_MAX_COMPUTED_FANOUT_73bb1daa(0u8);
t_67 = __nm_bdec(t_66);
t_68 = __nm_cat(&*(Arc::<str>::from(" referring records, at most ")), &*(t_67));
t_69 = __nm_cat(&*(t_65), &*(t_68));
t_70 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("computed:fanout"), t_69);
t_71 = { let mut __t = t_63; let __v = t_70; __nm_push("strata.kernel.computed.refer", &mut __t, __v); __t };
t_72 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_62, t_71);
r_150 = Tstrata_types_Result_17930b3c { v: Arc::new(__nm_Tstrata_types_Result_17930b3c::C1(t_72)) };
} else {
t_73 = a1.f_0.clone();
t_74 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_75 = t_73.f_7.clone();
t_76 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_77 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_78 = t_73.f_7.clone();
t_79 = k_std_map_empty_cca1c725();
t_80 = k_std_map_get_or_e41e729c_u(t_77, t_78, a2.clone(), t_79);
t_81 = a4.f_0.clone();
t_82 = k_std_map_insert_7a9d6b06_u(t_76, t_80, t_81, a4);
t_83 = k_std_map_insert_f262bfb6_u(t_74, t_75, a2, t_82);
t_84 = Tstrata_types_TenantState { f_7: t_83, ..t_73 };
t_85 = a1.f_1.clone();
x_86 = Tstrata_kernel_rules_Lookup { f_0: t_84, f_1: t_85 };
t_87 = k_std_set_elements_13839851(v_50);
t_88 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_89 = Arc::new(Vec::<Tstrata_types_EventBody>::new());
t_90 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_91 = Tstrata_kernel_computed_Recomputed { f_0: t_88, f_1: t_89, f_2: t_90 };
t_92 = Tstrata_types_Result_17930b3c { v: Arc::new(__nm_Tstrata_types_Result_17930b3c::C0(t_91)) };
t_93 = t_92;
t_95 = 0u64;
t_96 = (t_87.len() as u64);
'l_L_97: loop {
__nm_tick("strata.kernel.computed.refer");
if ((((t_95) >= (t_96)) as u8)) != 0 {
break 'l_L_97;
} else {
}
t_94 = t_87[__nm_ix(t_95)].clone();
{ let __nm_s = t_93;
match &*__nm_s.v {
__nm_Tstrata_types_Result_17930b3c::C0(__f0) => {
v_98 = __f0.clone();
t_99 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_100 = a0.f_1.clone();
t_101 = t_94.f_0.clone();
t_102 = k_std_map_get_72d7be2b_u(t_99, t_100, t_101);
{ let __nm_s = t_102;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_147 = Tstrata_types_Result_17930b3c { v: Arc::new(__nm_Tstrata_types_Result_17930b3c::C0(v_98)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_103 = __f0.clone();
t_104 = a1.f_0.clone();
t_105 = t_94.f_0.clone();
t_106 = t_94.f_1.clone();
t_107 = k_strata_kernel_state_TenantState_record_0f3416b9_u(t_104, t_105, t_106);
{ let __nm_s = t_107;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_146 = Tstrata_types_Result_17930b3c { v: Arc::new(__nm_Tstrata_types_Result_17930b3c::C0(v_98)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_108 = __f0.clone();
t_109 = k_strata_kernel_computed_values_d7eb0ede_u(x_86.clone(), v_103.clone(), v_108.clone(), a5.clone(), a6.clone(), a7.clone());
{ let __nm_s = t_109;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9baf6166::C0(__f0) => {
v_110 = __f0.clone();
t_116 = { let __c0 = v_108.clone(); (Arc::new(move |_a0: Tstd_Tuple2_dbd99d95| -> u8 { k_strata_kernel_computed_refer_9b2d4aeb_u_l_111(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>) };
t_117 = k_std_map_entries_53c3aff2(v_110.clone());
t_118 = k_std_array_all_ed145705_u(t_116, t_117);
if (t_118) != 0 {
r_143 = Tstrata_types_Result_17930b3c { v: Arc::new(__nm_Tstrata_types_Result_17930b3c::C0(v_98)) };
} else {
x_119 = k_strata_kernel_computed_store_9b29c6db_u(v_108.clone(), v_110);
t_120 = v_108.f_2.clone();
t_121 = (t_120).wrapping_add(1u64);
x_122 = Tstrata_types_Record { f_2: t_121, f_5: a7.clone(), ..x_119 };
t_123 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_108.clone())) };
t_124 = k_strata_kernel_rules_validate_record_0aafab07_u(x_86.clone(), a0.clone(), v_103, x_122.clone(), t_123, a5.clone(), a7.clone());
{ let __nm_s = t_124;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_125 = __f0.clone();
t_126 = v_98.f_2.clone();
t_127 = k_strata_kernel_rules_Validation_into_resu_bdd715b0_u(v_125, t_126);
t_128 = t_127.f_0.clone();
{ let __nm_s = t_128;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_129 = __f0.clone();
t_130 = v_98.f_0.clone();
t_131 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C3(x_122.clone())) };
t_132 = { let mut __t = t_130; let __v = t_131; __nm_push("strata.kernel.computed.refer", &mut __t, __v); __t };
t_133 = v_98.f_1.clone();
t_134 = Tstd_Option_ccceeea5 { v: Arc::new(__nm_Tstd_Option_ccceeea5::C0) };
t_135 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C4(v_108, x_122, t_134)) };
t_136 = { let mut __t = t_133; let __v = t_135; __nm_push("strata.kernel.computed.refer", &mut __t, __v); __t };
t_137 = t_127.f_1.clone();
t_138 = Tstrata_kernel_computed_Recomputed { f_0: t_132, f_1: t_136, f_2: t_137 };
r_140 = Tstrata_types_Result_17930b3c { v: Arc::new(__nm_Tstrata_types_Result_17930b3c::C0(t_138)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_139 = __f0.clone();
r_140 = Tstrata_types_Result_17930b3c { v: Arc::new(__nm_Tstrata_types_Result_17930b3c::C1(v_139)) };
}
_ => {
__nm_trap();
}
}
}
r_142 = r_140;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_141 = __f0.clone();
r_142 = Tstrata_types_Result_17930b3c { v: Arc::new(__nm_Tstrata_types_Result_17930b3c::C1(v_141)) };
}
_ => {
__nm_trap();
}
}
}
r_143 = r_142;
}
r_145 = r_143;
}
__nm_Tstrata_types_Result_9baf6166::C1(__f0) => {
v_144 = __f0.clone();
r_145 = Tstrata_types_Result_17930b3c { v: Arc::new(__nm_Tstrata_types_Result_17930b3c::C1(v_144)) };
}
_ => {
__nm_trap();
}
}
}
r_146 = r_145;
}
_ => {
__nm_trap();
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
r_149 = r_147;
}
__nm_Tstrata_types_Result_17930b3c::C1(__f0) => {
v_148 = __f0.clone();
r_149 = Tstrata_types_Result_17930b3c { v: Arc::new(__nm_Tstrata_types_Result_17930b3c::C1(v_148)) };
}
_ => {
__nm_trap();
}
}
}
t_93 = r_149;
t_95 = (t_95).wrapping_add(1u64);
}
r_150 = t_93;
}
r_152 = r_150;
}
__nm_Tstrata_types_Result_770d466f::C1(__f0) => {
v_151 = __f0.clone();
r_152 = Tstrata_types_Result_17930b3c { v: Arc::new(__nm_Tstrata_types_Result_17930b3c::C1(v_151)) };
}
_ => {
__nm_trap();
}
}
}
r_153 = r_152;
}
return r_153;
}

pub fn k_strata_kernel_computed_refer_9b2d4aeb_u_l_0(mut cp_1: Tstrata_types_Record, mut cp_2: Tstrata_types_Record, mut a0: Tstrata_kernel_computed_Dependent) -> u8 {
return k_strata_kernel_computed_triggered_c0c899d6_u(a0, cp_1, cp_2);
}

pub fn k_strata_kernel_computed_refer_9b2d4aeb_u_l_111(mut cp_112: Tstrata_types_Record, mut a0: Tstd_Tuple2_dbd99d95) -> u8 {
let mut t_113: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_114: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_115: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_113 = a0.f_0.clone();
t_114 = k_strata_kernel_state_Record_get_4ef205d7_u(cp_112, t_113);
t_115 = a0.f_1.clone();
return k_strata_types_Value_eq_f48447d0_u(t_114, t_115);
}

pub fn k_strata_kernel_computed_through_names_7ccd5451_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_types_FieldId) -> Tstd_Set_284063f7 {
let mut t_0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_1: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut v_8: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_9: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut v_11: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_15: u8 = 0u8;
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut r_19: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_20: Arc<str> = Arc::<str>::from("");
let mut v_21: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_22: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_23: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_24: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_25: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_26: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_27: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_28: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_29: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_30: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_32: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_33: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_35: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_36: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_45: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_46: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_47: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_50: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_51: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_52: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_53: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_54: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_55: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_56: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_57: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_computed_nodes_bcc8bc0d(a0);
t_2 = Arc::new(Vec::<Arc<str>>::new());
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.computed.through_names");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_8 = __f0.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
v_13 = __f2.clone();
t_14 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_15 = k_strata_types_Scope_eq_5d023ac2_u(v_11, t_14);
t_16 = a1.f_0.clone();
t_17 = __nm_seq(&*(v_12), &*(t_16));
t_18 = ((t_15) & (t_17));
if (t_18) != 0 {
r_19 = { let mut __t = t_3; let __v = v_13; __nm_push("strata.kernel.computed.through_names", &mut __t, __v); __t };
} else {
r_19 = t_3;
}
r_57 = r_19;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_20 = __f0.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C4 => {
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C5 => {
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_21 = __f0.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_22 = __f0.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_23 = __f0.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_24 = __f0.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
v_27 = __f2.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_30 = __f0.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_31 = __f0.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_32 = __f0.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_37 = __f0.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_38 = __f0.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_39 = __f0.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_40 = __f0.clone();
v_41 = __f1.clone();
v_42 = __f2.clone();
v_43 = __f3.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_44 = __f0.clone();
v_45 = __f1.clone();
v_46 = __f2.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_47 = __f0.clone();
v_48 = __f1.clone();
v_49 = __f2.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_50 = __f0.clone();
v_51 = __f1.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_52 = __f0.clone();
v_53 = __f1.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_56 = __f0.clone();
r_57 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_57;
t_5 = (t_5).wrapping_add(1u64);
}
return k_std_set_of_array_7ceb5b19_u(t_0, t_3);
}

pub fn k_strata_kernel_computed_triggered_c0c899d6_u(mut a0: Tstrata_kernel_computed_Dependent, mut a1: Tstrata_types_Record, mut a2: Tstrata_types_Record) -> u8 {
let mut t_31: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_32: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_33: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_31 = { let __c0 = a1; let __c1 = a2; (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_computed_triggered_c0c899d6_u_l_0(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_32 = a0.f_2.clone();
t_33 = k_std_set_elements_d9bfcab4(t_32);
return k_std_array_any_2cbde623_u(t_31, t_33);
}

pub fn k_strata_kernel_computed_triggered_c0c899d6_u_l_0(mut cp_22: Tstrata_types_Record, mut cp_25: Tstrata_types_Record, mut a0: Arc<str>) -> u8 {
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: u8 = 0u8;
let mut t_8: Big = Big::default();
let mut t_9: u32 = 0u32;
let mut t_10: u8 = 0u8;
let mut t_18: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_19: u8 = 0u8;
let mut r_20: u8 = 0u8;
let mut r_21: u8 = 0u8;
let mut t_23: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_24: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_26: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_27: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_28: u8 = 0u8;
let mut r_29: u8 = 0u8;
let mut r_30: u8 = 0u8;
t_1 = k_std_str_starts_with_27c40306_u(a0.clone(), Arc::<str>::from("$"));
if (t_1) != 0 {
r_30 = 1u8;
} else {
t_2 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_3 = Big::S(64i64);
t_4 = __nm_ble(t_2, t_3);
if (t_4) != 0 {
t_5 = Big::S(0i64);
t_6 = k_std_str_char_len_96e96389(a0.clone());
t_7 = __nm_blt(t_5, t_6);
if (t_7) != 0 {
t_8 = Big::S(0i64);
t_9 = k_std_str_char_at_1cb2f1fd_u(a0.clone(), t_8);
t_10 = k_std_char_is_ascii_lower_bf9a6c9e(t_9);
if (t_10) != 0 {
t_18 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_computed_triggered_c0c899d6_u_l_11(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_19 = k_std_str_all_chars_2cab6ee1_u(a0.clone(), t_18);
} else {
r_19 = 0u8;
}
r_20 = r_19;
} else {
r_20 = 0u8;
}
r_21 = r_20;
} else {
r_21 = 0u8;
}
if (r_21) != 0 {
t_23 = Tstrata_types_FieldId { f_0: a0.clone() };
t_24 = k_strata_kernel_state_Record_get_4ef205d7_u(cp_22, t_23);
t_26 = Tstrata_types_FieldId { f_0: a0 };
t_27 = k_strata_kernel_state_Record_get_4ef205d7_u(cp_25, t_26);
t_28 = k_strata_types_Value_eq_f48447d0_u(t_24, t_27);
r_29 = ((t_28) ^ (1u8));
} else {
r_29 = 1u8;
}
r_30 = r_29;
}
return r_30;
}

pub fn k_strata_kernel_computed_triggered_c0c899d6_u_l_11(mut a0: u32) -> u8 {
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut r_16: u8 = 0u8;
let mut r_17: u8 = 0u8;
t_12 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_12) != 0 {
r_17 = 1u8;
} else {
t_13 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_13) != 0 {
r_16 = 1u8;
} else {
t_14 = k_std_char_code_b1b749bb(a0);
t_15 = Big::S(95i64);
r_16 = __nm_beq(t_14, t_15);
}
r_17 = r_16;
}
return r_17;
}

pub fn k_strata_kernel_computed_written_4b12226a_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstd_Map_53439446) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_8: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_9: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_10: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_11: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_12: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_13: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_14: u8 = 0u8;
let mut r_15: u8 = 0u8;
let mut t_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut r_23: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_24: Arc<str> = Arc::<str>::from("");
let mut r_25: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = k_std_map_entries_53c3aff2(a1);
t_1 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.computed.written");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_7 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_8 = a0.f_2.clone();
t_9 = t_3.f_0.clone();
t_10 = k_std_map_get_57f6cd71_u(t_7, t_8, t_9);
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_15 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_11 = __f0.clone();
t_12 = v_11.f_9.clone();
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_14 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_13 = __f0.clone();
r_14 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_15 = r_14;
}
_ => {
__nm_trap();
}
}
}
if (r_15) != 0 {
t_16 = a0.f_0.clone();
t_17 = t_16.f_0.clone();
t_18 = __nm_cat(&*(t_17), &*(Arc::<str>::from(".")));
t_19 = t_3.f_0.clone();
t_20 = t_19.f_0.clone();
t_21 = __nm_cat(&*(t_18), &*(t_20));
t_22 = __nm_cat(&*(t_21), &*(Arc::<str>::from(" is computed by the kernel and cannot be written (D-8307)")));
r_23 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_22)) };
} else {
r_23 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_25 = r_23;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_24 = __f0.clone();
r_25 = t_2;
}
_ => {
__nm_trap();
}
}
}
t_2 = r_25;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_kernel_erasure_BATCH_746b2774(mut a0: u8) -> Big {
return Big::S(100i64);
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_PrincipalId, mut a3: Tstd_Option_e247e6e2, mut a4: Tstd_Option_9c2dd50d, mut a5: Arc<Vec<Tstrata_types_ObjectTypeId>>, mut a6: Arc<Vec<Tstrata_types_InvitationId>>) -> Tstrata_types_Result_af80b2a2 {
let mut t_0: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_1: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_2: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_3: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_4: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_5: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_7: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_8: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_9: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_10: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_13: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_14: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_15: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_16: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut x_17: u8 = 0u8;
let mut t_18: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut x_19: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut x_20: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_21: Arc<Vec<Tstrata_types_TeamDef>> = Arc::new(Vec::new());
let mut t_22: Arc<Vec<Tstrata_types_TeamDef>> = Arc::new(Vec::new());
let mut t_23: Tstd_Tuple2_56403605 = Tstd_Tuple2_56403605::__nm_zero();
let mut t_24: Tstd_Tuple2_56403605 = Tstd_Tuple2_56403605::__nm_zero();
let mut t_25: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_26: u64 = 0u64;
let mut t_27: u64 = 0u64;
let mut t_29: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_30: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_31: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut x_32: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_33: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_34: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_35: u8 = 0u8;
let mut t_36: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_37: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_38: Arc<Vec<Tstrata_types_TeamDef>> = Arc::new(Vec::new());
let mut t_39: Arc<Vec<Tstrata_types_TeamDef>> = Arc::new(Vec::new());
let mut r_40: Tstd_Tuple2_56403605 = Tstd_Tuple2_56403605::__nm_zero();
let mut x_41: Tstd_Tuple2_56403605 = Tstd_Tuple2_56403605::__nm_zero();
let mut x_42: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_43: Arc<Vec<Tstrata_types_TeamDef>> = Arc::new(Vec::new());
let mut x_44: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut v_45: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut r_46: Big = Big::default();
let mut x_47: Big = Big::default();
let mut v_48: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_53: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8> = (Arc::new(|_p0: Tstrata_types_ScopedRole| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>);
let mut r_54: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut x_55: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut x_56: Big = Big::default();
let mut t_57: u8 = 0u8;
let mut x_58: u8 = 0u8;
let mut v_59: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_60: Big = Big::default();
let mut t_61: Big = Big::default();
let mut t_62: u8 = 0u8;
let mut r_63: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut r_64: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_65: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_66: Arc<Vec<Tstrata_types_InvitationDef>> = Arc::new(Vec::new());
let mut t_67: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut t_68: Tstd_Tuple2_6eeffdaf = Tstd_Tuple2_6eeffdaf::__nm_zero();
let mut t_69: Tstd_Tuple2_6eeffdaf = Tstd_Tuple2_6eeffdaf::__nm_zero();
let mut t_70: Tstrata_types_InvitationDef = Tstrata_types_InvitationDef::__nm_zero();
let mut t_71: u64 = 0u64;
let mut t_72: u64 = 0u64;
let mut x_74: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut x_75: Arc<str> = Arc::<str>::from("");
let mut x_76: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut x_77: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_78: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut x_79: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut x_80: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_81: u8 = 0u8;
let mut v_82: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_83: u8 = 0u8;
let mut v_84: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_85: u8 = 0u8;
let mut t_86: u8 = 0u8;
let mut t_87: u8 = 0u8;
let mut v_88: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_89: u8 = 0u8;
let mut t_90: Big = Big::default();
let mut t_91: Big = Big::default();
let mut t_92: u8 = 0u8;
let mut t_93: u8 = 0u8;
let mut t_96: Arc<dyn Fn(Tstrata_types_InvitationId) -> u8> = (Arc::new(|_p0: Tstrata_types_InvitationId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> u8>);
let mut t_97: u8 = 0u8;
let mut v_98: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_99: u8 = 0u8;
let mut v_100: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_101: u8 = 0u8;
let mut t_102: u8 = 0u8;
let mut t_103: u8 = 0u8;
let mut t_104: u8 = 0u8;
let mut t_105: u8 = 0u8;
let mut t_106: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_107: Tstd_Option_03224bf2 = Tstd_Option_03224bf2::__nm_zero();
let mut v_108: Tstrata_types_InvitationDef = Tstrata_types_InvitationDef::__nm_zero();
let mut t_109: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_110: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_111: u8 = 0u8;
let mut t_112: Big = Big::default();
let mut t_113: Big = Big::default();
let mut t_114: u8 = 0u8;
let mut t_115: u8 = 0u8;
let mut t_118: Arc<dyn Fn(Tstrata_types_InvitationId) -> u8> = (Arc::new(|_p0: Tstrata_types_InvitationId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> u8>);
let mut t_119: u8 = 0u8;
let mut v_120: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_121: u8 = 0u8;
let mut v_122: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_123: u8 = 0u8;
let mut t_124: u8 = 0u8;
let mut t_125: u8 = 0u8;
let mut t_126: u8 = 0u8;
let mut r_127: Arc<str> = Arc::<str>::from("");
let mut t_128: u8 = 0u8;
let mut v_129: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_130: u8 = 0u8;
let mut v_131: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_132: u8 = 0u8;
let mut t_133: u8 = 0u8;
let mut t_134: u8 = 0u8;
let mut t_137: Arc<dyn Fn(Tstrata_types_InvitationId) -> u8> = (Arc::new(|_p0: Tstrata_types_InvitationId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> u8>);
let mut t_138: u8 = 0u8;
let mut v_139: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_140: u8 = 0u8;
let mut v_141: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_142: u8 = 0u8;
let mut t_143: u8 = 0u8;
let mut t_144: u8 = 0u8;
let mut t_145: u8 = 0u8;
let mut r_146: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_147: Tstrata_types_InvitationDef = Tstrata_types_InvitationDef::__nm_zero();
let mut r_148: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_149: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut t_150: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut r_151: Tstd_Tuple2_6eeffdaf = Tstd_Tuple2_6eeffdaf::__nm_zero();
let mut x_152: Tstd_Tuple2_6eeffdaf = Tstd_Tuple2_6eeffdaf::__nm_zero();
let mut x_153: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_154: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut t_155: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut v_156: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_157: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>);
let mut t_168: Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_e6fda874| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> u8>);
let mut t_169: Arc<Vec<Tstd_Tuple2_e6fda874>> = Arc::new(Vec::new());
let mut t_170: Arc<Vec<Tstd_Tuple2_e6fda874>> = Arc::new(Vec::new());
let mut t_179: Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> Tstd_Tuple2_e6fda874> = (Arc::new(|_p0: Tstd_Tuple2_e6fda874| -> Tstd_Tuple2_e6fda874 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> Tstd_Tuple2_e6fda874>);
let mut t_180: Arc<Vec<Tstd_Tuple2_e6fda874>> = Arc::new(Vec::new());
let mut t_181: u64 = 0u64;
let mut t_182: u64 = 0u64;
let mut x_184: Tstd_Map_1df81b76 = Tstd_Map_1df81b76::__nm_zero();
let mut t_185: Big = Big::default();
let mut t_186: Big = Big::default();
let mut t_187: u8 = 0u8;
let mut r_188: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_189: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_190: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> u8>> = (Arc::new(|_p0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> u8>>);
let mut t_191: Arc<dyn Fn(Tstrata_types_HeldOperation) -> Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8>> = (Arc::new(|_p0: Tstrata_types_HeldOperation| -> Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_HeldOperation) -> Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8>>);
let mut t_192: u8 = 0u8;
let mut t_193: u8 = 0u8;
let mut r_194: Tstd_Tuple2_0e8f2c87 = Tstd_Tuple2_0e8f2c87::__nm_zero();
let mut x_195: Tstd_Tuple2_0e8f2c87 = Tstd_Tuple2_0e8f2c87::__nm_zero();
let mut x_196: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_197: u8 = 0u8;
let mut t_198: Big = Big::default();
let mut t_199: Big = Big::default();
let mut t_200: u8 = 0u8;
let mut t_201: Big = Big::default();
let mut t_202: Big = Big::default();
let mut t_203: u8 = 0u8;
let mut t_204: u8 = 0u8;
let mut t_205: u8 = 0u8;
let mut t_206: u8 = 0u8;
let mut x_207: u8 = 0u8;
let mut t_208: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_209: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_210: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_211: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut r_212: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_213: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_214: Big = Big::default();
let mut t_215: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_216: Big = Big::default();
let mut t_217: u8 = 0u8;
let mut t_218: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_219: Big = Big::default();
let mut t_220: Big = Big::default();
let mut t_221: u8 = 0u8;
let mut t_222: u8 = 0u8;
let mut x_223: u8 = 0u8;
let mut x_224: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_225: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_226: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_227: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_228: u64 = 0u64;
let mut t_229: u64 = 0u64;
let mut t_231: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_232: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_233: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_234: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_235: u64 = 0u64;
let mut t_236: u64 = 0u64;
let mut t_238: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_239: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_240: Arc<str> = Arc::<str>::from("");
let mut t_241: Arc<str> = Arc::<str>::from("");
let mut t_242: Arc<str> = Arc::<str>::from("");
let mut t_243: Arc<str> = Arc::<str>::from("");
let mut t_244: Arc<str> = Arc::<str>::from("");
let mut t_245: Arc<str> = Arc::<str>::from("");
let mut x_246: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_247: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_248: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_249: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut r_250: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut x_251: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_252: Big = Big::default();
let mut t_253: Big = Big::default();
let mut t_254: u8 = 0u8;
let mut t_255: Big = Big::default();
let mut t_256: Big = Big::default();
let mut t_257: u8 = 0u8;
let mut t_258: u8 = 0u8;
let mut t_259: u8 = 0u8;
let mut t_260: u8 = 0u8;
let mut t_261: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut r_262: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut x_263: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_264: Big = Big::default();
let mut t_265: Big = Big::default();
let mut t_266: u8 = 0u8;
let mut t_267: u8 = 0u8;
let mut t_268: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_269: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_270: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut r_271: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut x_272: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_273: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_274: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_275: u64 = 0u64;
let mut t_276: u64 = 0u64;
let mut t_278: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut t_279: Arc<str> = Arc::<str>::from("");
let mut t_280: Arc<str> = Arc::<str>::from("");
let mut t_281: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_282: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_283: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut x_284: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_286: Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_TeamId> = (Arc::new(|_p0: Tstrata_types_TeamDef| -> Tstrata_types_TeamId { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_TeamId>);
let mut t_287: Arc<Vec<Tstrata_types_TeamId>> = Arc::new(Vec::new());
let mut t_288: u64 = 0u64;
let mut t_289: u64 = 0u64;
let mut x_291: Arc<Vec<Tstrata_types_TeamId>> = Arc::new(Vec::new());
let mut t_292: Tstd_Set_b3bc1daf = Tstd_Set_b3bc1daf::__nm_zero();
let mut t_293: Arc<Vec<Tstd_Tuple2_d9448f4b>> = Arc::new(Vec::new());
let mut t_294: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_295: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_296: Tstd_Tuple4_dd7cf8ef = Tstd_Tuple4_dd7cf8ef::__nm_zero();
let mut t_297: Tstd_Tuple4_dd7cf8ef = Tstd_Tuple4_dd7cf8ef::__nm_zero();
let mut t_298: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_299: u64 = 0u64;
let mut t_300: u64 = 0u64;
let mut t_302: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_303: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_304: Tstd_Tuple4_dd7cf8ef = Tstd_Tuple4_dd7cf8ef::__nm_zero();
let mut t_305: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_306: u64 = 0u64;
let mut t_307: u64 = 0u64;
let mut t_309: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut v_310: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_311: u8 = 0u8;
let mut t_312: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_313: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_314: Arc<str> = Arc::<str>::from("");
let mut t_315: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_316: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_317: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_318: Tstd_Tuple4_dd7cf8ef = Tstd_Tuple4_dd7cf8ef::__nm_zero();
let mut t_319: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_320: u64 = 0u64;
let mut t_321: u64 = 0u64;
let mut x_323: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_324: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_325: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_326: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_327: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_328: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_329: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_330: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_331: Tstd_Set_b3bc1daf = Tstd_Set_b3bc1daf::__nm_zero();
let mut t_332: u8 = 0u8;
let mut t_333: Tstd_Set_b3bc1daf = Tstd_Set_b3bc1daf::__nm_zero();
let mut t_334: Arc<Vec<Tstd_Tuple2_d9448f4b>> = Arc::new(Vec::new());
let mut t_335: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_336: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_337: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_338: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_339: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_340: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_341: Tstd_Set_b3bc1daf = Tstd_Set_b3bc1daf::__nm_zero();
let mut x_342: Tstd_Set_b3bc1daf = Tstd_Set_b3bc1daf::__nm_zero();
let mut t_345: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>);
let mut x_346: u8 = 0u8;
let mut t_350: Arc<dyn Fn(Tstrata_types_FieldDef) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldDef) -> u8>);
let mut t_351: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_352: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut x_353: u8 = 0u8;
let mut t_354: Arc<str> = Arc::<str>::from("");
let mut t_355: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_356: u64 = 0u64;
let mut t_357: Big = Big::default();
let mut t_358: Arc<str> = Arc::<str>::from("");
let mut t_359: Arc<str> = Arc::<str>::from("");
let mut t_360: Arc<str> = Arc::<str>::from("");
let mut t_361: Arc<str> = Arc::<str>::from("");
let mut x_362: Arc<str> = Arc::<str>::from("");
let mut t_363: Arc<Vec<Tstd_Tuple2_d9448f4b>> = Arc::new(Vec::new());
let mut t_364: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_365: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_366: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_367: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_368: Arc<Vec<Tstd_Tuple2_d9448f4b>> = Arc::new(Vec::new());
let mut t_369: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_370: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut r_371: Tstd_Tuple4_dd7cf8ef = Tstd_Tuple4_dd7cf8ef::__nm_zero();
let mut x_372: Tstd_Tuple2_0b3ecc69 = Tstd_Tuple2_0b3ecc69::__nm_zero();
let mut t_373: Tstd_Option_1f42cbea = Tstd_Option_1f42cbea::__nm_zero();
let mut v_374: Tstrata_kernel_erasure_Erased = Tstrata_kernel_erasure_Erased::__nm_zero();
let mut t_375: Arc<Vec<Tstd_Tuple2_d9448f4b>> = Arc::new(Vec::new());
let mut t_376: Tstd_Tuple2_d9448f4b = Tstd_Tuple2_d9448f4b::__nm_zero();
let mut r_377: Arc<Vec<Tstd_Tuple2_d9448f4b>> = Arc::new(Vec::new());
let mut t_378: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_379: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_380: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_381: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_382: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_383: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_384: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut r_385: Tstd_Tuple4_dd7cf8ef = Tstd_Tuple4_dd7cf8ef::__nm_zero();
let mut r_386: Tstd_Tuple4_dd7cf8ef = Tstd_Tuple4_dd7cf8ef::__nm_zero();
let mut v_387: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_388: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut r_389: Tstd_Tuple4_dd7cf8ef = Tstd_Tuple4_dd7cf8ef::__nm_zero();
let mut r_390: Tstd_Tuple4_dd7cf8ef = Tstd_Tuple4_dd7cf8ef::__nm_zero();
let mut x_391: Tstd_Tuple4_dd7cf8ef = Tstd_Tuple4_dd7cf8ef::__nm_zero();
let mut t_392: Tstd_Set_b3bc1daf = Tstd_Set_b3bc1daf::__nm_zero();
let mut t_393: Arc<Vec<Tstd_Tuple2_d9448f4b>> = Arc::new(Vec::new());
let mut t_394: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_395: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_396: Tstd_Option_46839d9d = Tstd_Option_46839d9d::__nm_zero();
let mut t_397: Tstd_Tuple5_d3887029 = Tstd_Tuple5_d3887029::__nm_zero();
let mut t_398: Tstd_Tuple5_d3887029 = Tstd_Tuple5_d3887029::__nm_zero();
let mut t_399: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_400: u64 = 0u64;
let mut t_401: u64 = 0u64;
let mut t_403: u8 = 0u8;
let mut v_404: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_405: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_406: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_407: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_408: u8 = 0u8;
let mut r_409: u8 = 0u8;
let mut t_410: Tstd_Option_46839d9d = Tstd_Option_46839d9d::__nm_zero();
let mut v_411: Tstd_Tuple3_a9dd18f2 = Tstd_Tuple3_a9dd18f2::__nm_zero();
let mut r_412: u8 = 0u8;
let mut t_413: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut v_414: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_415: u8 = 0u8;
let mut t_416: u8 = 0u8;
let mut t_417: u8 = 0u8;
let mut t_418: u8 = 0u8;
let mut t_419: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_420: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_421: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_422: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_423: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_424: u8 = 0u8;
let mut r_425: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_426: Big = Big::default();
let mut t_427: u32 = 0u32;
let mut x_428: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_429: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_430: Tstd_Set_b3bc1daf = Tstd_Set_b3bc1daf::__nm_zero();
let mut t_431: Arc<Vec<Tstd_Tuple2_d9448f4b>> = Arc::new(Vec::new());
let mut t_432: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_433: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_434: Tstd_Tuple4_dd7cf8ef = Tstd_Tuple4_dd7cf8ef::__nm_zero();
let mut t_435: Tstd_Tuple4_dd7cf8ef = Tstd_Tuple4_dd7cf8ef::__nm_zero();
let mut t_436: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_437: u64 = 0u64;
let mut t_438: u64 = 0u64;
let mut t_440: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_441: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_442: u8 = 0u8;
let mut x_443: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_444: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_445: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_446: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_447: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_448: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_449: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_450: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_451: Tstd_Set_b3bc1daf = Tstd_Set_b3bc1daf::__nm_zero();
let mut t_452: u8 = 0u8;
let mut t_453: Tstd_Set_b3bc1daf = Tstd_Set_b3bc1daf::__nm_zero();
let mut t_454: Arc<Vec<Tstd_Tuple2_d9448f4b>> = Arc::new(Vec::new());
let mut t_455: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_456: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_457: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_458: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_459: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_460: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_461: Tstd_Set_b3bc1daf = Tstd_Set_b3bc1daf::__nm_zero();
let mut x_462: Tstd_Set_b3bc1daf = Tstd_Set_b3bc1daf::__nm_zero();
let mut t_465: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>);
let mut x_466: u8 = 0u8;
let mut t_470: Arc<dyn Fn(Tstrata_types_FieldDef) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldDef) -> u8>);
let mut t_471: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_472: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut x_473: u8 = 0u8;
let mut t_474: Arc<str> = Arc::<str>::from("");
let mut t_475: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_476: u64 = 0u64;
let mut t_477: Big = Big::default();
let mut t_478: Arc<str> = Arc::<str>::from("");
let mut t_479: Arc<str> = Arc::<str>::from("");
let mut t_480: Arc<str> = Arc::<str>::from("");
let mut t_481: Arc<str> = Arc::<str>::from("");
let mut x_482: Arc<str> = Arc::<str>::from("");
let mut t_483: Arc<Vec<Tstd_Tuple2_d9448f4b>> = Arc::new(Vec::new());
let mut t_484: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_485: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_486: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_487: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_488: Arc<Vec<Tstd_Tuple2_d9448f4b>> = Arc::new(Vec::new());
let mut t_489: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_490: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut r_491: Tstd_Tuple4_dd7cf8ef = Tstd_Tuple4_dd7cf8ef::__nm_zero();
let mut x_492: Tstd_Tuple2_0b3ecc69 = Tstd_Tuple2_0b3ecc69::__nm_zero();
let mut t_493: Tstd_Option_1f42cbea = Tstd_Option_1f42cbea::__nm_zero();
let mut v_494: Tstrata_kernel_erasure_Erased = Tstrata_kernel_erasure_Erased::__nm_zero();
let mut t_495: Arc<Vec<Tstd_Tuple2_d9448f4b>> = Arc::new(Vec::new());
let mut t_496: Tstd_Tuple2_d9448f4b = Tstd_Tuple2_d9448f4b::__nm_zero();
let mut r_497: Arc<Vec<Tstd_Tuple2_d9448f4b>> = Arc::new(Vec::new());
let mut t_498: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_499: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_500: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_501: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_502: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_503: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_504: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut r_505: Tstd_Tuple4_dd7cf8ef = Tstd_Tuple4_dd7cf8ef::__nm_zero();
let mut r_506: Tstd_Tuple4_dd7cf8ef = Tstd_Tuple4_dd7cf8ef::__nm_zero();
let mut r_507: Tstd_Tuple4_dd7cf8ef = Tstd_Tuple4_dd7cf8ef::__nm_zero();
let mut x_508: Tstd_Tuple4_dd7cf8ef = Tstd_Tuple4_dd7cf8ef::__nm_zero();
let mut t_509: Tstd_Set_b3bc1daf = Tstd_Set_b3bc1daf::__nm_zero();
let mut t_510: Arc<Vec<Tstd_Tuple2_d9448f4b>> = Arc::new(Vec::new());
let mut t_511: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_512: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_513: Big = Big::default();
let mut t_514: Big = Big::default();
let mut t_515: u8 = 0u8;
let mut t_516: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_517: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_518: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_519: Big = Big::default();
let mut t_520: Big = Big::default();
let mut t_521: Big = Big::default();
let mut t_522: Big = Big::default();
let mut t_523: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_524: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_525: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_526: Tstd_Tuple3_a9dd18f2 = Tstd_Tuple3_a9dd18f2::__nm_zero();
let mut t_527: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut t_528: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut t_529: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_530: u64 = 0u64;
let mut t_531: u64 = 0u64;
let mut t_533: u8 = 0u8;
let mut t_534: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_535: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_536: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_537: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_538: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_539: u8 = 0u8;
let mut t_540: u8 = 0u8;
let mut r_541: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut v_542: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut r_543: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut t_544: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_545: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_546: Tstd_Tuple3_a9dd18f2 = Tstd_Tuple3_a9dd18f2::__nm_zero();
let mut v_547: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_548: Arc<Vec<Tstd_Tuple2_d9448f4b>> = Arc::new(Vec::new());
let mut t_549: Big = Big::default();
let mut t_550: Big = Big::default();
let mut t_551: u8 = 0u8;
let mut t_552: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_553: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_554: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_555: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_556: Tstd_Tuple3_a9dd18f2 = Tstd_Tuple3_a9dd18f2::__nm_zero();
let mut r_557: Tstd_Option_46839d9d = Tstd_Option_46839d9d::__nm_zero();
let mut r_558: Tstd_Option_46839d9d = Tstd_Option_46839d9d::__nm_zero();
let mut r_559: Tstd_Option_46839d9d = Tstd_Option_46839d9d::__nm_zero();
let mut v_560: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_561: Tstd_Set_b3bc1daf = Tstd_Set_b3bc1daf::__nm_zero();
let mut t_562: Arc<Vec<Tstd_Tuple2_d9448f4b>> = Arc::new(Vec::new());
let mut t_563: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_564: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_565: Tstd_Option_46839d9d = Tstd_Option_46839d9d::__nm_zero();
let mut r_566: Tstd_Tuple5_d3887029 = Tstd_Tuple5_d3887029::__nm_zero();
let mut r_567: Tstd_Tuple5_d3887029 = Tstd_Tuple5_d3887029::__nm_zero();
let mut x_568: Tstd_Tuple5_d3887029 = Tstd_Tuple5_d3887029::__nm_zero();
let mut t_569: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut v_570: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_571: u8 = 0u8;
let mut t_572: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_573: Arc<Vec<Tstd_Tuple2_d9448f4b>> = Arc::new(Vec::new());
let mut t_574: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_575: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_576: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_577: Big = Big::default();
let mut t_578: Arc<Vec<Tstd_Tuple2_d9448f4b>> = Arc::new(Vec::new());
let mut t_579: Big = Big::default();
let mut t_580: u8 = 0u8;
let mut t_581: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_582: Arc<Vec<Tstd_Tuple2_d9448f4b>> = Arc::new(Vec::new());
let mut t_583: Big = Big::default();
let mut t_584: Big = Big::default();
let mut t_585: Big = Big::default();
let mut t_586: Arc<Vec<Tstd_Tuple2_d9448f4b>> = Arc::new(Vec::new());
let mut t_587: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_588: Big = Big::default();
let mut t_589: Arc<Vec<Tstd_Tuple2_d9448f4b>> = Arc::new(Vec::new());
let mut t_590: Big = Big::default();
let mut t_591: u8 = 0u8;
let mut t_592: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut t_593: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_594: Arc<Vec<Tstd_Tuple2_d9448f4b>> = Arc::new(Vec::new());
let mut t_595: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_596: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_597: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_598: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_599: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_600: Arc<Vec<Tstd_Tuple2_d9448f4b>> = Arc::new(Vec::new());
let mut t_601: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_602: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_603: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_604: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_605: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_606: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_607: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_608: u8 = 0u8;
let mut r_609: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut r_610: Tstd_Tuple6_e4ef4ace = Tstd_Tuple6_e4ef4ace::__nm_zero();
let mut t_611: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_612: Arc<Vec<Tstd_Tuple2_d9448f4b>> = Arc::new(Vec::new());
let mut t_613: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_614: Tstd_Option_46839d9d = Tstd_Option_46839d9d::__nm_zero();
let mut v_615: Tstd_Tuple3_a9dd18f2 = Tstd_Tuple3_a9dd18f2::__nm_zero();
let mut r_616: u8 = 0u8;
let mut t_617: Tstd_Option_46839d9d = Tstd_Option_46839d9d::__nm_zero();
let mut v_618: Tstd_Tuple3_a9dd18f2 = Tstd_Tuple3_a9dd18f2::__nm_zero();
let mut r_619: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_620: Tstd_Option_46839d9d = Tstd_Option_46839d9d::__nm_zero();
let mut v_621: Tstd_Tuple3_a9dd18f2 = Tstd_Tuple3_a9dd18f2::__nm_zero();
let mut r_622: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut r_623: Tstd_Tuple6_e4ef4ace = Tstd_Tuple6_e4ef4ace::__nm_zero();
let mut r_624: Tstd_Tuple6_e4ef4ace = Tstd_Tuple6_e4ef4ace::__nm_zero();
let mut r_625: Tstd_Tuple6_e4ef4ace = Tstd_Tuple6_e4ef4ace::__nm_zero();
let mut x_626: Tstd_Tuple6_e4ef4ace = Tstd_Tuple6_e4ef4ace::__nm_zero();
let mut t_627: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_628: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_629: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_630: Arc<Vec<Tstd_Tuple2_d9448f4b>> = Arc::new(Vec::new());
let mut t_634: Arc<dyn Fn(Tstd_Tuple2_d9448f4b) -> Tstrata_types_DeltaOp> = (Arc::new(|_p0: Tstd_Tuple2_d9448f4b| -> Tstrata_types_DeltaOp { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_d9448f4b) -> Tstrata_types_DeltaOp>);
let mut t_635: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_636: u64 = 0u64;
let mut t_637: u64 = 0u64;
let mut t_639: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_640: Arc<Vec<Tstd_Tuple2_d9448f4b>> = Arc::new(Vec::new());
let mut t_646: Arc<dyn Fn(Tstd_Tuple2_d9448f4b) -> Tstrata_types_EventBody> = (Arc::new(|_p0: Tstd_Tuple2_d9448f4b| -> Tstrata_types_EventBody { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_d9448f4b) -> Tstrata_types_EventBody>);
let mut t_647: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_648: u64 = 0u64;
let mut t_649: u64 = 0u64;
let mut t_651: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_652: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_653: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_654: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_655: Arc<Vec<Tstd_Tuple2_d9448f4b>> = Arc::new(Vec::new());
let mut t_662: Arc<dyn Fn(Tstd_Tuple2_d9448f4b) -> Tstrata_types_ErasedRecord> = (Arc::new(|_p0: Tstd_Tuple2_d9448f4b| -> Tstrata_types_ErasedRecord { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_d9448f4b) -> Tstrata_types_ErasedRecord>);
let mut t_663: Arc<Vec<Tstrata_types_ErasedRecord>> = Arc::new(Vec::new());
let mut t_664: u64 = 0u64;
let mut t_665: u64 = 0u64;
let mut t_667: Big = Big::default();
let mut t_668: Arc<str> = Arc::<str>::from("");
let mut t_669: Big = Big::default();
let mut t_670: Arc<str> = Arc::<str>::from("");
let mut t_671: u8 = 0u8;
let mut r_672: Arc<str> = Arc::<str>::from("");
let mut t_673: Arc<str> = Arc::<str>::from("");
let mut t_674: Arc<str> = Arc::<str>::from("");
let mut t_675: Arc<str> = Arc::<str>::from("");
let mut t_676: Arc<str> = Arc::<str>::from("");
let mut t_677: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_678: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_679: Arc<Vec<Tstd_Tuple2_d9448f4b>> = Arc::new(Vec::new());
let mut t_686: Arc<dyn Fn(Tstd_Tuple2_d9448f4b) -> Tstrata_types_ErasedRecord> = (Arc::new(|_p0: Tstd_Tuple2_d9448f4b| -> Tstrata_types_ErasedRecord { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_d9448f4b) -> Tstrata_types_ErasedRecord>);
let mut t_687: Arc<Vec<Tstrata_types_ErasedRecord>> = Arc::new(Vec::new());
let mut t_688: u64 = 0u64;
let mut t_689: u64 = 0u64;
let mut t_691: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_692: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_693: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_694: u8 = 0u8;
let mut t_695: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_696: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_697: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_698: Tstrata_kernel_erasure_Erasure = Tstrata_kernel_erasure_Erasure::__nm_zero();
let mut v_699: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_700: Tstrata_types_Result_af80b2a2 = Tstrata_types_Result_af80b2a2::__nm_zero();
let mut r_701: Tstrata_types_Result_af80b2a2 = Tstrata_types_Result_af80b2a2::__nm_zero();
let mut t_702: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_703: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_704: Tstrata_types_Result_af80b2a2 = Tstrata_types_Result_af80b2a2::__nm_zero();
let mut r_705: Tstrata_types_Result_af80b2a2 = Tstrata_types_Result_af80b2a2::__nm_zero();
t_0 = a1.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
t_1 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_2 = k_strata_kernel_erasure_refuse_f5ea6442_u(t_1, Arc::<str>::from("erasure:owner_only"), Arc::<str>::from("a person who owns the tenant erases a subject"));
r_705 = Tstrata_types_Result_af80b2a2 { v: Arc::new(__nm_Tstrata_types_Result_af80b2a2::C1(t_2)) };
}
__nm_Tstrata_types_Principal::C1 => {
t_3 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_4 = k_strata_kernel_erasure_refuse_f5ea6442_u(t_3, Arc::<str>::from("erasure:owner_only"), Arc::<str>::from("a person who owns the tenant erases a subject"));
r_705 = Tstrata_types_Result_af80b2a2 { v: Arc::new(__nm_Tstrata_types_Result_af80b2a2::C1(t_4)) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_5 = __f0.clone();
t_6 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_7 = a0.f_0.clone();
t_8 = a1.f_1.clone();
t_9 = k_strata_kernel_rules_roles_of_b70b3808_u(t_7, t_8);
t_10 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_11 = k_std_set_has_4580e789_u(t_6, t_9, t_10);
if (t_11) != 0 {
t_12 = a0.f_0.clone();
x_13 = t_12.f_5.clone();
t_14 = a0.f_0.clone();
x_15 = t_14.f_6.clone();
t_16 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
x_17 = k_std_map_has_364f4ccb_u(t_16, x_15.clone(), a2.clone());
t_18 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
x_19 = k_std_map_remove_65b1cf9c_u(t_18, x_15.clone(), a2.clone());
x_20 = a1.f_3.clone();
t_21 = k_strata_kernel_schema_TenantSchema_all_te_331d645c(x_13.clone());
t_22 = Arc::new(Vec::<Tstrata_types_TeamDef>::new());
t_23 = Tstd_Tuple2_56403605 { f_0: x_13.clone(), f_1: t_22 };
t_24 = t_23;
t_26 = 0u64;
t_27 = (t_21.len() as u64);
'l_L_28: loop {
__nm_tick("strata.kernel.erasure.decide");
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
t_25 = t_21[__nm_ix(t_26)].clone();
t_29 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_30 = t_25.f_2.clone();
t_31 = k_std_set_remove_f37f5f55_u(t_29, t_30, a2.clone());
x_32 = Tstrata_types_TeamDef { f_2: t_31, ..t_25.clone() };
t_33 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_34 = t_25.f_2.clone();
t_35 = k_std_set_has_f7dc0dff_u(t_33, t_34, a2.clone());
if (t_35) != 0 {
t_36 = t_24.f_0.clone();
t_37 = k_strata_kernel_schema_TenantSchema_put_te_b4ec7810_u(t_36, x_32.clone());
t_38 = t_24.f_1.clone();
t_39 = { let mut __t = t_38; let __v = x_32; __nm_push("strata.kernel.erasure.decide", &mut __t, __v); __t };
r_40 = Tstd_Tuple2_56403605 { f_0: t_37, f_1: t_39 };
} else {
r_40 = t_24;
}
t_24 = r_40;
t_26 = (t_26).wrapping_add(1u64);
}
x_41 = t_24;
x_42 = x_41.f_0.clone();
x_43 = x_41.f_1.clone();
x_44 = x_42.f_21.clone();
{ let __nm_s = x_44.clone();
match &*__nm_s.v {
__nm_Tstd_Option_5ecd551b::C0 => {
r_46 = Big::S(0i64);
}
__nm_Tstd_Option_5ecd551b::C1(__f0) => {
v_45 = __f0.clone();
r_46 = __nm_bofu((((v_45.len() as u64)) as u128));
}
_ => {
__nm_trap();
}
}
}
x_47 = r_46;
{ let __nm_s = x_44.clone();
match &*__nm_s.v {
__nm_Tstd_Option_5ecd551b::C0 => {
r_54 = Arc::new(Vec::<Tstrata_types_ScopedRole>::new());
}
__nm_Tstd_Option_5ecd551b::C1(__f0) => {
v_48 = __f0.clone();
t_53 = { let __c0 = a2.clone(); (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_erasure_decide_9c35ae9c_u_l_49(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
r_54 = k_std_array_filter_718768e5_u(t_53, v_48);
}
_ => {
__nm_trap();
}
}
}
x_55 = r_54;
x_56 = __nm_bofu((((x_55.len() as u64)) as u128));
t_57 = __nm_beq(x_47, x_56);
x_58 = ((t_57) ^ (1u8));
{ let __nm_s = x_44;
match &*__nm_s.v {
__nm_Tstd_Option_5ecd551b::C0 => {
r_64 = x_42;
}
__nm_Tstd_Option_5ecd551b::C1(__f0) => {
v_59 = __f0.clone();
t_60 = __nm_bofu((((x_55.len() as u64)) as u128));
t_61 = Big::S(0i64);
t_62 = __nm_beq(t_60, t_61);
if (t_62) != 0 {
r_63 = Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) };
} else {
r_63 = Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C1(x_55)) };
}
r_64 = Tstrata_types_TenantSchema { f_21: r_63, ..x_42 };
}
_ => {
__nm_trap();
}
}
}
x_65 = r_64;
t_66 = k_strata_kernel_schema_TenantSchema_all_in_f85f0ee1(x_13.clone());
t_67 = Arc::new(Vec::<Tstrata_types_InvitationId>::new());
t_68 = Tstd_Tuple2_6eeffdaf { f_0: x_65, f_1: t_67 };
t_69 = t_68;
t_71 = 0u64;
t_72 = (t_66.len() as u64);
'l_L_73: loop {
__nm_tick("strata.kernel.erasure.decide");
if ((((t_71) >= (t_72)) as u8)) != 0 {
break 'l_L_73;
} else {
}
t_70 = t_66[__nm_ix(t_71)].clone();
x_74 = t_70.f_0.clone();
x_75 = t_70.f_1.clone();
x_76 = t_70.f_2.clone();
x_77 = t_70.f_3.clone();
x_78 = t_70.f_4.clone();
x_79 = t_70.f_5.clone();
x_80 = t_70.f_6.clone();
t_81 = k_strata_types_PrincipalId_eq_f32e258b_u(x_77.clone(), a2.clone());
{ let __nm_s = x_78.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_83 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_82 = __f0.clone();
r_83 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_80.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_85 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_84 = __f0.clone();
r_85 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_86 = ((r_83) & (r_85));
t_87 = ((t_81) & (t_86));
{ let __nm_s = x_78.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_89 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_88 = __f0.clone();
r_89 = k_strata_types_PrincipalId_eq_f32e258b_u(v_88, a2.clone());
}
_ => {
__nm_trap();
}
}
}
t_90 = Big::S(0i64);
t_91 = __nm_bofu(((__nm_sblen(&*(x_75.clone()))) as u128));
t_92 = __nm_blt(t_90, t_91);
t_93 = ((r_89) & (t_92));
t_96 = { let __c0 = x_74.clone(); (Arc::new(move |_a0: Tstrata_types_InvitationId| -> u8 { k_strata_kernel_erasure_decide_9c35ae9c_u_l_94(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> u8>) };
t_97 = k_std_array_any_5fcf36f1_u(t_96, a6.clone());
{ let __nm_s = x_78.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_99 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_98 = __f0.clone();
r_99 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_80.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_101 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_100 = __f0.clone();
r_101 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_102 = ((r_99) & (r_101));
t_103 = ((t_97) & (t_102));
t_104 = ((t_93) | (t_103));
t_105 = ((t_87) | (t_104));
if (t_105) != 0 {
t_106 = t_69.f_0.clone();
t_107 = k_strata_kernel_schema_TenantSchema_invita_d937a4e4_u(t_106, x_74.clone());
{ let __nm_s = t_107;
match &*__nm_s.v {
__nm_Tstd_Option_03224bf2::C0 => {
r_148 = t_69.f_0.clone();
}
__nm_Tstd_Option_03224bf2::C1(__f0) => {
v_108 = __f0.clone();
t_109 = t_69.f_0.clone();
{ let __nm_s = x_78.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_111 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_110 = __f0.clone();
r_111 = k_strata_types_PrincipalId_eq_f32e258b_u(v_110, a2.clone());
}
_ => {
__nm_trap();
}
}
}
t_112 = Big::S(0i64);
t_113 = __nm_bofu(((__nm_sblen(&*(x_75))) as u128));
t_114 = __nm_blt(t_112, t_113);
t_115 = ((r_111) & (t_114));
t_118 = { let __c0 = x_74.clone(); (Arc::new(move |_a0: Tstrata_types_InvitationId| -> u8 { k_strata_kernel_erasure_decide_9c35ae9c_u_l_116(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> u8>) };
t_119 = k_std_array_any_5fcf36f1_u(t_118, a6.clone());
{ let __nm_s = x_78.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_121 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_120 = __f0.clone();
r_121 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_80.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_123 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_122 = __f0.clone();
r_123 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_124 = ((r_121) & (r_123));
t_125 = ((t_119) & (t_124));
t_126 = ((t_115) | (t_125));
if (t_126) != 0 {
r_127 = Arc::<str>::from("");
} else {
r_127 = v_108.f_1.clone();
}
t_128 = k_strata_types_PrincipalId_eq_f32e258b_u(x_77, a2.clone());
{ let __nm_s = x_78.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_130 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_129 = __f0.clone();
r_130 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_80.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_132 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_131 = __f0.clone();
r_132 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_133 = ((r_130) & (r_132));
t_134 = ((t_128) & (t_133));
t_137 = { let __c0 = x_74.clone(); (Arc::new(move |_a0: Tstrata_types_InvitationId| -> u8 { k_strata_kernel_erasure_decide_9c35ae9c_u_l_135(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> u8>) };
t_138 = k_std_array_any_5fcf36f1_u(t_137, a6.clone());
{ let __nm_s = x_78;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_140 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_139 = __f0.clone();
r_140 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_80;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_142 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_141 = __f0.clone();
r_142 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_143 = ((r_140) & (r_142));
t_144 = ((t_138) & (t_143));
t_145 = ((t_134) | (t_144));
if (t_145) != 0 {
r_146 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_5.clone())) };
} else {
r_146 = v_108.f_6.clone();
}
t_147 = Tstrata_types_InvitationDef { f_1: r_127, f_6: r_146, ..v_108 };
r_148 = k_strata_kernel_schema_TenantSchema_invita_241ceb39_u(t_109, x_74.clone(), t_147);
}
_ => {
__nm_trap();
}
}
}
t_149 = t_69.f_1.clone();
t_150 = { let mut __t = t_149; let __v = x_74; __nm_push("strata.kernel.erasure.decide", &mut __t, __v); __t };
r_151 = Tstd_Tuple2_6eeffdaf { f_0: r_148, f_1: t_150 };
} else {
r_151 = t_69;
}
t_69 = r_151;
t_71 = (t_71).wrapping_add(1u64);
}
x_152 = t_69;
x_153 = x_152.f_0.clone();
x_154 = x_152.f_1.clone();
t_155 = x_153.f_23.clone();
{ let __nm_s = t_155;
match &*__nm_s.v {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_194 = Tstd_Tuple2_0e8f2c87 { f_0: x_153, f_1: 0u8 };
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
v_156 = __f0.clone();
t_157 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
t_168 = { let __c0 = a2.clone(); (Arc::new(move |_a0: Tstd_Tuple2_e6fda874| -> u8 { k_strata_kernel_erasure_decide_9c35ae9c_u_l_158(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> u8>) };
t_169 = k_std_map_entries_8e3646ce(v_156.clone());
t_170 = k_std_array_filter_3eb33eb5_u(t_168, t_169);
t_179 = { let __c0 = a2.clone(); (Arc::new(move |_a0: Tstd_Tuple2_e6fda874| -> Tstd_Tuple2_e6fda874 { k_strata_kernel_erasure_decide_9c35ae9c_u_l_171(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> Tstd_Tuple2_e6fda874>) };
t_180 = Arc::new(Vec::<Tstd_Tuple2_e6fda874>::new());
t_181 = 0u64;
t_182 = (t_170.len() as u64);
'l_L_183: loop {
__nm_tick("strata.kernel.erasure.decide");
if ((((t_181) >= (t_182)) as u8)) != 0 {
break 'l_L_183;
} else {
}
{ let __v = (&*(t_179.clone()))(t_170[__nm_ix(t_181)].clone()); __nm_push("strata.kernel.erasure.decide", &mut t_180, __v); }
t_181 = (t_181).wrapping_add(1u64);
}
x_184 = k_std_map_of_entries_752415e7_u(t_157, t_180);
t_185 = k_std_map_size_77c59f97(x_184.clone());
t_186 = Big::S(0i64);
t_187 = __nm_beq(t_185, t_186);
if (t_187) != 0 {
r_188 = Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) };
} else {
r_188 = Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C1(x_184.clone())) };
}
t_189 = Tstrata_types_TenantSchema { f_23: r_188, ..x_153 };
t_190 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> u8> { k_strata_types_HeldOperationId_eq_e7351320(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> u8>>) };
t_191 = { (Arc::new(move |_a0: Tstrata_types_HeldOperation| -> Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8> { k_strata_types_HeldOperation_eq_4f2e6755(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperation) -> Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8>>) };
t_192 = k_std_Map_eq_147c63fa_u(t_190, t_191, v_156, x_184);
t_193 = ((t_192) ^ (1u8));
r_194 = Tstd_Tuple2_0e8f2c87 { f_0: t_189, f_1: t_193 };
}
_ => {
__nm_trap();
}
}
}
x_195 = r_194;
x_196 = x_195.f_0.clone();
x_197 = x_195.f_1.clone();
t_198 = Big::S(0i64);
t_199 = __nm_bofu((((x_43.len() as u64)) as u128));
t_200 = __nm_blt(t_198, t_199);
t_201 = Big::S(0i64);
t_202 = __nm_bofu((((x_154.len() as u64)) as u128));
t_203 = __nm_blt(t_201, t_202);
t_204 = ((t_203) | (x_197));
t_205 = ((t_200) | (t_204));
t_206 = ((x_58) | (t_205));
x_207 = ((x_17) | (t_206));
t_208 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_209 = Tstrata_types_Check { f_0: Arc::<str>::from("erasure:owner_only"), f_1: 1u8, f_2: Arc::<str>::from("the actor owns the tenant") };
x_210 = { let mut __t = t_208; let __v = t_209; __nm_push("strata.kernel.erasure.decide", &mut __t, __v); __t };
if (x_207) != 0 {
t_211 = Tstrata_types_Check { f_0: Arc::<str>::from("erasure:an_owner_remains"), f_1: 1u8, f_2: Arc::<str>::from("an owner of the tenant remains") };
r_212 = { let mut __t = x_210; let __v = t_211; __nm_push("strata.kernel.erasure.decide", &mut __t, __v); __t };
} else {
r_212 = x_210;
}
x_213 = r_212;
t_214 = Big::S(0i64);
t_215 = k_strata_kernel_erasure_owners_0f7681e6_u(x_15, x_13.clone());
t_216 = k_std_set_size_fe7323d7(t_215);
t_217 = __nm_blt(t_214, t_216);
t_218 = k_strata_kernel_erasure_owners_0f7681e6_u(x_19, x_196.clone());
t_219 = k_std_set_size_fe7323d7(t_218);
t_220 = Big::S(0i64);
t_221 = __nm_beq(t_219, t_220);
t_222 = ((t_217) & (t_221));
x_223 = ((x_207) & (t_222));
x_224 = k_strata_kernel_erasure_declared_c3d6dc98(x_13);
t_225 = Arc::new(Vec::<Arc<str>>::new());
t_226 = t_225;
t_228 = 0u64;
t_229 = (x_224.len() as u64);
'l_L_230: loop {
__nm_tick("strata.kernel.erasure.decide");
if ((((t_228) >= (t_229)) as u8)) != 0 {
break 'l_L_230;
} else {
}
t_227 = x_224[__nm_ix(t_228)].clone();
t_231 = t_227.f_2.clone();
t_232 = k_std_set_elements_78e553b6(t_231);
t_233 = t_226;
t_235 = 0u64;
t_236 = (t_232.len() as u64);
'l_L_237: loop {
__nm_tick("strata.kernel.erasure.decide");
if ((((t_235) >= (t_236)) as u8)) != 0 {
break 'l_L_237;
} else {
}
t_234 = t_232[__nm_ix(t_235)].clone();
t_238 = t_227.f_0.clone();
t_239 = t_238.f_0.clone();
t_240 = t_239.f_0.clone();
t_241 = t_234.f_0.clone();
t_242 = __nm_cat(&*(t_241), &*(Arc::<str>::from(": the field that names the subject is not text, so the principal cannot be matched to it")));
t_243 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_242));
t_244 = __nm_cat(&*(t_240), &*(t_243));
t_245 = __nm_cat(&*(Arc::<str>::from("unresolved ")), &*(t_244));
{ let __v = t_245; __nm_push("strata.kernel.erasure.decide", &mut t_233, __v); }
t_235 = (t_235).wrapping_add(1u64);
}
t_226 = t_233;
t_228 = (t_228).wrapping_add(1u64);
}
x_246 = t_226;
if (x_17) != 0 {
t_247 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_248 = k_std_set_empty_1c7e9b02();
t_249 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C2(a2.clone(), t_248)) };
r_250 = { let mut __t = t_247; let __v = t_249; __nm_push("strata.kernel.erasure.decide", &mut __t, __v); __t };
} else {
r_250 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
}
x_251 = r_250;
t_252 = Big::S(0i64);
t_253 = __nm_bofu((((x_43.len() as u64)) as u128));
t_254 = __nm_blt(t_252, t_253);
t_255 = Big::S(0i64);
t_256 = __nm_bofu((((x_154.len() as u64)) as u128));
t_257 = __nm_blt(t_255, t_256);
t_258 = ((x_58) | (x_197));
t_259 = ((t_257) | (t_258));
t_260 = ((t_254) | (t_259));
if (t_260) != 0 {
t_261 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(x_196)) };
r_262 = { let mut __t = x_251; let __v = t_261; __nm_push("strata.kernel.erasure.decide", &mut __t, __v); __t };
} else {
r_262 = x_251;
}
x_263 = r_262;
t_264 = Big::S(0i64);
t_265 = __nm_bofu((((x_43.len() as u64)) as u128));
t_266 = __nm_blt(t_264, t_265);
t_267 = ((x_17) | (t_266));
if (t_267) != 0 {
t_268 = Arc::new(Vec::<Tstrata_types_EventBody>::new());
t_269 = k_std_set_empty_1c7e9b02();
t_270 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C2(a2.clone(), t_269)) };
r_271 = { let mut __t = t_268; let __v = t_270; __nm_push("strata.kernel.erasure.decide", &mut __t, __v); __t };
} else {
r_271 = Arc::new(Vec::<Tstrata_types_EventBody>::new());
}
x_272 = r_271;
t_273 = x_272;
t_275 = 0u64;
t_276 = (x_43.len() as u64);
'l_L_277: loop {
__nm_tick("strata.kernel.erasure.decide");
if ((((t_275) >= (t_276)) as u8)) != 0 {
break 'l_L_277;
} else {
}
t_274 = x_43[__nm_ix(t_275)].clone();
t_278 = t_274.f_0.clone();
t_279 = t_278.f_0.clone();
t_280 = __nm_cat(&*(Arc::<str>::from("team:")), &*(t_279));
t_281 = Tstrata_types_PrincipalId { f_0: t_280 };
t_282 = t_274.f_3.clone();
t_283 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C2(t_281, t_282)) };
{ let __v = t_283; __nm_push("strata.kernel.erasure.decide", &mut t_273, __v); }
t_275 = (t_275).wrapping_add(1u64);
}
x_284 = t_273;
t_286 = { (Arc::new(move |_a0: Tstrata_types_TeamDef| -> Tstrata_types_TeamId { k_strata_kernel_erasure_decide_9c35ae9c_u_l_285(_a0) }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_TeamId>) };
t_287 = Arc::new(Vec::<Tstrata_types_TeamId>::new());
t_288 = 0u64;
t_289 = (x_43.len() as u64);
'l_L_290: loop {
__nm_tick("strata.kernel.erasure.decide");
if ((((t_288) >= (t_289)) as u8)) != 0 {
break 'l_L_290;
} else {
}
{ let __v = (&*(t_286.clone()))(x_43[__nm_ix(t_288)].clone()); __nm_push("strata.kernel.erasure.decide", &mut t_287, __v); }
t_288 = (t_288).wrapping_add(1u64);
}
x_291 = t_287;
t_292 = k_std_set_empty_550011d9();
t_293 = Arc::new(Vec::<Tstd_Tuple2_d9448f4b>::new());
t_294 = k_std_set_empty_f00da84b();
t_295 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_296 = Tstd_Tuple4_dd7cf8ef { f_0: t_292, f_1: t_293, f_2: t_294, f_3: t_295 };
t_297 = t_296;
t_299 = 0u64;
t_300 = (x_224.len() as u64);
'l_L_301: loop {
__nm_tick("strata.kernel.erasure.decide");
if ((((t_299) >= (t_300)) as u8)) != 0 {
break 'l_L_301;
} else {
}
t_298 = x_224[__nm_ix(t_299)].clone();
t_302 = t_298.f_1.clone();
t_303 = k_std_set_elements_78e553b6(t_302);
t_304 = t_297;
t_306 = 0u64;
t_307 = (t_303.len() as u64);
'l_L_308: loop {
__nm_tick("strata.kernel.erasure.decide");
if ((((t_306) >= (t_307)) as u8)) != 0 {
break 'l_L_308;
} else {
}
t_305 = t_303[__nm_ix(t_306)].clone();
t_309 = t_304.f_3.clone();
{ let __nm_s = t_309;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
r_311 = 0u8;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_310 = __f0.clone();
r_311 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_311) != 0 {
r_390 = t_304;
} else {
t_312 = t_298.f_0.clone();
t_313 = t_312.f_0.clone();
t_314 = a2.f_0.clone();
t_315 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_314)) };
t_316 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u(a0.clone(), t_313, t_305, t_315);
{ let __nm_s = t_316;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_317 = __f0.clone();
t_318 = t_304;
t_320 = 0u64;
t_321 = (v_317.len() as u64);
'l_L_322: loop {
__nm_tick("strata.kernel.erasure.decide");
if ((((t_320) >= (t_321)) as u8)) != 0 {
break 'l_L_322;
} else {
}
t_319 = v_317[__nm_ix(t_320)].clone();
x_323 = t_298.f_0.clone();
x_324 = x_323.f_0.clone();
t_325 = t_319.f_0.clone();
x_326 = Tstd_Tuple2_da862ef4 { f_0: x_324.clone(), f_1: t_325 };
t_327 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_328 = k_std_Tuple2_cmp_5f72b2af(t_327);
t_329 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_330 = (&*(t_328))(t_329);
t_331 = t_318.f_0.clone();
t_332 = k_std_set_has_812d5871_u(t_330, t_331, x_326.clone());
if (t_332) != 0 {
t_333 = t_318.f_0.clone();
t_334 = t_318.f_1.clone();
t_335 = t_318.f_2.clone();
t_336 = t_318.f_3.clone();
r_386 = Tstd_Tuple4_dd7cf8ef { f_0: t_333, f_1: t_334, f_2: t_335, f_3: t_336 };
} else {
t_337 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_338 = k_std_Tuple2_cmp_5f72b2af(t_337);
t_339 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_340 = (&*(t_338))(t_339);
t_341 = t_318.f_0.clone();
x_342 = k_std_set_insert_98c9aa16_u(t_340, t_341, x_326);
t_345 = { let __c0 = x_324.clone(); (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> u8 { k_strata_kernel_erasure_decide_9c35ae9c_u_l_343(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>) };
x_346 = k_std_array_any_77ece951_u(t_345, a5.clone());
t_350 = { let __c0 = t_319.clone(); let __c1 = a2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldDef| -> u8 { k_strata_kernel_erasure_decide_9c35ae9c_u_l_347(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldDef) -> u8>) };
t_351 = x_323.f_2.clone();
t_352 = k_std_map_values_e3472a93(t_351);
x_353 = k_std_array_any_8517e7e8_u(t_350, t_352);
t_354 = x_324.f_0.clone();
t_355 = t_319.f_0.clone();
t_356 = t_355.f_0.clone();
t_357 = __nm_bofu(((t_356) as u128));
t_358 = __nm_bdec(t_357);
t_359 = __nm_cat(&*(t_358), &*(Arc::<str>::from(": a legal hold on the record type suspends its erasure (PRV-355)")));
t_360 = __nm_cat(&*(Arc::<str>::from(" record ")), &*(t_359));
t_361 = __nm_cat(&*(t_354), &*(t_360));
x_362 = __nm_cat(&*(Arc::<str>::from("held ")), &*(t_361));
if (x_346) != 0 {
if (x_353) != 0 {
t_363 = t_318.f_1.clone();
t_364 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_365 = t_318.f_2.clone();
t_366 = k_std_set_insert_9d1a40e7_u(t_364, t_365, x_362);
t_367 = t_318.f_3.clone();
r_371 = Tstd_Tuple4_dd7cf8ef { f_0: x_342, f_1: t_363, f_2: t_366, f_3: t_367 };
} else {
t_368 = t_318.f_1.clone();
t_369 = t_318.f_2.clone();
t_370 = t_318.f_3.clone();
r_371 = Tstd_Tuple4_dd7cf8ef { f_0: x_342, f_1: t_368, f_2: t_369, f_3: t_370 };
}
r_385 = r_371;
} else {
x_372 = k_strata_kernel_erasure_erase_record_8cf12002_u(x_323, t_319, a2.clone(), x_20.clone());
t_373 = x_372.f_0.clone();
{ let __nm_s = t_373;
match &*__nm_s.v {
__nm_Tstd_Option_1f42cbea::C0 => {
r_377 = t_318.f_1.clone();
}
__nm_Tstd_Option_1f42cbea::C1(__f0) => {
v_374 = __f0.clone();
t_375 = t_318.f_1.clone();
t_376 = Tstd_Tuple2_d9448f4b { f_0: x_324, f_1: v_374 };
r_377 = { let mut __t = t_375; let __v = t_376; __nm_push("strata.kernel.erasure.decide", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_378 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_379 = t_318.f_2.clone();
t_380 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_381 = x_372.f_1.clone();
t_382 = k_std_set_of_array_7ceb5b19_u(t_380, t_381);
t_383 = k_std_set_union_d531662b_u(t_378, t_379, t_382);
t_384 = t_318.f_3.clone();
r_385 = Tstd_Tuple4_dd7cf8ef { f_0: x_342, f_1: r_377, f_2: t_383, f_3: t_384 };
}
r_386 = r_385;
}
t_318 = r_386;
t_320 = (t_320).wrapping_add(1u64);
}
r_389 = t_318;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_387 = __f0.clone();
t_388 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(v_387)) };
r_389 = Tstd_Tuple4_dd7cf8ef { f_3: t_388, ..t_304 };
}
_ => {
__nm_trap();
}
}
}
r_390 = r_389;
}
t_304 = r_390;
t_306 = (t_306).wrapping_add(1u64);
}
t_297 = t_304;
t_299 = (t_299).wrapping_add(1u64);
}
x_391 = t_297;
t_392 = x_391.f_0.clone();
t_393 = Arc::new(Vec::<Tstd_Tuple2_d9448f4b>::new());
t_394 = x_391.f_2.clone();
t_395 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_396 = Tstd_Option_46839d9d { v: Arc::new(__nm_Tstd_Option_46839d9d::C0) };
t_397 = Tstd_Tuple5_d3887029 { f_0: t_392, f_1: t_393, f_2: t_394, f_3: t_395, f_4: t_396 };
t_398 = t_397;
t_400 = 0u64;
t_401 = (x_224.len() as u64);
'l_L_402: loop {
__nm_tick("strata.kernel.erasure.decide");
if ((((t_400) >= (t_401)) as u8)) != 0 {
break 'l_L_402;
} else {
}
t_399 = x_224[__nm_ix(t_400)].clone();
t_403 = t_399.f_3.clone();
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_409 = 1u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_404 = __f0.clone();
t_405 = t_399.f_0.clone();
t_406 = t_405.f_0.clone();
t_407 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(t_406, v_404);
{ let __nm_s = t_407;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_408 = 0u8;
}
__nm_Tstd_Ordering::C1 => {
r_408 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_408 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_409 = r_408;
}
_ => {
__nm_trap();
}
}
}
t_410 = t_398.f_4.clone();
{ let __nm_s = t_410;
match &*__nm_s.v {
__nm_Tstd_Option_46839d9d::C0 => {
r_412 = 1u8;
}
__nm_Tstd_Option_46839d9d::C1(__f0) => {
v_411 = __f0.clone();
r_412 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_413 = t_398.f_3.clone();
{ let __nm_s = t_413;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
r_415 = 1u8;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_414 = __f0.clone();
r_415 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_416 = ((r_412) & (r_415));
t_417 = ((r_409) & (t_416));
t_418 = ((t_403) & (t_417));
if (t_418) != 0 {
t_419 = t_399.f_0.clone();
t_420 = t_419.f_0.clone();
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_424 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_421 = __f0.clone();
t_422 = t_399.f_0.clone();
t_423 = t_422.f_0.clone();
r_424 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_421, t_423);
}
_ => {
__nm_trap();
}
}
}
if (r_424) != 0 {
r_425 = a4.clone();
} else {
r_425 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}
t_426 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
if (((__nm_blt(t_426.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_426.clone())))) != 0 {
__nm_fail("strata.kernel.erasure.decide", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_427 = ((__nm_btos(t_426)) as u32);
x_428 = k_strata_kernel_rules_Lookup_page_of_7f74adf0_u(a0.clone(), t_420, r_425, t_427);
{ let __nm_s = x_428;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_429 = __f0.clone();
t_430 = t_398.f_0.clone();
t_431 = t_398.f_1.clone();
t_432 = t_398.f_2.clone();
t_433 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_434 = Tstd_Tuple4_dd7cf8ef { f_0: t_430, f_1: t_431, f_2: t_432, f_3: t_433 };
t_435 = t_434;
t_437 = 0u64;
t_438 = (v_429.len() as u64);
'l_L_439: loop {
__nm_tick("strata.kernel.erasure.decide");
if ((((t_437) >= (t_438)) as u8)) != 0 {
break 'l_L_439;
} else {
}
t_436 = v_429[__nm_ix(t_437)].clone();
t_440 = t_436.f_3.clone();
{ let __nm_s = t_440;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_442 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_441 = __f0.clone();
r_442 = k_strata_types_PrincipalId_eq_f32e258b_u(v_441, a2.clone());
}
_ => {
__nm_trap();
}
}
}
if (r_442) != 0 {
x_443 = t_399.f_0.clone();
x_444 = x_443.f_0.clone();
t_445 = t_436.f_0.clone();
x_446 = Tstd_Tuple2_da862ef4 { f_0: x_444.clone(), f_1: t_445 };
t_447 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_448 = k_std_Tuple2_cmp_5f72b2af(t_447);
t_449 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_450 = (&*(t_448))(t_449);
t_451 = t_435.f_0.clone();
t_452 = k_std_set_has_812d5871_u(t_450, t_451, x_446.clone());
if (t_452) != 0 {
t_453 = t_435.f_0.clone();
t_454 = t_435.f_1.clone();
t_455 = t_435.f_2.clone();
t_456 = t_435.f_3.clone();
r_506 = Tstd_Tuple4_dd7cf8ef { f_0: t_453, f_1: t_454, f_2: t_455, f_3: t_456 };
} else {
t_457 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_458 = k_std_Tuple2_cmp_5f72b2af(t_457);
t_459 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_460 = (&*(t_458))(t_459);
t_461 = t_435.f_0.clone();
x_462 = k_std_set_insert_98c9aa16_u(t_460, t_461, x_446);
t_465 = { let __c0 = x_444.clone(); (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> u8 { k_strata_kernel_erasure_decide_9c35ae9c_u_l_463(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>) };
x_466 = k_std_array_any_77ece951_u(t_465, a5.clone());
t_470 = { let __c0 = t_436.clone(); let __c1 = a2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldDef| -> u8 { k_strata_kernel_erasure_decide_9c35ae9c_u_l_467(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldDef) -> u8>) };
t_471 = x_443.f_2.clone();
t_472 = k_std_map_values_e3472a93(t_471);
x_473 = k_std_array_any_8517e7e8_u(t_470, t_472);
t_474 = x_444.f_0.clone();
t_475 = t_436.f_0.clone();
t_476 = t_475.f_0.clone();
t_477 = __nm_bofu(((t_476) as u128));
t_478 = __nm_bdec(t_477);
t_479 = __nm_cat(&*(t_478), &*(Arc::<str>::from(": a legal hold on the record type suspends its erasure (PRV-355)")));
t_480 = __nm_cat(&*(Arc::<str>::from(" record ")), &*(t_479));
t_481 = __nm_cat(&*(t_474), &*(t_480));
x_482 = __nm_cat(&*(Arc::<str>::from("held ")), &*(t_481));
if (x_466) != 0 {
if (x_473) != 0 {
t_483 = t_435.f_1.clone();
t_484 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_485 = t_435.f_2.clone();
t_486 = k_std_set_insert_9d1a40e7_u(t_484, t_485, x_482);
t_487 = t_435.f_3.clone();
r_491 = Tstd_Tuple4_dd7cf8ef { f_0: x_462, f_1: t_483, f_2: t_486, f_3: t_487 };
} else {
t_488 = t_435.f_1.clone();
t_489 = t_435.f_2.clone();
t_490 = t_435.f_3.clone();
r_491 = Tstd_Tuple4_dd7cf8ef { f_0: x_462, f_1: t_488, f_2: t_489, f_3: t_490 };
}
r_505 = r_491;
} else {
x_492 = k_strata_kernel_erasure_erase_record_8cf12002_u(x_443, t_436, a2.clone(), x_20.clone());
t_493 = x_492.f_0.clone();
{ let __nm_s = t_493;
match &*__nm_s.v {
__nm_Tstd_Option_1f42cbea::C0 => {
r_497 = t_435.f_1.clone();
}
__nm_Tstd_Option_1f42cbea::C1(__f0) => {
v_494 = __f0.clone();
t_495 = t_435.f_1.clone();
t_496 = Tstd_Tuple2_d9448f4b { f_0: x_444, f_1: v_494 };
r_497 = { let mut __t = t_495; let __v = t_496; __nm_push("strata.kernel.erasure.decide", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_498 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_499 = t_435.f_2.clone();
t_500 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_501 = x_492.f_1.clone();
t_502 = k_std_set_of_array_7ceb5b19_u(t_500, t_501);
t_503 = k_std_set_union_d531662b_u(t_498, t_499, t_502);
t_504 = t_435.f_3.clone();
r_505 = Tstd_Tuple4_dd7cf8ef { f_0: x_462, f_1: r_497, f_2: t_503, f_3: t_504 };
}
r_506 = r_505;
}
r_507 = r_506;
} else {
r_507 = t_435;
}
t_435 = r_507;
t_437 = (t_437).wrapping_add(1u64);
}
x_508 = t_435;
t_509 = x_508.f_0.clone();
t_510 = x_508.f_1.clone();
t_511 = x_508.f_2.clone();
t_512 = x_508.f_3.clone();
t_513 = __nm_bofu((((v_429.len() as u64)) as u128));
t_514 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
t_515 = __nm_beq(t_513, t_514);
if (t_515) != 0 {
t_516 = t_399.f_0.clone();
t_517 = t_516.f_0.clone();
t_518 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_517)) };
t_519 = __nm_bofu((((v_429.len() as u64)) as u128));
t_520 = Big::S(1i64);
t_521 = __nm_bsub(t_519, t_520);
t_522 = __nm_bofu((((v_429.len() as u64)) as u128));
if (((__nm_blt(t_521.clone(), Big::S(0i64))) | (__nm_ble(t_522, t_521.clone())))) != 0 {
__nm_fail("strata.kernel.erasure.decide", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_523 = v_429[__nm_ix(((__nm_btos(t_521)) as u64))].clone();
t_524 = t_523.f_0.clone();
t_525 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_524)) };
t_526 = Tstd_Tuple3_a9dd18f2 { f_0: 1u8, f_1: t_518, f_2: t_525 };
r_559 = Tstd_Option_46839d9d { v: Arc::new(__nm_Tstd_Option_46839d9d::C1(t_526)) };
} else {
t_527 = Tstd_Option_98a2e51a { v: Arc::new(__nm_Tstd_Option_98a2e51a::C0) };
t_528 = t_527;
t_530 = 0u64;
t_531 = (x_224.len() as u64);
'l_L_532: loop {
__nm_tick("strata.kernel.erasure.decide");
if ((((t_530) >= (t_531)) as u8)) != 0 {
break 'l_L_532;
} else {
}
t_529 = x_224[__nm_ix(t_530)].clone();
{ let __nm_s = t_528.clone();
match &*__nm_s.v {
__nm_Tstd_Option_98a2e51a::C0 => {
t_533 = t_529.f_3.clone();
t_534 = t_529.f_0.clone();
t_535 = t_534.f_0.clone();
t_536 = t_399.f_0.clone();
t_537 = t_536.f_0.clone();
t_538 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(t_535, t_537);
{ let __nm_s = t_538;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_539 = 0u8;
}
__nm_Tstd_Ordering::C1 => {
r_539 = 0u8;
}
__nm_Tstd_Ordering::C2 => {
r_539 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_540 = ((t_533) & (r_539));
if (t_540) != 0 {
r_541 = Tstd_Option_98a2e51a { v: Arc::new(__nm_Tstd_Option_98a2e51a::C1(t_529)) };
} else {
r_541 = Tstd_Option_98a2e51a { v: Arc::new(__nm_Tstd_Option_98a2e51a::C0) };
}
r_543 = r_541;
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
v_542 = __f0.clone();
r_543 = t_528;
}
_ => {
__nm_trap();
}
}
}
t_528 = r_543;
t_530 = (t_530).wrapping_add(1u64);
}
{ let __nm_s = t_528;
match &*__nm_s.v {
__nm_Tstd_Option_98a2e51a::C0 => {
t_544 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
t_545 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_546 = Tstd_Tuple3_a9dd18f2 { f_0: 0u8, f_1: t_544, f_2: t_545 };
r_558 = Tstd_Option_46839d9d { v: Arc::new(__nm_Tstd_Option_46839d9d::C1(t_546)) };
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
v_547 = __f0.clone();
t_548 = x_508.f_1.clone();
t_549 = __nm_bofu((((t_548.len() as u64)) as u128));
t_550 = Big::S(0i64);
t_551 = __nm_beq(t_549, t_550);
if (t_551) != 0 {
r_557 = Tstd_Option_46839d9d { v: Arc::new(__nm_Tstd_Option_46839d9d::C0) };
} else {
t_552 = v_547.f_0.clone();
t_553 = t_552.f_0.clone();
t_554 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_553)) };
t_555 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_556 = Tstd_Tuple3_a9dd18f2 { f_0: 1u8, f_1: t_554, f_2: t_555 };
r_557 = Tstd_Option_46839d9d { v: Arc::new(__nm_Tstd_Option_46839d9d::C1(t_556)) };
}
r_558 = r_557;
}
_ => {
__nm_trap();
}
}
}
r_559 = r_558;
}
r_566 = Tstd_Tuple5_d3887029 { f_0: t_509, f_1: t_510, f_2: t_511, f_3: t_512, f_4: r_559 };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_560 = __f0.clone();
t_561 = t_398.f_0.clone();
t_562 = t_398.f_1.clone();
t_563 = t_398.f_2.clone();
t_564 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(v_560)) };
t_565 = t_398.f_4.clone();
r_566 = Tstd_Tuple5_d3887029 { f_0: t_561, f_1: t_562, f_2: t_563, f_3: t_564, f_4: t_565 };
}
_ => {
__nm_trap();
}
}
}
r_567 = r_566;
} else {
r_567 = t_398;
}
t_398 = r_567;
t_400 = (t_400).wrapping_add(1u64);
}
x_568 = t_398;
t_569 = x_391.f_3.clone();
{ let __nm_s = t_569;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
r_571 = 0u8;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_570 = __f0.clone();
r_571 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_571) != 0 {
t_572 = x_391.f_3.clone();
t_573 = Arc::new(Vec::<Tstd_Tuple2_d9448f4b>::new());
t_574 = k_std_set_empty_f00da84b();
t_575 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
t_576 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
r_625 = Tstd_Tuple6_e4ef4ace { f_0: t_572, f_1: t_573, f_2: t_574, f_3: 0u8, f_4: t_575, f_5: t_576 };
} else {
t_577 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
t_578 = x_391.f_1.clone();
t_579 = __nm_bofu((((t_578.len() as u64)) as u128));
t_580 = __nm_blt(t_577, t_579);
if (t_580) != 0 {
t_581 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_582 = x_391.f_1.clone();
t_583 = Big::S(0i64);
t_584 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
t_585 = __nm_bofu((((t_582.len() as u64)) as u128));
if (((__nm_blt(t_583.clone(), Big::S(0i64))) | (((__nm_blt(t_584.clone(), Big::S(0i64))) | (((__nm_blt(t_585.clone(), t_583.clone())) | (__nm_blt(__nm_bsub(t_585.clone(), t_583.clone()), t_584.clone())))))))) != 0 {
__nm_fail("strata.kernel.erasure.decide", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_586 = __nm_arr_slice("strata.kernel.erasure.decide", t_582, ((__nm_btos(t_583)) as u64), ((__nm_btos(t_584)) as u64));
t_587 = x_391.f_2.clone();
r_624 = Tstd_Tuple6_e4ef4ace { f_0: t_581, f_1: t_586, f_2: t_587, f_3: 1u8, f_4: a3, f_5: a4 };
} else {
t_588 = Big::S(0i64);
t_589 = x_391.f_1.clone();
t_590 = __nm_bofu((((t_589.len() as u64)) as u128));
t_591 = __nm_blt(t_588, t_590);
if (t_591) != 0 {
t_592 = k_strata_kernel_erasure_scan_from_40f6aad5_u(x_224, a3.clone());
{ let __nm_s = t_592;
match &*__nm_s.v {
__nm_Tstd_Option_98a2e51a::C0 => {
t_593 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_594 = x_391.f_1.clone();
t_595 = x_391.f_2.clone();
t_596 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
t_597 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
r_610 = Tstd_Tuple6_e4ef4ace { f_0: t_593, f_1: t_594, f_2: t_595, f_3: 0u8, f_4: t_596, f_5: t_597 };
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
v_598 = __f0.clone();
t_599 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_600 = x_391.f_1.clone();
t_601 = x_391.f_2.clone();
t_602 = v_598.f_0.clone();
t_603 = t_602.f_0.clone();
t_604 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_603)) };
{ let __nm_s = a3;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_608 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_605 = __f0.clone();
t_606 = v_598.f_0.clone();
t_607 = t_606.f_0.clone();
r_608 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_605, t_607);
}
_ => {
__nm_trap();
}
}
}
if (r_608) != 0 {
r_609 = a4;
} else {
r_609 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}
r_610 = Tstd_Tuple6_e4ef4ace { f_0: t_599, f_1: t_600, f_2: t_601, f_3: 1u8, f_4: t_604, f_5: r_609 };
}
_ => {
__nm_trap();
}
}
}
r_623 = r_610;
} else {
t_611 = x_568.f_3.clone();
t_612 = x_568.f_1.clone();
t_613 = x_568.f_2.clone();
t_614 = x_568.f_4.clone();
{ let __nm_s = t_614;
match &*__nm_s.v {
__nm_Tstd_Option_46839d9d::C0 => {
r_616 = 0u8;
}
__nm_Tstd_Option_46839d9d::C1(__f0) => {
v_615 = __f0.clone();
r_616 = v_615.f_0.clone();
}
_ => {
__nm_trap();
}
}
}
t_617 = x_568.f_4.clone();
{ let __nm_s = t_617;
match &*__nm_s.v {
__nm_Tstd_Option_46839d9d::C0 => {
r_619 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstd_Option_46839d9d::C1(__f0) => {
v_618 = __f0.clone();
r_619 = v_618.f_1.clone();
}
_ => {
__nm_trap();
}
}
}
t_620 = x_568.f_4.clone();
{ let __nm_s = t_620;
match &*__nm_s.v {
__nm_Tstd_Option_46839d9d::C0 => {
r_622 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}
__nm_Tstd_Option_46839d9d::C1(__f0) => {
v_621 = __f0.clone();
r_622 = v_621.f_2.clone();
}
_ => {
__nm_trap();
}
}
}
r_623 = Tstd_Tuple6_e4ef4ace { f_0: t_611, f_1: t_612, f_2: t_613, f_3: r_616, f_4: r_619, f_5: r_622 };
}
r_624 = r_623;
}
r_625 = r_624;
}
x_626 = r_625;
if (x_223) != 0 {
t_627 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C26) };
t_628 = k_strata_kernel_erasure_refuse_f5ea6442_u(t_627, Arc::<str>::from("erasure:an_owner_remains"), Arc::<str>::from("a tenant keeps at least one owner: hand the ownership on before erasing the last owner"));
r_701 = Tstrata_types_Result_af80b2a2 { v: Arc::new(__nm_Tstrata_types_Result_af80b2a2::C1(t_628)) };
} else {
t_629 = x_626.f_0.clone();
{ let __nm_s = t_629;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_630 = x_626.f_1.clone();
t_634 = { (Arc::new(move |_a0: Tstd_Tuple2_d9448f4b| -> Tstrata_types_DeltaOp { k_strata_kernel_erasure_decide_9c35ae9c_u_l_631(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_d9448f4b) -> Tstrata_types_DeltaOp>) };
t_635 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_636 = 0u64;
t_637 = (t_630.len() as u64);
'l_L_638: loop {
__nm_tick("strata.kernel.erasure.decide");
if ((((t_636) >= (t_637)) as u8)) != 0 {
break 'l_L_638;
} else {
}
{ let __v = (&*(t_634.clone()))(t_630[__nm_ix(t_636)].clone()); __nm_push("strata.kernel.erasure.decide", &mut t_635, __v); }
t_636 = (t_636).wrapping_add(1u64);
}
t_639 = k_std_array_concat_a6e108f0_u(x_263, t_635);
t_640 = x_626.f_1.clone();
t_646 = { (Arc::new(move |_a0: Tstd_Tuple2_d9448f4b| -> Tstrata_types_EventBody { k_strata_kernel_erasure_decide_9c35ae9c_u_l_641(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_d9448f4b) -> Tstrata_types_EventBody>) };
t_647 = Arc::new(Vec::<Tstrata_types_EventBody>::new());
t_648 = 0u64;
t_649 = (t_640.len() as u64);
'l_L_650: loop {
__nm_tick("strata.kernel.erasure.decide");
if ((((t_648) >= (t_649)) as u8)) != 0 {
break 'l_L_650;
} else {
}
{ let __v = (&*(t_646.clone()))(t_640[__nm_ix(t_648)].clone()); __nm_push("strata.kernel.erasure.decide", &mut t_647, __v); }
t_648 = (t_648).wrapping_add(1u64);
}
t_651 = k_std_array_concat_9aadabf5_u(x_284, t_647);
t_652 = Arc::new(Vec::<Tstrata_types_Effect>::new());
t_653 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C1(a2)) };
t_654 = { let mut __t = t_652; let __v = t_653; __nm_push("strata.kernel.erasure.decide", &mut __t, __v); __t };
t_655 = x_626.f_1.clone();
t_662 = { (Arc::new(move |_a0: Tstd_Tuple2_d9448f4b| -> Tstrata_types_ErasedRecord { k_strata_kernel_erasure_decide_9c35ae9c_u_l_656(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_d9448f4b) -> Tstrata_types_ErasedRecord>) };
t_663 = Arc::new(Vec::<Tstrata_types_ErasedRecord>::new());
t_664 = 0u64;
t_665 = (t_655.len() as u64);
'l_L_666: loop {
__nm_tick("strata.kernel.erasure.decide");
if ((((t_664) >= (t_665)) as u8)) != 0 {
break 'l_L_666;
} else {
}
{ let __v = (&*(t_662.clone()))(t_655[__nm_ix(t_664)].clone()); __nm_push("strata.kernel.erasure.decide", &mut t_663, __v); }
t_664 = (t_664).wrapping_add(1u64);
}
t_667 = __nm_bofu((((t_663.len() as u64)) as u128));
t_668 = __nm_bdec(t_667);
t_669 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
t_670 = __nm_bdec(t_669);
t_671 = x_626.f_3.clone();
if (t_671) != 0 {
r_672 = Arc::<str>::from("true");
} else {
r_672 = Arc::<str>::from("false");
}
t_673 = __nm_cat(&*(Arc::<str>::from(" in one decision; more to do: ")), &*(r_672));
t_674 = __nm_cat(&*(t_670), &*(t_673));
t_675 = __nm_cat(&*(Arc::<str>::from(" records changed, at most ")), &*(t_674));
t_676 = __nm_cat(&*(t_668), &*(t_675));
t_677 = Tstrata_types_Check { f_0: Arc::<str>::from("erasure:batch"), f_1: 1u8, f_2: t_676 };
t_678 = { let mut __t = x_213; let __v = t_677; __nm_push("strata.kernel.erasure.decide", &mut __t, __v); __t };
t_679 = x_626.f_1.clone();
t_686 = { (Arc::new(move |_a0: Tstd_Tuple2_d9448f4b| -> Tstrata_types_ErasedRecord { k_strata_kernel_erasure_decide_9c35ae9c_u_l_680(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_d9448f4b) -> Tstrata_types_ErasedRecord>) };
t_687 = Arc::new(Vec::<Tstrata_types_ErasedRecord>::new());
t_688 = 0u64;
t_689 = (t_679.len() as u64);
'l_L_690: loop {
__nm_tick("strata.kernel.erasure.decide");
if ((((t_688) >= (t_689)) as u8)) != 0 {
break 'l_L_690;
} else {
}
{ let __v = (&*(t_686.clone()))(t_679[__nm_ix(t_688)].clone()); __nm_push("strata.kernel.erasure.decide", &mut t_687, __v); }
t_688 = (t_688).wrapping_add(1u64);
}
t_691 = x_626.f_2.clone();
t_692 = k_std_set_elements_d9bfcab4(t_691);
t_693 = k_std_array_concat_2da9cacc_u(x_246, t_692);
t_694 = x_626.f_3.clone();
t_695 = x_626.f_4.clone();
t_696 = x_626.f_5.clone();
t_697 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C5(t_687, x_17, x_291, x_154, t_693, t_694, t_695, t_696)) };
t_698 = Tstrata_kernel_erasure_Erasure { f_0: t_639, f_1: t_651, f_2: t_654, f_3: t_678, f_4: t_697 };
r_700 = Tstrata_types_Result_af80b2a2 { v: Arc::new(__nm_Tstrata_types_Result_af80b2a2::C0(t_698)) };
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_699 = __f0.clone();
r_700 = Tstrata_types_Result_af80b2a2 { v: Arc::new(__nm_Tstrata_types_Result_af80b2a2::C1(v_699)) };
}
_ => {
__nm_trap();
}
}
}
r_701 = r_700;
}
r_704 = r_701;
} else {
t_702 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_703 = k_strata_kernel_erasure_refuse_f5ea6442_u(t_702, Arc::<str>::from("erasure:owner_only"), Arc::<str>::from("only an owner of the tenant erases a subject"));
r_704 = Tstrata_types_Result_af80b2a2 { v: Arc::new(__nm_Tstrata_types_Result_af80b2a2::C1(t_703)) };
}
r_705 = r_704;
}
_ => {
__nm_trap();
}
}
}
return r_705;
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_l_116(mut cp_117: Tstrata_types_InvitationId, mut a0: Tstrata_types_InvitationId) -> u8 {
return k_strata_types_InvitationId_eq_7ae1e186_u(a0, cp_117);
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_l_135(mut cp_136: Tstrata_types_InvitationId, mut a0: Tstrata_types_InvitationId) -> u8 {
return k_strata_types_InvitationId_eq_7ae1e186_u(a0, cp_136);
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_l_158(mut cp_161: Tstrata_types_PrincipalId, mut a0: Tstd_Tuple2_e6fda874) -> u8 {
let mut t_159: Tstrata_types_HeldOperation = Tstrata_types_HeldOperation::__nm_zero();
let mut t_160: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_162: u8 = 0u8;
let mut t_163: u8 = 0u8;
let mut t_164: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_165: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_166: u8 = 0u8;
let mut t_167: u8 = 0u8;
t_159 = a0.f_1.clone();
t_160 = t_159.f_4.clone();
t_162 = k_strata_types_PrincipalId_eq_f32e258b_u(t_160, cp_161.clone());
t_163 = ((t_162) ^ (1u8));
t_164 = t_159.f_5.clone();
{ let __nm_s = t_164;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_166 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_165 = __f0.clone();
r_166 = k_strata_types_PrincipalId_eq_f32e258b_u(v_165, cp_161);
}
_ => {
__nm_trap();
}
}
}
t_167 = ((r_166) ^ (1u8));
return ((t_163) & (t_167));
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_l_171(mut cp_175: Tstrata_types_PrincipalId, mut a0: Tstd_Tuple2_e6fda874) -> Tstd_Tuple2_e6fda874 {
let mut t_172: Tstrata_types_HeldOperation = Tstrata_types_HeldOperation::__nm_zero();
let mut t_173: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_174: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_176: u8 = 0u8;
let mut r_177: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_178: Tstrata_types_HeldOperation = Tstrata_types_HeldOperation::__nm_zero();
t_172 = a0.f_1.clone();
t_173 = t_172.f_11.clone();
{ let __nm_s = t_173;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_176 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_174 = __f0.clone();
r_176 = k_strata_types_PrincipalId_eq_f32e258b_u(v_174, cp_175);
}
_ => {
__nm_trap();
}
}
}
if (r_176) != 0 {
r_177 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
} else {
r_177 = t_172.f_11.clone();
}
t_178 = Tstrata_types_HeldOperation { f_11: r_177, ..t_172 };
return Tstd_Tuple2_e6fda874 { f_1: t_178, ..a0 };
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_l_285(mut a0: Tstrata_types_TeamDef) -> Tstrata_types_TeamId {
return a0.f_0.clone();
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_l_343(mut cp_344: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_ObjectTypeId) -> u8 {
return k_strata_types_ObjectTypeId_eq_ee014195_u(a0, cp_344);
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_l_347(mut cp_348: Tstrata_types_Record, mut cp_349: Tstrata_types_PrincipalId, mut a0: Tstrata_types_FieldDef) -> u8 {
return k_strata_kernel_erasure_is_subject_of_b461e7b8_u(a0, cp_348, cp_349);
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_l_463(mut cp_464: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_ObjectTypeId) -> u8 {
return k_strata_types_ObjectTypeId_eq_ee014195_u(a0, cp_464);
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_l_467(mut cp_468: Tstrata_types_Record, mut cp_469: Tstrata_types_PrincipalId, mut a0: Tstrata_types_FieldDef) -> u8 {
return k_strata_kernel_erasure_is_subject_of_b461e7b8_u(a0, cp_468, cp_469);
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_l_49(mut cp_51: Tstrata_types_PrincipalId, mut a0: Tstrata_types_ScopedRole) -> u8 {
let mut t_50: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_52: u8 = 0u8;
t_50 = a0.f_0.clone();
t_52 = k_strata_types_PrincipalId_eq_f32e258b_u(t_50, cp_51);
return ((t_52) ^ (1u8));
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_l_631(mut a0: Tstd_Tuple2_d9448f4b) -> Tstrata_types_DeltaOp {
let mut t_632: Tstrata_kernel_erasure_Erased = Tstrata_kernel_erasure_Erased::__nm_zero();
let mut t_633: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
t_632 = a0.f_1.clone();
t_633 = t_632.f_0.clone();
return Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C3(t_633)) };
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_l_641(mut a0: Tstd_Tuple2_d9448f4b) -> Tstrata_types_EventBody {
let mut t_642: Tstrata_kernel_erasure_Erased = Tstrata_kernel_erasure_Erased::__nm_zero();
let mut t_643: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_644: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_645: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
t_642 = a0.f_1.clone();
t_643 = t_642.f_1.clone();
t_644 = t_642.f_0.clone();
t_645 = Tstd_Option_ccceeea5 { v: Arc::new(__nm_Tstd_Option_ccceeea5::C0) };
return Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C4(t_643, t_644, t_645)) };
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_l_656(mut a0: Tstd_Tuple2_d9448f4b) -> Tstrata_types_ErasedRecord {
let mut t_657: Tstrata_kernel_erasure_Erased = Tstrata_kernel_erasure_Erased::__nm_zero();
let mut t_658: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_659: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_660: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_661: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
t_657 = a0.f_1.clone();
t_658 = a0.f_0.clone();
t_659 = t_657.f_0.clone();
t_660 = t_659.f_0.clone();
t_661 = t_657.f_2.clone();
return Tstrata_types_ErasedRecord { f_0: t_658, f_1: t_660, f_2: t_661 };
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_l_680(mut a0: Tstd_Tuple2_d9448f4b) -> Tstrata_types_ErasedRecord {
let mut t_681: Tstrata_kernel_erasure_Erased = Tstrata_kernel_erasure_Erased::__nm_zero();
let mut t_682: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_683: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_684: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_685: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
t_681 = a0.f_1.clone();
t_682 = a0.f_0.clone();
t_683 = t_681.f_0.clone();
t_684 = t_683.f_0.clone();
t_685 = t_681.f_2.clone();
return Tstrata_types_ErasedRecord { f_0: t_682, f_1: t_684, f_2: t_685 };
}

pub fn k_strata_kernel_erasure_decide_9c35ae9c_u_l_94(mut cp_95: Tstrata_types_InvitationId, mut a0: Tstrata_types_InvitationId) -> u8 {
return k_strata_types_InvitationId_eq_7ae1e186_u(a0, cp_95);
}

pub fn k_strata_kernel_erasure_declared_c3d6dc98(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_kernel_erasure_Declared>> {
let mut t_0: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_ObjectTypeDef>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_10: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_11: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_12: Tstd_Tuple3_bf0e2766 = Tstd_Tuple3_bf0e2766::__nm_zero();
let mut t_13: Tstd_Tuple3_bf0e2766 = Tstd_Tuple3_bf0e2766::__nm_zero();
let mut t_14: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut t_18: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut v_19: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut t_20: Tstrata_types_DataSubject = Tstrata_types_DataSubject::__nm_zero();
let mut v_21: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_22: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_23: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_24: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_25: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_26: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_27: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_28: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_29: u8 = 0u8;
let mut v_30: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_31: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_32: u8 = 0u8;
let mut t_33: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_34: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_35: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_36: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_37: u8 = 0u8;
let mut t_38: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_39: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_40: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_41: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_42: u8 = 0u8;
let mut r_43: Tstd_Tuple3_bf0e2766 = Tstd_Tuple3_bf0e2766::__nm_zero();
let mut r_44: Tstd_Tuple3_bf0e2766 = Tstd_Tuple3_bf0e2766::__nm_zero();
let mut r_45: Tstd_Tuple3_bf0e2766 = Tstd_Tuple3_bf0e2766::__nm_zero();
let mut r_46: Tstd_Tuple3_bf0e2766 = Tstd_Tuple3_bf0e2766::__nm_zero();
let mut x_47: Tstd_Tuple3_bf0e2766 = Tstd_Tuple3_bf0e2766::__nm_zero();
let mut t_48: u8 = 0u8;
let mut t_49: Big = Big::default();
let mut t_50: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_51: Big = Big::default();
let mut t_52: u8 = 0u8;
let mut t_53: Big = Big::default();
let mut t_54: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_55: Big = Big::default();
let mut t_56: u8 = 0u8;
let mut t_57: u8 = 0u8;
let mut t_58: u8 = 0u8;
let mut t_59: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_60: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_61: u8 = 0u8;
let mut t_62: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut r_63: Arc<Vec<Tstrata_kernel_erasure_Declared>> = Arc::new(Vec::new());
t_0 = a0.f_1.clone();
t_1 = k_std_map_values_0e7cc881(t_0);
t_2 = Arc::new(Vec::<Tstrata_kernel_erasure_Declared>::new());
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.erasure.declared");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = t_4.f_2.clone();
t_9 = k_std_map_values_e3472a93(t_8);
t_10 = k_std_set_empty_2e508217();
t_11 = k_std_set_empty_2e508217();
t_12 = Tstd_Tuple3_bf0e2766 { f_0: t_10, f_1: t_11, f_2: 0u8 };
t_13 = t_12;
t_15 = 0u64;
t_16 = (t_9.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.erasure.declared");
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = t_9[__nm_ix(t_15)].clone();
t_18 = t_14.f_7.clone();
{ let __nm_s = t_18;
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_46 = t_13;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_19 = __f0.clone();
t_20 = v_19.f_1.clone();
{ let __nm_s = t_20;
match &*__nm_s.v {
__nm_Tstrata_types_DataSubject::C0 => {
r_45 = Tstd_Tuple3_bf0e2766 { f_2: 1u8, ..t_13 };
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_21 = __f0.clone();
t_22 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_23 = t_4.f_2.clone();
t_24 = k_std_map_get_57f6cd71_u(t_22, t_23, v_21.clone());
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_25 = t_13.f_0.clone();
t_26 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_27 = t_13.f_1.clone();
t_28 = k_std_set_insert_7629e770_u(t_26, t_27, v_21);
t_29 = t_13.f_2.clone();
r_44 = Tstd_Tuple3_bf0e2766 { f_0: t_25, f_1: t_28, f_2: t_29 };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_30 = __f0.clone();
t_31 = v_30.f_2.clone();
t_32 = k_strata_kernel_erasure_holds_text_e9830d6b(t_31);
if (t_32) != 0 {
t_33 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_34 = t_13.f_0.clone();
t_35 = k_std_set_insert_7629e770_u(t_33, t_34, v_21);
t_36 = t_13.f_1.clone();
t_37 = t_13.f_2.clone();
r_43 = Tstd_Tuple3_bf0e2766 { f_0: t_35, f_1: t_36, f_2: t_37 };
} else {
t_38 = t_13.f_0.clone();
t_39 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_40 = t_13.f_1.clone();
t_41 = k_std_set_insert_7629e770_u(t_39, t_40, v_21);
t_42 = t_13.f_2.clone();
r_43 = Tstd_Tuple3_bf0e2766 { f_0: t_38, f_1: t_41, f_2: t_42 };
}
r_44 = r_43;
}
_ => {
__nm_trap();
}
}
}
r_45 = r_44;
}
_ => {
__nm_trap();
}
}
}
r_46 = r_45;
}
_ => {
__nm_trap();
}
}
}
t_13 = r_46;
t_15 = (t_15).wrapping_add(1u64);
}
x_47 = t_13;
t_48 = x_47.f_2.clone();
t_49 = Big::S(0i64);
t_50 = x_47.f_0.clone();
t_51 = k_std_set_size_ba4be943(t_50);
t_52 = __nm_blt(t_49, t_51);
t_53 = Big::S(0i64);
t_54 = x_47.f_1.clone();
t_55 = k_std_set_size_ba4be943(t_54);
t_56 = __nm_blt(t_53, t_55);
t_57 = ((t_52) | (t_56));
t_58 = ((t_48) | (t_57));
if (t_58) != 0 {
t_59 = x_47.f_0.clone();
t_60 = x_47.f_1.clone();
t_61 = x_47.f_2.clone();
t_62 = Tstrata_kernel_erasure_Declared { f_0: t_4, f_1: t_59, f_2: t_60, f_3: t_61 };
r_63 = { let mut __t = t_3; let __v = t_62; __nm_push("strata.kernel.erasure.declared", &mut __t, __v); __t };
} else {
r_63 = t_3;
}
t_3 = r_63;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_kernel_erasure_empty_of_24871891(mut a0: Tstrata_types_FieldType) -> Tstd_Option_c822ccc5 {
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_6: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_7: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_8: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_10: u64 = 0u64;
let mut v_11: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_13: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::<str>::from(""))) };
r_13 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_0)) };
}
__nm_Tstrata_types_FieldType::C1 => {
t_1 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2((0u64 as i64))) };
r_13 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_1)) };
}
__nm_Tstrata_types_FieldType::C2 => {
t_2 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(0u8)) };
r_13 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_2)) };
}
__nm_Tstrata_types_FieldType::C3 => {
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4((0u64 as i64))) };
r_13 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_3)) };
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
r_13 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_6 = __f0.clone();
t_7 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_8 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C6(t_7)) };
r_13 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_8)) };
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
v_11 = __f2.clone();
t_12 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::<str>::from(""))) };
r_13 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_12)) };
}
__nm_Tstrata_types_FieldType::C7 => {
r_13 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_13;
}

pub fn k_strata_kernel_erasure_erase_record_8cf12002_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_types_Record, mut a2: Tstrata_types_PrincipalId, mut a3: Tstrata_types_Timestamp) -> Tstd_Tuple2_0b3ecc69 {
let mut t_0: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_1: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_4: Tstd_Tuple5_3a1b7eb0 = Tstd_Tuple5_3a1b7eb0::__nm_zero();
let mut t_5: Tstd_Tuple5_3a1b7eb0 = Tstd_Tuple5_3a1b7eb0::__nm_zero();
let mut t_6: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_13: u8 = 0u8;
let mut t_14: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_15: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_16: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_17: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_18: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_22: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_23: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_30: u64 = 0u64;
let mut t_31: Big = Big::default();
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_34: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_45: u8 = 0u8;
let mut t_46: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_47: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut v_48: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut t_49: Tstrata_types_DataSubject = Tstrata_types_DataSubject::__nm_zero();
let mut v_50: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_51: u8 = 0u8;
let mut r_52: u8 = 0u8;
let mut t_53: u8 = 0u8;
let mut t_54: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_55: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_56: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_57: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_58: u8 = 0u8;
let mut t_59: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_60: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut v_61: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut t_62: Tstrata_types_DataSubject = Tstrata_types_DataSubject::__nm_zero();
let mut v_63: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_64: u8 = 0u8;
let mut r_65: u8 = 0u8;
let mut t_66: u8 = 0u8;
let mut r_67: Tstd_Tuple5_3a1b7eb0 = Tstd_Tuple5_3a1b7eb0::__nm_zero();
let mut v_68: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_69: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_70: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_71: u8 = 0u8;
let mut t_72: u8 = 0u8;
let mut t_73: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_74: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_75: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_76: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_77: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_78: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_79: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_80: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_81: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_82: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_83: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_84: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_85: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_86: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_87: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_88: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_89: u8 = 0u8;
let mut t_90: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_91: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut v_92: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut t_93: Tstrata_types_DataSubject = Tstrata_types_DataSubject::__nm_zero();
let mut v_94: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_95: u8 = 0u8;
let mut r_96: u8 = 0u8;
let mut t_97: u8 = 0u8;
let mut t_98: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_99: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_100: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_101: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_102: u8 = 0u8;
let mut t_103: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_104: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut v_105: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut t_106: Tstrata_types_DataSubject = Tstrata_types_DataSubject::__nm_zero();
let mut v_107: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_108: u8 = 0u8;
let mut r_109: u8 = 0u8;
let mut t_110: u8 = 0u8;
let mut r_111: Tstd_Tuple5_3a1b7eb0 = Tstd_Tuple5_3a1b7eb0::__nm_zero();
let mut r_112: Tstd_Tuple5_3a1b7eb0 = Tstd_Tuple5_3a1b7eb0::__nm_zero();
let mut t_113: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_114: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_115: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_116: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_117: u8 = 0u8;
let mut t_118: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_119: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_120: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_121: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_122: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_123: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_124: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_125: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_126: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_127: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_128: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_129: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_130: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_131: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_132: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_133: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_134: u8 = 0u8;
let mut t_135: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_136: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut v_137: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut t_138: Tstrata_types_DataSubject = Tstrata_types_DataSubject::__nm_zero();
let mut v_139: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_140: u8 = 0u8;
let mut r_141: u8 = 0u8;
let mut t_142: u8 = 0u8;
let mut t_143: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_144: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_145: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_146: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_147: u8 = 0u8;
let mut t_148: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_149: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut v_150: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut t_151: Tstrata_types_DataSubject = Tstrata_types_DataSubject::__nm_zero();
let mut v_152: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_153: u8 = 0u8;
let mut r_154: u8 = 0u8;
let mut t_155: u8 = 0u8;
let mut r_156: Tstd_Tuple5_3a1b7eb0 = Tstd_Tuple5_3a1b7eb0::__nm_zero();
let mut r_157: Tstd_Tuple5_3a1b7eb0 = Tstd_Tuple5_3a1b7eb0::__nm_zero();
let mut r_158: Tstd_Tuple5_3a1b7eb0 = Tstd_Tuple5_3a1b7eb0::__nm_zero();
let mut t_159: u8 = 0u8;
let mut t_160: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_161: Big = Big::default();
let mut t_162: Big = Big::default();
let mut t_163: u8 = 0u8;
let mut t_164: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_165: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_166: u8 = 0u8;
let mut t_167: u8 = 0u8;
let mut x_168: u8 = 0u8;
let mut t_169: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_170: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut r_171: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_172: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_173: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_174: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut r_175: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_176: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_177: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_178: Big = Big::default();
let mut t_179: Big = Big::default();
let mut t_180: u8 = 0u8;
let mut t_181: u8 = 0u8;
let mut x_182: u8 = 0u8;
let mut t_183: Tstd_Option_1f42cbea = Tstd_Option_1f42cbea::__nm_zero();
let mut t_184: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_185: u64 = 0u64;
let mut t_186: Big = Big::default();
let mut t_187: u64 = 0u64;
let mut t_188: u64 = 0u64;
let mut t_189: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_190: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_191: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_192: Tstrata_kernel_erasure_Erased = Tstrata_kernel_erasure_Erased::__nm_zero();
let mut t_193: Tstd_Option_1f42cbea = Tstd_Option_1f42cbea::__nm_zero();
let mut t_194: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_195: Tstd_Tuple2_0b3ecc69 = Tstd_Tuple2_0b3ecc69::__nm_zero();
t_0 = a0.f_2.clone();
t_1 = k_std_map_entries_c5154c12(t_0);
t_2 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
t_3 = Arc::new(Vec::<Arc<str>>::new());
t_4 = Tstd_Tuple5_3a1b7eb0 { f_0: a1.clone(), f_1: a1.clone(), f_2: t_2, f_3: t_3, f_4: 0u8 };
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_1.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.erasure.erase_record");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_1[__nm_ix(t_7)].clone();
t_10 = t_6.f_1.clone();
t_11 = k_strata_kernel_erasure_is_subject_of_b461e7b8_u(t_10, a1.clone(), a2.clone());
if (t_11) != 0 {
t_12 = t_6.f_1.clone();
t_13 = t_12.f_3.clone();
if (t_13) != 0 {
t_14 = t_6.f_1.clone();
t_15 = t_14.f_2.clone();
t_16 = k_strata_kernel_erasure_empty_of_24871891(t_15);
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
t_17 = t_6.f_0.clone();
t_18 = k_strata_kernel_state_Record_get_4ef205d7_u(a1.clone(), t_17);
t_19 = k_strata_kernel_types_Value_is_null_1f043704(t_18);
t_20 = ((t_19) ^ (1u8));
if (t_20) != 0 {
t_21 = t_5.f_0.clone();
t_22 = t_5.f_1.clone();
t_23 = t_5.f_2.clone();
t_24 = t_5.f_3.clone();
t_25 = a0.f_0.clone();
t_26 = t_25.f_0.clone();
t_27 = t_6.f_0.clone();
t_28 = t_27.f_0.clone();
t_29 = a1.f_0.clone();
t_30 = t_29.f_0.clone();
t_31 = __nm_bofu(((t_30) as u128));
t_32 = __nm_bdec(t_31);
t_33 = t_6.f_1.clone();
t_34 = t_33.f_2.clone();
t_35 = k_strata_kernel_types_FieldType_name_f8696b0f(t_34);
t_36 = __nm_cat(&*(t_35), &*(Arc::<str>::from(" has no empty value")));
t_37 = __nm_cat(&*(Arc::<str>::from(": a required ")), &*(t_36));
t_38 = __nm_cat(&*(t_32), &*(t_37));
t_39 = __nm_cat(&*(Arc::<str>::from(" of record ")), &*(t_38));
t_40 = __nm_cat(&*(t_28), &*(t_39));
t_41 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_40));
t_42 = __nm_cat(&*(t_26), &*(t_41));
t_43 = __nm_cat(&*(Arc::<str>::from("held ")), &*(t_42));
t_44 = { let mut __t = t_24; let __v = t_43; __nm_push("strata.kernel.erasure.erase_record", &mut __t, __v); __t };
t_45 = t_5.f_4.clone();
t_46 = t_6.f_1.clone();
t_47 = t_46.f_7.clone();
{ let __nm_s = t_47;
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_52 = 0u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_48 = __f0.clone();
t_49 = v_48.f_1.clone();
{ let __nm_s = t_49;
match &*__nm_s.v {
__nm_Tstrata_types_DataSubject::C0 => {
r_51 = 1u8;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_50 = __f0.clone();
r_51 = 0u8;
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
t_53 = ((t_45) | (r_52));
r_67 = Tstd_Tuple5_3a1b7eb0 { f_0: t_21, f_1: t_22, f_2: t_23, f_3: t_44, f_4: t_53 };
} else {
t_54 = t_5.f_0.clone();
t_55 = t_5.f_1.clone();
t_56 = t_5.f_2.clone();
t_57 = t_5.f_3.clone();
t_58 = t_5.f_4.clone();
t_59 = t_6.f_1.clone();
t_60 = t_59.f_7.clone();
{ let __nm_s = t_60;
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_65 = 0u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_61 = __f0.clone();
t_62 = v_61.f_1.clone();
{ let __nm_s = t_62;
match &*__nm_s.v {
__nm_Tstrata_types_DataSubject::C0 => {
r_64 = 1u8;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_63 = __f0.clone();
r_64 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_65 = r_64;
}
_ => {
__nm_trap();
}
}
}
t_66 = ((t_58) | (r_65));
r_67 = Tstd_Tuple5_3a1b7eb0 { f_0: t_54, f_1: t_55, f_2: t_56, f_3: t_57, f_4: t_66 };
}
r_112 = r_67;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_68 = __f0.clone();
t_69 = t_6.f_0.clone();
t_70 = k_strata_kernel_state_Record_get_4ef205d7_u(a1.clone(), t_69);
t_71 = k_strata_types_Value_eq_f48447d0_u(t_70, v_68.clone());
t_72 = ((t_71) ^ (1u8));
if (t_72) != 0 {
t_73 = t_5.f_0.clone();
t_74 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_75 = t_73.f_6.clone();
t_76 = t_6.f_0.clone();
t_77 = k_std_map_insert_a112722b_u(t_74, t_75, t_76, v_68);
t_78 = Tstrata_types_Record { f_6: t_77, ..t_73 };
t_79 = t_5.f_1.clone();
t_80 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_81 = t_79.f_6.clone();
t_82 = t_6.f_0.clone();
t_83 = k_std_map_remove_2e3a8cee_u(t_80, t_81, t_82);
t_84 = Tstrata_types_Record { f_6: t_83, ..t_79 };
t_85 = t_5.f_2.clone();
t_86 = t_6.f_0.clone();
t_87 = { let mut __t = t_85; let __v = t_86; __nm_push("strata.kernel.erasure.erase_record", &mut __t, __v); __t };
t_88 = t_5.f_3.clone();
t_89 = t_5.f_4.clone();
t_90 = t_6.f_1.clone();
t_91 = t_90.f_7.clone();
{ let __nm_s = t_91;
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_96 = 0u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_92 = __f0.clone();
t_93 = v_92.f_1.clone();
{ let __nm_s = t_93;
match &*__nm_s.v {
__nm_Tstrata_types_DataSubject::C0 => {
r_95 = 1u8;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_94 = __f0.clone();
r_95 = 0u8;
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
t_97 = ((t_89) | (r_96));
r_111 = Tstd_Tuple5_3a1b7eb0 { f_0: t_78, f_1: t_84, f_2: t_87, f_3: t_88, f_4: t_97 };
} else {
t_98 = t_5.f_0.clone();
t_99 = t_5.f_1.clone();
t_100 = t_5.f_2.clone();
t_101 = t_5.f_3.clone();
t_102 = t_5.f_4.clone();
t_103 = t_6.f_1.clone();
t_104 = t_103.f_7.clone();
{ let __nm_s = t_104;
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_109 = 0u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_105 = __f0.clone();
t_106 = v_105.f_1.clone();
{ let __nm_s = t_106;
match &*__nm_s.v {
__nm_Tstrata_types_DataSubject::C0 => {
r_108 = 1u8;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_107 = __f0.clone();
r_108 = 0u8;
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
t_110 = ((t_102) | (r_109));
r_111 = Tstd_Tuple5_3a1b7eb0 { f_0: t_98, f_1: t_99, f_2: t_100, f_3: t_101, f_4: t_110 };
}
r_112 = r_111;
}
_ => {
__nm_trap();
}
}
}
r_157 = r_112;
} else {
t_113 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_114 = t_5.f_0.clone();
t_115 = t_114.f_6.clone();
t_116 = t_6.f_0.clone();
t_117 = k_std_map_has_2134c802_u(t_113, t_115, t_116);
if (t_117) != 0 {
t_118 = t_5.f_0.clone();
t_119 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_120 = t_118.f_6.clone();
t_121 = t_6.f_0.clone();
t_122 = k_std_map_remove_2e3a8cee_u(t_119, t_120, t_121);
t_123 = Tstrata_types_Record { f_6: t_122, ..t_118 };
t_124 = t_5.f_1.clone();
t_125 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_126 = t_124.f_6.clone();
t_127 = t_6.f_0.clone();
t_128 = k_std_map_remove_2e3a8cee_u(t_125, t_126, t_127);
t_129 = Tstrata_types_Record { f_6: t_128, ..t_124 };
t_130 = t_5.f_2.clone();
t_131 = t_6.f_0.clone();
t_132 = { let mut __t = t_130; let __v = t_131; __nm_push("strata.kernel.erasure.erase_record", &mut __t, __v); __t };
t_133 = t_5.f_3.clone();
t_134 = t_5.f_4.clone();
t_135 = t_6.f_1.clone();
t_136 = t_135.f_7.clone();
{ let __nm_s = t_136;
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_141 = 0u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_137 = __f0.clone();
t_138 = v_137.f_1.clone();
{ let __nm_s = t_138;
match &*__nm_s.v {
__nm_Tstrata_types_DataSubject::C0 => {
r_140 = 1u8;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_139 = __f0.clone();
r_140 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_141 = r_140;
}
_ => {
__nm_trap();
}
}
}
t_142 = ((t_134) | (r_141));
r_156 = Tstd_Tuple5_3a1b7eb0 { f_0: t_123, f_1: t_129, f_2: t_132, f_3: t_133, f_4: t_142 };
} else {
t_143 = t_5.f_0.clone();
t_144 = t_5.f_1.clone();
t_145 = t_5.f_2.clone();
t_146 = t_5.f_3.clone();
t_147 = t_5.f_4.clone();
t_148 = t_6.f_1.clone();
t_149 = t_148.f_7.clone();
{ let __nm_s = t_149;
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_154 = 0u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_150 = __f0.clone();
t_151 = v_150.f_1.clone();
{ let __nm_s = t_151;
match &*__nm_s.v {
__nm_Tstrata_types_DataSubject::C0 => {
r_153 = 1u8;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_152 = __f0.clone();
r_153 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_154 = r_153;
}
_ => {
__nm_trap();
}
}
}
t_155 = ((t_147) | (r_154));
r_156 = Tstd_Tuple5_3a1b7eb0 { f_0: t_143, f_1: t_144, f_2: t_145, f_3: t_146, f_4: t_155 };
}
r_157 = r_156;
}
r_158 = r_157;
} else {
r_158 = t_5;
}
t_5 = r_158;
t_7 = (t_7).wrapping_add(1u64);
}
t_159 = t_5.f_4.clone();
t_160 = t_5.f_3.clone();
t_161 = __nm_bofu((((t_160.len() as u64)) as u128));
t_162 = Big::S(0i64);
t_163 = __nm_beq(t_161, t_162);
t_164 = a1.f_3.clone();
{ let __nm_s = t_164;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_166 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_165 = __f0.clone();
r_166 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_167 = ((t_163) & (r_166));
x_168 = ((t_159) & (t_167));
if (x_168) != 0 {
t_169 = t_5.f_0.clone();
t_170 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
r_171 = Tstrata_types_Record { f_3: t_170, ..t_169 };
} else {
r_171 = t_5.f_0.clone();
}
x_172 = r_171;
if (x_168) != 0 {
t_173 = t_5.f_1.clone();
t_174 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
r_175 = Tstrata_types_Record { f_3: t_174, ..t_173 };
} else {
r_175 = t_5.f_1.clone();
}
x_176 = r_175;
t_177 = t_5.f_2.clone();
t_178 = __nm_bofu((((t_177.len() as u64)) as u128));
t_179 = Big::S(0i64);
t_180 = __nm_beq(t_178, t_179);
t_181 = ((x_168) ^ (1u8));
x_182 = ((t_180) & (t_181));
if (x_182) != 0 {
t_183 = Tstd_Option_1f42cbea { v: Arc::new(__nm_Tstd_Option_1f42cbea::C0) };
t_184 = t_5.f_3.clone();
r_195 = Tstd_Tuple2_0b3ecc69 { f_0: t_183, f_1: t_184 };
} else {
t_185 = x_172.f_2.clone();
t_186 = Big::S(1i64);
if (((__nm_blt(t_186.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_186.clone())))) != 0 {
__nm_fail("strata.kernel.erasure.erase_record", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_187 = ((__nm_btos(t_186)) as u64);
t_188 = (t_185).wrapping_add(t_187);
t_189 = Tstrata_types_Record { f_2: t_188, ..x_172 };
t_190 = Tstrata_types_Record { f_5: a3, ..t_189 };
t_191 = t_5.f_2.clone();
t_192 = Tstrata_kernel_erasure_Erased { f_0: t_190, f_1: x_176, f_2: t_191 };
t_193 = Tstd_Option_1f42cbea { v: Arc::new(__nm_Tstd_Option_1f42cbea::C1(t_192)) };
t_194 = t_5.f_3.clone();
r_195 = Tstd_Tuple2_0b3ecc69 { f_0: t_193, f_1: t_194 };
}
return r_195;
}

pub fn k_strata_kernel_erasure_holds_d279b662_u(mut a0: Tstrata_types_Value, mut a1: Tstrata_types_PrincipalId) -> u8 {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut v_4: i64 = 0i64;
let mut v_5: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_6: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_9: Arc<dyn Fn(Tstrata_types_Value) -> u8> = (Arc::new(|_p0: Tstrata_types_Value| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>);
let mut r_10: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_10 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0.clone();
r_10 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0.clone();
r_10 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0.clone();
t_3 = a1.f_0.clone();
r_10 = __nm_seq(&*(v_2), &*(t_3));
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_4 = __f0.clone();
r_10 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_5 = __f0.clone();
r_10 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_6 = __f0.clone();
t_9 = { let __c0 = a1; (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_erasure_holds_d279b662_u_l_7(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
r_10 = k_std_array_any_8ead2542_u(t_9, v_6);
}
_ => {
__nm_trap();
}
}
}
return r_10;
}

pub fn k_strata_kernel_erasure_holds_d279b662_u_l_7(mut cp_8: Tstrata_types_PrincipalId, mut a0: Tstrata_types_Value) -> u8 {
return k_strata_kernel_erasure_holds_d279b662_u(a0, cp_8);
}

pub fn k_strata_kernel_erasure_holds_text_e9830d6b(mut a0: Tstrata_types_FieldType) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_5: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_6: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_7: u64 = 0u64;
let mut v_8: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_9: u8 = 0u8;
let mut v_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_11: u64 = 0u64;
let mut v_12: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_13: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_13 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_2 = __f0.clone();
{ let __nm_s = v_2;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_9 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_5 = __f0.clone();
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
v_8 = __f2.clone();
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_9 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_13 = r_9;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
v_12 = __f2.clone();
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_13 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_13;
}

pub fn k_strata_kernel_erasure_is_subject_of_b461e7b8_u(mut a0: Tstrata_types_FieldDef, mut a1: Tstrata_types_Record, mut a2: Tstrata_types_PrincipalId) -> u8 {
let mut t_0: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut v_1: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut t_2: Tstrata_types_DataSubject = Tstrata_types_DataSubject::__nm_zero();
let mut t_3: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_4: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_5: u8 = 0u8;
let mut v_6: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_7: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_8: u8 = 0u8;
let mut r_9: u8 = 0u8;
t_0 = a0.f_7.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_9 = 0u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_1 = __f0.clone();
t_2 = v_1.f_1.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_DataSubject::C0 => {
t_3 = a1.f_3.clone();
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_5 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_4 = __f0.clone();
r_5 = k_strata_types_PrincipalId_eq_f32e258b_u(v_4, a2);
}
_ => {
__nm_trap();
}
}
}
r_8 = r_5;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_6 = __f0.clone();
t_7 = k_strata_kernel_state_Record_get_4ef205d7_u(a1, v_6);
r_8 = k_strata_kernel_erasure_holds_d279b662_u(t_7, a2);
}
_ => {
__nm_trap();
}
}
}
r_9 = r_8;
}
_ => {
__nm_trap();
}
}
}
return r_9;
}

pub fn k_strata_kernel_erasure_owners_0f7681e6_u(mut a0: Tstd_Map_b4c7e4e8, mut a1: Tstrata_types_TenantSchema) -> Tstd_Set_129b97bf {
let mut t_0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_7: Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>);
let mut t_8: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Tstrata_types_TeamDef>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_11: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut t_16: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_17: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_7 = { let __c0 = a0.clone(); let __c1 = a1.clone(); (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> u8 { k_strata_kernel_erasure_owners_0f7681e6_u_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>) };
t_8 = k_std_map_keys_3a6562bb(a0);
t_9 = k_strata_kernel_schema_TenantSchema_all_te_331d645c(a1);
t_10 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_11 = t_10;
t_13 = 0u64;
t_14 = (t_9.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.erasure.owners");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = t_9[__nm_ix(t_13)].clone();
t_16 = t_12.f_2.clone();
t_17 = k_std_set_elements_46e3272e(t_16);
t_11 = k_std_array_concat_14a561e9_u(t_11, t_17);
t_13 = (t_13).wrapping_add(1u64);
}
t_18 = k_std_array_concat_14a561e9_u(t_8, t_11);
t_19 = k_std_array_filter_6dbe1226_u(t_7, t_18);
return k_std_set_of_array_c128c3e2_u(t_0, t_19);
}

pub fn k_strata_kernel_erasure_owners_0f7681e6_u_l_1(mut cp_3: Tstd_Map_b4c7e4e8, mut cp_4: Tstrata_types_TenantSchema, mut a0: Tstrata_types_PrincipalId) -> u8 {
let mut t_2: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_5: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_6: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
t_2 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_rules_assigned_roles_a8e09eeb_u(cp_3, cp_4, a0);
t_6 = k_strata_kernel_types_owner_role_01c29659(0u8);
return k_std_set_has_4580e789_u(t_2, t_5, t_6);
}

pub fn k_strata_kernel_erasure_refuse_f5ea6442_u(mut a0: Tstrata_types_ErrorKind, mut a1: Arc<str>, mut a2: Arc<str>) -> Tstrata_types_DomainError {
let mut t_0: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_3: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_1 = Tstrata_types_Check { f_0: a1, f_1: 0u8, f_2: a2.clone() };
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.erasure.refuse", &mut __t, __v); __t };
t_3 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
return Tstrata_types_DomainError { f_0: a0, f_1: a2, f_2: t_2, f_3: t_3 };
}

pub fn k_strata_kernel_erasure_scan_from_40f6aad5_u(mut a0: Arc<Vec<Tstrata_kernel_erasure_Declared>>, mut a1: Tstd_Option_e247e6e2) -> Tstd_Option_98a2e51a {
let mut t_0: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut t_1: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut t_2: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_8: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut r_14: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
let mut v_15: Tstrata_kernel_erasure_Declared = Tstrata_kernel_erasure_Declared::__nm_zero();
let mut r_16: Tstd_Option_98a2e51a = Tstd_Option_98a2e51a::__nm_zero();
t_0 = Tstd_Option_98a2e51a { v: Arc::new(__nm_Tstd_Option_98a2e51a::C0) };
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.erasure.scan_from");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
{ let __nm_s = t_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_98a2e51a::C0 => {
t_6 = t_2.f_3.clone();
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_12 = 1u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_7 = __f0.clone();
t_8 = t_2.f_0.clone();
t_9 = t_8.f_0.clone();
t_10 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(t_9, v_7);
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_11 = 0u8;
}
__nm_Tstd_Ordering::C1 => {
r_11 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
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
t_13 = ((t_6) & (r_12));
if (t_13) != 0 {
r_14 = Tstd_Option_98a2e51a { v: Arc::new(__nm_Tstd_Option_98a2e51a::C1(t_2)) };
} else {
r_14 = Tstd_Option_98a2e51a { v: Arc::new(__nm_Tstd_Option_98a2e51a::C0) };
}
r_16 = r_14;
}
__nm_Tstd_Option_98a2e51a::C1(__f0) => {
v_15 = __f0.clone();
r_16 = t_1;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_16;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_ledger_DAY_MS_ae0986df(mut a0: u8) -> i64 {
return (86400000u64 as i64);
}

pub fn k_strata_kernel_ledger_HOUR_MS_ed349da0(mut a0: u8) -> i64 {
return (3600000u64 as i64);
}

pub fn k_strata_kernel_ledger_PERIODS_00c6ec1a(mut a0: u8) -> Arc<Vec<Tstrata_types_LedgerPeriod>> {
let mut t_0: Arc<Vec<Tstrata_types_LedgerPeriod>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_LedgerPeriod>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_LedgerPeriod>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_LedgerPeriod>> = Arc::new(Vec::new());
let mut t_7: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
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

pub fn k_strata_kernel_ledger_account_id_baae09fe_u(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_LedgerOwner, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<str>) -> Tstrata_types_LedgerAccountId {
let mut t_0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_1: Arc<dyn Fn(Tstrata_types_TenantId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Tstrata_types_Json>);
let mut t_2: Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_LedgerOwner| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstrata_types_Json>);
let mut t_3: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstrata_types_Json>);
let mut t_4: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_5: Tstd_Tuple5_5f6c2af9 = Tstd_Tuple5_5f6c2af9::__nm_zero();
let mut t_6: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Big = Big::default();
let mut x_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut x_12: u8 = 0u8;
let mut x_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: u8 = 0u8;
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut r_18: Big = Big::default();
let mut x_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut x_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: u8 = 0u8;
let mut t_24: Big = Big::default();
let mut t_25: u8 = 0u8;
let mut t_26: Big = Big::default();
let mut t_27: u8 = 0u8;
let mut r_28: Arc<str> = Arc::<str>::from("");
let mut r_29: Arc<str> = Arc::<str>::from("");
let mut r_30: Arc<str> = Arc::<str>::from("");
let mut x_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: u64 = 0u64;
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: u64 = 0u64;
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut t_48: Big = Big::default();
let mut t_49: u64 = 0u64;
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut t_56: Big = Big::default();
let mut t_57: u64 = 0u64;
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Big = Big::default();
let mut t_62: Big = Big::default();
let mut t_63: Big = Big::default();
let mut t_64: u64 = 0u64;
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut x_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
t_0 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_1 = { (Arc::new(move |_a0: Tstrata_types_TenantId| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantId_1c4d85bb(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Tstrata_types_Json>) };
t_2 = { (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Tstrata_types_Json { k_strata_kernel_json_types_LedgerOwner_9fcaea3f(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstrata_types_Json>) };
t_3 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Tstrata_types_Json { k_strata_kernel_json_types_LedgerUnit_249374ef(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstrata_types_Json>) };
t_4 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_5 = Tstd_Tuple5_5f6c2af9 { f_0: Arc::<str>::from("strata-ledger-account"), f_1: a0, f_2: a1, f_3: a2, f_4: a3 };
t_6 = k_strata_kernel_json_tuple5_781b5de1_u(t_0, t_1, t_2, t_3, t_4, t_5);
x_7 = k_strata_kernel_canon_hash_of_d98d0076(t_6);
t_8 = Big::S(32i64);
x_9 = k_std_str_prefix_chars_8554a0ae_u(x_7, t_8);
t_10 = Big::S(16i64);
t_11 = __nm_bofu(((__nm_sblen(&*(x_9.clone()))) as u128));
if (((__nm_blt(t_10.clone(), Big::S(0i64))) | (__nm_ble(t_11, t_10.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
x_12 = __nm_sbat(&*(x_9.clone()), ((__nm_btos(t_10)) as u64));
x_13 = __nm_bofu(((x_12) as u128));
t_14 = Big::S(57i64);
t_15 = __nm_ble(x_13.clone(), t_14);
if (t_15) != 0 {
t_16 = Big::S(48i64);
r_18 = __nm_bsub(x_13, t_16);
} else {
t_17 = Big::S(87i64);
r_18 = __nm_bsub(x_13, t_17);
}
x_19 = r_18;
t_20 = Big::S(4i64);
x_21 = k_std_int_rem_euclid_cb15806e_u(x_19, t_20);
t_22 = Big::S(0i64);
t_23 = __nm_beq(x_21.clone(), t_22);
if (t_23) != 0 {
r_30 = Arc::<str>::from("8");
} else {
t_24 = Big::S(1i64);
t_25 = __nm_beq(x_21.clone(), t_24);
if (t_25) != 0 {
r_29 = Arc::<str>::from("9");
} else {
t_26 = Big::S(2i64);
t_27 = __nm_beq(x_21, t_26);
if (t_27) != 0 {
r_28 = Arc::<str>::from("a");
} else {
r_28 = Arc::<str>::from("b");
}
r_29 = r_28;
}
r_30 = r_29;
}
x_31 = r_30;
t_32 = Big::S(0i64);
t_33 = Big::S(8i64);
t_34 = __nm_bofu(((__nm_sblen(&*(x_9.clone()))) as u128));
if (((__nm_blt(t_32.clone(), Big::S(0i64))) | (((__nm_blt(t_33.clone(), Big::S(0i64))) | (((__nm_blt(t_34.clone(), t_32.clone())) | (__nm_blt(__nm_bsub(t_34.clone(), t_32.clone()), t_33.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_35 = (((__nm_btos(t_32.clone())) as u64)).wrapping_add(((__nm_btos(t_33.clone())) as u64));
if ((((((__nm_sbound(&*(x_9.clone()), ((__nm_btos(t_32.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_9.clone()), t_35)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_36 = __nm_sslice(&*(x_9.clone()), ((__nm_btos(t_32)) as u64), ((__nm_btos(t_33)) as u64));
t_37 = __nm_cat(&*(t_36), &*(Arc::<str>::from("-")));
t_38 = Big::S(8i64);
t_39 = Big::S(4i64);
t_40 = __nm_bofu(((__nm_sblen(&*(x_9.clone()))) as u128));
if (((__nm_blt(t_38.clone(), Big::S(0i64))) | (((__nm_blt(t_39.clone(), Big::S(0i64))) | (((__nm_blt(t_40.clone(), t_38.clone())) | (__nm_blt(__nm_bsub(t_40.clone(), t_38.clone()), t_39.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_41 = (((__nm_btos(t_38.clone())) as u64)).wrapping_add(((__nm_btos(t_39.clone())) as u64));
if ((((((__nm_sbound(&*(x_9.clone()), ((__nm_btos(t_38.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_9.clone()), t_41)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_42 = __nm_sslice(&*(x_9.clone()), ((__nm_btos(t_38)) as u64), ((__nm_btos(t_39)) as u64));
t_43 = __nm_cat(&*(t_37), &*(t_42));
t_44 = __nm_cat(&*(t_43), &*(Arc::<str>::from("-")));
t_45 = __nm_cat(&*(t_44), &*(Arc::<str>::from("8")));
t_46 = Big::S(13i64);
t_47 = Big::S(3i64);
t_48 = __nm_bofu(((__nm_sblen(&*(x_9.clone()))) as u128));
if (((__nm_blt(t_46.clone(), Big::S(0i64))) | (((__nm_blt(t_47.clone(), Big::S(0i64))) | (((__nm_blt(t_48.clone(), t_46.clone())) | (__nm_blt(__nm_bsub(t_48.clone(), t_46.clone()), t_47.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_49 = (((__nm_btos(t_46.clone())) as u64)).wrapping_add(((__nm_btos(t_47.clone())) as u64));
if ((((((__nm_sbound(&*(x_9.clone()), ((__nm_btos(t_46.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_9.clone()), t_49)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_50 = __nm_sslice(&*(x_9.clone()), ((__nm_btos(t_46)) as u64), ((__nm_btos(t_47)) as u64));
t_51 = __nm_cat(&*(t_45), &*(t_50));
t_52 = __nm_cat(&*(t_51), &*(Arc::<str>::from("-")));
t_53 = __nm_cat(&*(t_52), &*(x_31));
t_54 = Big::S(17i64);
t_55 = Big::S(3i64);
t_56 = __nm_bofu(((__nm_sblen(&*(x_9.clone()))) as u128));
if (((__nm_blt(t_54.clone(), Big::S(0i64))) | (((__nm_blt(t_55.clone(), Big::S(0i64))) | (((__nm_blt(t_56.clone(), t_54.clone())) | (__nm_blt(__nm_bsub(t_56.clone(), t_54.clone()), t_55.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_57 = (((__nm_btos(t_54.clone())) as u64)).wrapping_add(((__nm_btos(t_55.clone())) as u64));
if ((((((__nm_sbound(&*(x_9.clone()), ((__nm_btos(t_54.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_9.clone()), t_57)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_58 = __nm_sslice(&*(x_9.clone()), ((__nm_btos(t_54)) as u64), ((__nm_btos(t_55)) as u64));
t_59 = __nm_cat(&*(t_53), &*(t_58));
t_60 = __nm_cat(&*(t_59), &*(Arc::<str>::from("-")));
t_61 = Big::S(20i64);
t_62 = Big::S(12i64);
t_63 = __nm_bofu(((__nm_sblen(&*(x_9.clone()))) as u128));
if (((__nm_blt(t_61.clone(), Big::S(0i64))) | (((__nm_blt(t_62.clone(), Big::S(0i64))) | (((__nm_blt(t_63.clone(), t_61.clone())) | (__nm_blt(__nm_bsub(t_63.clone(), t_61.clone()), t_62.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_64 = (((__nm_btos(t_61.clone())) as u64)).wrapping_add(((__nm_btos(t_62.clone())) as u64));
if ((((((__nm_sbound(&*(x_9.clone()), ((__nm_btos(t_61.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_9.clone()), t_64)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_65 = __nm_sslice(&*(x_9), ((__nm_btos(t_61)) as u64), ((__nm_btos(t_62)) as u64));
x_66 = __nm_cat(&*(t_60), &*(t_65));
t_67 = Tstrata_types_Uuid { f_0: x_66 };
return Tstrata_types_LedgerAccountId { f_0: t_67 };
}

pub fn k_strata_kernel_ledger_balance_of_39f03729(mut a0: Tstrata_types_LedgerAccount) -> Tstrata_types_LedgerBalance {
let mut t_0: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_1: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_2: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: u8 = 0u8;
let mut t_7: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_8: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = a0.f_2.clone();
t_2 = a0.f_4.clone();
t_3 = a0.f_5.clone();
t_4 = a0.f_3.clone();
t_5 = t_4.f_0.clone();
t_6 = __nm_seq(&*(t_5), &*(Arc::<str>::from("")));
if (t_6) != 0 {
r_8 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) };
} else {
t_7 = a0.f_3.clone();
r_8 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C1(t_7)) };
}
return Tstrata_types_LedgerBalance { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: r_8 };
}

pub fn k_strata_kernel_ledger_civil_month_40a95737(mut a0: i64) -> Tstd_Tuple2_ebe226a8 {
let mut x_0: i64 = 0i64;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut x_4: i64 = 0i64;
let mut t_5: i64 = 0i64;
let mut x_6: i64 = 0i64;
let mut t_7: i64 = 0i64;
let mut t_8: i64 = 0i64;
let mut t_9: i64 = 0i64;
let mut t_10: i64 = 0i64;
let mut t_11: i64 = 0i64;
let mut t_12: i64 = 0i64;
let mut x_13: i64 = 0i64;
let mut t_14: i64 = 0i64;
let mut t_15: i64 = 0i64;
let mut t_16: i64 = 0i64;
let mut t_17: i64 = 0i64;
let mut t_18: i64 = 0i64;
let mut x_19: i64 = 0i64;
let mut t_20: i64 = 0i64;
let mut t_21: i64 = 0i64;
let mut x_22: i64 = 0i64;
let mut t_23: u8 = 0u8;
let mut r_24: i64 = 0i64;
let mut x_25: i64 = 0i64;
let mut t_26: i64 = 0i64;
let mut t_27: i64 = 0i64;
let mut t_28: u8 = 0u8;
let mut r_29: i64 = 0i64;
let mut x_30: i64 = 0i64;
x_0 = (a0).wrapping_add((719468u64 as i64));
t_1 = __nm_bofs(((x_0) as i128));
t_2 = Big::S(146097i64);
t_3 = k_std_int_div_euclid_e279a2e8_u(t_1, t_2);
if (((__nm_blt(t_3.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_3.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*(Arc::<str>::from("i64 out of range")));
} else {
}
x_4 = ((__nm_btos(t_3)) as i64);
t_5 = (x_4).wrapping_mul((146097u64 as i64));
x_6 = (x_0).wrapping_sub(t_5);
if (((((1460u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((x_6) == ((9223372036854775808u64 as i64))) as u8)) & (((((1460u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*(Arc::<str>::from("signed division overflow")));
} else {
}
t_7 = ((x_6) / ((1460u64 as i64)));
t_8 = (x_6).wrapping_sub(t_7);
if (((((36524u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((x_6) == ((9223372036854775808u64 as i64))) as u8)) & (((((36524u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*(Arc::<str>::from("signed division overflow")));
} else {
}
t_9 = ((x_6) / ((36524u64 as i64)));
t_10 = (t_8).wrapping_add(t_9);
if (((((146096u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((x_6) == ((9223372036854775808u64 as i64))) as u8)) & (((((146096u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*(Arc::<str>::from("signed division overflow")));
} else {
}
t_11 = ((x_6) / ((146096u64 as i64)));
t_12 = (t_10).wrapping_sub(t_11);
if (((((365u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((t_12) == ((9223372036854775808u64 as i64))) as u8)) & (((((365u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*(Arc::<str>::from("signed division overflow")));
} else {
}
x_13 = ((t_12) / ((365u64 as i64)));
t_14 = ((365u64 as i64)).wrapping_mul(x_13);
if (((((4u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((x_13) == ((9223372036854775808u64 as i64))) as u8)) & (((((4u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*(Arc::<str>::from("signed division overflow")));
} else {
}
t_15 = ((x_13) / ((4u64 as i64)));
t_16 = (t_14).wrapping_add(t_15);
if (((((100u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((x_13) == ((9223372036854775808u64 as i64))) as u8)) & (((((100u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*(Arc::<str>::from("signed division overflow")));
} else {
}
t_17 = ((x_13) / ((100u64 as i64)));
t_18 = (t_16).wrapping_sub(t_17);
x_19 = (x_6).wrapping_sub(t_18);
t_20 = ((5u64 as i64)).wrapping_mul(x_19);
t_21 = (t_20).wrapping_add((2u64 as i64));
if (((((153u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((t_21) == ((9223372036854775808u64 as i64))) as u8)) & (((((153u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*(Arc::<str>::from("signed division overflow")));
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
let mut x_0: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_LedgerPeriodTotal>> = Arc::new(Vec::new());
let mut t_2: Tstd_Option_3589c90e = Tstd_Option_3589c90e::__nm_zero();
let mut t_3: Tstd_Option_3589c90e = Tstd_Option_3589c90e::__nm_zero();
let mut t_4: Tstrata_types_LedgerPeriodTotal = Tstrata_types_LedgerPeriodTotal::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut t_9: u8 = 0u8;
let mut t_10: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut r_13: Tstd_Option_3589c90e = Tstd_Option_3589c90e::__nm_zero();
let mut v_14: Tstrata_types_LedgerPeriodTotal = Tstrata_types_LedgerPeriodTotal::__nm_zero();
let mut r_15: Tstd_Option_3589c90e = Tstd_Option_3589c90e::__nm_zero();
let mut x_16: Tstd_Option_3589c90e = Tstd_Option_3589c90e::__nm_zero();
let mut v_17: Tstrata_types_LedgerPeriodTotal = Tstrata_types_LedgerPeriodTotal::__nm_zero();
let mut r_18: u64 = 0u64;
x_0 = k_strata_kernel_ledger_period_start_7e1c52fb_u(a1.clone(), a2);
t_1 = a0.f_7.clone();
t_2 = Tstd_Option_3589c90e { v: Arc::new(__nm_Tstd_Option_3589c90e::C0) };
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.ledger.credits_in");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3589c90e::C0 => {
t_8 = t_4.f_0.clone();
t_9 = k_strata_types_LedgerPeriod_eq_0b0b606c_u(t_8, a1.clone());
t_10 = t_4.f_1.clone();
t_11 = k_strata_types_Timestamp_eq_9e38908b_u(t_10, x_0.clone());
t_12 = ((t_9) & (t_11));
if (t_12) != 0 {
r_13 = Tstd_Option_3589c90e { v: Arc::new(__nm_Tstd_Option_3589c90e::C1(t_4)) };
} else {
r_13 = Tstd_Option_3589c90e { v: Arc::new(__nm_Tstd_Option_3589c90e::C0) };
}
r_15 = r_13;
}
__nm_Tstd_Option_3589c90e::C1(__f0) => {
v_14 = __f0.clone();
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
{ let __nm_s = x_16;
match &*__nm_s.v {
__nm_Tstd_Option_3589c90e::C0 => {
r_18 = 0u64;
}
__nm_Tstd_Option_3589c90e::C1(__f0) => {
v_17 = __f0.clone();
r_18 = v_17.f_2.clone();
}
_ => {
__nm_trap();
}
}
}
return r_18;
}

pub fn k_strata_kernel_ledger_days_from_civil_6236a38d_u(mut a0: i64, mut a1: i64, mut a2: i64) -> i64 {
let mut t_0: u8 = 0u8;
let mut r_1: i64 = 0i64;
let mut x_2: i64 = 0i64;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut x_6: i64 = 0i64;
let mut t_7: i64 = 0i64;
let mut x_8: i64 = 0i64;
let mut t_9: i64 = 0i64;
let mut x_10: i64 = 0i64;
let mut t_11: i64 = 0i64;
let mut t_12: i64 = 0i64;
let mut t_13: i64 = 0i64;
let mut t_14: i64 = 0i64;
let mut x_15: i64 = 0i64;
let mut t_16: i64 = 0i64;
let mut t_17: i64 = 0i64;
let mut t_18: i64 = 0i64;
let mut t_19: i64 = 0i64;
let mut t_20: i64 = 0i64;
let mut x_21: i64 = 0i64;
let mut t_22: i64 = 0i64;
let mut t_23: i64 = 0i64;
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
__nm_fail("strata.kernel.ledger.days_from_civil", &*(Arc::<str>::from("i64 out of range")));
} else {
}
x_6 = ((__nm_btos(t_5)) as i64);
t_7 = (x_6).wrapping_mul((400u64 as i64));
x_8 = (x_2).wrapping_sub(t_7);
t_9 = (a1).wrapping_add((9u64 as i64));
if (((((12u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.ledger.days_from_civil", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((t_9) == ((9223372036854775808u64 as i64))) as u8)) & (((((12u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.days_from_civil", &*(Arc::<str>::from("signed division overflow")));
} else {
}
x_10 = ((t_9) % ((12u64 as i64)));
t_11 = ((153u64 as i64)).wrapping_mul(x_10);
t_12 = (t_11).wrapping_add((2u64 as i64));
if (((((5u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.ledger.days_from_civil", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((t_12) == ((9223372036854775808u64 as i64))) as u8)) & (((((5u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.days_from_civil", &*(Arc::<str>::from("signed division overflow")));
} else {
}
t_13 = ((t_12) / ((5u64 as i64)));
t_14 = (t_13).wrapping_add(a2);
x_15 = (t_14).wrapping_sub((1u64 as i64));
t_16 = (x_8).wrapping_mul((365u64 as i64));
if (((((4u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.ledger.days_from_civil", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((x_8) == ((9223372036854775808u64 as i64))) as u8)) & (((((4u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.days_from_civil", &*(Arc::<str>::from("signed division overflow")));
} else {
}
t_17 = ((x_8) / ((4u64 as i64)));
t_18 = (t_16).wrapping_add(t_17);
if (((((100u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.ledger.days_from_civil", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((x_8) == ((9223372036854775808u64 as i64))) as u8)) & (((((100u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.days_from_civil", &*(Arc::<str>::from("signed division overflow")));
} else {
}
t_19 = ((x_8) / ((100u64 as i64)));
t_20 = (t_18).wrapping_sub(t_19);
x_21 = (t_20).wrapping_add(x_15);
t_22 = (x_6).wrapping_mul((146097u64 as i64));
t_23 = (t_22).wrapping_add(x_21);
return (t_23).wrapping_sub((719468u64 as i64));
}

pub fn k_strata_kernel_ledger_expiry_EXPIRY_KEY_P_1dec9a23(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("expiry:");
}

pub fn k_strata_kernel_ledger_expiry_apply_entry_6c429075_u(mut a0: Arc<Vec<Tstrata_types_LedgerBucket>>, mut a1: i64, mut a2: i64, mut a3: Tstrata_types_Timestamp, mut a4: Tstrata_types_LedgerExpiry) -> Arc<Vec<Tstrata_types_LedgerBucket>> {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: u64 = 0u64;
let mut r_3: u64 = 0u64;
let mut x_4: u64 = 0u64;
let mut x_5: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut r_7: u64 = 0u64;
let mut x_8: u64 = 0u64;
let mut x_9: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut x_10: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_11: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_12: Tstd_Tuple2_f7675355 = Tstd_Tuple2_f7675355::__nm_zero();
let mut t_13: Tstd_Tuple2_f7675355 = Tstd_Tuple2_f7675355::__nm_zero();
let mut t_14: Tstrata_types_LedgerBucket = Tstrata_types_LedgerBucket::__nm_zero();
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut t_20: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut t_23: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_24: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_25: u64 = 0u64;
let mut x_26: u64 = 0u64;
let mut t_27: u64 = 0u64;
let mut t_28: u8 = 0u8;
let mut r_29: u64 = 0u64;
let mut t_30: Tstrata_types_LedgerBucket = Tstrata_types_LedgerBucket::__nm_zero();
let mut t_31: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_32: u8 = 0u8;
let mut t_33: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_34: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut r_35: Tstd_Tuple2_f7675355 = Tstd_Tuple2_f7675355::__nm_zero();
let mut x_36: Tstd_Tuple2_f7675355 = Tstd_Tuple2_f7675355::__nm_zero();
let mut x_37: u8 = 0u8;
let mut x_38: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_39: Tstrata_types_LedgerBucket = Tstrata_types_LedgerBucket::__nm_zero();
let mut x_40: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_41: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_42: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_43: Tstrata_types_LedgerBucket = Tstrata_types_LedgerBucket::__nm_zero();
let mut t_44: u64 = 0u64;
let mut t_45: u64 = 0u64;
let mut t_47: Big = Big::default();
let mut t_48: Big = Big::default();
let mut t_49: Tstrata_types_LedgerBucket = Tstrata_types_LedgerBucket::__nm_zero();
let mut t_50: u64 = 0u64;
let mut t_51: u64 = 0u64;
let mut t_53: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_54: i64 = 0i64;
let mut t_55: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_56: i64 = 0i64;
let mut t_57: u8 = 0u8;
let mut t_58: Big = Big::default();
let mut r_59: Big = Big::default();
let mut x_60: Big = Big::default();
let mut x_61: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut r_62: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut x_63: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_64: u8 = 0u8;
let mut t_65: Big = Big::default();
let mut t_66: Big = Big::default();
let mut t_67: u8 = 0u8;
let mut t_68: Big = Big::default();
let mut t_69: Big = Big::default();
let mut x_70: Tstrata_types_LedgerBucket = Tstrata_types_LedgerBucket::__nm_zero();
let mut t_71: Big = Big::default();
let mut t_72: Big = Big::default();
let mut t_73: Big = Big::default();
let mut t_74: Big = Big::default();
let mut t_75: Big = Big::default();
let mut x_76: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_77: Big = Big::default();
let mut t_78: Big = Big::default();
let mut x_79: Tstrata_types_LedgerBucket = Tstrata_types_LedgerBucket::__nm_zero();
let mut t_80: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_81: u64 = 0u64;
let mut t_82: u64 = 0u64;
let mut x_83: u64 = 0u64;
let mut t_84: u64 = 0u64;
let mut t_85: u8 = 0u8;
let mut r_86: u64 = 0u64;
let mut x_87: Tstrata_types_LedgerBucket = Tstrata_types_LedgerBucket::__nm_zero();
let mut t_88: Big = Big::default();
let mut t_89: Big = Big::default();
let mut r_90: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut r_91: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut x_92: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_93: u64 = 0u64;
let mut x_94: u64 = 0u64;
let mut t_95: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_96: Tstd_Tuple2_216024bc = Tstd_Tuple2_216024bc::__nm_zero();
let mut t_97: Tstd_Tuple2_216024bc = Tstd_Tuple2_216024bc::__nm_zero();
let mut t_98: Tstrata_types_LedgerBucket = Tstrata_types_LedgerBucket::__nm_zero();
let mut t_99: u64 = 0u64;
let mut t_100: u64 = 0u64;
let mut t_102: u64 = 0u64;
let mut t_103: u64 = 0u64;
let mut t_104: u8 = 0u8;
let mut r_105: u64 = 0u64;
let mut x_106: u64 = 0u64;
let mut t_107: u64 = 0u64;
let mut x_108: u64 = 0u64;
let mut t_109: u64 = 0u64;
let mut x_110: u64 = 0u64;
let mut t_111: u8 = 0u8;
let mut t_112: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_113: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_114: Tstrata_types_LedgerBucket = Tstrata_types_LedgerBucket::__nm_zero();
let mut r_115: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut x_116: Tstd_Tuple2_216024bc = Tstd_Tuple2_216024bc::__nm_zero();
let mut r_117: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
t_0 = ((((0u64 as i64)) < (a2)) as u8);
if (t_0) != 0 {
t_1 = (((a1) < ((0u64 as i64))) as u8);
if (t_1) != 0 {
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
x_9 = a4.f_0.clone();
x_10 = k_strata_kernel_ledger_period_start_7e1c52fb_u(x_9, a3);
t_11 = Arc::new(Vec::<Tstrata_types_LedgerBucket>::new());
t_12 = Tstd_Tuple2_f7675355 { f_0: 0u8, f_1: t_11 };
t_13 = t_12;
t_15 = 0u64;
t_16 = (a0.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.ledger_expiry.apply_entry");
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = a0[__nm_ix(t_15)].clone();
t_18 = t_13.f_0.clone();
t_19 = ((t_18) ^ (1u8));
t_20 = t_14.f_0.clone();
t_21 = k_strata_types_Timestamp_eq_9e38908b_u(t_20, x_10.clone());
t_22 = ((t_19) & (t_21));
if (t_22) != 0 {
t_23 = t_13.f_1.clone();
t_24 = t_14.f_0.clone();
t_25 = t_14.f_1.clone();
x_26 = (t_25).wrapping_add(x_8);
t_27 = t_14.f_1.clone();
t_28 = (((x_26) < (t_27)) as u8);
if (t_28) != 0 {
r_29 = 18446744073709551615u64;
} else {
r_29 = x_26;
}
t_30 = Tstrata_types_LedgerBucket { f_0: t_24, f_1: r_29 };
t_31 = { let mut __t = t_23; let __v = t_30; __nm_push("strata.kernel.ledger_expiry.apply_entry", &mut __t, __v); __t };
r_35 = Tstd_Tuple2_f7675355 { f_0: 1u8, f_1: t_31 };
} else {
t_32 = t_13.f_0.clone();
t_33 = t_13.f_1.clone();
t_34 = { let mut __t = t_33; let __v = t_14; __nm_push("strata.kernel.ledger_expiry.apply_entry", &mut __t, __v); __t };
r_35 = Tstd_Tuple2_f7675355 { f_0: t_32, f_1: t_34 };
}
t_13 = r_35;
t_15 = (t_15).wrapping_add(1u64);
}
x_36 = t_13;
x_37 = x_36.f_0.clone();
x_38 = x_36.f_1.clone();
t_39 = Tstrata_types_LedgerBucket { f_0: x_10, f_1: x_8 };
x_40 = { let mut __t = a0.clone(); let __v = t_39; __nm_push("strata.kernel.ledger_expiry.apply_entry", &mut __t, __v); __t };
t_41 = Arc::new(Vec::<Tstrata_types_LedgerBucket>::new());
t_42 = t_41;
t_44 = 0u64;
t_45 = (x_40.len() as u64);
'l_L_46: loop {
__nm_tick("strata.kernel.ledger_expiry.apply_entry");
if ((((t_44) >= (t_45)) as u8)) != 0 {
break 'l_L_46;
} else {
}
t_43 = x_40[__nm_ix(t_44)].clone();
t_47 = Big::S(0i64);
t_48 = t_47;
t_50 = 0u64;
t_51 = (t_42.len() as u64);
'l_L_52: loop {
__nm_tick("strata.kernel.ledger_expiry.apply_entry");
if ((((t_50) >= (t_51)) as u8)) != 0 {
break 'l_L_52;
} else {
}
t_49 = t_42[__nm_ix(t_50)].clone();
t_53 = t_49.f_0.clone();
t_54 = t_53.f_0.clone();
t_55 = t_43.f_0.clone();
t_56 = t_55.f_0.clone();
t_57 = (((t_54) <= (t_56)) as u8);
if (t_57) != 0 {
t_58 = Big::S(1i64);
r_59 = __nm_badd(t_48, t_58);
} else {
r_59 = t_48;
}
t_48 = r_59;
t_50 = (t_50).wrapping_add(1u64);
}
x_60 = t_48;
t_42 = k_std_array_insert_at_5de97f91_u(t_42, x_60, t_43);
t_44 = (t_44).wrapping_add(1u64);
}
x_61 = t_42;
if (x_37) != 0 {
r_62 = x_38;
} else {
r_62 = x_61;
}
x_63 = r_62;
t_64 = (((0u64) < (x_8)) as u8);
if (t_64) != 0 {
t_65 = k_strata_kernel_ledger_expiry_MAX_BUCKETS_5c62d3f0(0u8);
t_66 = __nm_bofu((((x_63.len() as u64)) as u128));
t_67 = __nm_blt(t_65, t_66);
if (t_67) != 0 {
t_68 = Big::S(0i64);
t_69 = __nm_bofu((((x_63.len() as u64)) as u128));
if (((__nm_blt(t_68.clone(), Big::S(0i64))) | (__nm_ble(t_69, t_68.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_expiry.apply_entry", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_70 = x_63[__nm_ix(((__nm_btos(t_68)) as u64))].clone();
t_71 = Big::S(1i64);
t_72 = __nm_bofu((((x_63.len() as u64)) as u128));
t_73 = Big::S(1i64);
t_74 = __nm_bsub(t_72, t_73);
t_75 = __nm_bofu((((x_63.len() as u64)) as u128));
if (((__nm_blt(t_71.clone(), Big::S(0i64))) | (((__nm_blt(t_74.clone(), Big::S(0i64))) | (((__nm_blt(t_75.clone(), t_71.clone())) | (__nm_blt(__nm_bsub(t_75.clone(), t_71.clone()), t_74.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger_expiry.apply_entry", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_76 = __nm_arr_slice("strata.kernel.ledger_expiry.apply_entry", x_63, ((__nm_btos(t_71)) as u64), ((__nm_btos(t_74)) as u64));
t_77 = Big::S(0i64);
t_78 = __nm_bofu((((x_76.len() as u64)) as u128));
if (((__nm_blt(t_77.clone(), Big::S(0i64))) | (__nm_ble(t_78, t_77.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_expiry.apply_entry", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_79 = x_76[__nm_ix(((__nm_btos(t_77)) as u64))].clone();
t_80 = x_79.f_0.clone();
t_81 = x_79.f_1.clone();
t_82 = x_70.f_1.clone();
x_83 = (t_81).wrapping_add(t_82);
t_84 = x_79.f_1.clone();
t_85 = (((x_83) < (t_84)) as u8);
if (t_85) != 0 {
r_86 = 18446744073709551615u64;
} else {
r_86 = x_83;
}
x_87 = Tstrata_types_LedgerBucket { f_0: t_80, f_1: r_86 };
t_88 = Big::S(0i64);
t_89 = __nm_bofu((((x_76.len() as u64)) as u128));
if (((__nm_blt(t_88.clone(), Big::S(0i64))) | (__nm_ble(t_89, t_88.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_expiry.apply_entry", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_90 = { let mut __t = x_76; let __i = __nm_ix(((__nm_btos(t_88)) as u64)); let __v = x_87; __nm_set("strata.kernel.ledger_expiry.apply_entry", &mut __t, __i, __v); __t };
} else {
r_90 = x_63;
}
r_91 = r_90;
} else {
r_91 = a0;
}
x_92 = r_91;
r_117 = x_92;
} else {
t_93 = ((a2) as u64);
x_94 = (0u64).wrapping_sub(t_93);
t_95 = Arc::new(Vec::<Tstrata_types_LedgerBucket>::new());
t_96 = Tstd_Tuple2_216024bc { f_0: x_94, f_1: t_95 };
t_97 = t_96;
t_99 = 0u64;
t_100 = (a0.len() as u64);
'l_L_101: loop {
__nm_tick("strata.kernel.ledger_expiry.apply_entry");
if ((((t_99) >= (t_100)) as u8)) != 0 {
break 'l_L_101;
} else {
}
t_98 = a0[__nm_ix(t_99)].clone();
t_102 = t_97.f_0.clone();
t_103 = t_98.f_1.clone();
t_104 = (((t_102) < (t_103)) as u8);
if (t_104) != 0 {
r_105 = t_97.f_0.clone();
} else {
r_105 = t_98.f_1.clone();
}
x_106 = r_105;
t_107 = t_98.f_1.clone();
x_108 = (t_107).wrapping_sub(x_106);
t_109 = t_97.f_0.clone();
x_110 = (t_109).wrapping_sub(x_106);
t_111 = (((0u64) < (x_108)) as u8);
if (t_111) != 0 {
t_112 = t_97.f_1.clone();
t_113 = t_98.f_0.clone();
t_114 = Tstrata_types_LedgerBucket { f_0: t_113, f_1: x_108 };
r_115 = { let mut __t = t_112; let __v = t_114; __nm_push("strata.kernel.ledger_expiry.apply_entry", &mut __t, __v); __t };
} else {
r_115 = t_97.f_1.clone();
}
t_97 = Tstd_Tuple2_216024bc { f_0: x_110, f_1: r_115 };
t_99 = (t_99).wrapping_add(1u64);
}
x_116 = t_97;
r_117 = x_116.f_1.clone();
}
return r_117;
}

pub fn k_strata_kernel_ledger_expiry_expiry_of_37085838_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_LedgerUnit) -> Tstd_Option_28ed1865 {
let mut t_0: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut v_1: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut t_4: Tstd_Option_b2aeaf5b = Tstd_Option_b2aeaf5b::__nm_zero();
let mut v_5: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut r_6: Tstd_Option_28ed1865 = Tstd_Option_28ed1865::__nm_zero();
let mut r_7: Tstd_Option_28ed1865 = Tstd_Option_28ed1865::__nm_zero();
t_0 = a0.f_15.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_7 = Tstd_Option_28ed1865 { v: Arc::new(__nm_Tstd_Option_28ed1865::C0) };
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_3 = v_1.f_0.clone();
t_4 = k_std_map_get_45faa19e_u(t_2, t_3, a1);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_b2aeaf5b::C0 => {
r_6 = Tstd_Option_28ed1865 { v: Arc::new(__nm_Tstd_Option_28ed1865::C0) };
}
__nm_Tstd_Option_b2aeaf5b::C1(__f0) => {
v_5 = __f0.clone();
r_6 = v_5.f_2.clone();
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
return r_7;
}

pub fn k_strata_kernel_ledger_expiry_header_bucke_48b95898(mut a0: Arc<Vec<Tstrata_types_LedgerBucket>>) -> Tstd_Option_3b775134 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut r_3: Tstd_Option_3b775134 = Tstd_Option_3b775134::__nm_zero();
t_0 = __nm_bofu((((a0.len() as u64)) as u128));
t_1 = Big::S(0i64);
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
r_3 = Tstd_Option_3b775134 { v: Arc::new(__nm_Tstd_Option_3b775134::C0) };
} else {
r_3 = Tstd_Option_3b775134 { v: Arc::new(__nm_Tstd_Option_3b775134::C1(a0)) };
}
return r_3;
}

pub fn k_strata_kernel_ledger_header_1054e0dd_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_LedgerAccountId) -> Tstd_Option_ddb9eb7d {
let mut t_0: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut v_1: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_2: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut r_5: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
t_0 = a0.f_9.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_7f437f1b::C0 => {
r_5 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C0) };
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_3 = v_1.f_0.clone();
t_4 = k_strata_kernel_ledger_account_key_30bdee25(a1);
r_5 = k_std_map_get_e55d82a7_u(t_2, t_3, t_4);
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_kernel_ledger_loaded_entries_697cb0d4_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_LedgerAccountId) -> Arc<Vec<Tstrata_types_LedgerEntry>> {
let mut t_0: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut v_1: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_2: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstd_Option_b0fec59b = Tstd_Option_b0fec59b::__nm_zero();
let mut v_6: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_7: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_8: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
t_0 = a0.f_9.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_7f437f1b::C0 => {
r_8 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_3 = v_1.f_1.clone();
t_4 = k_strata_kernel_ledger_account_key_30bdee25(a1);
t_5 = k_std_map_get_1c58c2e9_u(t_2, t_3, t_4);
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_b0fec59b::C0 => {
r_7 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
}
__nm_Tstd_Option_b0fec59b::C1(__f0) => {
v_6 = __f0.clone();
r_7 = v_6;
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

pub fn k_strata_kernel_ledger_period_start_7e1c52fb_u(mut a0: Tstrata_types_LedgerPeriod, mut a1: Tstrata_types_Timestamp) -> Tstrata_types_Timestamp {
let mut t_0: i64 = 0i64;
let mut t_1: Big = Big::default();
let mut t_2: i64 = 0i64;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: i64 = 0i64;
let mut t_6: i64 = 0i64;
let mut t_7: i64 = 0i64;
let mut t_8: i64 = 0i64;
let mut t_9: Big = Big::default();
let mut t_10: i64 = 0i64;
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut x_13: i64 = 0i64;
let mut t_14: i64 = 0i64;
let mut t_15: i64 = 0i64;
let mut t_16: i64 = 0i64;
let mut t_17: Big = Big::default();
let mut t_18: i64 = 0i64;
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut x_21: i64 = 0i64;
let mut t_22: i64 = 0i64;
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut x_26: i64 = 0i64;
let mut t_27: i64 = 0i64;
let mut t_28: i64 = 0i64;
let mut t_29: i64 = 0i64;
let mut t_30: i64 = 0i64;
let mut t_31: Big = Big::default();
let mut t_32: i64 = 0i64;
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut x_35: i64 = 0i64;
let mut x_36: Tstd_Tuple2_ebe226a8 = Tstd_Tuple2_ebe226a8::__nm_zero();
let mut t_37: i64 = 0i64;
let mut t_38: i64 = 0i64;
let mut t_39: i64 = 0i64;
let mut t_40: i64 = 0i64;
let mut t_41: i64 = 0i64;
let mut r_42: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerPeriod::C0 => {
t_0 = a1.f_0.clone();
t_1 = __nm_bofs(((t_0) as i128));
t_2 = k_strata_kernel_ledger_HOUR_MS_ed349da0(0u8);
t_3 = __nm_bofs(((t_2) as i128));
t_4 = k_std_int_div_euclid_e279a2e8_u(t_1, t_3);
if (((__nm_blt(t_4.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_4.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.period_start", &*(Arc::<str>::from("i64 out of range")));
} else {
}
x_5 = ((__nm_btos(t_4)) as i64);
t_6 = k_strata_kernel_ledger_HOUR_MS_ed349da0(0u8);
t_7 = (x_5).wrapping_mul(t_6);
r_42 = Tstrata_types_Timestamp { f_0: t_7 };
}
__nm_Tstrata_types_LedgerPeriod::C1 => {
t_8 = a1.f_0.clone();
t_9 = __nm_bofs(((t_8) as i128));
t_10 = k_strata_kernel_ledger_DAY_MS_ae0986df(0u8);
t_11 = __nm_bofs(((t_10) as i128));
t_12 = k_std_int_div_euclid_e279a2e8_u(t_9, t_11);
if (((__nm_blt(t_12.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_12.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.period_start", &*(Arc::<str>::from("i64 out of range")));
} else {
}
x_13 = ((__nm_btos(t_12)) as i64);
t_14 = k_strata_kernel_ledger_DAY_MS_ae0986df(0u8);
t_15 = (x_13).wrapping_mul(t_14);
r_42 = Tstrata_types_Timestamp { f_0: t_15 };
}
__nm_Tstrata_types_LedgerPeriod::C2 => {
t_16 = a1.f_0.clone();
t_17 = __nm_bofs(((t_16) as i128));
t_18 = k_strata_kernel_ledger_DAY_MS_ae0986df(0u8);
t_19 = __nm_bofs(((t_18) as i128));
t_20 = k_std_int_div_euclid_e279a2e8_u(t_17, t_19);
if (((__nm_blt(t_20.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_20.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.period_start", &*(Arc::<str>::from("i64 out of range")));
} else {
}
x_21 = ((__nm_btos(t_20)) as i64);
t_22 = (x_21).wrapping_add((3u64 as i64));
t_23 = __nm_bofs(((t_22) as i128));
t_24 = Big::S(7i64);
t_25 = k_std_int_rem_euclid_cb15806e_u(t_23, t_24);
if (((__nm_blt(t_25.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_25.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.period_start", &*(Arc::<str>::from("i64 out of range")));
} else {
}
x_26 = ((__nm_btos(t_25)) as i64);
t_27 = (x_21).wrapping_sub(x_26);
t_28 = k_strata_kernel_ledger_DAY_MS_ae0986df(0u8);
t_29 = (t_27).wrapping_mul(t_28);
r_42 = Tstrata_types_Timestamp { f_0: t_29 };
}
__nm_Tstrata_types_LedgerPeriod::C3 => {
t_30 = a1.f_0.clone();
t_31 = __nm_bofs(((t_30) as i128));
t_32 = k_strata_kernel_ledger_DAY_MS_ae0986df(0u8);
t_33 = __nm_bofs(((t_32) as i128));
t_34 = k_std_int_div_euclid_e279a2e8_u(t_31, t_33);
if (((__nm_blt(t_34.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_34.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.period_start", &*(Arc::<str>::from("i64 out of range")));
} else {
}
x_35 = ((__nm_btos(t_34)) as i64);
x_36 = k_strata_kernel_ledger_civil_month_40a95737(x_35);
t_37 = x_36.f_0.clone();
t_38 = x_36.f_1.clone();
t_39 = k_strata_kernel_ledger_days_from_civil_6236a38d_u(t_37, t_38, (1u64 as i64));
t_40 = k_strata_kernel_ledger_DAY_MS_ae0986df(0u8);
t_41 = (t_39).wrapping_mul(t_40);
r_42 = Tstrata_types_Timestamp { f_0: t_41 };
}
_ => {
__nm_trap();
}
}
}
return r_42;
}

pub fn k_strata_kernel_ledger_pool_declared_83f7135b_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_LedgerPoolName) -> u8 {
let mut t_0: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut v_1: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut r_4: u8 = 0u8;
t_0 = a0.f_15.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_4 = 0u8;
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { k_strata_types_LedgerPoolName_cmp_98c5684b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>) };
t_3 = v_1.f_1.clone();
r_4 = k_std_map_has_b0354769_u(t_2, t_3, a1);
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_l_498(mut cp_499: Tstd_Option_ddb9eb7d, mut cp_501: Tstrata_types_Timestamp, mut cp_505: u8, mut cp_507: i64, mut a0: Tstrata_types_LedgerPeriod) -> Tstrata_types_LedgerPeriodTotal {
let mut v_500: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut r_502: u64 = 0u64;
let mut x_503: u64 = 0u64;
let mut t_504: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_506: Big = Big::default();
let mut t_508: Big = Big::default();
let mut x_509: Big = Big::default();
let mut t_510: Big = Big::default();
let mut t_511: u8 = 0u8;
let mut r_512: Big = Big::default();
let mut r_513: u64 = 0u64;
{ let __nm_s = cp_499;
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_502 = 0u64;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_500 = __f0.clone();
r_502 = k_strata_kernel_ledger_credits_in_7f81ee2b_u(v_500, a0.clone(), cp_501.clone());
}
_ => {
__nm_trap();
}
}
}
x_503 = r_502;
t_504 = k_strata_kernel_ledger_period_start_7e1c52fb_u(a0.clone(), cp_501);
if (cp_505) != 0 {
t_506 = __nm_bofu(((x_503) as u128));
t_508 = __nm_bofs(((cp_507) as i128));
x_509 = __nm_badd(t_506, t_508);
t_510 = __nm_blit("18446744073709551615");
t_511 = __nm_blt(t_510, x_509.clone());
if (t_511) != 0 {
r_512 = __nm_blit("18446744073709551615");
} else {
r_512 = x_509;
}
if (((__nm_blt(r_512.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), r_512.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.post_in", &*(Arc::<str>::from("u64 out of range")));
} else {
}
r_513 = ((__nm_btos(r_512)) as u64);
} else {
r_513 = x_503;
}
return Tstrata_types_LedgerPeriodTotal { f_0: a0, f_1: t_504, f_2: r_513 };
}

pub fn k_strata_kernel_ledger_refuse_d26f06c6_u(mut a0: Tstrata_types_ErrorKind, mut a1: Arc<str>, mut a2: Arc<str>) -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_intent_DomainError_new_996df661_u(a0, a2.clone());
t_1 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_2 = k_strata_kernel_intent_Check_fail_a37ca752_u(a1, a2);
t_3 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.ledger.refuse", &mut __t, __v); __t };
return k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_0, t_3);
}

pub fn k_strata_kernel_ledger_refused_831dfb7b_u(mut a0: Arc<Vec<Tstrata_types_Check>>, mut a1: Tstrata_types_ErrorKind, mut a2: Arc<str>, mut a3: Arc<str>) -> Tstrata_types_DomainError {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_3: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
t_0 = __nm_cat(&*(a2.clone()), &*(Arc::<str>::from(": ")));
t_1 = __nm_cat(&*(t_0), &*(a3.clone()));
t_2 = k_strata_kernel_intent_DomainError_new_996df661_u(a1, t_1);
t_3 = k_strata_kernel_intent_Check_fail_a37ca752_u(a2, a3);
t_4 = { let mut __t = a0; let __v = t_3; __nm_push("strata.kernel.ledger.refused", &mut __t, __v); __t };
return k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_2, t_4);
}

pub fn k_strata_kernel_ledger_require_9c7d9cc1_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_LedgerNeed) -> Tstrata_types_Result_bf6b37d9 {
let mut t_0: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_1: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_4: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_5: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
t_0 = a0.f_2.clone();
t_1 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(a1.clone())) };
t_2 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_0, t_1);
if (t_2) != 0 {
r_5 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
} else {
t_3 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(a1)) };
t_4 = k_strata_kernel_rules_insufficient_f1fa08ec(t_3);
r_5 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_4)) };
}
return r_5;
}

pub fn k_strata_kernel_ledger_unit_declared_32f837ff_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_LedgerUnit) -> u8 {
let mut t_0: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut v_1: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut r_4: u8 = 0u8;
t_0 = a0.f_15.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_4 = 0u8;
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_3 = v_1.f_0.clone();
r_4 = k_std_map_has_cccebae6_u(t_2, t_3, a1);
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_operations_MAX_KEY_BYTES_393c18f3(mut a0: u8) -> Big {
return Big::S(128i64);
}

pub fn k_strata_kernel_operations_Run_create_f82b0a67_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<str>, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstd_Map_43abfc77) -> Tstd_Tuple2_5c75fa23 {
let mut t_0: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_1: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut t_2: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_3: u8 = 0u8;
let mut t_4: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_5: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_6: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_7: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_8: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_9: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_10: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_11: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_12: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_13: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_21: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_22: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut v_23: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_24: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_25: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_26: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut t_27: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut t_28: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_29: u64 = 0u64;
let mut t_30: u64 = 0u64;
let mut v_32: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_33: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_39: Tstrata_types_Result_bfc7cff4 = Tstrata_types_Result_bfc7cff4::__nm_zero();
let mut v_40: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_41: u8 = 0u8;
let mut t_42: u8 = 0u8;
let mut t_43: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_44: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_45: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut r_46: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut v_47: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_48: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut v_49: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_50: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut v_51: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_52: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_53: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_54: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_55: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_56: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_57: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_58: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_59: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_60: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_61: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_62: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_63: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_64: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_65: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_66: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_67: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_68: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_69: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_70: Arc<Vec<Tstd_Tuple3_21e7ee0e>> = Arc::new(Vec::new());
let mut t_71: Tstrata_types_Result_cb5d04d7 = Tstrata_types_Result_cb5d04d7::__nm_zero();
let mut t_72: Tstrata_types_Result_cb5d04d7 = Tstrata_types_Result_cb5d04d7::__nm_zero();
let mut t_73: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_74: u64 = 0u64;
let mut t_75: u64 = 0u64;
let mut x_77: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_78: Arc<Vec<Tstd_Tuple3_21e7ee0e>> = Arc::new(Vec::new());
let mut t_79: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_80: u8 = 0u8;
let mut t_81: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_82: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_83: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_84: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_85: u8 = 0u8;
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Tstd_Tuple3_21e7ee0e = Tstd_Tuple3_21e7ee0e::__nm_zero();
let mut t_88: Arc<Vec<Tstd_Tuple3_21e7ee0e>> = Arc::new(Vec::new());
let mut r_89: Tstrata_types_Result_cb5d04d7 = Tstrata_types_Result_cb5d04d7::__nm_zero();
let mut v_90: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_91: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_92: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_104: Tstrata_types_Result_cb5d04d7 = Tstrata_types_Result_cb5d04d7::__nm_zero();
let mut r_105: Tstrata_types_Result_cb5d04d7 = Tstrata_types_Result_cb5d04d7::__nm_zero();
let mut r_106: Tstrata_types_Result_cb5d04d7 = Tstrata_types_Result_cb5d04d7::__nm_zero();
let mut v_107: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_108: Tstrata_types_Result_cb5d04d7 = Tstrata_types_Result_cb5d04d7::__nm_zero();
let mut v_109: Arc<Vec<Tstd_Tuple3_21e7ee0e>> = Arc::new(Vec::new());
let mut t_110: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_111: Tstd_Tuple2_6c0bfeaa = Tstd_Tuple2_6c0bfeaa::__nm_zero();
let mut t_112: Tstd_Tuple2_6c0bfeaa = Tstd_Tuple2_6c0bfeaa::__nm_zero();
let mut t_113: Tstd_Tuple3_21e7ee0e = Tstd_Tuple3_21e7ee0e::__nm_zero();
let mut t_114: u64 = 0u64;
let mut t_115: u64 = 0u64;
let mut t_117: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_118: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_127: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_128: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_129: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_130: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_131: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_132: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_133: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_134: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_135: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_136: u64 = 0u64;
let mut x_137: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_138: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_139: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut x_140: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_141: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_142: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_143: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_144: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_145: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut x_146: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_147: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut t_148: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_149: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_150: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut t_151: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut t_152: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_153: u64 = 0u64;
let mut t_154: u64 = 0u64;
let mut t_156: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_157: u8 = 0u8;
let mut t_158: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_159: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_160: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_161: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_162: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_163: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_164: Arc<str> = Arc::<str>::from("");
let mut t_165: Arc<str> = Arc::<str>::from("");
let mut t_166: Arc<str> = Arc::<str>::from("");
let mut t_167: Arc<str> = Arc::<str>::from("");
let mut t_168: Arc<str> = Arc::<str>::from("");
let mut t_169: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_170: Arc<str> = Arc::<str>::from("");
let mut t_171: Arc<str> = Arc::<str>::from("");
let mut t_172: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_173: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_174: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut v_175: Arc<str> = Arc::<str>::from("");
let mut t_176: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_177: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_178: u8 = 0u8;
let mut t_179: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_180: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_181: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_182: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_183: Arc<str> = Arc::<str>::from("");
let mut t_184: Arc<str> = Arc::<str>::from("");
let mut t_185: Arc<str> = Arc::<str>::from("");
let mut t_186: Arc<str> = Arc::<str>::from("");
let mut t_187: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_188: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_189: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_190: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_191: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_192: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_193: Arc<str> = Arc::<str>::from("");
let mut t_194: Arc<str> = Arc::<str>::from("");
let mut t_195: Arc<str> = Arc::<str>::from("");
let mut t_196: Arc<str> = Arc::<str>::from("");
let mut t_197: Arc<str> = Arc::<str>::from("");
let mut t_198: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_199: Arc<str> = Arc::<str>::from("");
let mut t_200: Arc<str> = Arc::<str>::from("");
let mut t_201: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_202: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_203: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut r_204: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut r_205: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_206: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_207: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut t_208: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_209: u8 = 0u8;
let mut t_210: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_211: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_212: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_213: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_214: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_215: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_216: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_217: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_218: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_219: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_220: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_221: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_222: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_223: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut t_224: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_225: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_226: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_227: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_228: u8 = 0u8;
let mut t_229: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_230: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_231: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_232: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_233: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_234: Arc<str> = Arc::<str>::from("");
let mut t_235: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_236: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_237: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_238: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_239: Arc<str> = Arc::<str>::from("");
let mut t_240: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_241: u64 = 0u64;
let mut t_242: u64 = 0u64;
let mut t_243: u64 = 0u64;
let mut t_244: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_245: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_246: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_247: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_248: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_249: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut t_250: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_251: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_252: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_253: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_254: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_255: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_256: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_257: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_258: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_259: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut x_260: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_261: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_262: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_263: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut x_264: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_265: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_266: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_267: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut x_268: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_269: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_270: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut x_271: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_272: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_273: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_274: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_275: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut x_276: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_277: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_278: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_279: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_280: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_281: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_282: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_283: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut r_284: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_285: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_286: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_287: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut r_288: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_289: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_290: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_291: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut r_292: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_293: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_294: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_295: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut r_296: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut r_297: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_298: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_299: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_300: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut r_301: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
t_0 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C1) };
t_1 = k_strata_kernel_operations_Run_power_90ef96ec_u(a0, t_0, a2.clone());
t_2 = t_1.f_0.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_3 = __f0.clone();
t_4 = t_1.f_1.clone();
t_5 = t_4.f_8.clone();
x_6 = t_5.f_5.clone();
x_7 = x_6.f_1.clone();
t_8 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_9 = k_std_map_get_72d7be2b_u(t_8, x_7, a2.clone());
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_10 = t_1.f_1.clone();
t_11 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
t_12 = t_1.f_1.clone();
t_13 = t_12.f_2.clone();
t_14 = t_13.f_0.clone();
t_15 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_14));
t_16 = __nm_cat(&*(t_15), &*(Arc::<str>::from(":")));
t_17 = __nm_cat(&*(t_16), &*(a1));
t_18 = a2.f_0.clone();
t_19 = __nm_cat(&*(Arc::<str>::from("no object type ")), &*(t_18));
t_20 = k_strata_kernel_operations_Run_fail_4990a0c0_u(t_10, t_11, t_17, t_19);
t_21 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_20)) };
t_22 = t_1.f_1.clone();
r_297 = Tstd_Tuple2_5c75fa23 { f_0: t_21, f_1: t_22 };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_23 = __f0.clone();
t_24 = k_std_map_entries_72a575c4(a3.clone());
t_25 = k_std_map_empty_4af37d18();
t_26 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C0(t_25)) };
t_27 = t_26;
t_29 = 0u64;
t_30 = (t_24.len() as u64);
'l_L_31: loop {
__nm_tick("strata.kernel.operations.Run.create");
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = t_24[__nm_ix(t_29)].clone();
{ let __nm_s = t_27.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_9baf6166::C0(__f0) => {
v_32 = __f0.clone();
t_33 = t_1.f_1.clone();
t_34 = __nm_cat(&*(a1.clone()), &*(Arc::<str>::from(".")));
t_35 = t_28.f_0.clone();
t_36 = t_35.f_0.clone();
t_37 = __nm_cat(&*(t_34), &*(t_36));
t_38 = t_28.f_1.clone();
t_39 = k_strata_kernel_operations_Run_eval_edfa5f4e_u(t_33, t_37, t_38);
{ let __nm_s = t_39;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bfc7cff4::C0(__f0) => {
v_40 = __f0.clone();
t_41 = k_strata_kernel_types_Value_is_null_1f043704(v_40.clone());
t_42 = ((t_41) ^ (1u8));
if (t_42) != 0 {
t_43 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_44 = t_28.f_0.clone();
t_45 = k_std_map_insert_a112722b_u(t_43, v_32, t_44, v_40);
r_46 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C0(t_45)) };
} else {
r_46 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C0(v_32)) };
}
r_48 = r_46;
}
__nm_Tstrata_types_Result_bfc7cff4::C1(__f0) => {
v_47 = __f0.clone();
r_48 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C1(v_47)) };
}
_ => {
__nm_trap();
}
}
}
r_50 = r_48;
}
__nm_Tstrata_types_Result_9baf6166::C1(__f0) => {
v_49 = __f0.clone();
r_50 = t_27;
}
_ => {
__nm_trap();
}
}
}
t_27 = r_50;
t_29 = (t_29).wrapping_add(1u64);
}
{ let __nm_s = t_27;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9baf6166::C0(__f0) => {
v_51 = __f0.clone();
x_52 = v_23.f_2.clone();
t_53 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_54 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_55 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_56 = k_std_map_empty_a5915e25();
t_57 = t_1.f_1.clone();
t_58 = t_57.f_0.clone();
t_59 = t_58.f_3.clone();
t_60 = t_1.f_1.clone();
t_61 = t_60.f_0.clone();
t_62 = t_61.f_1.clone();
t_63 = t_1.f_1.clone();
t_64 = t_63.f_5.clone();
t_65 = t_1.f_1.clone();
t_66 = k_strata_kernel_operations_Run_lookup_53ff18c6(t_65);
t_67 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(t_66)) };
x_68 = Tstrata_kernel_expr_Env { f_0: t_53, f_1: t_54, f_2: t_55, f_3: t_56, f_4: t_59, f_5: t_62, f_6: t_64, f_7: t_67 };
t_69 = k_std_map_values_e3472a93(x_52);
t_70 = Arc::new(Vec::<Tstd_Tuple3_21e7ee0e>::new());
t_71 = Tstrata_types_Result_cb5d04d7 { v: Arc::new(__nm_Tstrata_types_Result_cb5d04d7::C0(t_70)) };
t_72 = t_71;
t_74 = 0u64;
t_75 = (t_69.len() as u64);
'l_L_76: loop {
__nm_tick("strata.kernel.operations.Run.create");
if ((((t_74) >= (t_75)) as u8)) != 0 {
break 'l_L_76;
} else {
}
t_73 = t_69[__nm_ix(t_74)].clone();
x_77 = t_73.f_0.clone();
{ let __nm_s = t_72.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_cb5d04d7::C0(__f0) => {
v_78 = __f0.clone();
t_79 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_80 = k_std_map_has_6146c0c7_u(t_79, a3.clone(), x_77.clone());
if (t_80) != 0 {
r_106 = t_72;
} else {
t_81 = t_73.f_5.clone();
{ let __nm_s = t_81;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_105 = t_72;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_82 = __f0.clone();
t_83 = k_strata_kernel_expr_eval_1a19cd7b_u(v_82.clone(), x_68.clone());
{ let __nm_s = t_83;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_84 = __f0.clone();
t_85 = k_strata_kernel_types_Value_is_null_1f043704(v_84.clone());
if (t_85) != 0 {
r_89 = t_72;
} else {
t_86 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_82);
t_87 = Tstd_Tuple3_21e7ee0e { f_0: x_77, f_1: v_84, f_2: t_86 };
t_88 = { let mut __t = v_78; let __v = t_87; __nm_push("strata.kernel.operations.Run.create", &mut __t, __v); __t };
r_89 = Tstrata_types_Result_cb5d04d7 { v: Arc::new(__nm_Tstrata_types_Result_cb5d04d7::C0(t_88)) };
}
r_104 = r_89;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_90 = __f0.clone();
t_91 = t_1.f_1.clone();
t_92 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
t_93 = a2.f_0.clone();
t_94 = __nm_cat(&*(Arc::<str>::from("default:")), &*(t_93));
t_95 = __nm_cat(&*(t_94), &*(Arc::<str>::from(".")));
t_96 = x_77.f_0.clone();
t_97 = __nm_cat(&*(t_95), &*(t_96));
t_98 = x_77.f_0.clone();
t_99 = __nm_cat(&*(Arc::<str>::from("default of ")), &*(t_98));
t_100 = __nm_cat(&*(t_99), &*(Arc::<str>::from(": ")));
t_101 = k_strata_kernel_model_core_tenant_rule_lan_b91a9241(v_90);
t_102 = __nm_cat(&*(t_100), &*(t_101));
t_103 = k_strata_kernel_operations_Run_fail_4990a0c0_u(t_91, t_92, t_97, t_102);
r_104 = Tstrata_types_Result_cb5d04d7 { v: Arc::new(__nm_Tstrata_types_Result_cb5d04d7::C1(t_103)) };
}
_ => {
__nm_trap();
}
}
}
r_105 = r_104;
}
_ => {
__nm_trap();
}
}
}
r_106 = r_105;
}
r_108 = r_106;
}
__nm_Tstrata_types_Result_cb5d04d7::C1(__f0) => {
v_107 = __f0.clone();
r_108 = t_72;
}
_ => {
__nm_trap();
}
}
}
t_72 = r_108;
t_74 = (t_74).wrapping_add(1u64);
}
{ let __nm_s = t_72;
match &*__nm_s.v {
__nm_Tstrata_types_Result_cb5d04d7::C0(__f0) => {
v_109 = __f0.clone();
t_110 = t_1.f_1.clone();
t_111 = Tstd_Tuple2_6c0bfeaa { f_0: t_110, f_1: v_51 };
t_112 = t_111;
t_114 = 0u64;
t_115 = (v_109.len() as u64);
'l_L_116: loop {
__nm_tick("strata.kernel.operations.Run.create");
if ((((t_114) >= (t_115)) as u8)) != 0 {
break 'l_L_116;
} else {
}
t_113 = v_109[__nm_ix(t_114)].clone();
t_117 = t_112.f_0.clone();
t_118 = t_117.f_12.clone();
t_119 = a2.f_0.clone();
t_120 = __nm_cat(&*(Arc::<str>::from("default:")), &*(t_119));
t_121 = __nm_cat(&*(t_120), &*(Arc::<str>::from(".")));
t_122 = t_113.f_0.clone();
t_123 = t_122.f_0.clone();
t_124 = __nm_cat(&*(t_121), &*(t_123));
t_125 = t_113.f_2.clone();
t_126 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_124, t_125);
t_127 = { let mut __t = t_118; let __v = t_126; __nm_push("strata.kernel.operations.Run.create", &mut __t, __v); __t };
t_128 = Tstrata_kernel_operations_Run { f_12: t_127, ..t_117 };
t_129 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_130 = t_112.f_1.clone();
t_131 = t_113.f_0.clone();
t_132 = t_113.f_1.clone();
t_133 = k_std_map_insert_a112722b_u(t_129, t_130, t_131, t_132);
t_112 = Tstd_Tuple2_6c0bfeaa { f_0: t_128, f_1: t_133 };
t_114 = (t_114).wrapping_add(1u64);
}
t_134 = t_112.f_0.clone();
t_135 = t_134.f_8.clone();
t_136 = t_135.f_3.clone();
x_137 = Tstrata_types_RecordId { f_0: t_136 };
t_138 = t_112.f_0.clone();
t_139 = t_138.f_0.clone();
x_140 = t_139.f_3.clone();
t_141 = t_112.f_1.clone();
x_142 = k_strata_kernel_normalise_normalise_fields_03311fbe_u(v_23.clone(), t_141);
t_143 = t_112.f_0.clone();
t_144 = t_143.f_3.clone();
t_145 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(t_144)) };
x_146 = Tstrata_types_Record { f_0: x_137.clone(), f_1: a2.clone(), f_2: 1u64, f_3: t_145, f_4: x_140.clone(), f_5: x_140.clone(), f_6: x_142 };
t_147 = k_strata_kernel_schema_TenantSchema_workfl_9b00cdb7_u(x_6.clone(), a2);
t_148 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_149 = t_112.f_0.clone();
t_150 = Tstd_Tuple2_5c75fa23 { f_0: t_148, f_1: t_149 };
t_151 = t_150;
t_153 = 0u64;
t_154 = (t_147.len() as u64);
'l_L_155: loop {
__nm_tick("strata.kernel.operations.Run.create");
if ((((t_153) >= (t_154)) as u8)) != 0 {
break 'l_L_155;
} else {
}
t_152 = t_147[__nm_ix(t_153)].clone();
t_156 = t_151.f_0.clone();
{ let __nm_s = t_156;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_157 = __f0.clone();
t_158 = t_152.f_2.clone();
x_159 = k_strata_kernel_state_Record_get_4ef205d7_u(x_146.clone(), t_158);
t_160 = k_strata_kernel_types_Value_as_str_0cf6370d(x_159.clone());
{ let __nm_s = t_160;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_161 = t_151.f_1.clone();
t_162 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C15) };
t_163 = t_152.f_0.clone();
t_164 = t_163.f_0.clone();
t_165 = __nm_cat(&*(Arc::<str>::from("workflow:")), &*(t_164));
t_166 = __nm_cat(&*(t_165), &*(Arc::<str>::from(":initial")));
t_167 = k_strata_kernel_debug_types_Value_e585e563(x_159);
t_168 = __nm_cat(&*(t_167), &*(Arc::<str>::from(" is not an initial state of ")));
t_169 = t_152.f_0.clone();
t_170 = t_169.f_0.clone();
t_171 = __nm_cat(&*(t_168), &*(t_170));
t_172 = k_strata_kernel_operations_Run_fail_4990a0c0_u(t_161, t_162, t_166, t_171);
t_173 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_172)) };
t_174 = t_151.f_1.clone();
r_205 = Tstd_Tuple2_5c75fa23 { f_0: t_173, f_1: t_174 };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_175 = __f0.clone();
t_176 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_177 = t_152.f_3.clone();
t_178 = k_std_set_has_d3ea80de_u(t_176, t_177, v_175.clone());
if (t_178) != 0 {
t_179 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_180 = t_151.f_1.clone();
t_181 = t_180.f_12.clone();
t_182 = t_152.f_0.clone();
t_183 = t_182.f_0.clone();
t_184 = __nm_cat(&*(Arc::<str>::from("workflow:")), &*(t_183));
t_185 = __nm_cat(&*(t_184), &*(Arc::<str>::from(":initial")));
t_186 = __nm_cat(&*(Arc::<str>::from("starts in ")), &*(v_175));
t_187 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_185, t_186);
t_188 = { let mut __t = t_181; let __v = t_187; __nm_push("strata.kernel.operations.Run.create", &mut __t, __v); __t };
t_189 = Tstrata_kernel_operations_Run { f_12: t_188, ..t_180 };
r_204 = Tstd_Tuple2_5c75fa23 { f_0: t_179, f_1: t_189 };
} else {
t_190 = t_151.f_1.clone();
t_191 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C15) };
t_192 = t_152.f_0.clone();
t_193 = t_192.f_0.clone();
t_194 = __nm_cat(&*(Arc::<str>::from("workflow:")), &*(t_193));
t_195 = __nm_cat(&*(t_194), &*(Arc::<str>::from(":initial")));
t_196 = k_strata_kernel_debug_types_Value_e585e563(x_159);
t_197 = __nm_cat(&*(t_196), &*(Arc::<str>::from(" is not an initial state of ")));
t_198 = t_152.f_0.clone();
t_199 = t_198.f_0.clone();
t_200 = __nm_cat(&*(t_197), &*(t_199));
t_201 = k_strata_kernel_operations_Run_fail_4990a0c0_u(t_190, t_191, t_195, t_200);
t_202 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_201)) };
t_203 = t_151.f_1.clone();
r_204 = Tstd_Tuple2_5c75fa23 { f_0: t_202, f_1: t_203 };
}
r_205 = r_204;
}
_ => {
__nm_trap();
}
}
}
r_207 = r_205;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_206 = __f0.clone();
r_207 = t_151;
}
_ => {
__nm_trap();
}
}
}
t_151 = r_207;
t_153 = (t_153).wrapping_add(1u64);
}
t_208 = t_151.f_0.clone();
{ let __nm_s = t_208;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_209 = __f0.clone();
t_210 = t_151.f_1.clone();
t_211 = k_strata_kernel_operations_Run_lookup_53ff18c6(t_210);
t_212 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_213 = t_151.f_1.clone();
t_214 = t_213.f_0.clone();
t_215 = t_214.f_1.clone();
t_216 = t_151.f_1.clone();
t_217 = t_216.f_0.clone();
t_218 = t_217.f_3.clone();
t_219 = k_strata_kernel_rules_validate_record_0aafab07_u(t_211, x_6, v_23, x_146.clone(), t_212, t_215, t_218);
{ let __nm_s = t_219;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_220 = __f0.clone();
t_221 = t_151.f_1.clone();
t_222 = t_221.f_12.clone();
t_223 = k_strata_kernel_rules_Validation_into_resu_bdd715b0_u(v_220, t_222);
t_224 = t_151.f_1.clone();
t_225 = t_223.f_1.clone();
x_226 = Tstrata_kernel_operations_Run { f_12: t_225, ..t_224 };
t_227 = t_223.f_0.clone();
{ let __nm_s = t_227;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_228 = __f0.clone();
t_229 = x_226.f_8.clone();
t_230 = x_226.f_0.clone();
t_231 = x_226.f_1.clone();
t_232 = x_226.f_2.clone();
t_233 = x_226.f_3.clone();
t_234 = x_226.f_4.clone();
t_235 = x_226.f_5.clone();
t_236 = x_226.f_6.clone();
t_237 = x_226.f_7.clone();
t_238 = t_229.f_0.clone();
t_239 = t_229.f_1.clone();
t_240 = t_229.f_2.clone();
t_241 = t_229.f_3.clone();
t_242 = (t_241).wrapping_add(1u64);
t_243 = t_229.f_4.clone();
t_244 = t_229.f_5.clone();
t_245 = t_229.f_6.clone();
t_246 = t_229.f_7.clone();
t_247 = t_229.f_8.clone();
t_248 = t_229.f_9.clone();
t_249 = t_229.f_10.clone();
t_250 = Tstrata_types_TenantState { f_0: t_238, f_1: t_239, f_2: t_240, f_3: t_242, f_4: t_243, f_5: t_244, f_6: t_245, f_7: t_246, f_8: t_247, f_9: t_248, f_10: t_249 };
t_251 = x_226.f_9.clone();
t_252 = x_226.f_10.clone();
t_253 = x_226.f_11.clone();
t_254 = x_226.f_12.clone();
t_255 = x_226.f_13.clone();
t_256 = x_226.f_14.clone();
t_257 = x_226.f_15.clone();
t_258 = x_226.f_16.clone();
x_259 = Tstrata_kernel_operations_Run { f_0: t_230, f_1: t_231, f_2: t_232, f_3: t_233, f_4: t_234, f_5: t_235, f_6: t_236, f_7: t_237, f_8: t_250, f_9: t_251, f_10: t_252, f_11: t_253, f_12: t_254, f_13: t_255, f_14: t_256, f_15: t_257, f_16: t_258 };
x_260 = k_strata_kernel_operations_Run_put_8238810d_u(x_259, x_146.clone());
t_261 = x_260.f_10.clone();
t_262 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C3(x_146.clone())) };
t_263 = { let mut __t = t_261; let __v = t_262; __nm_push("strata.kernel.operations.Run.create", &mut __t, __v); __t };
x_264 = Tstrata_kernel_operations_Run { f_10: t_263, ..x_260 };
t_265 = x_264.f_11.clone();
t_266 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C3(x_146)) };
t_267 = { let mut __t = t_265; let __v = t_266; __nm_push("strata.kernel.operations.Run.create", &mut __t, __v); __t };
x_268 = Tstrata_kernel_operations_Run { f_11: t_267, ..x_264 };
t_269 = x_268.f_13.clone();
t_270 = { let mut __t = t_269; let __v = x_137.clone(); __nm_push("strata.kernel.operations.Run.create", &mut __t, __v); __t };
x_271 = Tstrata_kernel_operations_Run { f_13: t_270, ..x_268 };
t_272 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_273 = x_271.f_7.clone();
t_274 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(x_137)) };
t_275 = k_std_map_insert_6f72ce72_u(t_272, t_273, a1, t_274);
x_276 = Tstrata_kernel_operations_Run { f_7: t_275, ..x_271 };
t_277 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
r_280 = Tstd_Tuple2_5c75fa23 { f_0: t_277, f_1: x_276 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_278 = __f0.clone();
t_279 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_278)) };
r_280 = Tstd_Tuple2_5c75fa23 { f_0: t_279, f_1: x_226 };
}
_ => {
__nm_trap();
}
}
}
r_284 = r_280;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_281 = __f0.clone();
t_282 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_281)) };
t_283 = t_151.f_1.clone();
r_284 = Tstd_Tuple2_5c75fa23 { f_0: t_282, f_1: t_283 };
}
_ => {
__nm_trap();
}
}
}
r_288 = r_284;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_285 = __f0.clone();
t_286 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_285)) };
t_287 = t_151.f_1.clone();
r_288 = Tstd_Tuple2_5c75fa23 { f_0: t_286, f_1: t_287 };
}
_ => {
__nm_trap();
}
}
}
r_292 = r_288;
}
__nm_Tstrata_types_Result_cb5d04d7::C1(__f0) => {
v_289 = __f0.clone();
t_290 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_289)) };
t_291 = t_1.f_1.clone();
r_292 = Tstd_Tuple2_5c75fa23 { f_0: t_290, f_1: t_291 };
}
_ => {
__nm_trap();
}
}
}
r_296 = r_292;
}
__nm_Tstrata_types_Result_9baf6166::C1(__f0) => {
v_293 = __f0.clone();
t_294 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_293)) };
t_295 = t_1.f_1.clone();
r_296 = Tstd_Tuple2_5c75fa23 { f_0: t_294, f_1: t_295 };
}
_ => {
__nm_trap();
}
}
}
r_297 = r_296;
}
_ => {
__nm_trap();
}
}
}
r_301 = r_297;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_298 = __f0.clone();
t_299 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_298)) };
t_300 = t_1.f_1.clone();
r_301 = Tstd_Tuple2_5c75fa23 { f_0: t_299, f_1: t_300 };
}
_ => {
__nm_trap();
}
}
}
return r_301;
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<str>, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_Expr) -> Tstd_Tuple2_5c75fa23 {
let mut t_0: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_1: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut t_2: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_3: u8 = 0u8;
let mut t_4: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_5: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_6: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_7: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_8: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_12: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_13: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_14: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_22: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_23: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_24: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_25: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut x_26: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_27: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_28: Tstrata_types_Result_70d4b894 = Tstrata_types_Result_70d4b894::__nm_zero();
let mut v_29: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_30: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_31: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_32: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_33: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_34: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_35: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_36: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_37: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_38: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: u64 = 0u64;
let mut t_48: Big = Big::default();
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_52: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_53: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut v_54: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_55: Arc<Vec<Tstd_Tuple3_1c1ab26c>> = Arc::new(Vec::new());
let mut t_56: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_57: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_58: Tstd_Map_398dc52b = Tstd_Map_398dc52b::__nm_zero();
let mut t_59: Tstd_Tuple3_7cba03d2 = Tstd_Tuple3_7cba03d2::__nm_zero();
let mut t_60: Tstd_Tuple3_7cba03d2 = Tstd_Tuple3_7cba03d2::__nm_zero();
let mut t_61: Tstd_Tuple3_1c1ab26c = Tstd_Tuple3_1c1ab26c::__nm_zero();
let mut t_62: u64 = 0u64;
let mut t_63: u64 = 0u64;
let mut t_65: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_66: u8 = 0u8;
let mut t_67: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_68: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_69: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_70: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_71: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_72: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_73: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_74: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_75: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_76: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_77: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_78: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_79: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_80: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_81: Tstd_Map_398dc52b = Tstd_Map_398dc52b::__nm_zero();
let mut t_82: Tstd_Tuple3_7cba03d2 = Tstd_Tuple3_7cba03d2::__nm_zero();
let mut t_83: Tstd_Tuple3_7cba03d2 = Tstd_Tuple3_7cba03d2::__nm_zero();
let mut t_84: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_85: u64 = 0u64;
let mut t_86: u64 = 0u64;
let mut t_88: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_89: u8 = 0u8;
let mut t_90: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_91: u8 = 0u8;
let mut t_92: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_93: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_94: u8 = 0u8;
let mut t_95: u8 = 0u8;
let mut t_96: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_97: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_102: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut x_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut t_106: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut t_107: u8 = 0u8;
let mut t_108: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_109: u8 = 0u8;
let mut t_110: u8 = 0u8;
let mut t_111: u8 = 0u8;
let mut t_112: u8 = 0u8;
let mut t_113: u8 = 0u8;
let mut t_114: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_115: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_116: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_117: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_121: u64 = 0u64;
let mut t_122: Big = Big::default();
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut t_129: u64 = 0u64;
let mut t_130: Big = Big::default();
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut t_133: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_134: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_135: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_136: Tstd_Map_398dc52b = Tstd_Map_398dc52b::__nm_zero();
let mut t_137: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_138: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_139: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_140: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_141: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_142: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_143: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_144: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_145: Tstd_Map_398dc52b = Tstd_Map_398dc52b::__nm_zero();
let mut t_146: Tstd_Option_9b9e48e7 = Tstd_Option_9b9e48e7::__nm_zero();
let mut v_147: Tstd_Tuple2_2095af4f = Tstd_Tuple2_2095af4f::__nm_zero();
let mut r_148: Tstd_Tuple2_2095af4f = Tstd_Tuple2_2095af4f::__nm_zero();
let mut x_149: Tstd_Tuple2_2095af4f = Tstd_Tuple2_2095af4f::__nm_zero();
let mut x_150: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_151: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_152: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_153: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut x_154: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_155: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_156: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_157: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut v_158: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_159: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut v_160: u8 = 0u8;
let mut t_161: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut v_162: i64 = 0i64;
let mut t_163: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut v_164: Arc<str> = Arc::<str>::from("");
let mut t_165: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut v_166: i64 = 0i64;
let mut t_167: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut v_168: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_169: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut v_170: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_171: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_175: Arc<dyn Fn(Tstrata_types_Value) -> u8> = (Arc::new(|_p0: Tstrata_types_Value| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>);
let mut t_176: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_177: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_178: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut r_179: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_180: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_181: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_182: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_183: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_184: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_185: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_186: Tstd_Map_398dc52b = Tstd_Map_398dc52b::__nm_zero();
let mut t_187: Tstd_Tuple2_2095af4f = Tstd_Tuple2_2095af4f::__nm_zero();
let mut x_188: Tstd_Map_398dc52b = Tstd_Map_398dc52b::__nm_zero();
let mut t_189: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_190: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_191: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_192: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_193: Arc<str> = Arc::<str>::from("");
let mut t_194: Arc<str> = Arc::<str>::from("");
let mut t_195: Arc<str> = Arc::<str>::from("");
let mut t_196: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_197: u64 = 0u64;
let mut t_198: Big = Big::default();
let mut t_199: Arc<str> = Arc::<str>::from("");
let mut t_200: Arc<str> = Arc::<str>::from("");
let mut t_201: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_202: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_203: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_204: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_205: Tstd_Tuple3_7cba03d2 = Tstd_Tuple3_7cba03d2::__nm_zero();
let mut r_206: Tstd_Tuple3_7cba03d2 = Tstd_Tuple3_7cba03d2::__nm_zero();
let mut v_207: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_208: Tstd_Tuple3_7cba03d2 = Tstd_Tuple3_7cba03d2::__nm_zero();
let mut v_209: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_210: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_211: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_212: Tstd_Map_398dc52b = Tstd_Map_398dc52b::__nm_zero();
let mut r_213: Tstd_Tuple3_7cba03d2 = Tstd_Tuple3_7cba03d2::__nm_zero();
let mut r_214: Tstd_Tuple3_7cba03d2 = Tstd_Tuple3_7cba03d2::__nm_zero();
let mut v_215: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_216: Tstd_Tuple3_7cba03d2 = Tstd_Tuple3_7cba03d2::__nm_zero();
let mut t_217: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_218: u8 = 0u8;
let mut t_219: Tstd_Map_398dc52b = Tstd_Map_398dc52b::__nm_zero();
let mut t_220: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut t_221: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_222: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_223: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut t_224: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut t_225: Tstd_Tuple2_2095af4f = Tstd_Tuple2_2095af4f::__nm_zero();
let mut t_226: u64 = 0u64;
let mut t_227: u64 = 0u64;
let mut t_229: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_230: u8 = 0u8;
let mut t_231: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_232: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_233: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_234: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_235: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_236: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_237: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_238: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_239: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_240: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_241: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_242: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_243: u8 = 0u8;
let mut t_244: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_245: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_246: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_247: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_248: Arc<str> = Arc::<str>::from("");
let mut t_249: Arc<str> = Arc::<str>::from("");
let mut t_250: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_251: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_252: Arc<str> = Arc::<str>::from("");
let mut t_253: Arc<str> = Arc::<str>::from("");
let mut t_254: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_255: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_256: u64 = 0u64;
let mut t_257: Big = Big::default();
let mut t_258: Arc<str> = Arc::<str>::from("");
let mut t_259: Arc<str> = Arc::<str>::from("");
let mut t_260: Arc<str> = Arc::<str>::from("");
let mut t_261: Arc<str> = Arc::<str>::from("");
let mut t_262: Arc<str> = Arc::<str>::from("");
let mut t_263: Arc<str> = Arc::<str>::from("");
let mut t_264: u64 = 0u64;
let mut t_265: Big = Big::default();
let mut t_266: Arc<str> = Arc::<str>::from("");
let mut t_267: Arc<str> = Arc::<str>::from("");
let mut t_268: Arc<str> = Arc::<str>::from("");
let mut t_269: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_270: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_271: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut r_272: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_273: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_274: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_275: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut r_276: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut r_277: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_278: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_279: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut t_280: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_281: u8 = 0u8;
let mut t_282: Tstd_Map_398dc52b = Tstd_Map_398dc52b::__nm_zero();
let mut t_283: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut t_284: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_285: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_286: Tstd_Tuple2_2095af4f = Tstd_Tuple2_2095af4f::__nm_zero();
let mut t_287: u64 = 0u64;
let mut t_288: u64 = 0u64;
let mut t_290: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_291: u64 = 0u64;
let mut t_292: u64 = 0u64;
let mut x_293: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_294: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_295: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_296: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_297: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut x_298: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_299: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_300: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_301: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut t_302: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_303: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut x_304: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_305: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_306: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_307: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_308: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_309: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_310: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_311: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_312: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_313: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_314: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_315: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_316: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_317: Arc<str> = Arc::<str>::from("");
let mut t_318: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_319: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_320: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_321: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_322: Arc<str> = Arc::<str>::from("");
let mut t_323: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_324: u64 = 0u64;
let mut t_325: u64 = 0u64;
let mut t_326: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_327: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_328: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_329: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_330: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_331: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_332: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_333: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_334: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut t_335: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_336: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_337: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_338: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_339: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_340: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_341: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_342: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_343: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_344: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut x_345: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_346: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_347: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_348: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut x_349: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_350: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_351: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_352: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut x_353: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_356: Arc<dyn Fn(Tstrata_types_RecordId) -> u8> = (Arc::new(|_p0: Tstrata_types_RecordId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> u8>);
let mut t_357: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_358: u8 = 0u8;
let mut t_359: u8 = 0u8;
let mut t_360: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_361: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_362: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_363: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_364: Arc<str> = Arc::<str>::from("");
let mut t_365: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_366: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_367: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_368: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_369: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_370: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_371: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_372: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_373: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_374: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_375: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_376: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_377: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_378: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_379: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_380: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_381: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_382: Arc<str> = Arc::<str>::from("");
let mut t_383: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_384: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_385: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_386: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_387: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_388: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_389: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_390: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_391: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_392: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_393: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_394: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_395: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut x_396: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_397: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_398: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_399: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_400: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut r_401: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_402: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_403: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_404: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut r_405: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut r_406: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_407: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_408: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_409: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut r_410: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_411: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_412: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_413: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut r_414: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut r_415: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_416: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_417: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_418: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut r_419: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
t_0 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C3) };
t_1 = k_strata_kernel_operations_Run_power_90ef96ec_u(a0, t_0, a2.clone());
t_2 = t_1.f_0.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_3 = __f0.clone();
t_4 = t_1.f_1.clone();
t_5 = t_4.f_8.clone();
x_6 = t_5.f_5.clone();
x_7 = x_6.f_1.clone();
t_8 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_9 = k_std_map_has_603daa88_u(t_8, x_7.clone(), a2.clone());
t_10 = ((t_9) ^ (1u8));
if (t_10) != 0 {
t_11 = t_1.f_1.clone();
t_12 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
t_13 = t_1.f_1.clone();
t_14 = t_13.f_2.clone();
t_15 = t_14.f_0.clone();
t_16 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_15));
t_17 = __nm_cat(&*(t_16), &*(Arc::<str>::from(":")));
t_18 = __nm_cat(&*(t_17), &*(a1));
t_19 = a2.f_0.clone();
t_20 = __nm_cat(&*(Arc::<str>::from("no object type ")), &*(t_19));
t_21 = k_strata_kernel_operations_Run_fail_4990a0c0_u(t_11, t_12, t_18, t_20);
t_22 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_21)) };
t_23 = t_1.f_1.clone();
r_415 = Tstd_Tuple2_5c75fa23 { f_0: t_22, f_1: t_23 };
} else {
t_24 = t_1.f_1.clone();
t_25 = t_24.f_0.clone();
x_26 = t_25.f_3.clone();
t_27 = t_1.f_1.clone();
t_28 = k_strata_kernel_operations_Run_target_c1d0b2cc_u(t_27, a1.clone(), a3);
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstrata_types_Result_70d4b894::C0(__f0) => {
v_29 = __f0.clone();
x_30 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(v_29.clone())) };
t_31 = t_1.f_1.clone();
t_32 = k_strata_kernel_operations_Run_lookup_53ff18c6(t_31);
t_33 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(t_32, a2.clone(), v_29.clone());
{ let __nm_s = t_33;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_34 = __f0.clone();
{ let __nm_s = v_34;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_35 = t_1.f_1.clone();
t_36 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_37 = t_1.f_1.clone();
t_38 = t_37.f_2.clone();
t_39 = t_38.f_0.clone();
t_40 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_39));
t_41 = __nm_cat(&*(t_40), &*(Arc::<str>::from(":")));
t_42 = __nm_cat(&*(t_41), &*(a1));
t_43 = __nm_cat(&*(t_42), &*(Arc::<str>::from(".record")));
t_44 = a2.f_0.clone();
t_45 = __nm_cat(&*(Arc::<str>::from("no ")), &*(t_44));
t_46 = __nm_cat(&*(t_45), &*(Arc::<str>::from(" ")));
t_47 = v_29.f_0.clone();
t_48 = __nm_bofu(((t_47) as u128));
t_49 = __nm_bdec(t_48);
t_50 = __nm_cat(&*(t_46), &*(t_49));
t_51 = k_strata_kernel_operations_Run_fail_4990a0c0_u(t_35, t_36, t_43, t_50);
t_52 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_51)) };
t_53 = t_1.f_1.clone();
r_406 = Tstd_Tuple2_5c75fa23 { f_0: t_52, f_1: t_53 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_54 = __f0.clone();
t_55 = k_strata_kernel_schema_TenantSchema_referr_3cb62d2c_u(x_6, a2.clone());
t_56 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_57 = t_1.f_1.clone();
t_58 = k_std_map_empty_bb8edb68();
t_59 = Tstd_Tuple3_7cba03d2 { f_0: t_56, f_1: t_57, f_2: t_58 };
t_60 = t_59;
t_62 = 0u64;
t_63 = (t_55.len() as u64);
'l_L_64: loop {
__nm_tick("strata.kernel.operations.Run.delete");
if ((((t_62) >= (t_63)) as u8)) != 0 {
break 'l_L_64;
} else {
}
t_61 = t_55[__nm_ix(t_62)].clone();
t_65 = t_60.f_0.clone();
{ let __nm_s = t_65;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_66 = __f0.clone();
t_67 = t_61.f_1.clone();
t_68 = t_67.f_2.clone();
t_69 = k_strata_kernel_types_FieldType_ref_target_01044950(t_68);
{ let __nm_s = t_69;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_214 = t_60;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_70 = __f0.clone();
t_71 = t_60.f_1.clone();
t_72 = k_strata_kernel_operations_Run_lookup_53ff18c6(t_71);
t_73 = t_61.f_0.clone();
t_74 = t_73.f_0.clone();
t_75 = t_61.f_1.clone();
t_76 = t_75.f_0.clone();
t_77 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u(t_72, t_74, t_76, x_30.clone());
{ let __nm_s = t_77;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_78 = __f0.clone();
t_79 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_80 = t_60.f_1.clone();
t_81 = t_60.f_2.clone();
t_82 = Tstd_Tuple3_7cba03d2 { f_0: t_79, f_1: t_80, f_2: t_81 };
t_83 = t_82;
t_85 = 0u64;
t_86 = (v_78.len() as u64);
'l_L_87: loop {
__nm_tick("strata.kernel.operations.Run.delete");
if ((((t_85) >= (t_86)) as u8)) != 0 {
break 'l_L_87;
} else {
}
t_84 = v_78[__nm_ix(t_85)].clone();
t_88 = t_83.f_0.clone();
{ let __nm_s = t_88;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_89 = __f0.clone();
t_90 = t_84.f_0.clone();
t_91 = k_strata_types_RecordId_eq_5262f089_u(t_90, v_29.clone());
t_92 = t_61.f_0.clone();
t_93 = t_92.f_0.clone();
t_94 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_93, a2.clone());
t_95 = ((t_91) & (t_94));
if (t_95) != 0 {
r_206 = t_83;
} else {
t_96 = t_61.f_0.clone();
t_97 = t_96.f_0.clone();
t_98 = t_97.f_0.clone();
t_99 = __nm_cat(&*(Arc::<str>::from("reference:")), &*(t_98));
t_100 = __nm_cat(&*(t_99), &*(Arc::<str>::from(".")));
t_101 = t_61.f_1.clone();
t_102 = t_101.f_0.clone();
t_103 = t_102.f_0.clone();
x_104 = __nm_cat(&*(t_100), &*(t_103));
t_105 = v_70.f_1.clone();
t_106 = Tstrata_types_OnDelete { v: Arc::new(__nm_Tstrata_types_OnDelete::C0) };
t_107 = k_strata_types_OnDelete_eq_aa966df6_u(t_105, t_106);
t_108 = t_61.f_1.clone();
t_109 = t_108.f_3.clone();
t_110 = t_61.f_2.clone();
t_111 = ((t_110) ^ (1u8));
t_112 = ((t_109) & (t_111));
t_113 = ((t_107) | (t_112));
if (t_113) != 0 {
t_114 = t_83.f_1.clone();
t_115 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C14) };
t_116 = t_61.f_0.clone();
t_117 = t_116.f_0.clone();
t_118 = t_117.f_0.clone();
t_119 = __nm_cat(&*(t_118), &*(Arc::<str>::from(" ")));
t_120 = t_84.f_0.clone();
t_121 = t_120.f_0.clone();
t_122 = __nm_bofu(((t_121) as u128));
t_123 = __nm_bdec(t_122);
t_124 = __nm_cat(&*(t_119), &*(t_123));
t_125 = __nm_cat(&*(t_124), &*(Arc::<str>::from(" refers to ")));
t_126 = a2.f_0.clone();
t_127 = __nm_cat(&*(t_125), &*(t_126));
t_128 = __nm_cat(&*(t_127), &*(Arc::<str>::from(" ")));
t_129 = v_29.f_0.clone();
t_130 = __nm_bofu(((t_129) as u128));
t_131 = __nm_bdec(t_130);
t_132 = __nm_cat(&*(t_128), &*(t_131));
t_133 = k_strata_kernel_operations_Run_fail_4990a0c0_u(t_114, t_115, x_104, t_132);
t_134 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_133)) };
t_135 = t_83.f_1.clone();
t_136 = t_83.f_2.clone();
r_205 = Tstd_Tuple3_7cba03d2 { f_0: t_134, f_1: t_135, f_2: t_136 };
} else {
t_137 = t_61.f_0.clone();
t_138 = t_137.f_0.clone();
t_139 = t_84.f_0.clone();
x_140 = Tstd_Tuple2_da862ef4 { f_0: t_138, f_1: t_139 };
t_141 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_142 = k_std_Tuple2_cmp_5f72b2af(t_141);
t_143 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_144 = (&*(t_142))(t_143);
t_145 = t_83.f_2.clone();
t_146 = k_std_map_get_20cbbf7e_u(t_144, t_145, x_140.clone());
{ let __nm_s = t_146;
match &*__nm_s.v {
__nm_Tstd_Option_9b9e48e7::C0 => {
r_148 = Tstd_Tuple2_2095af4f { f_0: t_84.clone(), f_1: t_84.clone() };
}
__nm_Tstd_Option_9b9e48e7::C1(__f0) => {
v_147 = __f0.clone();
r_148 = v_147;
}
_ => {
__nm_trap();
}
}
}
x_149 = r_148;
x_150 = x_149.f_0.clone();
x_151 = x_149.f_1.clone();
x_152 = x_151.f_6.clone();
t_153 = t_61.f_1.clone();
x_154 = t_153.f_0.clone();
t_155 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_156 = k_std_map_get_3d9cea3a_u(t_155, x_152.clone(), x_154.clone());
{ let __nm_s = t_156;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
t_157 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_179 = k_std_map_remove_2e3a8cee_u(t_157, x_152, x_154);
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_158 = __f0.clone();
{ let __nm_s = v_158;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_159 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_178 = k_std_map_remove_2e3a8cee_u(t_159, x_152, x_154);
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_160 = __f0.clone();
t_161 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_178 = k_std_map_remove_2e3a8cee_u(t_161, x_152, x_154);
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_162 = __f0.clone();
t_163 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_178 = k_std_map_remove_2e3a8cee_u(t_163, x_152, x_154);
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_164 = __f0.clone();
t_165 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_178 = k_std_map_remove_2e3a8cee_u(t_165, x_152, x_154);
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_166 = __f0.clone();
t_167 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_178 = k_std_map_remove_2e3a8cee_u(t_167, x_152, x_154);
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_168 = __f0.clone();
t_169 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_178 = k_std_map_remove_2e3a8cee_u(t_169, x_152, x_154);
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_170 = __f0.clone();
t_171 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_175 = { let __c0 = x_30.clone(); (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_operations_Run_delete_3da58a39_u_l_172(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
t_176 = k_std_array_filter_f017a75d_u(t_175, v_170);
t_177 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C6(t_176)) };
r_178 = k_std_map_insert_a112722b_u(t_171, x_152, x_154, t_177);
}
_ => {
__nm_trap();
}
}
}
r_179 = r_178;
}
_ => {
__nm_trap();
}
}
}
x_180 = r_179;
x_181 = Tstrata_types_Record { f_6: x_180, ..x_151 };
t_182 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_183 = k_std_Tuple2_cmp_5f72b2af(t_182);
t_184 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_185 = (&*(t_183))(t_184);
t_186 = t_83.f_2.clone();
t_187 = Tstd_Tuple2_2095af4f { f_0: x_150, f_1: x_181 };
x_188 = k_std_map_insert_f6068566_u(t_185, t_186, x_140, t_187);
t_189 = t_83.f_1.clone();
t_190 = t_189.f_12.clone();
t_191 = t_61.f_0.clone();
t_192 = t_191.f_0.clone();
t_193 = t_192.f_0.clone();
t_194 = __nm_cat(&*(Arc::<str>::from("cleared on ")), &*(t_193));
t_195 = __nm_cat(&*(t_194), &*(Arc::<str>::from(" ")));
t_196 = t_84.f_0.clone();
t_197 = t_196.f_0.clone();
t_198 = __nm_bofu(((t_197) as u128));
t_199 = __nm_bdec(t_198);
t_200 = __nm_cat(&*(t_195), &*(t_199));
t_201 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(x_104, t_200);
t_202 = { let mut __t = t_190; let __v = t_201; __nm_push("strata.kernel.operations.Run.delete", &mut __t, __v); __t };
x_203 = Tstrata_kernel_operations_Run { f_12: t_202, ..t_189 };
t_204 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
r_205 = Tstd_Tuple3_7cba03d2 { f_0: t_204, f_1: x_203, f_2: x_188 };
}
r_206 = r_205;
}
r_208 = r_206;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_207 = __f0.clone();
r_208 = t_83;
}
_ => {
__nm_trap();
}
}
}
t_83 = r_208;
t_85 = (t_85).wrapping_add(1u64);
}
r_213 = t_83;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_209 = __f0.clone();
t_210 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_209)) };
t_211 = t_60.f_1.clone();
t_212 = t_60.f_2.clone();
r_213 = Tstd_Tuple3_7cba03d2 { f_0: t_210, f_1: t_211, f_2: t_212 };
}
_ => {
__nm_trap();
}
}
}
r_214 = r_213;
}
_ => {
__nm_trap();
}
}
}
r_216 = r_214;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_215 = __f0.clone();
r_216 = t_60;
}
_ => {
__nm_trap();
}
}
}
t_60 = r_216;
t_62 = (t_62).wrapping_add(1u64);
}
t_217 = t_60.f_0.clone();
{ let __nm_s = t_217;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_218 = __f0.clone();
t_219 = t_60.f_2.clone();
t_220 = k_std_map_values_e3a0eb98(t_219);
t_221 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_222 = t_60.f_1.clone();
t_223 = Tstd_Tuple2_5c75fa23 { f_0: t_221, f_1: t_222 };
t_224 = t_223;
t_226 = 0u64;
t_227 = (t_220.len() as u64);
'l_L_228: loop {
__nm_tick("strata.kernel.operations.Run.delete");
if ((((t_226) >= (t_227)) as u8)) != 0 {
break 'l_L_228;
} else {
}
t_225 = t_220[__nm_ix(t_226)].clone();
t_229 = t_224.f_0.clone();
{ let __nm_s = t_229;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_230 = __f0.clone();
t_231 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_232 = t_225.f_0.clone();
t_233 = t_232.f_1.clone();
t_234 = k_std_map_get_72d7be2b_u(t_231, x_7.clone(), t_233);
{ let __nm_s = t_234;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_277 = t_224;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_235 = __f0.clone();
t_236 = t_224.f_1.clone();
t_237 = k_strata_kernel_operations_Run_lookup_53ff18c6(t_236);
t_238 = t_225.f_1.clone();
t_239 = t_224.f_1.clone();
t_240 = t_239.f_0.clone();
t_241 = t_240.f_1.clone();
t_242 = k_strata_kernel_rules_constraint_breaks_6382ccc4_u(t_237, v_235, t_238, t_241, x_26.clone());
{ let __nm_s = t_242;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_243 = __f0.clone();
if (v_243) != 0 {
t_244 = t_224.f_1.clone();
t_245 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
t_246 = t_225.f_0.clone();
t_247 = t_246.f_1.clone();
t_248 = t_247.f_0.clone();
t_249 = __nm_cat(&*(Arc::<str>::from("constraint:")), &*(t_248));
t_250 = t_225.f_0.clone();
t_251 = t_250.f_1.clone();
t_252 = t_251.f_0.clone();
t_253 = __nm_cat(&*(t_252), &*(Arc::<str>::from(" ")));
t_254 = t_225.f_1.clone();
t_255 = t_254.f_0.clone();
t_256 = t_255.f_0.clone();
t_257 = __nm_bofu(((t_256) as u128));
t_258 = __nm_bdec(t_257);
t_259 = __nm_cat(&*(t_253), &*(t_258));
t_260 = __nm_cat(&*(t_259), &*(Arc::<str>::from(" would violate a constraint when ")));
t_261 = a2.f_0.clone();
t_262 = __nm_cat(&*(t_260), &*(t_261));
t_263 = __nm_cat(&*(t_262), &*(Arc::<str>::from(" ")));
t_264 = v_29.f_0.clone();
t_265 = __nm_bofu(((t_264) as u128));
t_266 = __nm_bdec(t_265);
t_267 = __nm_cat(&*(t_263), &*(t_266));
t_268 = __nm_cat(&*(t_267), &*(Arc::<str>::from(" is deleted")));
t_269 = k_strata_kernel_operations_Run_fail_4990a0c0_u(t_244, t_245, t_249, t_268);
t_270 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_269)) };
t_271 = t_224.f_1.clone();
r_272 = Tstd_Tuple2_5c75fa23 { f_0: t_270, f_1: t_271 };
} else {
r_272 = t_224;
}
r_276 = r_272;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_273 = __f0.clone();
t_274 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_273)) };
t_275 = t_224.f_1.clone();
r_276 = Tstd_Tuple2_5c75fa23 { f_0: t_274, f_1: t_275 };
}
_ => {
__nm_trap();
}
}
}
r_277 = r_276;
}
_ => {
__nm_trap();
}
}
}
r_279 = r_277;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_278 = __f0.clone();
r_279 = t_224;
}
_ => {
__nm_trap();
}
}
}
t_224 = r_279;
t_226 = (t_226).wrapping_add(1u64);
}
t_280 = t_224.f_0.clone();
{ let __nm_s = t_280;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_281 = __f0.clone();
t_282 = t_60.f_2.clone();
t_283 = k_std_map_values_e3a0eb98(t_282);
t_284 = t_224.f_1.clone();
t_285 = t_284;
t_287 = 0u64;
t_288 = (t_283.len() as u64);
'l_L_289: loop {
__nm_tick("strata.kernel.operations.Run.delete");
if ((((t_287) >= (t_288)) as u8)) != 0 {
break 'l_L_289;
} else {
}
t_286 = t_283[__nm_ix(t_287)].clone();
t_290 = t_286.f_1.clone();
t_291 = t_290.f_2.clone();
t_292 = (t_291).wrapping_add(1u64);
x_293 = Tstrata_types_Record { f_2: t_292, f_5: x_26.clone(), ..t_290 };
x_294 = k_strata_kernel_operations_Run_put_8238810d_u(t_285, x_293.clone());
t_295 = x_294.f_10.clone();
t_296 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C3(x_293.clone())) };
t_297 = { let mut __t = t_295; let __v = t_296; __nm_push("strata.kernel.operations.Run.delete", &mut __t, __v); __t };
x_298 = Tstrata_kernel_operations_Run { f_10: t_297, ..x_294 };
t_299 = x_298.f_11.clone();
t_300 = t_286.f_0.clone();
t_301 = Tstd_Option_ccceeea5 { v: Arc::new(__nm_Tstd_Option_ccceeea5::C0) };
t_302 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C4(t_300, x_293.clone(), t_301)) };
t_303 = { let mut __t = t_299; let __v = t_302; __nm_push("strata.kernel.operations.Run.delete", &mut __t, __v); __t };
x_304 = Tstrata_kernel_operations_Run { f_11: t_303, ..x_298 };
t_305 = x_293.f_0.clone();
t_285 = k_strata_kernel_operations_Run_mark_change_f9b53b60_u(x_304, t_305);
t_287 = (t_287).wrapping_add(1u64);
}
x_306 = t_285;
t_307 = x_306.f_8.clone();
x_308 = t_307.f_7.clone();
t_309 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_310 = k_std_map_get_c0f25c9a_u(t_309, x_308.clone(), a2.clone());
{ let __nm_s = t_310;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_344 = x_306;
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_311 = __f0.clone();
t_312 = x_306.f_8.clone();
t_313 = x_306.f_0.clone();
t_314 = x_306.f_1.clone();
t_315 = x_306.f_2.clone();
t_316 = x_306.f_3.clone();
t_317 = x_306.f_4.clone();
t_318 = x_306.f_5.clone();
t_319 = x_306.f_6.clone();
t_320 = x_306.f_7.clone();
t_321 = t_312.f_0.clone();
t_322 = t_312.f_1.clone();
t_323 = t_312.f_2.clone();
t_324 = t_312.f_3.clone();
t_325 = t_312.f_4.clone();
t_326 = t_312.f_5.clone();
t_327 = t_312.f_6.clone();
t_328 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_329 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_330 = k_std_map_remove_de2b604d_u(t_329, v_311, v_29.clone());
t_331 = k_std_map_insert_f262bfb6_u(t_328, x_308, a2.clone(), t_330);
t_332 = t_312.f_8.clone();
t_333 = t_312.f_9.clone();
t_334 = t_312.f_10.clone();
t_335 = Tstrata_types_TenantState { f_0: t_321, f_1: t_322, f_2: t_323, f_3: t_324, f_4: t_325, f_5: t_326, f_6: t_327, f_7: t_331, f_8: t_332, f_9: t_333, f_10: t_334 };
t_336 = x_306.f_9.clone();
t_337 = x_306.f_10.clone();
t_338 = x_306.f_11.clone();
t_339 = x_306.f_12.clone();
t_340 = x_306.f_13.clone();
t_341 = x_306.f_14.clone();
t_342 = x_306.f_15.clone();
t_343 = x_306.f_16.clone();
r_344 = Tstrata_kernel_operations_Run { f_0: t_313, f_1: t_314, f_2: t_315, f_3: t_316, f_4: t_317, f_5: t_318, f_6: t_319, f_7: t_320, f_8: t_335, f_9: t_336, f_10: t_337, f_11: t_338, f_12: t_339, f_13: t_340, f_14: t_341, f_15: t_342, f_16: t_343 };
}
_ => {
__nm_trap();
}
}
}
x_345 = r_344;
t_346 = x_345.f_10.clone();
t_347 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C4(a2, v_29.clone())) };
t_348 = { let mut __t = t_346; let __v = t_347; __nm_push("strata.kernel.operations.Run.delete", &mut __t, __v); __t };
x_349 = Tstrata_kernel_operations_Run { f_10: t_348, ..x_345 };
t_350 = x_349.f_11.clone();
t_351 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C5(v_54)) };
t_352 = { let mut __t = t_350; let __v = t_351; __nm_push("strata.kernel.operations.Run.delete", &mut __t, __v); __t };
x_353 = Tstrata_kernel_operations_Run { f_11: t_352, ..x_349 };
t_356 = { let __c0 = v_29.clone(); (Arc::new(move |_a0: Tstrata_types_RecordId| -> u8 { k_strata_kernel_operations_Run_delete_3da58a39_u_l_354(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> u8>) };
t_357 = x_353.f_15.clone();
t_358 = k_std_array_any_f98cde7b_u(t_356, t_357);
t_359 = ((t_358) ^ (1u8));
if (t_359) != 0 {
t_360 = x_353.f_0.clone();
t_361 = x_353.f_1.clone();
t_362 = x_353.f_2.clone();
t_363 = x_353.f_3.clone();
t_364 = x_353.f_4.clone();
t_365 = x_353.f_5.clone();
t_366 = x_353.f_6.clone();
t_367 = x_353.f_7.clone();
t_368 = x_353.f_8.clone();
t_369 = x_353.f_9.clone();
t_370 = x_353.f_10.clone();
t_371 = x_353.f_11.clone();
t_372 = x_353.f_12.clone();
t_373 = x_353.f_13.clone();
t_374 = x_353.f_14.clone();
t_375 = x_353.f_15.clone();
t_376 = { let mut __t = t_375; let __v = v_29; __nm_push("strata.kernel.operations.Run.delete", &mut __t, __v); __t };
t_377 = x_353.f_16.clone();
r_395 = Tstrata_kernel_operations_Run { f_0: t_360, f_1: t_361, f_2: t_362, f_3: t_363, f_4: t_364, f_5: t_365, f_6: t_366, f_7: t_367, f_8: t_368, f_9: t_369, f_10: t_370, f_11: t_371, f_12: t_372, f_13: t_373, f_14: t_374, f_15: t_376, f_16: t_377 };
} else {
t_378 = x_353.f_0.clone();
t_379 = x_353.f_1.clone();
t_380 = x_353.f_2.clone();
t_381 = x_353.f_3.clone();
t_382 = x_353.f_4.clone();
t_383 = x_353.f_5.clone();
t_384 = x_353.f_6.clone();
t_385 = x_353.f_7.clone();
t_386 = x_353.f_8.clone();
t_387 = x_353.f_9.clone();
t_388 = x_353.f_10.clone();
t_389 = x_353.f_11.clone();
t_390 = x_353.f_12.clone();
t_391 = x_353.f_13.clone();
t_392 = x_353.f_14.clone();
t_393 = x_353.f_15.clone();
t_394 = x_353.f_16.clone();
r_395 = Tstrata_kernel_operations_Run { f_0: t_378, f_1: t_379, f_2: t_380, f_3: t_381, f_4: t_382, f_5: t_383, f_6: t_384, f_7: t_385, f_8: t_386, f_9: t_387, f_10: t_388, f_11: t_389, f_12: t_390, f_13: t_391, f_14: t_392, f_15: t_393, f_16: t_394 };
}
x_396 = r_395;
t_397 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
r_401 = Tstd_Tuple2_5c75fa23 { f_0: t_397, f_1: x_396 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_398 = __f0.clone();
t_399 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_398)) };
t_400 = t_224.f_1.clone();
r_401 = Tstd_Tuple2_5c75fa23 { f_0: t_399, f_1: t_400 };
}
_ => {
__nm_trap();
}
}
}
r_405 = r_401;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_402 = __f0.clone();
t_403 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_402)) };
t_404 = t_60.f_1.clone();
r_405 = Tstd_Tuple2_5c75fa23 { f_0: t_403, f_1: t_404 };
}
_ => {
__nm_trap();
}
}
}
r_406 = r_405;
}
_ => {
__nm_trap();
}
}
}
r_410 = r_406;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_407 = __f0.clone();
t_408 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_407)) };
t_409 = t_1.f_1.clone();
r_410 = Tstd_Tuple2_5c75fa23 { f_0: t_408, f_1: t_409 };
}
_ => {
__nm_trap();
}
}
}
r_414 = r_410;
}
__nm_Tstrata_types_Result_70d4b894::C1(__f0) => {
v_411 = __f0.clone();
t_412 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_411)) };
t_413 = t_1.f_1.clone();
r_414 = Tstd_Tuple2_5c75fa23 { f_0: t_412, f_1: t_413 };
}
_ => {
__nm_trap();
}
}
}
r_415 = r_414;
}
r_419 = r_415;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_416 = __f0.clone();
t_417 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_416)) };
t_418 = t_1.f_1.clone();
r_419 = Tstd_Tuple2_5c75fa23 { f_0: t_417, f_1: t_418 };
}
_ => {
__nm_trap();
}
}
}
return r_419;
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_l_172(mut cp_173: Tstrata_types_Value, mut a0: Tstrata_types_Value) -> u8 {
let mut t_174: u8 = 0u8;
t_174 = k_strata_types_Value_eq_f48447d0_u(a0, cp_173);
return ((t_174) ^ (1u8));
}

pub fn k_strata_kernel_operations_Run_delete_3da58a39_u_l_354(mut cp_355: Tstrata_types_RecordId, mut a0: Tstrata_types_RecordId) -> u8 {
return k_strata_types_RecordId_eq_5262f089_u(a0, cp_355);
}

pub fn k_strata_kernel_operations_Run_eval_edfa5f4e_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<str>, mut a2: Tstrata_types_Expr) -> Tstrata_types_Result_bfc7cff4 {
let mut t_0: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_1: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_2: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_3: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_4: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_5: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_6: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_7: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_8: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_9: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_10: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_11: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_12: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_13: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_14: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_15: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_16: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_17: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_29: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_30: Tstrata_types_Result_bfc7cff4 = Tstrata_types_Result_bfc7cff4::__nm_zero();
let mut r_31: Tstrata_types_Result_bfc7cff4 = Tstrata_types_Result_bfc7cff4::__nm_zero();
t_0 = a0.f_6.clone();
t_1 = a0.f_6.clone();
t_2 = a0.f_6.clone();
t_3 = a0.f_7.clone();
t_4 = a0.f_0.clone();
t_5 = t_4.f_3.clone();
t_6 = a0.f_0.clone();
t_7 = t_6.f_1.clone();
t_8 = a0.f_5.clone();
t_9 = k_strata_kernel_operations_Run_lookup_53ff18c6(a0.clone());
t_10 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(t_9)) };
x_11 = Tstrata_kernel_expr_Env { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: t_5, f_5: t_7, f_6: t_8, f_7: t_10 };
t_12 = k_strata_kernel_expr_eval_1a19cd7b_u(a2.clone(), x_11.clone());
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_13 = __f0.clone();
r_31 = Tstrata_types_Result_bfc7cff4 { v: Arc::new(__nm_Tstrata_types_Result_bfc7cff4::C0(v_13)) };
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_14 = __f0.clone();
t_15 = k_strata_kernel_rules_missing_error_4c4b271b_u(a2.clone(), x_11);
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_16 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
t_17 = a0.f_2.clone();
t_18 = t_17.f_0.clone();
t_19 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_18));
t_20 = __nm_cat(&*(t_19), &*(Arc::<str>::from(":")));
t_21 = __nm_cat(&*(t_20), &*(a1.clone()));
t_22 = __nm_cat(&*(a1), &*(Arc::<str>::from(": ")));
t_23 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(a2);
t_24 = __nm_cat(&*(t_22), &*(t_23));
t_25 = __nm_cat(&*(t_24), &*(Arc::<str>::from(": ")));
t_26 = k_strata_kernel_model_core_tenant_rule_lan_b91a9241(v_14);
t_27 = __nm_cat(&*(t_25), &*(t_26));
t_28 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0, t_16, t_21, t_27);
r_30 = Tstrata_types_Result_bfc7cff4 { v: Arc::new(__nm_Tstrata_types_Result_bfc7cff4::C1(t_28)) };
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_29 = __f0.clone();
r_30 = Tstrata_types_Result_bfc7cff4 { v: Arc::new(__nm_Tstrata_types_Result_bfc7cff4::C1(v_29)) };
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

pub fn k_strata_kernel_operations_Run_fail_4990a0c0_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Tstrata_types_ErrorKind, mut a2: Arc<str>, mut a3: Arc<str>) -> Tstrata_types_DomainError {
let mut t_0: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
t_0 = a0.f_12.clone();
return k_strata_kernel_operations_refusal_7ee76be5_u(t_0, a1, a2, a3);
}

pub fn k_strata_kernel_operations_Run_lookup_53ff18c6(mut a0: Tstrata_kernel_operations_Run) -> Tstrata_kernel_rules_Lookup {
let mut t_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_1: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
t_0 = a0.f_8.clone();
t_1 = a0.f_9.clone();
return Tstrata_kernel_rules_Lookup { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_operations_Run_mark_change_f9b53b60_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Tstrata_types_RecordId) -> Tstrata_kernel_operations_Run {
let mut t_2: Arc<dyn Fn(Tstrata_types_RecordId) -> u8> = (Arc::new(|_p0: Tstrata_types_RecordId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> u8>);
let mut t_3: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_8: Arc<dyn Fn(Tstrata_types_RecordId) -> u8> = (Arc::new(|_p0: Tstrata_types_RecordId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> u8>);
let mut t_9: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_14: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_15: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_16: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_19: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_20: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_21: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_22: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_23: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_25: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_26: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_27: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_31: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
t_2 = { let __c0 = a1.clone(); (Arc::new(move |_a0: Tstrata_types_RecordId| -> u8 { k_strata_kernel_operations_Run_mark_change_f9b53b60_u_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> u8>) };
t_3 = a0.f_13.clone();
t_4 = k_std_array_any_f98cde7b_u(t_2, t_3);
t_5 = ((t_4) ^ (1u8));
t_8 = { let __c0 = a1.clone(); (Arc::new(move |_a0: Tstrata_types_RecordId| -> u8 { k_strata_kernel_operations_Run_mark_change_f9b53b60_u_l_6(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> u8>) };
t_9 = a0.f_14.clone();
t_10 = k_std_array_any_f98cde7b_u(t_8, t_9);
t_11 = ((t_10) ^ (1u8));
t_12 = ((t_5) & (t_11));
if (t_12) != 0 {
t_13 = a0.f_0.clone();
t_14 = a0.f_1.clone();
t_15 = a0.f_2.clone();
t_16 = a0.f_3.clone();
t_17 = a0.f_4.clone();
t_18 = a0.f_5.clone();
t_19 = a0.f_6.clone();
t_20 = a0.f_7.clone();
t_21 = a0.f_8.clone();
t_22 = a0.f_9.clone();
t_23 = a0.f_10.clone();
t_24 = a0.f_11.clone();
t_25 = a0.f_12.clone();
t_26 = a0.f_13.clone();
t_27 = a0.f_14.clone();
t_28 = { let mut __t = t_27; let __v = a1; __nm_push("strata.kernel.operations.Run.mark_changed", &mut __t, __v); __t };
t_29 = a0.f_15.clone();
t_30 = a0.f_16.clone();
r_31 = Tstrata_kernel_operations_Run { f_0: t_13, f_1: t_14, f_2: t_15, f_3: t_16, f_4: t_17, f_5: t_18, f_6: t_19, f_7: t_20, f_8: t_21, f_9: t_22, f_10: t_23, f_11: t_24, f_12: t_25, f_13: t_26, f_14: t_28, f_15: t_29, f_16: t_30 };
} else {
r_31 = a0;
}
return r_31;
}

pub fn k_strata_kernel_operations_Run_mark_change_f9b53b60_u_l_0(mut cp_1: Tstrata_types_RecordId, mut a0: Tstrata_types_RecordId) -> u8 {
return k_strata_types_RecordId_eq_5262f089_u(a0, cp_1);
}

pub fn k_strata_kernel_operations_Run_mark_change_f9b53b60_u_l_6(mut cp_7: Tstrata_types_RecordId, mut a0: Tstrata_types_RecordId) -> u8 {
return k_strata_types_RecordId_eq_5262f089_u(a0, cp_7);
}

pub fn k_strata_kernel_operations_Run_posting_own_66ce7d56_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<str>, mut a2: Tstrata_types_TenantOperationPostingOwner) -> Tstrata_types_Result_3847f1f4 {
let mut t_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_1: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_2: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_3: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Tstrata_types_Result_bfc7cff4 = Tstrata_types_Result_bfc7cff4::__nm_zero();
let mut v_7: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_8: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_9: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_10: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Tstrata_types_Result_a974e693 = Tstrata_types_Result_a974e693::__nm_zero();
let mut v_24: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_25: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_26: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_27: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_28: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_40: Tstrata_types_Result_3847f1f4 = Tstrata_types_Result_3847f1f4::__nm_zero();
let mut r_41: Tstrata_types_Result_3847f1f4 = Tstrata_types_Result_3847f1f4::__nm_zero();
let mut v_42: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_43: Tstrata_types_Result_3847f1f4 = Tstrata_types_Result_3847f1f4::__nm_zero();
let mut r_44: Tstrata_types_Result_3847f1f4 = Tstrata_types_Result_3847f1f4::__nm_zero();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationPostingOwner::C0 => {
t_0 = a0.f_3.clone();
t_1 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C0(t_0)) };
r_44 = Tstrata_types_Result_3847f1f4 { v: Arc::new(__nm_Tstrata_types_Result_3847f1f4::C0(t_1)) };
}
__nm_Tstrata_types_TenantOperationPostingOwner::C1(__f0) => {
v_2 = __f0.clone();
t_3 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C1(v_2)) };
r_44 = Tstrata_types_Result_3847f1f4 { v: Arc::new(__nm_Tstrata_types_Result_3847f1f4::C0(t_3)) };
}
__nm_Tstrata_types_TenantOperationPostingOwner::C2(__f0) => {
v_4 = __f0.clone();
t_5 = __nm_cat(&*(a1.clone()), &*(Arc::<str>::from(".owner")));
t_6 = k_strata_kernel_operations_Run_eval_edfa5f4e_u(a0.clone(), t_5, v_4);
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bfc7cff4::C0(__f0) => {
v_7 = __f0.clone();
t_8 = k_strata_kernel_types_Value_as_str_0cf6370d(v_7.clone());
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_9 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_10 = a0.f_2.clone();
t_11 = t_10.f_0.clone();
t_12 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_11));
t_13 = __nm_cat(&*(t_12), &*(Arc::<str>::from(":")));
t_14 = __nm_cat(&*(t_13), &*(a1.clone()));
t_15 = __nm_cat(&*(t_14), &*(Arc::<str>::from(".owner")));
t_16 = __nm_cat(&*(Arc::<str>::from("the owner of step ")), &*(a1));
t_17 = __nm_cat(&*(t_16), &*(Arc::<str>::from(" is ")));
t_18 = k_strata_kernel_types_Value_kind_9a8444fc(v_7);
t_19 = __nm_cat(&*(t_17), &*(t_18));
t_20 = __nm_cat(&*(t_19), &*(Arc::<str>::from(" not a principal id")));
t_21 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0, t_9, t_15, t_20);
r_41 = Tstrata_types_Result_3847f1f4 { v: Arc::new(__nm_Tstrata_types_Result_3847f1f4::C1(t_21)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_22 = __f0.clone();
t_23 = k_strata_kernel_model_PrincipalId_new_005520f9(v_22.clone());
{ let __nm_s = t_23;
match &*__nm_s.v {
__nm_Tstrata_types_Result_a974e693::C0(__f0) => {
v_24 = __f0.clone();
t_25 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C0(v_24)) };
r_40 = Tstrata_types_Result_3847f1f4 { v: Arc::new(__nm_Tstrata_types_Result_3847f1f4::C0(t_25)) };
}
__nm_Tstrata_types_Result_a974e693::C1(__f0) => {
v_26 = __f0.clone();
t_27 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_28 = a0.f_2.clone();
t_29 = t_28.f_0.clone();
t_30 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_29));
t_31 = __nm_cat(&*(t_30), &*(Arc::<str>::from(":")));
t_32 = __nm_cat(&*(t_31), &*(a1.clone()));
t_33 = __nm_cat(&*(t_32), &*(Arc::<str>::from(".owner")));
t_34 = __nm_cat(&*(Arc::<str>::from("the owner of step ")), &*(a1));
t_35 = __nm_cat(&*(t_34), &*(Arc::<str>::from(", ")));
t_36 = k_strata_kernel_debug_str_366768f8(v_22);
t_37 = __nm_cat(&*(t_35), &*(t_36));
t_38 = __nm_cat(&*(t_37), &*(Arc::<str>::from(" is not a principal id")));
t_39 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0, t_27, t_33, t_38);
r_40 = Tstrata_types_Result_3847f1f4 { v: Arc::new(__nm_Tstrata_types_Result_3847f1f4::C1(t_39)) };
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
r_43 = r_41;
}
__nm_Tstrata_types_Result_bfc7cff4::C1(__f0) => {
v_42 = __f0.clone();
r_43 = Tstrata_types_Result_3847f1f4 { v: Arc::new(__nm_Tstrata_types_Result_3847f1f4::C1(v_42)) };
}
_ => {
__nm_trap();
}
}
}
r_44 = r_43;
}
_ => {
__nm_trap();
}
}
}
return r_44;
}

pub fn k_strata_kernel_operations_Run_posting_sco_c0767987_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<str>, mut a2: Tstd_Option_28e54c83) -> Tstrata_types_Result_3b9ac4ba {
let mut t_0: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut v_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Result_bfc7cff4 = Tstrata_types_Result_bfc7cff4::__nm_zero();
let mut v_4: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_5: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut v_6: u8 = 0u8;
let mut t_7: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_8: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_20: i64 = 0i64;
let mut t_21: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_22: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Tstrata_types_Result_58c12546 = Tstrata_types_Result_58c12546::__nm_zero();
let mut v_36: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_37: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut v_38: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_39: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_40: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_49: Tstrata_types_Result_3b9ac4ba = Tstrata_types_Result_3b9ac4ba::__nm_zero();
let mut v_50: i64 = 0i64;
let mut t_51: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_52: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_64: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_65: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_66: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_78: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_79: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_80: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_92: Tstrata_types_Result_3b9ac4ba = Tstrata_types_Result_3b9ac4ba::__nm_zero();
let mut v_93: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_94: Tstrata_types_Result_3b9ac4ba = Tstrata_types_Result_3b9ac4ba::__nm_zero();
let mut r_95: Tstrata_types_Result_3b9ac4ba = Tstrata_types_Result_3b9ac4ba::__nm_zero();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_0 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) };
r_95 = Tstrata_types_Result_3b9ac4ba { v: Arc::new(__nm_Tstrata_types_Result_3b9ac4ba::C0(t_0)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_1 = __f0.clone();
t_2 = __nm_cat(&*(a1.clone()), &*(Arc::<str>::from(".scope")));
t_3 = k_strata_kernel_operations_Run_eval_edfa5f4e_u(a0.clone(), t_2, v_1);
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bfc7cff4::C0(__f0) => {
v_4 = __f0.clone();
{ let __nm_s = v_4.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_5 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) };
r_92 = Tstrata_types_Result_3b9ac4ba { v: Arc::new(__nm_Tstrata_types_Result_3b9ac4ba::C0(t_5)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_6 = __f0.clone();
t_7 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_8 = a0.f_2.clone();
t_9 = t_8.f_0.clone();
t_10 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_9));
t_11 = __nm_cat(&*(t_10), &*(Arc::<str>::from(":")));
t_12 = __nm_cat(&*(t_11), &*(a1.clone()));
t_13 = __nm_cat(&*(t_12), &*(Arc::<str>::from(".scope")));
t_14 = __nm_cat(&*(Arc::<str>::from("the scope of step ")), &*(a1));
t_15 = __nm_cat(&*(t_14), &*(Arc::<str>::from(" is ")));
t_16 = k_strata_kernel_types_Value_kind_9a8444fc(v_4);
t_17 = __nm_cat(&*(t_15), &*(t_16));
t_18 = __nm_cat(&*(t_17), &*(Arc::<str>::from(", not text")));
t_19 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0, t_7, t_13, t_18);
r_92 = Tstrata_types_Result_3b9ac4ba { v: Arc::new(__nm_Tstrata_types_Result_3b9ac4ba::C1(t_19)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_20 = __f0.clone();
t_21 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_22 = a0.f_2.clone();
t_23 = t_22.f_0.clone();
t_24 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_23));
t_25 = __nm_cat(&*(t_24), &*(Arc::<str>::from(":")));
t_26 = __nm_cat(&*(t_25), &*(a1.clone()));
t_27 = __nm_cat(&*(t_26), &*(Arc::<str>::from(".scope")));
t_28 = __nm_cat(&*(Arc::<str>::from("the scope of step ")), &*(a1));
t_29 = __nm_cat(&*(t_28), &*(Arc::<str>::from(" is ")));
t_30 = k_strata_kernel_types_Value_kind_9a8444fc(v_4);
t_31 = __nm_cat(&*(t_29), &*(t_30));
t_32 = __nm_cat(&*(t_31), &*(Arc::<str>::from(", not text")));
t_33 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0, t_21, t_27, t_32);
r_92 = Tstrata_types_Result_3b9ac4ba { v: Arc::new(__nm_Tstrata_types_Result_3b9ac4ba::C1(t_33)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_34 = __f0.clone();
t_35 = k_strata_kernel_model_LedgerScope_new_ffa48cef(v_34);
{ let __nm_s = t_35;
match &*__nm_s.v {
__nm_Tstrata_types_Result_58c12546::C0(__f0) => {
v_36 = __f0.clone();
t_37 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C1(v_36)) };
r_49 = Tstrata_types_Result_3b9ac4ba { v: Arc::new(__nm_Tstrata_types_Result_3b9ac4ba::C0(t_37)) };
}
__nm_Tstrata_types_Result_58c12546::C1(__f0) => {
v_38 = __f0.clone();
t_39 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_40 = a0.f_2.clone();
t_41 = t_40.f_0.clone();
t_42 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_41));
t_43 = __nm_cat(&*(t_42), &*(Arc::<str>::from(":")));
t_44 = __nm_cat(&*(t_43), &*(a1.clone()));
t_45 = __nm_cat(&*(t_44), &*(Arc::<str>::from(".scope")));
t_46 = __nm_cat(&*(Arc::<str>::from("the scope of step ")), &*(a1));
t_47 = __nm_cat(&*(t_46), &*(Arc::<str>::from(" is longer than 128 characters")));
t_48 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0, t_39, t_45, t_47);
r_49 = Tstrata_types_Result_3b9ac4ba { v: Arc::new(__nm_Tstrata_types_Result_3b9ac4ba::C1(t_48)) };
}
_ => {
__nm_trap();
}
}
}
r_92 = r_49;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_50 = __f0.clone();
t_51 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_52 = a0.f_2.clone();
t_53 = t_52.f_0.clone();
t_54 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_53));
t_55 = __nm_cat(&*(t_54), &*(Arc::<str>::from(":")));
t_56 = __nm_cat(&*(t_55), &*(a1.clone()));
t_57 = __nm_cat(&*(t_56), &*(Arc::<str>::from(".scope")));
t_58 = __nm_cat(&*(Arc::<str>::from("the scope of step ")), &*(a1));
t_59 = __nm_cat(&*(t_58), &*(Arc::<str>::from(" is ")));
t_60 = k_strata_kernel_types_Value_kind_9a8444fc(v_4);
t_61 = __nm_cat(&*(t_59), &*(t_60));
t_62 = __nm_cat(&*(t_61), &*(Arc::<str>::from(", not text")));
t_63 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0, t_51, t_57, t_62);
r_92 = Tstrata_types_Result_3b9ac4ba { v: Arc::new(__nm_Tstrata_types_Result_3b9ac4ba::C1(t_63)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_64 = __f0.clone();
t_65 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_66 = a0.f_2.clone();
t_67 = t_66.f_0.clone();
t_68 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_67));
t_69 = __nm_cat(&*(t_68), &*(Arc::<str>::from(":")));
t_70 = __nm_cat(&*(t_69), &*(a1.clone()));
t_71 = __nm_cat(&*(t_70), &*(Arc::<str>::from(".scope")));
t_72 = __nm_cat(&*(Arc::<str>::from("the scope of step ")), &*(a1));
t_73 = __nm_cat(&*(t_72), &*(Arc::<str>::from(" is ")));
t_74 = k_strata_kernel_types_Value_kind_9a8444fc(v_4);
t_75 = __nm_cat(&*(t_73), &*(t_74));
t_76 = __nm_cat(&*(t_75), &*(Arc::<str>::from(", not text")));
t_77 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0, t_65, t_71, t_76);
r_92 = Tstrata_types_Result_3b9ac4ba { v: Arc::new(__nm_Tstrata_types_Result_3b9ac4ba::C1(t_77)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_78 = __f0.clone();
t_79 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_80 = a0.f_2.clone();
t_81 = t_80.f_0.clone();
t_82 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_81));
t_83 = __nm_cat(&*(t_82), &*(Arc::<str>::from(":")));
t_84 = __nm_cat(&*(t_83), &*(a1.clone()));
t_85 = __nm_cat(&*(t_84), &*(Arc::<str>::from(".scope")));
t_86 = __nm_cat(&*(Arc::<str>::from("the scope of step ")), &*(a1));
t_87 = __nm_cat(&*(t_86), &*(Arc::<str>::from(" is ")));
t_88 = k_strata_kernel_types_Value_kind_9a8444fc(v_4);
t_89 = __nm_cat(&*(t_87), &*(t_88));
t_90 = __nm_cat(&*(t_89), &*(Arc::<str>::from(", not text")));
t_91 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0, t_79, t_85, t_90);
r_92 = Tstrata_types_Result_3b9ac4ba { v: Arc::new(__nm_Tstrata_types_Result_3b9ac4ba::C1(t_91)) };
}
_ => {
__nm_trap();
}
}
}
r_94 = r_92;
}
__nm_Tstrata_types_Result_bfc7cff4::C1(__f0) => {
v_93 = __f0.clone();
r_94 = Tstrata_types_Result_3b9ac4ba { v: Arc::new(__nm_Tstrata_types_Result_3b9ac4ba::C1(v_93)) };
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
return r_95;
}

pub fn k_strata_kernel_operations_Run_power_90ef96ec_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Tstrata_types_Action, mut a2: Tstrata_types_ObjectTypeId) -> Tstd_Tuple2_5c75fa23 {
let mut t_0: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut x_1: Tstd_Tuple2_6f51de83 = Tstd_Tuple2_6f51de83::__nm_zero();
let mut x_2: Arc<Vec<Tstd_Tuple2_33a57399>> = Arc::new(Vec::new());
let mut t_11: Arc<dyn Fn(Tstd_Tuple2_33a57399) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_33a57399| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_33a57399) -> u8>);
let mut x_12: u8 = 0u8;
let mut t_13: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_14: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_24: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_25: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_26: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_27: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_28: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_29: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_32: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_33: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_34: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_35: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_36: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_37: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_38: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_39: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_40: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_41: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_42: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_43: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_44: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_54: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_55: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
t_0 = a0.f_1.clone();
x_1 = k_strata_kernel_definitions_operation_powe_04f6f68e(t_0);
x_2 = x_1.f_0.clone();
t_11 = { let __c0 = a1.clone(); let __c1 = a2.clone(); (Arc::new(move |_a0: Tstd_Tuple2_33a57399| -> u8 { k_strata_kernel_operations_Run_power_90ef96ec_u_l_3(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_33a57399) -> u8>) };
x_12 = k_std_array_any_91142356_u(t_11, x_2);
if (x_12) != 0 {
t_13 = a0.f_12.clone();
t_14 = a0.f_2.clone();
t_15 = t_14.f_0.clone();
t_16 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_15));
t_17 = __nm_cat(&*(t_16), &*(Arc::<str>::from(":power")));
t_18 = k_strata_kernel_debug_types_Action_c1269c7d(a1);
t_19 = __nm_cat(&*(t_18), &*(Arc::<str>::from(" on ")));
t_20 = a2.f_0.clone();
t_21 = __nm_cat(&*(t_19), &*(t_20));
t_22 = __nm_cat(&*(t_21), &*(Arc::<str>::from(", a power of the operation that its definer held")));
t_23 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_17, t_22);
x_24 = { let mut __t = t_13; let __v = t_23; __nm_push("strata.kernel.operations.Run.power", &mut __t, __v); __t };
t_25 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_26 = a0.f_0.clone();
t_27 = a0.f_1.clone();
t_28 = a0.f_2.clone();
t_29 = a0.f_3.clone();
t_30 = a0.f_4.clone();
t_31 = a0.f_5.clone();
t_32 = a0.f_6.clone();
t_33 = a0.f_7.clone();
t_34 = a0.f_8.clone();
t_35 = a0.f_9.clone();
t_36 = a0.f_10.clone();
t_37 = a0.f_11.clone();
t_38 = a0.f_13.clone();
t_39 = a0.f_14.clone();
t_40 = a0.f_15.clone();
t_41 = a0.f_16.clone();
t_42 = Tstrata_kernel_operations_Run { f_0: t_26, f_1: t_27, f_2: t_28, f_3: t_29, f_4: t_30, f_5: t_31, f_6: t_32, f_7: t_33, f_8: t_34, f_9: t_35, f_10: t_36, f_11: t_37, f_12: x_24, f_13: t_38, f_14: t_39, f_15: t_40, f_16: t_41 };
r_55 = Tstd_Tuple2_5c75fa23 { f_0: t_25, f_1: t_42 };
} else {
t_43 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_44 = a0.f_2.clone();
t_45 = t_44.f_0.clone();
t_46 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_45));
t_47 = __nm_cat(&*(t_46), &*(Arc::<str>::from(":power")));
t_48 = k_strata_kernel_debug_types_Action_c1269c7d(a1);
t_49 = __nm_cat(&*(Arc::<str>::from("the operation holds no power to ")), &*(t_48));
t_50 = __nm_cat(&*(t_49), &*(Arc::<str>::from(" ")));
t_51 = a2.f_0.clone();
t_52 = __nm_cat(&*(t_50), &*(t_51));
t_53 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0.clone(), t_43, t_47, t_52);
t_54 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_53)) };
r_55 = Tstd_Tuple2_5c75fa23 { f_0: t_54, f_1: a0 };
}
return r_55;
}

pub fn k_strata_kernel_operations_Run_power_90ef96ec_u_l_3(mut cp_5: Tstrata_types_Action, mut cp_8: Tstrata_types_ObjectTypeId, mut a0: Tstd_Tuple2_33a57399) -> u8 {
let mut t_4: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_6: u8 = 0u8;
let mut t_7: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_9: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_10: u8 = 0u8;
t_4 = a0.f_0.clone();
t_6 = k_strata_types_Action_eq_8bce0108_u(t_4, cp_5);
t_7 = a0.f_1.clone();
t_9 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(cp_8)) };
t_10 = k_strata_types_Resource_eq_ea274497_u(t_7, t_9);
return ((t_6) & (t_10));
}

pub fn k_strata_kernel_operations_Run_put_8238810d_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Tstrata_types_Record) -> Tstrata_kernel_operations_Run {
let mut t_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_1: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_2: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_3: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_4: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_7: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_8: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_9: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_14: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_15: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_16: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_17: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_19: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_20: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_21: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_22: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_23: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_24: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_25: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_26: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_27: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_28: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_29: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_30: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut t_31: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_32: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut v_33: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_34: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_36: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_37: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_38: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_39: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_40: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_41: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_42: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_43: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_44: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_45: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_46: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
t_0 = a0.f_8.clone();
t_1 = a0.f_0.clone();
t_2 = a0.f_1.clone();
t_3 = a0.f_2.clone();
t_4 = a0.f_3.clone();
t_5 = a0.f_4.clone();
t_6 = a0.f_5.clone();
t_7 = a0.f_6.clone();
t_8 = a0.f_7.clone();
t_9 = t_0.f_0.clone();
t_10 = t_0.f_1.clone();
t_11 = t_0.f_2.clone();
t_12 = t_0.f_3.clone();
t_13 = t_0.f_4.clone();
t_14 = t_0.f_5.clone();
t_15 = t_0.f_6.clone();
t_16 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_17 = t_0.f_7.clone();
t_18 = a1.f_1.clone();
t_19 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_20 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_21 = t_0.f_7.clone();
t_22 = a1.f_1.clone();
t_23 = k_std_map_empty_cca1c725();
t_24 = k_std_map_get_or_e41e729c_u(t_20, t_21, t_22, t_23);
t_25 = a1.f_0.clone();
t_26 = k_std_map_insert_7a9d6b06_u(t_19, t_24, t_25, a1.clone());
t_27 = k_std_map_insert_f262bfb6_u(t_16, t_17, t_18, t_26);
t_28 = t_0.f_8.clone();
t_29 = t_0.f_9.clone();
t_30 = t_0.f_10.clone();
t_31 = Tstrata_types_TenantState { f_0: t_9, f_1: t_10, f_2: t_11, f_3: t_12, f_4: t_13, f_5: t_14, f_6: t_15, f_7: t_27, f_8: t_28, f_9: t_29, f_10: t_30 };
t_32 = a0.f_9.clone();
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstrata_types_Coverage::C0 => {
r_39 = Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) };
}
__nm_Tstrata_types_Coverage::C1(__f0) => {
v_33 = __f0.clone();
t_34 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_35 = a1.f_1.clone();
t_36 = a1.f_0.clone();
t_37 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(t_35, t_36)) };
t_38 = k_std_set_insert_cc1161f9_u(t_34, v_33, t_37);
r_39 = Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C1(t_38)) };
}
_ => {
__nm_trap();
}
}
}
t_40 = a0.f_10.clone();
t_41 = a0.f_11.clone();
t_42 = a0.f_12.clone();
t_43 = a0.f_13.clone();
t_44 = a0.f_14.clone();
t_45 = a0.f_15.clone();
t_46 = a0.f_16.clone();
return Tstrata_kernel_operations_Run { f_0: t_1, f_1: t_2, f_2: t_3, f_3: t_4, f_4: t_5, f_5: t_6, f_6: t_7, f_7: t_8, f_8: t_31, f_9: r_39, f_10: t_40, f_11: t_41, f_12: t_42, f_13: t_43, f_14: t_44, f_15: t_45, f_16: t_46 };
}

pub fn k_strata_kernel_operations_Run_reference_t_44b88126_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<str>, mut a2: Tstrata_types_Expr) -> Tstrata_types_Result_e830d00b {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_Result_bfc7cff4 = Tstrata_types_Result_bfc7cff4::__nm_zero();
let mut v_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_3: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_4: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_16: u8 = 0u8;
let mut t_17: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_18: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_30: i64 = 0i64;
let mut t_31: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_32: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Big = Big::default();
let mut t_46: Big = Big::default();
let mut t_47: u8 = 0u8;
let mut t_48: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_49: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_61: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut v_62: i64 = 0i64;
let mut t_63: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_64: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_76: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_77: u64 = 0u64;
let mut t_78: Big = Big::default();
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut v_80: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_81: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_82: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_94: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut v_95: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_96: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
t_0 = __nm_cat(&*(a1.clone()), &*(Arc::<str>::from(".reference")));
t_1 = k_strata_kernel_operations_Run_eval_edfa5f4e_u(a0.clone(), t_0, a2);
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bfc7cff4::C0(__f0) => {
v_2 = __f0.clone();
{ let __nm_s = v_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_3 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_4 = a0.f_2.clone();
t_5 = t_4.f_0.clone();
t_6 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_5));
t_7 = __nm_cat(&*(t_6), &*(Arc::<str>::from(":")));
t_8 = __nm_cat(&*(t_7), &*(a1.clone()));
t_9 = __nm_cat(&*(t_8), &*(Arc::<str>::from(".reference")));
t_10 = __nm_cat(&*(Arc::<str>::from("the reference of step ")), &*(a1));
t_11 = __nm_cat(&*(t_10), &*(Arc::<str>::from(" is ")));
t_12 = k_strata_kernel_types_Value_kind_9a8444fc(v_2);
t_13 = __nm_cat(&*(t_11), &*(t_12));
t_14 = __nm_cat(&*(t_13), &*(Arc::<str>::from(", not a record or text")));
t_15 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0, t_3, t_9, t_14);
r_94 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_15)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_16 = __f0.clone();
t_17 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_18 = a0.f_2.clone();
t_19 = t_18.f_0.clone();
t_20 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_19));
t_21 = __nm_cat(&*(t_20), &*(Arc::<str>::from(":")));
t_22 = __nm_cat(&*(t_21), &*(a1.clone()));
t_23 = __nm_cat(&*(t_22), &*(Arc::<str>::from(".reference")));
t_24 = __nm_cat(&*(Arc::<str>::from("the reference of step ")), &*(a1));
t_25 = __nm_cat(&*(t_24), &*(Arc::<str>::from(" is ")));
t_26 = k_strata_kernel_types_Value_kind_9a8444fc(v_2);
t_27 = __nm_cat(&*(t_25), &*(t_26));
t_28 = __nm_cat(&*(t_27), &*(Arc::<str>::from(", not a record or text")));
t_29 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0, t_17, t_23, t_28);
r_94 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_29)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_30 = __f0.clone();
t_31 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_32 = a0.f_2.clone();
t_33 = t_32.f_0.clone();
t_34 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_33));
t_35 = __nm_cat(&*(t_34), &*(Arc::<str>::from(":")));
t_36 = __nm_cat(&*(t_35), &*(a1.clone()));
t_37 = __nm_cat(&*(t_36), &*(Arc::<str>::from(".reference")));
t_38 = __nm_cat(&*(Arc::<str>::from("the reference of step ")), &*(a1));
t_39 = __nm_cat(&*(t_38), &*(Arc::<str>::from(" is ")));
t_40 = k_strata_kernel_types_Value_kind_9a8444fc(v_2);
t_41 = __nm_cat(&*(t_39), &*(t_40));
t_42 = __nm_cat(&*(t_41), &*(Arc::<str>::from(", not a record or text")));
t_43 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0, t_31, t_37, t_42);
r_94 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_43)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_44 = __f0.clone();
t_45 = Big::S(0i64);
t_46 = __nm_bofu(((__nm_sblen(&*(v_44.clone()))) as u128));
t_47 = __nm_blt(t_45, t_46);
if (t_47) != 0 {
r_61 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(v_44)) };
} else {
t_48 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_49 = a0.f_2.clone();
t_50 = t_49.f_0.clone();
t_51 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_50));
t_52 = __nm_cat(&*(t_51), &*(Arc::<str>::from(":")));
t_53 = __nm_cat(&*(t_52), &*(a1.clone()));
t_54 = __nm_cat(&*(t_53), &*(Arc::<str>::from(".reference")));
t_55 = __nm_cat(&*(Arc::<str>::from("the reference of step ")), &*(a1));
t_56 = __nm_cat(&*(t_55), &*(Arc::<str>::from(" is ")));
t_57 = k_strata_kernel_types_Value_kind_9a8444fc(v_2);
t_58 = __nm_cat(&*(t_56), &*(t_57));
t_59 = __nm_cat(&*(t_58), &*(Arc::<str>::from(", not a record or text")));
t_60 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0, t_48, t_54, t_59);
r_61 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_60)) };
}
r_94 = r_61;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_62 = __f0.clone();
t_63 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_64 = a0.f_2.clone();
t_65 = t_64.f_0.clone();
t_66 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_65));
t_67 = __nm_cat(&*(t_66), &*(Arc::<str>::from(":")));
t_68 = __nm_cat(&*(t_67), &*(a1.clone()));
t_69 = __nm_cat(&*(t_68), &*(Arc::<str>::from(".reference")));
t_70 = __nm_cat(&*(Arc::<str>::from("the reference of step ")), &*(a1));
t_71 = __nm_cat(&*(t_70), &*(Arc::<str>::from(" is ")));
t_72 = k_strata_kernel_types_Value_kind_9a8444fc(v_2);
t_73 = __nm_cat(&*(t_71), &*(t_72));
t_74 = __nm_cat(&*(t_73), &*(Arc::<str>::from(", not a record or text")));
t_75 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0, t_63, t_69, t_74);
r_94 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_75)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_76 = __f0.clone();
t_77 = v_76.f_0.clone();
t_78 = __nm_bofu(((t_77) as u128));
t_79 = __nm_bdec(t_78);
r_94 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(t_79)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_80 = __f0.clone();
t_81 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_82 = a0.f_2.clone();
t_83 = t_82.f_0.clone();
t_84 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_83));
t_85 = __nm_cat(&*(t_84), &*(Arc::<str>::from(":")));
t_86 = __nm_cat(&*(t_85), &*(a1.clone()));
t_87 = __nm_cat(&*(t_86), &*(Arc::<str>::from(".reference")));
t_88 = __nm_cat(&*(Arc::<str>::from("the reference of step ")), &*(a1));
t_89 = __nm_cat(&*(t_88), &*(Arc::<str>::from(" is ")));
t_90 = k_strata_kernel_types_Value_kind_9a8444fc(v_2);
t_91 = __nm_cat(&*(t_89), &*(t_90));
t_92 = __nm_cat(&*(t_91), &*(Arc::<str>::from(", not a record or text")));
t_93 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0, t_81, t_87, t_92);
r_94 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_93)) };
}
_ => {
__nm_trap();
}
}
}
r_96 = r_94;
}
__nm_Tstrata_types_Result_bfc7cff4::C1(__f0) => {
v_95 = __f0.clone();
r_96 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(v_95)) };
}
_ => {
__nm_trap();
}
}
}
return r_96;
}

pub fn k_strata_kernel_operations_Run_target_c1d0b2cc_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<str>, mut a2: Tstrata_types_Expr) -> Tstrata_types_Result_70d4b894 {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_Result_bfc7cff4 = Tstrata_types_Result_bfc7cff4::__nm_zero();
let mut v_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_3: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_4: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_16: u8 = 0u8;
let mut t_17: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_18: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_30: i64 = 0i64;
let mut t_31: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_32: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_46: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_58: i64 = 0i64;
let mut t_59: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_60: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_72: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_73: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_74: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_75: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_87: Tstrata_types_Result_70d4b894 = Tstrata_types_Result_70d4b894::__nm_zero();
let mut v_88: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_89: Tstrata_types_Result_70d4b894 = Tstrata_types_Result_70d4b894::__nm_zero();
t_0 = __nm_cat(&*(a1.clone()), &*(Arc::<str>::from(".record")));
t_1 = k_strata_kernel_operations_Run_eval_edfa5f4e_u(a0.clone(), t_0, a2);
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bfc7cff4::C0(__f0) => {
v_2 = __f0.clone();
{ let __nm_s = v_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_3 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_4 = a0.f_2.clone();
t_5 = t_4.f_0.clone();
t_6 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_5));
t_7 = __nm_cat(&*(t_6), &*(Arc::<str>::from(":")));
t_8 = __nm_cat(&*(t_7), &*(a1.clone()));
t_9 = __nm_cat(&*(t_8), &*(Arc::<str>::from(".record")));
t_10 = __nm_cat(&*(Arc::<str>::from("the record of step ")), &*(a1));
t_11 = __nm_cat(&*(t_10), &*(Arc::<str>::from(" is ")));
t_12 = k_strata_kernel_types_Value_kind_9a8444fc(v_2);
t_13 = __nm_cat(&*(t_11), &*(t_12));
t_14 = __nm_cat(&*(t_13), &*(Arc::<str>::from(", not a reference")));
t_15 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0, t_3, t_9, t_14);
r_87 = Tstrata_types_Result_70d4b894 { v: Arc::new(__nm_Tstrata_types_Result_70d4b894::C1(t_15)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_16 = __f0.clone();
t_17 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_18 = a0.f_2.clone();
t_19 = t_18.f_0.clone();
t_20 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_19));
t_21 = __nm_cat(&*(t_20), &*(Arc::<str>::from(":")));
t_22 = __nm_cat(&*(t_21), &*(a1.clone()));
t_23 = __nm_cat(&*(t_22), &*(Arc::<str>::from(".record")));
t_24 = __nm_cat(&*(Arc::<str>::from("the record of step ")), &*(a1));
t_25 = __nm_cat(&*(t_24), &*(Arc::<str>::from(" is ")));
t_26 = k_strata_kernel_types_Value_kind_9a8444fc(v_2);
t_27 = __nm_cat(&*(t_25), &*(t_26));
t_28 = __nm_cat(&*(t_27), &*(Arc::<str>::from(", not a reference")));
t_29 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0, t_17, t_23, t_28);
r_87 = Tstrata_types_Result_70d4b894 { v: Arc::new(__nm_Tstrata_types_Result_70d4b894::C1(t_29)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_30 = __f0.clone();
t_31 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_32 = a0.f_2.clone();
t_33 = t_32.f_0.clone();
t_34 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_33));
t_35 = __nm_cat(&*(t_34), &*(Arc::<str>::from(":")));
t_36 = __nm_cat(&*(t_35), &*(a1.clone()));
t_37 = __nm_cat(&*(t_36), &*(Arc::<str>::from(".record")));
t_38 = __nm_cat(&*(Arc::<str>::from("the record of step ")), &*(a1));
t_39 = __nm_cat(&*(t_38), &*(Arc::<str>::from(" is ")));
t_40 = k_strata_kernel_types_Value_kind_9a8444fc(v_2);
t_41 = __nm_cat(&*(t_39), &*(t_40));
t_42 = __nm_cat(&*(t_41), &*(Arc::<str>::from(", not a reference")));
t_43 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0, t_31, t_37, t_42);
r_87 = Tstrata_types_Result_70d4b894 { v: Arc::new(__nm_Tstrata_types_Result_70d4b894::C1(t_43)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_44 = __f0.clone();
t_45 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_46 = a0.f_2.clone();
t_47 = t_46.f_0.clone();
t_48 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_47));
t_49 = __nm_cat(&*(t_48), &*(Arc::<str>::from(":")));
t_50 = __nm_cat(&*(t_49), &*(a1.clone()));
t_51 = __nm_cat(&*(t_50), &*(Arc::<str>::from(".record")));
t_52 = __nm_cat(&*(Arc::<str>::from("the record of step ")), &*(a1));
t_53 = __nm_cat(&*(t_52), &*(Arc::<str>::from(" is ")));
t_54 = k_strata_kernel_types_Value_kind_9a8444fc(v_2);
t_55 = __nm_cat(&*(t_53), &*(t_54));
t_56 = __nm_cat(&*(t_55), &*(Arc::<str>::from(", not a reference")));
t_57 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0, t_45, t_51, t_56);
r_87 = Tstrata_types_Result_70d4b894 { v: Arc::new(__nm_Tstrata_types_Result_70d4b894::C1(t_57)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_58 = __f0.clone();
t_59 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_60 = a0.f_2.clone();
t_61 = t_60.f_0.clone();
t_62 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_61));
t_63 = __nm_cat(&*(t_62), &*(Arc::<str>::from(":")));
t_64 = __nm_cat(&*(t_63), &*(a1.clone()));
t_65 = __nm_cat(&*(t_64), &*(Arc::<str>::from(".record")));
t_66 = __nm_cat(&*(Arc::<str>::from("the record of step ")), &*(a1));
t_67 = __nm_cat(&*(t_66), &*(Arc::<str>::from(" is ")));
t_68 = k_strata_kernel_types_Value_kind_9a8444fc(v_2);
t_69 = __nm_cat(&*(t_67), &*(t_68));
t_70 = __nm_cat(&*(t_69), &*(Arc::<str>::from(", not a reference")));
t_71 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0, t_59, t_65, t_70);
r_87 = Tstrata_types_Result_70d4b894 { v: Arc::new(__nm_Tstrata_types_Result_70d4b894::C1(t_71)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_72 = __f0.clone();
r_87 = Tstrata_types_Result_70d4b894 { v: Arc::new(__nm_Tstrata_types_Result_70d4b894::C0(v_72)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_73 = __f0.clone();
t_74 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_75 = a0.f_2.clone();
t_76 = t_75.f_0.clone();
t_77 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_76));
t_78 = __nm_cat(&*(t_77), &*(Arc::<str>::from(":")));
t_79 = __nm_cat(&*(t_78), &*(a1.clone()));
t_80 = __nm_cat(&*(t_79), &*(Arc::<str>::from(".record")));
t_81 = __nm_cat(&*(Arc::<str>::from("the record of step ")), &*(a1));
t_82 = __nm_cat(&*(t_81), &*(Arc::<str>::from(" is ")));
t_83 = k_strata_kernel_types_Value_kind_9a8444fc(v_2);
t_84 = __nm_cat(&*(t_82), &*(t_83));
t_85 = __nm_cat(&*(t_84), &*(Arc::<str>::from(", not a reference")));
t_86 = k_strata_kernel_operations_Run_fail_4990a0c0_u(a0, t_74, t_80, t_85);
r_87 = Tstrata_types_Result_70d4b894 { v: Arc::new(__nm_Tstrata_types_Result_70d4b894::C1(t_86)) };
}
_ => {
__nm_trap();
}
}
}
r_89 = r_87;
}
__nm_Tstrata_types_Result_bfc7cff4::C1(__f0) => {
v_88 = __f0.clone();
r_89 = Tstrata_types_Result_70d4b894 { v: Arc::new(__nm_Tstrata_types_Result_70d4b894::C1(v_88)) };
}
_ => {
__nm_trap();
}
}
}
return r_89;
}

pub fn k_strata_kernel_operations_Run_update_52cb69fd_u(mut a0: Tstrata_kernel_operations_Run, mut a1: Arc<str>, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_Expr, mut a4: Tstd_Map_43abfc77) -> Tstd_Tuple2_5c75fa23 {
let mut t_0: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_1: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut t_2: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_3: u8 = 0u8;
let mut t_4: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_5: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_6: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_7: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_8: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_9: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_10: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_11: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_12: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_13: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_21: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_22: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut v_23: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_24: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_25: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut x_26: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_27: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_28: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut x_29: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_30: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_31: Tstrata_types_Result_70d4b894 = Tstrata_types_Result_70d4b894::__nm_zero();
let mut v_32: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_33: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_34: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_35: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_36: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_37: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_38: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_39: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_40: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: u64 = 0u64;
let mut t_50: Big = Big::default();
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_54: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_55: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut v_56: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_57: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_58: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_59: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut t_60: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut t_61: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_62: u64 = 0u64;
let mut t_63: u64 = 0u64;
let mut v_65: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_66: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_72: Tstrata_types_Result_bfc7cff4 = Tstrata_types_Result_bfc7cff4::__nm_zero();
let mut v_73: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_74: u8 = 0u8;
let mut t_75: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_76: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_77: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_78: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_79: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_80: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut r_81: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut v_82: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_83: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut v_84: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_85: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut v_86: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_87: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_88: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_89: u64 = 0u64;
let mut t_90: u64 = 0u64;
let mut t_91: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_92: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_93: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_94: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut t_95: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_96: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_97: Tstd_Tuple3_7bf338f9 = Tstd_Tuple3_7bf338f9::__nm_zero();
let mut t_98: Tstd_Tuple3_7bf338f9 = Tstd_Tuple3_7bf338f9::__nm_zero();
let mut t_99: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_100: u64 = 0u64;
let mut t_101: u64 = 0u64;
let mut t_103: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_104: u8 = 0u8;
let mut t_105: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_106: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_107: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_108: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_109: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_110: u8 = 0u8;
let mut t_111: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_112: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_113: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_114: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut t_115: Tstd_Option_f2911ac7 = Tstd_Option_f2911ac7::__nm_zero();
let mut t_116: Tstd_Option_f2911ac7 = Tstd_Option_f2911ac7::__nm_zero();
let mut t_117: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_118: u64 = 0u64;
let mut t_119: u64 = 0u64;
let mut t_121: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>);
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_124: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_125: u8 = 0u8;
let mut t_126: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>);
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_129: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_130: u8 = 0u8;
let mut t_131: u8 = 0u8;
let mut r_132: Tstd_Option_f2911ac7 = Tstd_Option_f2911ac7::__nm_zero();
let mut v_133: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut r_134: Tstd_Option_f2911ac7 = Tstd_Option_f2911ac7::__nm_zero();
let mut t_135: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_136: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_137: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_138: Arc<str> = Arc::<str>::from("");
let mut t_139: Arc<str> = Arc::<str>::from("");
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut t_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Arc<str> = Arc::<str>::from("");
let mut t_143: Arc<str> = Arc::<str>::from("");
let mut t_144: Arc<str> = Arc::<str>::from("");
let mut t_145: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_146: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_147: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_148: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_149: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_150: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_151: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_152: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_153: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_154: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_155: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_156: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_157: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_158: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_159: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_160: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_161: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_162: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_163: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_164: Tstrata_types_Result_b424fc29 = Tstrata_types_Result_b424fc29::__nm_zero();
let mut t_165: Tstrata_types_Result_b424fc29 = Tstrata_types_Result_b424fc29::__nm_zero();
let mut t_166: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_167: u64 = 0u64;
let mut t_168: u64 = 0u64;
let mut v_170: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_171: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_172: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_173: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_174: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_175: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_176: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut v_177: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_178: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_179: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_180: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_181: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_182: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_183: Arc<str> = Arc::<str>::from("");
let mut t_184: Arc<str> = Arc::<str>::from("");
let mut t_185: Arc<str> = Arc::<str>::from("");
let mut t_186: Arc<str> = Arc::<str>::from("");
let mut t_187: Arc<str> = Arc::<str>::from("");
let mut t_188: Arc<str> = Arc::<str>::from("");
let mut t_189: Arc<str> = Arc::<str>::from("");
let mut t_190: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_191: Arc<str> = Arc::<str>::from("");
let mut t_192: Arc<str> = Arc::<str>::from("");
let mut t_193: Arc<str> = Arc::<str>::from("");
let mut t_194: Arc<str> = Arc::<str>::from("");
let mut t_195: Arc<str> = Arc::<str>::from("");
let mut t_196: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_197: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_198: Tstrata_types_Result_b424fc29 = Tstrata_types_Result_b424fc29::__nm_zero();
let mut r_199: Tstrata_types_Result_b424fc29 = Tstrata_types_Result_b424fc29::__nm_zero();
let mut v_200: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_201: Tstrata_types_Result_b424fc29 = Tstrata_types_Result_b424fc29::__nm_zero();
let mut v_202: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_203: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_204: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_205: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_206: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_207: u64 = 0u64;
let mut t_208: u64 = 0u64;
let mut t_210: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_211: u8 = 0u8;
let mut t_212: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_213: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_214: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_215: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_216: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_217: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_218: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_219: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_220: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_221: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_222: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_223: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_224: u64 = 0u64;
let mut t_225: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_226: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_227: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_228: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_229: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_230: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_231: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_232: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_233: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_234: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_235: Arc<str> = Arc::<str>::from("");
let mut t_236: Arc<str> = Arc::<str>::from("");
let mut t_237: Arc<str> = Arc::<str>::from("");
let mut t_238: Arc<str> = Arc::<str>::from("");
let mut t_239: Arc<str> = Arc::<str>::from("");
let mut t_240: Arc<str> = Arc::<str>::from("");
let mut t_241: Arc<str> = Arc::<str>::from("");
let mut t_242: Arc<str> = Arc::<str>::from("");
let mut t_243: Arc<str> = Arc::<str>::from("");
let mut t_244: Arc<str> = Arc::<str>::from("");
let mut t_245: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_246: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_247: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_248: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_249: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_250: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_251: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_252: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_253: Tstd_Tuple3_7bf338f9 = Tstd_Tuple3_7bf338f9::__nm_zero();
let mut r_254: Tstd_Tuple3_7bf338f9 = Tstd_Tuple3_7bf338f9::__nm_zero();
let mut r_255: Tstd_Tuple3_7bf338f9 = Tstd_Tuple3_7bf338f9::__nm_zero();
let mut v_256: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_257: Tstd_Tuple3_7bf338f9 = Tstd_Tuple3_7bf338f9::__nm_zero();
let mut t_258: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_259: u8 = 0u8;
let mut t_260: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_261: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_262: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_263: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_264: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_265: u64 = 0u64;
let mut t_266: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_267: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_268: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_269: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_270: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_271: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_272: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_273: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_274: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_275: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_276: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_277: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_278: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_279: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_280: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_281: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_282: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_283: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut t_284: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_285: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_286: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_287: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_288: u8 = 0u8;
let mut x_289: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_290: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_291: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_292: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut x_293: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_294: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_295: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut t_296: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_297: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut x_298: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut x_299: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut t_300: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_301: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_302: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_303: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_304: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_305: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_306: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut r_307: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_308: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_309: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_310: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut r_311: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_312: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_313: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_314: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut r_315: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut r_316: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_317: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_318: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_319: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut r_320: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_321: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_322: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_323: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut r_324: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut r_325: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
let mut v_326: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_327: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_328: Tstrata_kernel_operations_Run = Tstrata_kernel_operations_Run::__nm_zero();
let mut r_329: Tstd_Tuple2_5c75fa23 = Tstd_Tuple2_5c75fa23::__nm_zero();
t_0 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C2) };
t_1 = k_strata_kernel_operations_Run_power_90ef96ec_u(a0, t_0, a2.clone());
t_2 = t_1.f_0.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_3 = __f0.clone();
t_4 = t_1.f_1.clone();
t_5 = t_4.f_8.clone();
x_6 = t_5.f_5.clone();
x_7 = x_6.f_1.clone();
t_8 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_9 = k_std_map_get_72d7be2b_u(t_8, x_7, a2.clone());
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_10 = t_1.f_1.clone();
t_11 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
t_12 = t_1.f_1.clone();
t_13 = t_12.f_2.clone();
t_14 = t_13.f_0.clone();
t_15 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_14));
t_16 = __nm_cat(&*(t_15), &*(Arc::<str>::from(":")));
t_17 = __nm_cat(&*(t_16), &*(a1));
t_18 = a2.f_0.clone();
t_19 = __nm_cat(&*(Arc::<str>::from("no object type ")), &*(t_18));
t_20 = k_strata_kernel_operations_Run_fail_4990a0c0_u(t_10, t_11, t_17, t_19);
t_21 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_20)) };
t_22 = t_1.f_1.clone();
r_325 = Tstd_Tuple2_5c75fa23 { f_0: t_21, f_1: t_22 };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_23 = __f0.clone();
t_24 = t_1.f_1.clone();
t_25 = t_24.f_0.clone();
x_26 = t_25.f_3.clone();
t_27 = t_1.f_1.clone();
t_28 = t_27.f_0.clone();
x_29 = t_28.f_1.clone();
t_30 = t_1.f_1.clone();
t_31 = k_strata_kernel_operations_Run_target_c1d0b2cc_u(t_30, a1.clone(), a3);
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstrata_types_Result_70d4b894::C0(__f0) => {
v_32 = __f0.clone();
t_33 = t_1.f_1.clone();
t_34 = k_strata_kernel_operations_Run_lookup_53ff18c6(t_33);
t_35 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(t_34, a2.clone(), v_32.clone());
{ let __nm_s = t_35;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_36 = __f0.clone();
{ let __nm_s = v_36;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_37 = t_1.f_1.clone();
t_38 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_39 = t_1.f_1.clone();
t_40 = t_39.f_2.clone();
t_41 = t_40.f_0.clone();
t_42 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_41));
t_43 = __nm_cat(&*(t_42), &*(Arc::<str>::from(":")));
t_44 = __nm_cat(&*(t_43), &*(a1));
t_45 = __nm_cat(&*(t_44), &*(Arc::<str>::from(".record")));
t_46 = a2.f_0.clone();
t_47 = __nm_cat(&*(Arc::<str>::from("no ")), &*(t_46));
t_48 = __nm_cat(&*(t_47), &*(Arc::<str>::from(" ")));
t_49 = v_32.f_0.clone();
t_50 = __nm_bofu(((t_49) as u128));
t_51 = __nm_bdec(t_50);
t_52 = __nm_cat(&*(t_48), &*(t_51));
t_53 = k_strata_kernel_operations_Run_fail_4990a0c0_u(t_37, t_38, t_45, t_52);
t_54 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_53)) };
t_55 = t_1.f_1.clone();
r_316 = Tstd_Tuple2_5c75fa23 { f_0: t_54, f_1: t_55 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_56 = __f0.clone();
t_57 = k_std_map_entries_72a575c4(a4);
t_58 = v_56.f_6.clone();
t_59 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C0(t_58)) };
t_60 = t_59;
t_62 = 0u64;
t_63 = (t_57.len() as u64);
'l_L_64: loop {
__nm_tick("strata.kernel.operations.Run.update");
if ((((t_62) >= (t_63)) as u8)) != 0 {
break 'l_L_64;
} else {
}
t_61 = t_57[__nm_ix(t_62)].clone();
{ let __nm_s = t_60.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_9baf6166::C0(__f0) => {
v_65 = __f0.clone();
t_66 = t_1.f_1.clone();
t_67 = __nm_cat(&*(a1.clone()), &*(Arc::<str>::from(".")));
t_68 = t_61.f_0.clone();
t_69 = t_68.f_0.clone();
t_70 = __nm_cat(&*(t_67), &*(t_69));
t_71 = t_61.f_1.clone();
t_72 = k_strata_kernel_operations_Run_eval_edfa5f4e_u(t_66, t_70, t_71);
{ let __nm_s = t_72;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bfc7cff4::C0(__f0) => {
v_73 = __f0.clone();
t_74 = k_strata_kernel_types_Value_is_null_1f043704(v_73.clone());
if (t_74) != 0 {
t_75 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_76 = t_61.f_0.clone();
t_77 = k_std_map_remove_2e3a8cee_u(t_75, v_65, t_76);
r_81 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C0(t_77)) };
} else {
t_78 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_79 = t_61.f_0.clone();
t_80 = k_std_map_insert_a112722b_u(t_78, v_65, t_79, v_73);
r_81 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C0(t_80)) };
}
r_83 = r_81;
}
__nm_Tstrata_types_Result_bfc7cff4::C1(__f0) => {
v_82 = __f0.clone();
r_83 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C1(v_82)) };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_83;
}
__nm_Tstrata_types_Result_9baf6166::C1(__f0) => {
v_84 = __f0.clone();
r_85 = t_60;
}
_ => {
__nm_trap();
}
}
}
t_60 = r_85;
t_62 = (t_62).wrapping_add(1u64);
}
{ let __nm_s = t_60;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9baf6166::C0(__f0) => {
v_86 = __f0.clone();
t_87 = v_56.f_0.clone();
t_88 = v_56.f_1.clone();
t_89 = v_56.f_2.clone();
t_90 = (t_89).wrapping_add(1u64);
t_91 = v_56.f_3.clone();
t_92 = v_56.f_4.clone();
x_93 = Tstrata_types_Record { f_0: t_87, f_1: t_88, f_2: t_90, f_3: t_91, f_4: t_92, f_5: x_26.clone(), f_6: v_86 };
t_94 = k_strata_kernel_schema_TenantSchema_workfl_9b00cdb7_u(x_6.clone(), a2);
t_95 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_96 = t_1.f_1.clone();
t_97 = Tstd_Tuple3_7bf338f9 { f_0: t_95, f_1: t_96, f_2: x_93 };
t_98 = t_97;
t_100 = 0u64;
t_101 = (t_94.len() as u64);
'l_L_102: loop {
__nm_tick("strata.kernel.operations.Run.update");
if ((((t_100) >= (t_101)) as u8)) != 0 {
break 'l_L_102;
} else {
}
t_99 = t_94[__nm_ix(t_100)].clone();
t_103 = t_98.f_0.clone();
{ let __nm_s = t_103;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_104 = __f0.clone();
t_105 = t_99.f_2.clone();
x_106 = k_strata_kernel_state_Record_get_4ef205d7_u(v_56.clone(), t_105);
t_107 = t_98.f_2.clone();
t_108 = t_99.f_2.clone();
x_109 = k_strata_kernel_state_Record_get_4ef205d7_u(t_107, t_108);
t_110 = k_strata_types_Value_eq_f48447d0_u(x_106.clone(), x_109.clone());
if (t_110) != 0 {
t_111 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_112 = t_98.f_1.clone();
t_113 = t_98.f_2.clone();
r_255 = Tstd_Tuple3_7bf338f9 { f_0: t_111, f_1: t_112, f_2: t_113 };
} else {
t_114 = t_99.f_4.clone();
t_115 = Tstd_Option_f2911ac7 { v: Arc::new(__nm_Tstd_Option_f2911ac7::C0) };
t_116 = t_115;
t_118 = 0u64;
t_119 = (t_114.len() as u64);
'l_L_120: loop {
__nm_tick("strata.kernel.operations.Run.update");
if ((((t_118) >= (t_119)) as u8)) != 0 {
break 'l_L_120;
} else {
}
t_117 = t_114[__nm_ix(t_118)].clone();
{ let __nm_s = t_116.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2911ac7::C0 => {
t_121 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>) };
t_122 = t_117.f_1.clone();
t_123 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_122)) };
t_124 = k_strata_kernel_types_Value_as_str_0cf6370d(x_106.clone());
t_125 = k_std_Option_eq_63c8ca36_u(t_121, t_123, t_124);
t_126 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>) };
t_127 = t_117.f_2.clone();
t_128 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_127)) };
t_129 = k_strata_kernel_types_Value_as_str_0cf6370d(x_109.clone());
t_130 = k_std_Option_eq_63c8ca36_u(t_126, t_128, t_129);
t_131 = ((t_125) & (t_130));
if (t_131) != 0 {
r_132 = Tstd_Option_f2911ac7 { v: Arc::new(__nm_Tstd_Option_f2911ac7::C1(t_117)) };
} else {
r_132 = Tstd_Option_f2911ac7 { v: Arc::new(__nm_Tstd_Option_f2911ac7::C0) };
}
r_134 = r_132;
}
__nm_Tstd_Option_f2911ac7::C1(__f0) => {
v_133 = __f0.clone();
r_134 = t_116;
}
_ => {
__nm_trap();
}
}
}
t_116 = r_134;
t_118 = (t_118).wrapping_add(1u64);
}
{ let __nm_s = t_116;
match &*__nm_s.v {
__nm_Tstd_Option_f2911ac7::C0 => {
t_135 = t_98.f_1.clone();
t_136 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C15) };
t_137 = t_99.f_0.clone();
t_138 = t_137.f_0.clone();
t_139 = __nm_cat(&*(Arc::<str>::from("workflow:")), &*(t_138));
t_140 = k_strata_kernel_debug_types_Value_e585e563(x_106);
t_141 = __nm_cat(&*(Arc::<str>::from("no transition from ")), &*(t_140));
t_142 = __nm_cat(&*(t_141), &*(Arc::<str>::from(" to ")));
t_143 = k_strata_kernel_debug_types_Value_e585e563(x_109);
t_144 = __nm_cat(&*(t_142), &*(t_143));
t_145 = k_strata_kernel_operations_Run_fail_4990a0c0_u(t_135, t_136, t_139, t_144);
t_146 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_145)) };
t_147 = t_98.f_1.clone();
t_148 = t_98.f_2.clone();
r_254 = Tstd_Tuple3_7bf338f9 { f_0: t_146, f_1: t_147, f_2: t_148 };
}
__nm_Tstd_Option_f2911ac7::C1(__f0) => {
v_149 = __f0.clone();
t_150 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_56.clone())) };
t_151 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_56.clone())) };
t_152 = t_98.f_2.clone();
t_153 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_152)) };
t_154 = k_std_map_empty_a5915e25();
t_155 = t_98.f_1.clone();
t_156 = t_155.f_5.clone();
t_157 = t_98.f_1.clone();
t_158 = k_strata_kernel_operations_Run_lookup_53ff18c6(t_157);
t_159 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(t_158)) };
x_160 = Tstrata_kernel_expr_Env { f_0: t_150, f_1: t_151, f_2: t_153, f_3: t_154, f_4: x_26.clone(), f_5: x_29.clone(), f_6: t_156, f_7: t_159 };
t_161 = v_149.f_4.clone();
t_162 = k_std_map_entries_72a575c4(t_161);
t_163 = Arc::new(Vec::<Tstd_Tuple2_dbd99d95>::new());
t_164 = Tstrata_types_Result_b424fc29 { v: Arc::new(__nm_Tstrata_types_Result_b424fc29::C0(t_163)) };
t_165 = t_164;
t_167 = 0u64;
t_168 = (t_162.len() as u64);
'l_L_169: loop {
__nm_tick("strata.kernel.operations.Run.update");
if ((((t_167) >= (t_168)) as u8)) != 0 {
break 'l_L_169;
} else {
}
t_166 = t_162[__nm_ix(t_167)].clone();
{ let __nm_s = t_165.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_b424fc29::C0(__f0) => {
v_170 = __f0.clone();
t_171 = t_166.f_1.clone();
t_172 = k_strata_kernel_expr_eval_1a19cd7b_u(t_171, x_160.clone());
{ let __nm_s = t_172;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_173 = __f0.clone();
t_174 = t_166.f_0.clone();
t_175 = Tstd_Tuple2_dbd99d95 { f_0: t_174, f_1: v_173 };
t_176 = { let mut __t = v_170; let __v = t_175; __nm_push("strata.kernel.operations.Run.update", &mut __t, __v); __t };
r_199 = Tstrata_types_Result_b424fc29 { v: Arc::new(__nm_Tstrata_types_Result_b424fc29::C0(t_176)) };
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_177 = __f0.clone();
t_178 = t_166.f_1.clone();
t_179 = k_strata_kernel_rules_missing_error_4c4b271b_u(t_178, x_160.clone());
{ let __nm_s = t_179;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_180 = t_98.f_1.clone();
t_181 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
t_182 = t_99.f_0.clone();
t_183 = t_182.f_0.clone();
t_184 = __nm_cat(&*(Arc::<str>::from("workflow:")), &*(t_183));
t_185 = __nm_cat(&*(t_184), &*(Arc::<str>::from(":")));
t_186 = v_149.f_0.clone();
t_187 = __nm_cat(&*(t_185), &*(t_186));
t_188 = v_149.f_0.clone();
t_189 = __nm_cat(&*(t_188), &*(Arc::<str>::from(": set ")));
t_190 = t_166.f_0.clone();
t_191 = t_190.f_0.clone();
t_192 = __nm_cat(&*(t_189), &*(t_191));
t_193 = __nm_cat(&*(t_192), &*(Arc::<str>::from(": ")));
t_194 = k_strata_kernel_model_core_tenant_rule_lan_b91a9241(v_177);
t_195 = __nm_cat(&*(t_193), &*(t_194));
t_196 = k_strata_kernel_operations_Run_fail_4990a0c0_u(t_180, t_181, t_187, t_195);
r_198 = Tstrata_types_Result_b424fc29 { v: Arc::new(__nm_Tstrata_types_Result_b424fc29::C1(t_196)) };
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_197 = __f0.clone();
r_198 = Tstrata_types_Result_b424fc29 { v: Arc::new(__nm_Tstrata_types_Result_b424fc29::C1(v_197)) };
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
r_201 = r_199;
}
__nm_Tstrata_types_Result_b424fc29::C1(__f0) => {
v_200 = __f0.clone();
r_201 = t_165;
}
_ => {
__nm_trap();
}
}
}
t_165 = r_201;
t_167 = (t_167).wrapping_add(1u64);
}
{ let __nm_s = t_165;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b424fc29::C0(__f0) => {
v_202 = __f0.clone();
t_203 = t_98.f_2.clone();
t_204 = t_203.f_6.clone();
t_205 = t_204;
t_207 = 0u64;
t_208 = (v_202.len() as u64);
'l_L_209: loop {
__nm_tick("strata.kernel.operations.Run.update");
if ((((t_207) >= (t_208)) as u8)) != 0 {
break 'l_L_209;
} else {
}
t_206 = v_202[__nm_ix(t_207)].clone();
t_210 = t_206.f_1.clone();
t_211 = k_strata_kernel_types_Value_is_null_1f043704(t_210);
if (t_211) != 0 {
t_212 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_213 = t_206.f_0.clone();
r_217 = k_std_map_remove_2e3a8cee_u(t_212, t_205, t_213);
} else {
t_214 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_215 = t_206.f_0.clone();
t_216 = t_206.f_1.clone();
r_217 = k_std_map_insert_a112722b_u(t_214, t_205, t_215, t_216);
}
t_205 = r_217;
t_207 = (t_207).wrapping_add(1u64);
}
x_218 = t_205;
t_219 = t_98.f_2.clone();
t_220 = t_219.f_0.clone();
t_221 = t_98.f_2.clone();
t_222 = t_221.f_1.clone();
t_223 = t_98.f_2.clone();
t_224 = t_223.f_2.clone();
t_225 = t_98.f_2.clone();
t_226 = t_225.f_3.clone();
t_227 = t_98.f_2.clone();
t_228 = t_227.f_4.clone();
t_229 = t_98.f_2.clone();
t_230 = t_229.f_5.clone();
x_231 = Tstrata_types_Record { f_0: t_220, f_1: t_222, f_2: t_224, f_3: t_226, f_4: t_228, f_5: t_230, f_6: x_218 };
t_232 = t_98.f_1.clone();
t_233 = t_232.f_12.clone();
t_234 = t_99.f_0.clone();
t_235 = t_234.f_0.clone();
t_236 = __nm_cat(&*(Arc::<str>::from("workflow:")), &*(t_235));
t_237 = __nm_cat(&*(t_236), &*(Arc::<str>::from(":")));
t_238 = v_149.f_0.clone();
t_239 = __nm_cat(&*(t_237), &*(t_238));
t_240 = v_149.f_1.clone();
t_241 = __nm_cat(&*(t_240), &*(Arc::<str>::from(" -> ")));
t_242 = v_149.f_2.clone();
t_243 = __nm_cat(&*(t_241), &*(t_242));
t_244 = __nm_cat(&*(t_243), &*(Arc::<str>::from(", as the operation; the guard is not asked of the invoker")));
t_245 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_239, t_244);
t_246 = { let mut __t = t_233; let __v = t_245; __nm_push("strata.kernel.operations.Run.update", &mut __t, __v); __t };
x_247 = Tstrata_kernel_operations_Run { f_12: t_246, ..t_232 };
t_248 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
r_253 = Tstd_Tuple3_7bf338f9 { f_0: t_248, f_1: x_247, f_2: x_231 };
}
__nm_Tstrata_types_Result_b424fc29::C1(__f0) => {
v_249 = __f0.clone();
t_250 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_249)) };
t_251 = t_98.f_1.clone();
t_252 = t_98.f_2.clone();
r_253 = Tstd_Tuple3_7bf338f9 { f_0: t_250, f_1: t_251, f_2: t_252 };
}
_ => {
__nm_trap();
}
}
}
r_254 = r_253;
}
_ => {
__nm_trap();
}
}
}
r_255 = r_254;
}
r_257 = r_255;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_256 = __f0.clone();
r_257 = t_98;
}
_ => {
__nm_trap();
}
}
}
t_98 = r_257;
t_100 = (t_100).wrapping_add(1u64);
}
t_258 = t_98.f_0.clone();
{ let __nm_s = t_258;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_259 = __f0.clone();
t_260 = t_98.f_2.clone();
t_261 = t_260.f_0.clone();
t_262 = t_98.f_2.clone();
t_263 = t_262.f_1.clone();
t_264 = t_98.f_2.clone();
t_265 = t_264.f_2.clone();
t_266 = t_98.f_2.clone();
t_267 = t_266.f_3.clone();
t_268 = t_98.f_2.clone();
t_269 = t_268.f_4.clone();
t_270 = t_98.f_2.clone();
t_271 = t_270.f_5.clone();
t_272 = t_98.f_2.clone();
t_273 = t_272.f_6.clone();
t_274 = k_strata_kernel_normalise_normalise_fields_03311fbe_u(v_23.clone(), t_273);
x_275 = Tstrata_types_Record { f_0: t_261, f_1: t_263, f_2: t_265, f_3: t_267, f_4: t_269, f_5: t_271, f_6: t_274 };
t_276 = t_98.f_1.clone();
t_277 = k_strata_kernel_operations_Run_lookup_53ff18c6(t_276);
t_278 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_56.clone())) };
t_279 = k_strata_kernel_rules_validate_record_0aafab07_u(t_277, x_6, v_23, x_275.clone(), t_278, x_29, x_26);
{ let __nm_s = t_279;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_280 = __f0.clone();
t_281 = t_98.f_1.clone();
t_282 = t_281.f_12.clone();
t_283 = k_strata_kernel_rules_Validation_into_resu_bdd715b0_u(v_280, t_282);
t_284 = t_98.f_1.clone();
t_285 = t_283.f_1.clone();
x_286 = Tstrata_kernel_operations_Run { f_12: t_285, ..t_284 };
t_287 = t_283.f_0.clone();
{ let __nm_s = t_287;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_288 = __f0.clone();
x_289 = k_strata_kernel_operations_Run_put_8238810d_u(x_286, x_275.clone());
t_290 = x_289.f_10.clone();
t_291 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C3(x_275.clone())) };
t_292 = { let mut __t = t_290; let __v = t_291; __nm_push("strata.kernel.operations.Run.update", &mut __t, __v); __t };
x_293 = Tstrata_kernel_operations_Run { f_10: t_292, ..x_289 };
t_294 = x_293.f_11.clone();
t_295 = Tstd_Option_ccceeea5 { v: Arc::new(__nm_Tstd_Option_ccceeea5::C0) };
t_296 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C4(v_56, x_275, t_295)) };
t_297 = { let mut __t = t_294; let __v = t_296; __nm_push("strata.kernel.operations.Run.update", &mut __t, __v); __t };
x_298 = Tstrata_kernel_operations_Run { f_11: t_297, ..x_293 };
x_299 = k_strata_kernel_operations_Run_mark_change_f9b53b60_u(x_298, v_32);
t_300 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
r_303 = Tstd_Tuple2_5c75fa23 { f_0: t_300, f_1: x_299 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_301 = __f0.clone();
t_302 = t_283.f_0.clone();
r_303 = Tstd_Tuple2_5c75fa23 { f_0: t_302, f_1: x_286 };
}
_ => {
__nm_trap();
}
}
}
r_307 = r_303;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_304 = __f0.clone();
t_305 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_304)) };
t_306 = t_98.f_1.clone();
r_307 = Tstd_Tuple2_5c75fa23 { f_0: t_305, f_1: t_306 };
}
_ => {
__nm_trap();
}
}
}
r_311 = r_307;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_308 = __f0.clone();
t_309 = t_98.f_0.clone();
t_310 = t_98.f_1.clone();
r_311 = Tstd_Tuple2_5c75fa23 { f_0: t_309, f_1: t_310 };
}
_ => {
__nm_trap();
}
}
}
r_315 = r_311;
}
__nm_Tstrata_types_Result_9baf6166::C1(__f0) => {
v_312 = __f0.clone();
t_313 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_312)) };
t_314 = t_1.f_1.clone();
r_315 = Tstd_Tuple2_5c75fa23 { f_0: t_313, f_1: t_314 };
}
_ => {
__nm_trap();
}
}
}
r_316 = r_315;
}
_ => {
__nm_trap();
}
}
}
r_320 = r_316;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_317 = __f0.clone();
t_318 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_317)) };
t_319 = t_1.f_1.clone();
r_320 = Tstd_Tuple2_5c75fa23 { f_0: t_318, f_1: t_319 };
}
_ => {
__nm_trap();
}
}
}
r_324 = r_320;
}
__nm_Tstrata_types_Result_70d4b894::C1(__f0) => {
v_321 = __f0.clone();
t_322 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_321)) };
t_323 = t_1.f_1.clone();
r_324 = Tstd_Tuple2_5c75fa23 { f_0: t_322, f_1: t_323 };
}
_ => {
__nm_trap();
}
}
}
r_325 = r_324;
}
_ => {
__nm_trap();
}
}
}
r_329 = r_325;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_326 = __f0.clone();
t_327 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_326)) };
t_328 = t_1.f_1.clone();
r_329 = Tstd_Tuple2_5c75fa23 { f_0: t_327, f_1: t_328 };
}
_ => {
__nm_trap();
}
}
}
return r_329;
}

pub fn k_strata_kernel_operations_operation_of_668aa93b_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_TenantOperationId) -> Tstd_Option_113152d7 {
let mut t_0: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut v_1: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut r_3: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
t_0 = a0.f_12.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_3723395b::C0 => {
r_3 = Tstd_Option_113152d7 { v: Arc::new(__nm_Tstd_Option_113152d7::C0) };
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
r_3 = k_std_map_get_086d788b_u(t_2, v_1, a1);
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_operations_posting_key_1acdc483_u(mut a0: Tstrata_types_TenantOperationId, mut a1: Tstrata_types_PrincipalId, mut a2: Arc<str>, mut a3: Arc<str>) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
t_2 = __nm_cat(&*(Arc::<str>::from(":")), &*(a3));
t_3 = __nm_cat(&*(a2), &*(t_2));
t_4 = __nm_cat(&*(Arc::<str>::from(":")), &*(t_3));
t_5 = __nm_cat(&*(t_1), &*(t_4));
t_6 = __nm_cat(&*(Arc::<str>::from(":")), &*(t_5));
t_7 = __nm_cat(&*(t_0), &*(t_6));
return __nm_cat(&*(Arc::<str>::from("op:")), &*(t_7));
}

pub fn k_strata_kernel_operations_reference_key_c7658476_u(mut a0: Tstrata_types_TenantOperationId, mut a1: Arc<str>, mut a2: Arc<str>) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = __nm_cat(&*(Arc::<str>::from(":")), &*(a2));
t_2 = __nm_cat(&*(a1), &*(t_1));
t_3 = __nm_cat(&*(Arc::<str>::from(":")), &*(t_2));
t_4 = __nm_cat(&*(t_0), &*(t_3));
return __nm_cat(&*(Arc::<str>::from("ref:")), &*(t_4));
}

pub fn k_strata_kernel_operations_refusal_7ee76be5_u(mut a0: Arc<Vec<Tstrata_types_Check>>, mut a1: Tstrata_types_ErrorKind, mut a2: Arc<str>, mut a3: Arc<str>) -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_1: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_intent_DomainError_new_996df661_u(a1, a3.clone());
t_1 = k_strata_kernel_intent_Check_fail_a37ca752_u(a2, a3);
t_2 = { let mut __t = a0; let __v = t_1; __nm_push("strata.kernel.operations.refusal", &mut __t, __v); __t };
return k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_0, t_2);
}

pub fn k_strata_kernel_operations_stage_condition_f85a21e4_u(mut a0: Big, mut a1: Arc<Vec<Tstrata_types_TenantOperationCondition>>, mut a2: Tstrata_kernel_expr_Env, mut a3: Arc<str>, mut a4: Big, mut a5: Arc<Vec<Tstrata_types_Check>>) -> Tstd_Tuple2_4e3a805f {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_2: Big = Big::default();
let mut x_3: Tstrata_types_TenantOperationCondition = Tstrata_types_TenantOperationCondition::__nm_zero();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut x_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_8: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_9: u8 = 0u8;
let mut t_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_13: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_22: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_23: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut v_24: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_25: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_26: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_27: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_28: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_34: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_35: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_36: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_37: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut r_38: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut r_39: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut tcp_a0: Big = Big::default();
let mut tcp_a1: Arc<Vec<Tstrata_types_TenantOperationCondition>> = Arc::new(Vec::new());
let mut tcp_a2: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut tcp_a3: Arc<str> = Arc::<str>::from("");
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
'l_tail: loop {
__nm_tick("strata.kernel.operations.stage_conditions/loop0");
t_0 = __nm_ble(a0.clone(), a4.clone());
if (t_0) != 0 {
t_1 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
r_39 = Tstd_Tuple2_4e3a805f { f_0: t_1, f_1: a5 };
} else {
t_2 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(a4.clone(), Big::S(0i64))) | (__nm_ble(t_2, a4.clone())))) != 0 {
__nm_fail("strata.kernel.operations.stage_conditions/loop0", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_3 = a1[__nm_ix(((__nm_btos(a4.clone())) as u64))].clone();
t_4 = __nm_cat(&*(a3.clone()), &*(Arc::<str>::from(":condition:")));
t_5 = x_3.f_0.clone();
x_6 = __nm_cat(&*(t_4), &*(t_5));
t_7 = x_3.f_1.clone();
x_8 = k_strata_kernel_expr_holds_7b3c8b1f_u(t_7, a2.clone());
{ let __nm_s = x_8;
match &*__nm_s.v {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_9 = __f0.clone();
if (v_9) != 0 {
t_10 = x_3.f_1.clone();
t_11 = k_strata_fn_lang_print_cf1bc3af(t_10);
t_12 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(x_6, t_11);
x_13 = { let mut __t = a5; let __v = t_12; __nm_push("strata.kernel.operations.stage_conditions/loop0", &mut __t, __v); __t };
t_14 = Big::S(1i64);
t_15 = __nm_badd(a4, t_14);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_15;
tcp_a5 = x_13;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
} else {
t_16 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
t_17 = x_3.f_2.clone();
t_18 = __nm_cat(&*(t_17), &*(Arc::<str>::from(": ")));
t_19 = x_3.f_3.clone();
t_20 = __nm_cat(&*(t_18), &*(t_19));
t_21 = k_strata_kernel_operations_refusal_7ee76be5_u(a5.clone(), t_16, x_6, t_20);
t_22 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_21)) };
r_23 = Tstd_Tuple2_4e3a805f { f_0: t_22, f_1: a5 };
}
r_38 = r_23;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_24 = __f0.clone();
t_25 = x_3.f_1.clone();
x_26 = k_strata_kernel_rules_missing_error_4c4b271b_u(t_25, a2);
{ let __nm_s = x_26;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_27 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
t_28 = x_3.f_1.clone();
t_29 = k_strata_fn_lang_print_cf1bc3af(t_28);
t_30 = __nm_cat(&*(t_29), &*(Arc::<str>::from(": ")));
t_31 = v_24.f_0.clone();
t_32 = __nm_cat(&*(t_30), &*(t_31));
t_33 = k_strata_kernel_operations_refusal_7ee76be5_u(a5.clone(), t_27, x_6, t_32);
t_34 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_33)) };
r_37 = Tstd_Tuple2_4e3a805f { f_0: t_34, f_1: a5 };
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_35 = __f0.clone();
t_36 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_35)) };
r_37 = Tstd_Tuple2_4e3a805f { f_0: t_36, f_1: a5 };
}
_ => {
__nm_trap();
}
}
}
r_38 = r_37;
}
_ => {
__nm_trap();
}
}
}
r_39 = r_38;
}
return r_39;
}
}

pub fn k_strata_kernel_operations_stage_condition_fa9352fa_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_TenantOperationId, mut a3: Tstrata_types_TenantOperationDef, mut a4: Tstd_Set_a4e5261e, mut a5: Tstd_Map_7ba94ddd, mut a6: Tstd_Option_f8e46209, mut a7: Arc<Vec<Tstrata_types_Check>>) -> Tstd_Tuple2_4e3a805f {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut x_1: Arc<str> = Arc::<str>::from("");
let mut x_2: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_3: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_4: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_5: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut x_6: Arc<Vec<Tstrata_types_TenantOperationCondition>> = Arc::new(Vec::new());
let mut x_7: Big = Big::default();
let mut t_8: Big = Big::default();
t_0 = a2.f_0.clone();
x_1 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_0));
x_2 = a1.f_3.clone();
x_3 = a1.f_1.clone();
t_4 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a0)) };
x_5 = Tstrata_kernel_expr_Env { f_0: a6.clone(), f_1: a6.clone(), f_2: a6.clone(), f_3: a5, f_4: x_2, f_5: x_3, f_6: a4, f_7: t_4 };
x_6 = a3.f_5.clone();
x_7 = __nm_bofu((((x_6.len() as u64)) as u128));
t_8 = Big::S(0i64);
return k_strata_kernel_operations_stage_condition_f85a21e4_u(x_7, x_6, x_5, x_1, t_8, a7);
}

pub fn k_strata_kernel_operations_stage_inputs_bb45d167_u(mut a0: Tstrata_types_TenantOperationId, mut a1: Tstrata_types_TenantOperationDef, mut a2: Tstd_Map_7ba94ddd, mut a3: Arc<Vec<Tstrata_types_Check>>) -> Tstd_Tuple2_868c1875 {
let mut x_0: Arc<Vec<Tstrata_types_TenantOperationInput>> = Arc::new(Vec::new());
let mut x_1: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_11: Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> u8> = (Arc::new(|_p0: Tstrata_types_TenantOperationInput| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> u8>);
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut r_14: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_15: Arc<str> = Arc::<str>::from("");
let mut r_16: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_17: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_18: Big = Big::default();
let mut t_19: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_31: Tstrata_types_Result_a5566697 = Tstrata_types_Result_a5566697::__nm_zero();
let mut r_32: Tstd_Tuple2_868c1875 = Tstd_Tuple2_868c1875::__nm_zero();
x_0 = a1.f_2.clone();
x_1 = k_std_map_keys_28cb092c(a2.clone());
t_2 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_3 = t_2;
t_5 = 0u64;
t_6 = (x_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.operations.stage_inputs");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = x_1[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_11 = { let __c0 = t_4.clone(); (Arc::new(move |_a0: Tstrata_types_TenantOperationInput| -> u8 { k_strata_kernel_operations_stage_inputs_bb45d167_u_l_8(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> u8>) };
t_12 = k_std_array_any_294fa619_u(t_11, x_0.clone());
t_13 = ((t_12) ^ (1u8));
if (t_13) != 0 {
r_14 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_4)) };
} else {
r_14 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_16 = r_14;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_15 = __f0.clone();
r_16 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_16;
t_5 = (t_5).wrapping_add(1u64);
}
x_17 = t_3;
{ let __nm_s = x_17;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_18 = Big::S(0i64);
t_19 = k_std_map_empty_a5915e25();
r_32 = k_strata_kernel_operations_stage_inputs_lo_904091b9_u(x_0, a2, a0, t_18, t_19, a3);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_20 = __f0.clone();
t_21 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C5) };
t_22 = a0.f_0.clone();
t_23 = __nm_cat(&*(Arc::<str>::from("input:")), &*(t_22));
t_24 = __nm_cat(&*(t_23), &*(Arc::<str>::from(".")));
t_25 = __nm_cat(&*(t_24), &*(v_20.clone()));
t_26 = a0.f_0.clone();
t_27 = __nm_cat(&*(Arc::<str>::from("operation ")), &*(t_26));
t_28 = __nm_cat(&*(t_27), &*(Arc::<str>::from(" has no input ")));
t_29 = __nm_cat(&*(t_28), &*(v_20));
t_30 = k_strata_kernel_operations_refusal_7ee76be5_u(a3.clone(), t_21, t_25, t_29);
t_31 = Tstrata_types_Result_a5566697 { v: Arc::new(__nm_Tstrata_types_Result_a5566697::C1(t_30)) };
r_32 = Tstd_Tuple2_868c1875 { f_0: t_31, f_1: a3 };
}
_ => {
__nm_trap();
}
}
}
return r_32;
}

pub fn k_strata_kernel_operations_stage_inputs_bb45d167_u_l_8(mut cp_10: Arc<str>, mut a0: Tstrata_types_TenantOperationInput) -> u8 {
let mut t_9: Arc<str> = Arc::<str>::from("");
t_9 = a0.f_0.clone();
return __nm_seq(&*(t_9), &*(cp_10));
}

pub fn k_strata_kernel_operations_stage_inputs_lo_904091b9_u(mut a0: Arc<Vec<Tstrata_types_TenantOperationInput>>, mut a1: Tstd_Map_7ba94ddd, mut a2: Tstrata_types_TenantOperationId, mut a3: Big, mut a4: Tstd_Map_7ba94ddd, mut a5: Arc<Vec<Tstrata_types_Check>>) -> Tstd_Tuple2_868c1875 {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Tstrata_types_Result_a5566697 = Tstrata_types_Result_a5566697::__nm_zero();
let mut t_3: Big = Big::default();
let mut t_4: Tstrata_types_TenantOperationInput = Tstrata_types_TenantOperationInput::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut x_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_13: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_14: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_15: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut t_18: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_23: Tstrata_types_Result_a5566697 = Tstrata_types_Result_a5566697::__nm_zero();
let mut t_24: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_27: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut r_30: Tstd_Tuple2_868c1875 = Tstd_Tuple2_868c1875::__nm_zero();
let mut t_31: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_32: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_33: u8 = 0u8;
let mut t_34: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_37: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_38: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut x_40: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_54: Tstrata_types_Result_a5566697 = Tstrata_types_Result_a5566697::__nm_zero();
let mut r_55: Tstd_Tuple2_868c1875 = Tstd_Tuple2_868c1875::__nm_zero();
let mut v_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_58: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_59: Tstrata_types_Result_a5566697 = Tstrata_types_Result_a5566697::__nm_zero();
let mut r_60: Tstd_Tuple2_868c1875 = Tstd_Tuple2_868c1875::__nm_zero();
let mut r_61: Tstd_Tuple2_868c1875 = Tstd_Tuple2_868c1875::__nm_zero();
let mut r_62: Tstd_Tuple2_868c1875 = Tstd_Tuple2_868c1875::__nm_zero();
let mut tcp_a0: Arc<Vec<Tstrata_types_TenantOperationInput>> = Arc::new(Vec::new());
let mut tcp_a1: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut tcp_a2: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut tcp_a3: Big = Big::default();
let mut tcp_a4: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut tcp_a5: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
'l_tail: loop {
__nm_tick("strata.kernel.operations.stage_inputs/loop0");
t_0 = __nm_bofu((((a0.len() as u64)) as u128));
t_1 = __nm_ble(t_0, a3.clone());
if (t_1) != 0 {
t_2 = Tstrata_types_Result_a5566697 { v: Arc::new(__nm_Tstrata_types_Result_a5566697::C0(a4)) };
r_62 = Tstd_Tuple2_868c1875 { f_0: t_2, f_1: a5 };
} else {
t_3 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a3.clone(), Big::S(0i64))) | (__nm_ble(t_3, a3.clone())))) != 0 {
__nm_fail("strata.kernel.operations.stage_inputs/loop0", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_4 = a0[__nm_ix(((__nm_btos(a3.clone())) as u64))].clone();
t_5 = a2.f_0.clone();
t_6 = __nm_cat(&*(Arc::<str>::from("input:")), &*(t_5));
t_7 = __nm_cat(&*(t_6), &*(Arc::<str>::from(".")));
t_8 = t_4.f_0.clone();
x_9 = __nm_cat(&*(t_7), &*(t_8));
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_11 = t_4.f_0.clone();
t_12 = k_std_map_get_ede6dc89_u(t_10, a1.clone(), t_11);
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_14 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_13 = __f0.clone();
r_14 = v_13;
}
_ => {
__nm_trap();
}
}
}
x_15 = r_14;
t_16 = k_strata_kernel_types_Value_is_null_1f043704(x_15.clone());
if (t_16) != 0 {
t_17 = t_4.f_2.clone();
if (t_17) != 0 {
t_18 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C10) };
t_19 = t_4.f_0.clone();
t_20 = __nm_cat(&*(Arc::<str>::from("the input ")), &*(t_19));
t_21 = __nm_cat(&*(t_20), &*(Arc::<str>::from(" is required")));
t_22 = k_strata_kernel_operations_refusal_7ee76be5_u(a5.clone(), t_18, x_9, t_21);
t_23 = Tstrata_types_Result_a5566697 { v: Arc::new(__nm_Tstrata_types_Result_a5566697::C1(t_22)) };
r_30 = Tstd_Tuple2_868c1875 { f_0: t_23, f_1: a5 };
} else {
t_24 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_25 = t_4.f_0.clone();
t_26 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
x_27 = k_std_map_insert_6f72ce72_u(t_24, a4, t_25, t_26);
t_28 = Big::S(1i64);
t_29 = __nm_badd(a3, t_28);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = t_29;
tcp_a4 = x_27;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
r_61 = r_30;
} else {
t_31 = k_strata_kernel_limits_value_problem_5fb13762(x_15.clone());
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_32 = t_4.f_1.clone();
t_33 = k_strata_kernel_types_FieldType_admits_1f78a871_u(t_32, x_15.clone());
if (t_33) != 0 {
t_34 = t_4.f_1.clone();
t_35 = k_strata_kernel_types_FieldType_name_f8696b0f(t_34);
t_36 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(x_9, t_35);
x_37 = { let mut __t = a5; let __v = t_36; __nm_push("strata.kernel.operations.stage_inputs/loop0", &mut __t, __v); __t };
t_38 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_39 = t_4.f_0.clone();
x_40 = k_std_map_insert_6f72ce72_u(t_38, a4, t_39, x_15);
t_41 = Big::S(1i64);
t_42 = __nm_badd(a3, t_41);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = t_42;
tcp_a4 = x_40;
tcp_a5 = x_37;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
} else {
t_43 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C9) };
t_44 = t_4.f_0.clone();
t_45 = __nm_cat(&*(Arc::<str>::from("the input ")), &*(t_44));
t_46 = __nm_cat(&*(t_45), &*(Arc::<str>::from(" expects ")));
t_47 = t_4.f_1.clone();
t_48 = k_strata_kernel_types_FieldType_name_f8696b0f(t_47);
t_49 = __nm_cat(&*(t_46), &*(t_48));
t_50 = __nm_cat(&*(t_49), &*(Arc::<str>::from(", found ")));
t_51 = k_strata_kernel_types_Value_kind_9a8444fc(x_15);
t_52 = __nm_cat(&*(t_50), &*(t_51));
t_53 = k_strata_kernel_operations_refusal_7ee76be5_u(a5.clone(), t_43, x_9, t_52);
t_54 = Tstrata_types_Result_a5566697 { v: Arc::new(__nm_Tstrata_types_Result_a5566697::C1(t_53)) };
r_55 = Tstd_Tuple2_868c1875 { f_0: t_54, f_1: a5 };
}
r_60 = r_55;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_56 = __f0.clone();
t_57 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_58 = k_strata_kernel_operations_refusal_7ee76be5_u(a5.clone(), t_57, x_9, v_56);
t_59 = Tstrata_types_Result_a5566697 { v: Arc::new(__nm_Tstrata_types_Result_a5566697::C1(t_58)) };
r_60 = Tstd_Tuple2_868c1875 { f_0: t_59, f_1: a5 };
}
_ => {
__nm_trap();
}
}
}
r_61 = r_60;
}
r_62 = r_61;
}
return r_62;
}
}

pub fn k_strata_kernel_operations_stage_invoker_0c14e9a8_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_TenantOperationId, mut a3: Tstrata_types_TenantOperationDef, mut a4: Arc<str>, mut a5: Arc<Vec<Tstrata_types_Check>>) -> Tstd_Tuple2_c0967632 {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut x_1: Arc<str> = Arc::<str>::from("");
let mut x_2: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_3: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_4: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut x_5: Tstrata_types_TenantOperationInvokers = Tstrata_types_TenantOperationInvokers::__nm_zero();
let mut x_6: u8 = 0u8;
let mut x_7: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_8: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_11: Tstrata_types_Result_6e16587e = Tstrata_types_Result_6e16587e::__nm_zero();
let mut t_12: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_15: Tstrata_types_Result_6e16587e = Tstrata_types_Result_6e16587e::__nm_zero();
let mut v_16: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_17: u8 = 0u8;
let mut t_18: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_19: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut t_24: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_32: Tstrata_types_Result_6e16587e = Tstrata_types_Result_6e16587e::__nm_zero();
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_35: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_36: u8 = 0u8;
let mut t_37: u8 = 0u8;
let mut t_38: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Big = Big::default();
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_45: Tstrata_types_Result_6e16587e = Tstrata_types_Result_6e16587e::__nm_zero();
let mut t_46: Tstrata_kernel_operations_Invoker = Tstrata_kernel_operations_Invoker::__nm_zero();
let mut t_47: Tstrata_types_Result_6e16587e = Tstrata_types_Result_6e16587e::__nm_zero();
let mut v_48: Arc<str> = Arc::<str>::from("");
let mut t_49: u8 = 0u8;
let mut t_50: u8 = 0u8;
let mut t_51: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_54: Tstrata_types_Result_6e16587e = Tstrata_types_Result_6e16587e::__nm_zero();
let mut t_55: Tstrata_kernel_operations_Invoker = Tstrata_kernel_operations_Invoker::__nm_zero();
let mut t_56: Tstrata_types_Result_6e16587e = Tstrata_types_Result_6e16587e::__nm_zero();
let mut r_57: Tstd_Tuple2_c0967632 = Tstd_Tuple2_c0967632::__nm_zero();
let mut r_58: Tstd_Tuple2_c0967632 = Tstd_Tuple2_c0967632::__nm_zero();
let mut r_59: Tstd_Tuple2_c0967632 = Tstd_Tuple2_c0967632::__nm_zero();
let mut r_60: Tstd_Tuple2_c0967632 = Tstd_Tuple2_c0967632::__nm_zero();
let mut r_61: Tstd_Tuple2_c0967632 = Tstd_Tuple2_c0967632::__nm_zero();
t_0 = a2.f_0.clone();
x_1 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_0));
x_2 = a1.f_1.clone();
x_3 = a1.f_6.clone();
x_4 = k_strata_kernel_rules_roles_of_b70b3808_u(a0, x_2.clone());
x_5 = a3.f_3.clone();
x_6 = x_5.f_0.clone();
x_7 = x_5.f_1.clone();
{ let __nm_s = x_2;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
t_8 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_9 = __nm_cat(&*(x_1), &*(Arc::<str>::from(":invoker")));
t_10 = k_strata_kernel_operations_refusal_7ee76be5_u(a5.clone(), t_8, t_9, Arc::<str>::from("only a signed-in person invokes a tenant operation"));
t_11 = Tstrata_types_Result_6e16587e { v: Arc::new(__nm_Tstrata_types_Result_6e16587e::C1(t_10)) };
r_61 = Tstd_Tuple2_c0967632 { f_0: t_11, f_1: a5 };
}
__nm_Tstrata_types_Principal::C1 => {
t_12 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_13 = __nm_cat(&*(x_1), &*(Arc::<str>::from(":invoker")));
t_14 = k_strata_kernel_operations_refusal_7ee76be5_u(a5.clone(), t_12, t_13, Arc::<str>::from("only a signed-in person invokes a tenant operation"));
t_15 = Tstrata_types_Result_6e16587e { v: Arc::new(__nm_Tstrata_types_Result_6e16587e::C1(t_14)) };
r_61 = Tstd_Tuple2_c0967632 { f_0: t_15, f_1: a5 };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_16 = __f0.clone();
t_17 = ((x_6) ^ (1u8));
t_18 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_19 = k_std_set_inter_a80d9909_u(t_18, x_7, x_4.clone());
t_20 = k_std_set_size_906a4d9b(t_19);
t_21 = Big::S(0i64);
t_22 = __nm_beq(t_20, t_21);
t_23 = ((t_17) & (t_22));
if (t_23) != 0 {
t_24 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_25 = __nm_cat(&*(x_1), &*(Arc::<str>::from(":invoker")));
t_26 = a2.f_0.clone();
t_27 = __nm_cat(&*(Arc::<str>::from("the invokers of operation ")), &*(t_26));
t_28 = __nm_cat(&*(t_27), &*(Arc::<str>::from(" do not name ")));
t_29 = v_16.f_0.clone();
t_30 = __nm_cat(&*(t_28), &*(t_29));
t_31 = k_strata_kernel_operations_refusal_7ee76be5_u(a5.clone(), t_24, t_25, t_30);
t_32 = Tstrata_types_Result_6e16587e { v: Arc::new(__nm_Tstrata_types_Result_6e16587e::C1(t_31)) };
r_60 = Tstd_Tuple2_c0967632 { f_0: t_32, f_1: a5 };
} else {
t_33 = __nm_cat(&*(x_1.clone()), &*(Arc::<str>::from(":invoker")));
t_34 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_33, Arc::<str>::from("a signed-in person the invokers name, holding tenant-operation-invoke as every signed-in person does"));
x_35 = { let mut __t = a5; let __v = t_34; __nm_push("strata.kernel.operations.stage_invoker", &mut __t, __v); __t };
t_36 = k_strata_kernel_operations_valid_key_9f6d50d4(a4.clone());
t_37 = ((t_36) ^ (1u8));
if (t_37) != 0 {
t_38 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_39 = __nm_cat(&*(x_1), &*(Arc::<str>::from(":idempotency_key")));
t_40 = k_strata_kernel_operations_MAX_KEY_BYTES_393c18f3(0u8);
t_41 = __nm_bdec(t_40);
t_42 = __nm_cat(&*(Arc::<str>::from("an idempotency key is 1 to ")), &*(t_41));
t_43 = __nm_cat(&*(t_42), &*(Arc::<str>::from(" visible ASCII characters")));
t_44 = k_strata_kernel_operations_refusal_7ee76be5_u(x_35.clone(), t_38, t_39, t_43);
t_45 = Tstrata_types_Result_6e16587e { v: Arc::new(__nm_Tstrata_types_Result_6e16587e::C1(t_44)) };
r_59 = Tstd_Tuple2_c0967632 { f_0: t_45, f_1: x_35 };
} else {
{ let __nm_s = x_3;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_46 = Tstrata_kernel_operations_Invoker { f_0: v_16, f_1: x_4 };
t_47 = Tstrata_types_Result_6e16587e { v: Arc::new(__nm_Tstrata_types_Result_6e16587e::C0(t_46)) };
r_58 = Tstd_Tuple2_c0967632 { f_0: t_47, f_1: x_35 };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_48 = __f0.clone();
t_49 = __nm_seq(&*(v_48), &*(a4));
t_50 = ((t_49) ^ (1u8));
if (t_50) != 0 {
t_51 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_52 = __nm_cat(&*(x_1), &*(Arc::<str>::from(":idempotency_key")));
t_53 = k_strata_kernel_operations_refusal_7ee76be5_u(x_35.clone(), t_51, t_52, Arc::<str>::from("the context carries another idempotency key than the invocation"));
t_54 = Tstrata_types_Result_6e16587e { v: Arc::new(__nm_Tstrata_types_Result_6e16587e::C1(t_53)) };
r_57 = Tstd_Tuple2_c0967632 { f_0: t_54, f_1: x_35 };
} else {
t_55 = Tstrata_kernel_operations_Invoker { f_0: v_16, f_1: x_4 };
t_56 = Tstrata_types_Result_6e16587e { v: Arc::new(__nm_Tstrata_types_Result_6e16587e::C0(t_55)) };
r_57 = Tstd_Tuple2_c0967632 { f_0: t_56, f_1: x_35 };
}
r_58 = r_57;
}
_ => {
__nm_trap();
}
}
}
r_59 = r_58;
}
r_60 = r_59;
}
r_61 = r_60;
}
_ => {
__nm_trap();
}
}
}
return r_61;
}

pub fn k_strata_kernel_operations_stage_subject_4dc94d13_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_TenantOperationId, mut a3: Tstrata_types_TenantOperationDef, mut a4: Tstd_Map_7ba94ddd, mut a5: Arc<Vec<Tstrata_types_Check>>) -> Tstd_Tuple2_75b16f8d {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut x_1: Arc<str> = Arc::<str>::from("");
let mut x_2: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_3: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_4: Tstd_Option_36a743c9 = Tstd_Option_36a743c9::__nm_zero();
let mut t_5: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_6: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_7: Tstrata_types_TenantOperationSubject = Tstrata_types_TenantOperationSubject::__nm_zero();
let mut x_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut x_11: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_12: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_20: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_21: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_22: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_23: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_30: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_31: u8 = 0u8;
let mut t_32: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_33: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_40: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_41: i64 = 0i64;
let mut t_42: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_43: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_50: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_53: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_60: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_61: i64 = 0i64;
let mut t_62: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_63: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_70: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_71: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_72: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_73: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_74: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_75: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: u64 = 0u64;
let mut t_79: Big = Big::default();
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_84: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_85: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_86: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_87: u8 = 0u8;
let mut t_88: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_89: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_90: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_91: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut t_92: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_93: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_94: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_95: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_96: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_97: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut r_100: u8 = 0u8;
let mut t_101: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Arc<str> = Arc::<str>::from("");
let mut t_106: u64 = 0u64;
let mut t_107: Big = Big::default();
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_115: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: u64 = 0u64;
let mut t_121: Big = Big::default();
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_128: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_129: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut r_130: Tstd_Tuple2_75b16f8d = Tstd_Tuple2_75b16f8d::__nm_zero();
let mut r_131: Tstd_Tuple2_75b16f8d = Tstd_Tuple2_75b16f8d::__nm_zero();
let mut r_132: Tstd_Tuple2_75b16f8d = Tstd_Tuple2_75b16f8d::__nm_zero();
let mut r_133: Tstd_Tuple2_75b16f8d = Tstd_Tuple2_75b16f8d::__nm_zero();
let mut t_134: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_135: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_136: Arc<str> = Arc::<str>::from("");
let mut t_137: Arc<str> = Arc::<str>::from("");
let mut t_138: u64 = 0u64;
let mut t_139: Big = Big::default();
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut t_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_143: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut r_144: Tstd_Tuple2_75b16f8d = Tstd_Tuple2_75b16f8d::__nm_zero();
let mut v_145: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_146: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut r_147: Tstd_Tuple2_75b16f8d = Tstd_Tuple2_75b16f8d::__nm_zero();
let mut v_148: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_149: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut r_150: Tstd_Tuple2_75b16f8d = Tstd_Tuple2_75b16f8d::__nm_zero();
let mut v_151: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_152: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_153: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_154: Arc<str> = Arc::<str>::from("");
let mut t_155: Arc<str> = Arc::<str>::from("");
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut t_157: Arc<str> = Arc::<str>::from("");
let mut t_158: Arc<str> = Arc::<str>::from("");
let mut t_159: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_160: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut r_161: Tstd_Tuple2_75b16f8d = Tstd_Tuple2_75b16f8d::__nm_zero();
let mut r_162: Tstd_Tuple2_75b16f8d = Tstd_Tuple2_75b16f8d::__nm_zero();
let mut r_163: Tstd_Tuple2_75b16f8d = Tstd_Tuple2_75b16f8d::__nm_zero();
t_0 = a2.f_0.clone();
x_1 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_0));
x_2 = a1.f_1.clone();
x_3 = a1.f_3.clone();
x_4 = a3.f_4.clone();
{ let __nm_s = x_4;
match &*__nm_s.v {
__nm_Tstd_Option_36a743c9::C0 => {
t_5 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_6 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(t_5)) };
r_163 = Tstd_Tuple2_75b16f8d { f_0: t_6, f_1: a5 };
}
__nm_Tstd_Option_36a743c9::C1(__f0) => {
v_7 = __f0.clone();
x_8 = __nm_cat(&*(x_1.clone()), &*(Arc::<str>::from(":subject")));
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = v_7.f_1.clone();
x_11 = k_std_map_get_ede6dc89_u(t_9, a4, t_10);
{ let __nm_s = x_11;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
t_12 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_13 = v_7.f_0.clone();
t_14 = t_13.f_0.clone();
t_15 = __nm_cat(&*(Arc::<str>::from("no ")), &*(t_14));
t_16 = __nm_cat(&*(t_15), &*(Arc::<str>::from(" named by the input ")));
t_17 = v_7.f_1.clone();
t_18 = __nm_cat(&*(t_16), &*(t_17));
t_19 = k_strata_kernel_operations_refusal_7ee76be5_u(a5.clone(), t_12, x_8, t_18);
t_20 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(t_19)) };
r_162 = Tstd_Tuple2_75b16f8d { f_0: t_20, f_1: a5 };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_21 = __f0.clone();
{ let __nm_s = v_21;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_22 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_23 = v_7.f_0.clone();
t_24 = t_23.f_0.clone();
t_25 = __nm_cat(&*(Arc::<str>::from("no ")), &*(t_24));
t_26 = __nm_cat(&*(t_25), &*(Arc::<str>::from(" named by the input ")));
t_27 = v_7.f_1.clone();
t_28 = __nm_cat(&*(t_26), &*(t_27));
t_29 = k_strata_kernel_operations_refusal_7ee76be5_u(a5.clone(), t_22, x_8, t_28);
t_30 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(t_29)) };
r_161 = Tstd_Tuple2_75b16f8d { f_0: t_30, f_1: a5 };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_31 = __f0.clone();
t_32 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_33 = v_7.f_0.clone();
t_34 = t_33.f_0.clone();
t_35 = __nm_cat(&*(Arc::<str>::from("no ")), &*(t_34));
t_36 = __nm_cat(&*(t_35), &*(Arc::<str>::from(" named by the input ")));
t_37 = v_7.f_1.clone();
t_38 = __nm_cat(&*(t_36), &*(t_37));
t_39 = k_strata_kernel_operations_refusal_7ee76be5_u(a5.clone(), t_32, x_8, t_38);
t_40 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(t_39)) };
r_161 = Tstd_Tuple2_75b16f8d { f_0: t_40, f_1: a5 };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_41 = __f0.clone();
t_42 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_43 = v_7.f_0.clone();
t_44 = t_43.f_0.clone();
t_45 = __nm_cat(&*(Arc::<str>::from("no ")), &*(t_44));
t_46 = __nm_cat(&*(t_45), &*(Arc::<str>::from(" named by the input ")));
t_47 = v_7.f_1.clone();
t_48 = __nm_cat(&*(t_46), &*(t_47));
t_49 = k_strata_kernel_operations_refusal_7ee76be5_u(a5.clone(), t_42, x_8, t_48);
t_50 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(t_49)) };
r_161 = Tstd_Tuple2_75b16f8d { f_0: t_50, f_1: a5 };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_51 = __f0.clone();
t_52 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_53 = v_7.f_0.clone();
t_54 = t_53.f_0.clone();
t_55 = __nm_cat(&*(Arc::<str>::from("no ")), &*(t_54));
t_56 = __nm_cat(&*(t_55), &*(Arc::<str>::from(" named by the input ")));
t_57 = v_7.f_1.clone();
t_58 = __nm_cat(&*(t_56), &*(t_57));
t_59 = k_strata_kernel_operations_refusal_7ee76be5_u(a5.clone(), t_52, x_8, t_58);
t_60 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(t_59)) };
r_161 = Tstd_Tuple2_75b16f8d { f_0: t_60, f_1: a5 };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_61 = __f0.clone();
t_62 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_63 = v_7.f_0.clone();
t_64 = t_63.f_0.clone();
t_65 = __nm_cat(&*(Arc::<str>::from("no ")), &*(t_64));
t_66 = __nm_cat(&*(t_65), &*(Arc::<str>::from(" named by the input ")));
t_67 = v_7.f_1.clone();
t_68 = __nm_cat(&*(t_66), &*(t_67));
t_69 = k_strata_kernel_operations_refusal_7ee76be5_u(a5.clone(), t_62, x_8, t_68);
t_70 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(t_69)) };
r_161 = Tstd_Tuple2_75b16f8d { f_0: t_70, f_1: a5 };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_71 = __f0.clone();
t_72 = v_7.f_0.clone();
x_73 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a0.clone(), t_72, v_71.clone());
{ let __nm_s = x_73;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_74 = __f0.clone();
t_75 = v_7.f_0.clone();
t_76 = t_75.f_0.clone();
t_77 = __nm_cat(&*(t_76), &*(Arc::<str>::from(" ")));
t_78 = v_71.f_0.clone();
t_79 = __nm_bofu(((t_78) as u128));
t_80 = __nm_bdec(t_79);
t_81 = __nm_cat(&*(t_77), &*(t_80));
t_82 = __nm_cat(&*(t_81), &*(Arc::<str>::from(" is readable by the invoker")));
t_83 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(x_8.clone(), t_82);
x_84 = { let mut __t = a5.clone(); let __v = t_83; __nm_push("strata.kernel.operations.stage_subject", &mut __t, __v); __t };
{ let __nm_s = v_74.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_86 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_85 = __f0.clone();
r_86 = k_strata_kernel_read_visible_in_a16c2a52_u(a0, x_2.clone(), v_85, x_3);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_86;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_87 = __f0.clone();
if (v_87) != 0 {
t_88 = v_7.f_2.clone();
{ let __nm_s = t_88;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_89 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(v_74)) };
r_133 = Tstd_Tuple2_75b16f8d { f_0: t_89, f_1: x_84 };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_90 = __f0.clone();
{ let __nm_s = x_2;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
t_91 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(v_74)) };
r_132 = Tstd_Tuple2_75b16f8d { f_0: t_91, f_1: x_84 };
}
__nm_Tstrata_types_Principal::C1 => {
t_92 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(v_74)) };
r_132 = Tstd_Tuple2_75b16f8d { f_0: t_92, f_1: x_84 };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_93 = __f0.clone();
{ let __nm_s = v_74.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_94 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(v_74)) };
r_131 = Tstd_Tuple2_75b16f8d { f_0: t_94, f_1: x_84 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_95 = __f0.clone();
t_96 = k_strata_kernel_state_Record_get_4ef205d7_u(v_95, v_90.clone());
x_97 = k_strata_kernel_types_Value_as_str_0cf6370d(t_96);
{ let __nm_s = x_97;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_100 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_98 = __f0.clone();
t_99 = v_93.f_0.clone();
r_100 = __nm_seq(&*(v_98), &*(t_99));
}
_ => {
__nm_trap();
}
}
}
if (r_100) != 0 {
t_101 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C25) };
t_102 = __nm_cat(&*(x_1), &*(Arc::<str>::from(":self_action")));
t_103 = v_7.f_0.clone();
t_104 = t_103.f_0.clone();
t_105 = __nm_cat(&*(t_104), &*(Arc::<str>::from(" ")));
t_106 = v_71.f_0.clone();
t_107 = __nm_bofu(((t_106) as u128));
t_108 = __nm_bdec(t_107);
t_109 = __nm_cat(&*(t_105), &*(t_108));
t_110 = __nm_cat(&*(t_109), &*(Arc::<str>::from(" names the invoker in ")));
t_111 = v_90.f_0.clone();
t_112 = __nm_cat(&*(t_110), &*(t_111));
t_113 = __nm_cat(&*(t_112), &*(Arc::<str>::from("; a person does not act on their own record")));
t_114 = k_strata_kernel_operations_refusal_7ee76be5_u(x_84.clone(), t_101, t_102, t_113);
t_115 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(t_114)) };
r_130 = Tstd_Tuple2_75b16f8d { f_0: t_115, f_1: x_84 };
} else {
t_116 = __nm_cat(&*(x_1), &*(Arc::<str>::from(":self_action")));
t_117 = v_7.f_0.clone();
t_118 = t_117.f_0.clone();
t_119 = __nm_cat(&*(t_118), &*(Arc::<str>::from(" ")));
t_120 = v_71.f_0.clone();
t_121 = __nm_bofu(((t_120) as u128));
t_122 = __nm_bdec(t_121);
t_123 = __nm_cat(&*(t_119), &*(t_122));
t_124 = __nm_cat(&*(t_123), &*(Arc::<str>::from(" names another person in ")));
t_125 = v_90.f_0.clone();
t_126 = __nm_cat(&*(t_124), &*(t_125));
t_127 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_116, t_126);
x_128 = { let mut __t = x_84; let __v = t_127; __nm_push("strata.kernel.operations.stage_subject", &mut __t, __v); __t };
t_129 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(v_74)) };
r_130 = Tstd_Tuple2_75b16f8d { f_0: t_129, f_1: x_128 };
}
r_131 = r_130;
}
_ => {
__nm_trap();
}
}
}
r_132 = r_131;
}
_ => {
__nm_trap();
}
}
}
r_133 = r_132;
}
_ => {
__nm_trap();
}
}
}
r_144 = r_133;
} else {
t_134 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_135 = v_7.f_0.clone();
t_136 = t_135.f_0.clone();
t_137 = __nm_cat(&*(t_136), &*(Arc::<str>::from(" ")));
t_138 = v_71.f_0.clone();
t_139 = __nm_bofu(((t_138) as u128));
t_140 = __nm_bdec(t_139);
t_141 = __nm_cat(&*(t_137), &*(t_140));
t_142 = k_strata_kernel_operations_refusal_7ee76be5_u(a5.clone(), t_134, x_8, t_141);
t_143 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(t_142)) };
r_144 = Tstd_Tuple2_75b16f8d { f_0: t_143, f_1: a5 };
}
r_147 = r_144;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_145 = __f0.clone();
t_146 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(v_145)) };
r_147 = Tstd_Tuple2_75b16f8d { f_0: t_146, f_1: a5 };
}
_ => {
__nm_trap();
}
}
}
r_150 = r_147;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_148 = __f0.clone();
t_149 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(v_148)) };
r_150 = Tstd_Tuple2_75b16f8d { f_0: t_149, f_1: a5 };
}
_ => {
__nm_trap();
}
}
}
r_161 = r_150;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_151 = __f0.clone();
t_152 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_153 = v_7.f_0.clone();
t_154 = t_153.f_0.clone();
t_155 = __nm_cat(&*(Arc::<str>::from("no ")), &*(t_154));
t_156 = __nm_cat(&*(t_155), &*(Arc::<str>::from(" named by the input ")));
t_157 = v_7.f_1.clone();
t_158 = __nm_cat(&*(t_156), &*(t_157));
t_159 = k_strata_kernel_operations_refusal_7ee76be5_u(a5.clone(), t_152, x_8, t_158);
t_160 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(t_159)) };
r_161 = Tstd_Tuple2_75b16f8d { f_0: t_160, f_1: a5 };
}
_ => {
__nm_trap();
}
}
}
r_162 = r_161;
}
_ => {
__nm_trap();
}
}
}
r_163 = r_162;
}
_ => {
__nm_trap();
}
}
}
return r_163;
}

pub fn k_strata_kernel_operations_step_id_655837f6(mut a0: Tstrata_types_TenantOperationStep) -> Arc<str> {
return k_strata_kernel_definitions_step_id_65e9c68b(a0);
}

pub fn k_strata_kernel_operations_valid_key_9f6d50d4(mut a0: Arc<str>) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_10: Arc<dyn Fn(u8) -> u8> = (Arc::new(|_p0: u8| -> u8 { __nm_trap() }) as Arc<dyn Fn(u8) -> u8>);
let mut t_11: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut r_12: u8 = 0u8;
t_0 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_1 = Big::S(0i64);
t_2 = __nm_beq(t_0, t_1);
t_3 = Big::S(128i64);
t_4 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_5 = __nm_blt(t_3, t_4);
t_6 = ((t_2) | (t_5));
if (t_6) != 0 {
r_12 = 0u8;
} else {
t_10 = { (Arc::new(move |_a0: u8| -> u8 { k_strata_kernel_operations_valid_key_9f6d50d4_l_7(_a0) }) as Arc<dyn Fn(u8) -> u8>) };
t_11 = k_std_str_bytes_33c0a508(a0);
r_12 = k_std_array_all_2c953a97_u(t_10, t_11);
}
return r_12;
}

pub fn k_strata_kernel_operations_valid_key_9f6d50d4_l_7(mut a0: u8) -> u8 {
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
t_8 = (((33u8) <= (a0)) as u8);
t_9 = (((a0) <= (126u8)) as u8);
return ((t_8) & (t_9));
}

pub fn k_strata_kernel_rules_Validation_into_resu_bdd715b0_u(mut a0: Tstrata_kernel_rules_Validation, mut a1: Arc<Vec<Tstrata_types_Check>>) -> Tstd_Tuple2_4e3a805f {
let mut t_0: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_1: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_2: Big = Big::default();
let mut t_3: Arc<Vec<Tstrata_kernel_rules_Failure>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<Vec<Tstrata_kernel_rules_Failure>> = Arc::new(Vec::new());
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut x_9: Tstrata_kernel_rules_Failure = Tstrata_kernel_rules_Failure::__nm_zero();
let mut t_10: Arc<Vec<Tstrata_kernel_rules_Failure>> = Arc::new(Vec::new());
let mut t_12: Arc<dyn Fn(Tstrata_kernel_rules_Failure) -> Tstrata_types_Check> = (Arc::new(|_p0: Tstrata_kernel_rules_Failure| -> Tstrata_types_Check { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_rules_Failure) -> Tstrata_types_Check>);
let mut t_13: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
let mut x_17: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_18: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_19: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_25: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_26: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_27: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_28: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
t_0 = a0.f_0.clone();
x_1 = k_std_array_concat_a022c4f7_u(a1, t_0);
t_2 = Big::S(0i64);
t_3 = a0.f_1.clone();
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
t_5 = __nm_blt(t_2, t_4);
if (t_5) != 0 {
t_6 = a0.f_1.clone();
t_7 = Big::S(0i64);
t_8 = __nm_bofu((((t_6.len() as u64)) as u128));
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (__nm_ble(t_8, t_7.clone())))) != 0 {
__nm_fail("strata.kernel.rules.Validation.into_result", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_9 = t_6[__nm_ix(((__nm_btos(t_7)) as u64))].clone();
t_10 = a0.f_1.clone();
t_12 = { (Arc::new(move |_a0: Tstrata_kernel_rules_Failure| -> Tstrata_types_Check { k_strata_kernel_rules_Validation_into_resu_bdd715b0_u_l_11(_a0) }) as Arc<dyn Fn(Tstrata_kernel_rules_Failure) -> Tstrata_types_Check>) };
t_13 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_14 = 0u64;
t_15 = (t_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.rules.Validation.into_result");
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
{ let __v = (&*(t_12.clone()))(t_10[__nm_ix(t_14)].clone()); __nm_push("strata.kernel.rules.Validation.into_result", &mut t_13, __v); }
t_14 = (t_14).wrapping_add(1u64);
}
x_17 = k_std_array_concat_a022c4f7_u(x_1, t_13);
t_18 = x_9.f_1.clone();
t_19 = x_9.f_0.clone();
t_20 = t_19.f_0.clone();
t_21 = __nm_cat(&*(t_20), &*(Arc::<str>::from(": ")));
t_22 = t_19.f_2.clone();
t_23 = __nm_cat(&*(t_21), &*(t_22));
t_24 = k_strata_kernel_intent_DomainError_new_996df661_u(t_18, t_23);
t_25 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_24, x_17.clone());
t_26 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_25)) };
r_28 = Tstd_Tuple2_4e3a805f { f_0: t_26, f_1: x_17 };
} else {
t_27 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
r_28 = Tstd_Tuple2_4e3a805f { f_0: t_27, f_1: x_1 };
}
return r_28;
}

pub fn k_strata_kernel_rules_Validation_into_resu_bdd715b0_u_l_11(mut a0: Tstrata_kernel_rules_Failure) -> Tstrata_types_Check {
return a0.f_0.clone();
}

pub fn k_strata_kernel_rules_constraint_breaks_6382ccc4_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeDef, mut a2: Tstrata_types_Record, mut a3: Tstrata_types_Principal, mut a4: Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7 {
let mut t_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_1: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_2: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_3: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_4: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_5: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_6: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_7: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_8: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_ConstraintDef>> = Arc::new(Vec::new());
let mut t_10: Tstd_Option_a4668637 = Tstd_Option_a4668637::__nm_zero();
let mut t_11: Tstd_Option_a4668637 = Tstd_Option_a4668637::__nm_zero();
let mut t_12: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut t_16: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_17: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_18: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_22: Tstd_Option_a4668637 = Tstd_Option_a4668637::__nm_zero();
let mut v_23: i64 = 0i64;
let mut v_24: Arc<str> = Arc::<str>::from("");
let mut v_25: i64 = 0i64;
let mut v_26: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_27: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_28: Tstd_Option_a4668637 = Tstd_Option_a4668637::__nm_zero();
let mut v_29: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_30: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_31: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_32: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_33: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_34: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_35: Tstd_Option_a4668637 = Tstd_Option_a4668637::__nm_zero();
let mut r_36: Tstd_Option_a4668637 = Tstd_Option_a4668637::__nm_zero();
let mut v_37: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_38: Tstd_Option_a4668637 = Tstd_Option_a4668637::__nm_zero();
let mut x_39: Tstd_Option_a4668637 = Tstd_Option_a4668637::__nm_zero();
let mut v_40: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_41: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
t_0 = a0.f_0.clone();
x_1 = k_strata_kernel_rules_roles_of_b70b3808_u(t_0, a3.clone());
t_2 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a2.clone())) };
t_3 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_4 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a2)) };
t_5 = k_std_map_empty_a5915e25();
t_6 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a0)) };
x_7 = Tstrata_kernel_expr_Env { f_0: t_2, f_1: t_3, f_2: t_4, f_3: t_5, f_4: a4, f_5: a3, f_6: x_1, f_7: t_6 };
t_8 = a1.f_3.clone();
t_9 = k_std_map_values_8ee93d36(t_8);
t_10 = Tstd_Option_a4668637 { v: Arc::new(__nm_Tstd_Option_a4668637::C0) };
t_11 = t_10;
t_13 = 0u64;
t_14 = (t_9.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.rules.constraint_breaks");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = t_9[__nm_ix(t_13)].clone();
{ let __nm_s = t_11.clone();
match &*__nm_s.v {
__nm_Tstd_Option_a4668637::C0 => {
t_16 = t_12.f_1.clone();
x_17 = k_strata_kernel_expr_eval_1a19cd7b_u(t_16, x_7.clone());
{ let __nm_s = x_17;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_18 = __f0.clone();
{ let __nm_s = v_18;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_28 = Tstd_Option_a4668637 { v: Arc::new(__nm_Tstd_Option_a4668637::C0) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_19 = __f0.clone();
t_20 = ((v_19) ^ (1u8));
if (t_20) != 0 {
t_21 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(1u8)) };
r_22 = Tstd_Option_a4668637 { v: Arc::new(__nm_Tstd_Option_a4668637::C1(t_21)) };
} else {
r_22 = Tstd_Option_a4668637 { v: Arc::new(__nm_Tstd_Option_a4668637::C0) };
}
r_28 = r_22;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_23 = __f0.clone();
r_28 = Tstd_Option_a4668637 { v: Arc::new(__nm_Tstd_Option_a4668637::C0) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_24 = __f0.clone();
r_28 = Tstd_Option_a4668637 { v: Arc::new(__nm_Tstd_Option_a4668637::C0) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_25 = __f0.clone();
r_28 = Tstd_Option_a4668637 { v: Arc::new(__nm_Tstd_Option_a4668637::C0) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_26 = __f0.clone();
r_28 = Tstd_Option_a4668637 { v: Arc::new(__nm_Tstd_Option_a4668637::C0) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_27 = __f0.clone();
r_28 = Tstd_Option_a4668637 { v: Arc::new(__nm_Tstd_Option_a4668637::C0) };
}
_ => {
__nm_trap();
}
}
}
r_36 = r_28;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_29 = __f0.clone();
t_30 = t_12.f_1.clone();
t_31 = k_strata_kernel_rules_missing_error_4c4b271b_u(t_30, x_7.clone());
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_32 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(1u8)) };
r_35 = Tstd_Option_a4668637 { v: Arc::new(__nm_Tstd_Option_a4668637::C1(t_32)) };
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_33 = __f0.clone();
t_34 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(v_33)) };
r_35 = Tstd_Option_a4668637 { v: Arc::new(__nm_Tstd_Option_a4668637::C1(t_34)) };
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
r_38 = r_36;
}
__nm_Tstd_Option_a4668637::C1(__f0) => {
v_37 = __f0.clone();
r_38 = t_11;
}
_ => {
__nm_trap();
}
}
}
t_11 = r_38;
t_13 = (t_13).wrapping_add(1u64);
}
x_39 = t_11;
{ let __nm_s = x_39;
match &*__nm_s.v {
__nm_Tstd_Option_a4668637::C0 => {
r_41 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}
__nm_Tstd_Option_a4668637::C1(__f0) => {
v_40 = __f0.clone();
r_41 = v_40;
}
_ => {
__nm_trap();
}
}
}
return r_41;
}

pub fn k_strata_kernel_schema_TenantSchema_referr_3cb62d2c_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId) -> Arc<Vec<Tstd_Tuple3_1c1ab26c>> {
let mut t_0: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_ObjectTypeDef>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstd_Tuple3_1c1ab26c>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple3_1c1ab26c>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Tstd_Tuple3_1c1ab26c>> = Arc::new(Vec::new());
let mut t_11: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_15: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_16: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_17: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: Tstd_Tuple3_1c1ab26c = Tstd_Tuple3_1c1ab26c::__nm_zero();
let mut r_22: Arc<Vec<Tstd_Tuple3_1c1ab26c>> = Arc::new(Vec::new());
let mut r_23: Arc<Vec<Tstd_Tuple3_1c1ab26c>> = Arc::new(Vec::new());
t_0 = a0.f_1.clone();
t_1 = k_std_map_values_0e7cc881(t_0);
t_2 = Arc::new(Vec::<Tstd_Tuple3_1c1ab26c>::new());
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.schema.TenantSchema.referrers");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = t_4.f_2.clone();
t_9 = k_std_map_values_e3472a93(t_8);
t_10 = t_3;
t_12 = 0u64;
t_13 = (t_9.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.schema.TenantSchema.referrers");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_9[__nm_ix(t_12)].clone();
t_15 = t_11.f_2.clone();
t_16 = k_strata_kernel_types_FieldType_ref_target_01044950(t_15);
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_23 = t_10;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_17 = __f0.clone();
t_18 = v_17.f_0.clone();
t_19 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_18, a1.clone());
if (t_19) != 0 {
t_20 = v_17.f_2.clone();
t_21 = Tstd_Tuple3_1c1ab26c { f_0: t_4.clone(), f_1: t_11, f_2: t_20 };
r_22 = { let mut __t = t_10; let __v = t_21; __nm_push("strata.kernel.schema.TenantSchema.referrers", &mut __t, __v); __t };
} else {
r_22 = t_10;
}
r_23 = r_22;
}
_ => {
__nm_trap();
}
}
}
t_10 = r_23;
t_12 = (t_12).wrapping_add(1u64);
}
t_3 = t_10;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_SettingAllowed, mut a3: Tstrata_types_Value) -> Tstd_Option_930dde03 {
let mut v_0: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_3: Arc<dyn Fn(Tstrata_types_Value) -> u8> = (Arc::new(|_p0: Tstrata_types_Value| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>);
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstd_Tuple3_738af0b6 = Tstd_Tuple3_738af0b6::__nm_zero();
let mut r_10: Tstd_Option_930dde03 = Tstd_Option_930dde03::__nm_zero();
let mut v_11: i64 = 0i64;
let mut v_12: i64 = 0i64;
let mut t_13: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_14: Big = Big::default();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Big = Big::default();
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Tstd_Tuple3_738af0b6 = Tstd_Tuple3_738af0b6::__nm_zero();
let mut v_22: u8 = 0u8;
let mut t_23: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_24: Big = Big::default();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Big = Big::default();
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Tstd_Tuple3_738af0b6 = Tstd_Tuple3_738af0b6::__nm_zero();
let mut v_32: i64 = 0i64;
let mut t_33: u8 = 0u8;
let mut t_34: u8 = 0u8;
let mut t_35: u8 = 0u8;
let mut t_36: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_37: Big = Big::default();
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Big = Big::default();
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Tstd_Tuple3_738af0b6 = Tstd_Tuple3_738af0b6::__nm_zero();
let mut r_45: Tstd_Option_930dde03 = Tstd_Option_930dde03::__nm_zero();
let mut v_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_48: Big = Big::default();
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Big = Big::default();
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Tstd_Tuple3_738af0b6 = Tstd_Tuple3_738af0b6::__nm_zero();
let mut v_56: i64 = 0i64;
let mut t_57: u8 = 0u8;
let mut t_58: u8 = 0u8;
let mut t_59: u8 = 0u8;
let mut t_60: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_61: Big = Big::default();
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Big = Big::default();
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Tstd_Tuple3_738af0b6 = Tstd_Tuple3_738af0b6::__nm_zero();
let mut r_69: Tstd_Option_930dde03 = Tstd_Option_930dde03::__nm_zero();
let mut v_70: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_71: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_72: Big = Big::default();
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Big = Big::default();
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Tstd_Tuple3_738af0b6 = Tstd_Tuple3_738af0b6::__nm_zero();
let mut v_80: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_81: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_82: Big = Big::default();
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Big = Big::default();
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Tstd_Tuple3_738af0b6 = Tstd_Tuple3_738af0b6::__nm_zero();
let mut r_90: Tstd_Option_930dde03 = Tstd_Option_930dde03::__nm_zero();
let mut v_91: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_92: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_93: Tstd_Tuple3_738af0b6 = Tstd_Tuple3_738af0b6::__nm_zero();
let mut v_94: u8 = 0u8;
let mut t_95: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_96: Tstd_Tuple3_738af0b6 = Tstd_Tuple3_738af0b6::__nm_zero();
let mut v_97: i64 = 0i64;
let mut t_98: u8 = 0u8;
let mut x_99: u64 = 0u64;
let mut t_100: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_101: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_102: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_103: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_104: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_105: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_106: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_107: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_108: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_109: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut t_110: Tstd_Tuple2_2c640bef = Tstd_Tuple2_2c640bef::__nm_zero();
let mut r_111: u8 = 0u8;
let mut r_112: u8 = 0u8;
let mut t_113: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_114: Big = Big::default();
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Arc<str> = Arc::<str>::from("");
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Tstd_Tuple3_738af0b6 = Tstd_Tuple3_738af0b6::__nm_zero();
let mut r_122: Tstd_Option_930dde03 = Tstd_Option_930dde03::__nm_zero();
let mut v_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_125: Tstd_Tuple3_738af0b6 = Tstd_Tuple3_738af0b6::__nm_zero();
let mut v_126: i64 = 0i64;
let mut t_127: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_128: Tstd_Tuple3_738af0b6 = Tstd_Tuple3_738af0b6::__nm_zero();
let mut v_129: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_130: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_131: Tstd_Tuple3_738af0b6 = Tstd_Tuple3_738af0b6::__nm_zero();
let mut v_132: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_133: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_134: Tstd_Tuple3_738af0b6 = Tstd_Tuple3_738af0b6::__nm_zero();
let mut r_135: Tstd_Option_930dde03 = Tstd_Option_930dde03::__nm_zero();
let mut r_136: Tstd_Option_930dde03 = Tstd_Option_930dde03::__nm_zero();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstrata_types_SettingAllowed::C0(__f0) => {
v_0 = __f0.clone();
t_3 = { let __c0 = a3.clone(); (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_l_1(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
t_4 = k_std_array_any_8ead2542_u(t_3, v_0);
t_5 = ((t_4) ^ (1u8));
if (t_5) != 0 {
t_6 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_7 = k_strata_kernel_debug_types_Value_e585e563(a3);
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(" is not one of the values the setting allows")));
t_9 = Tstd_Tuple3_738af0b6 { f_0: t_6, f_1: Arc::<str>::from("setting:value_is_allowed"), f_2: t_8 };
r_10 = Tstd_Option_930dde03 { v: Arc::new(__nm_Tstd_Option_930dde03::C1(t_9)) };
} else {
r_10 = Tstd_Option_930dde03 { v: Arc::new(__nm_Tstd_Option_930dde03::C0) };
}
r_136 = r_10;
}
__nm_Tstrata_types_SettingAllowed::C1(__f0, __f1) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
{ let __nm_s = a3;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_13 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_14 = __nm_bofs(((v_11) as i128));
t_15 = __nm_bdec(t_14);
t_16 = __nm_bofs(((v_12) as i128));
t_17 = __nm_bdec(t_16);
t_18 = __nm_cat(&*(Arc::<str>::from(" to ")), &*(t_17));
t_19 = __nm_cat(&*(t_15), &*(t_18));
t_20 = __nm_cat(&*(Arc::<str>::from("the setting takes a whole number from ")), &*(t_19));
t_21 = Tstd_Tuple3_738af0b6 { f_0: t_13, f_1: Arc::<str>::from("setting:value_in_range"), f_2: t_20 };
r_90 = Tstd_Option_930dde03 { v: Arc::new(__nm_Tstd_Option_930dde03::C1(t_21)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_22 = __f0.clone();
t_23 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_24 = __nm_bofs(((v_11) as i128));
t_25 = __nm_bdec(t_24);
t_26 = __nm_bofs(((v_12) as i128));
t_27 = __nm_bdec(t_26);
t_28 = __nm_cat(&*(Arc::<str>::from(" to ")), &*(t_27));
t_29 = __nm_cat(&*(t_25), &*(t_28));
t_30 = __nm_cat(&*(Arc::<str>::from("the setting takes a whole number from ")), &*(t_29));
t_31 = Tstd_Tuple3_738af0b6 { f_0: t_23, f_1: Arc::<str>::from("setting:value_in_range"), f_2: t_30 };
r_90 = Tstd_Option_930dde03 { v: Arc::new(__nm_Tstd_Option_930dde03::C1(t_31)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_32 = __f0.clone();
t_33 = (((v_11) <= (v_32)) as u8);
t_34 = (((v_32) <= (v_12)) as u8);
t_35 = ((t_33) & (t_34));
if (t_35) != 0 {
r_45 = Tstd_Option_930dde03 { v: Arc::new(__nm_Tstd_Option_930dde03::C0) };
} else {
t_36 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_37 = __nm_bofs(((v_11) as i128));
t_38 = __nm_bdec(t_37);
t_39 = __nm_bofs(((v_12) as i128));
t_40 = __nm_bdec(t_39);
t_41 = __nm_cat(&*(Arc::<str>::from(" to ")), &*(t_40));
t_42 = __nm_cat(&*(t_38), &*(t_41));
t_43 = __nm_cat(&*(Arc::<str>::from("the setting takes a whole number from ")), &*(t_42));
t_44 = Tstd_Tuple3_738af0b6 { f_0: t_36, f_1: Arc::<str>::from("setting:value_in_range"), f_2: t_43 };
r_45 = Tstd_Option_930dde03 { v: Arc::new(__nm_Tstd_Option_930dde03::C1(t_44)) };
}
r_90 = r_45;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_46 = __f0.clone();
t_47 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_48 = __nm_bofs(((v_11) as i128));
t_49 = __nm_bdec(t_48);
t_50 = __nm_bofs(((v_12) as i128));
t_51 = __nm_bdec(t_50);
t_52 = __nm_cat(&*(Arc::<str>::from(" to ")), &*(t_51));
t_53 = __nm_cat(&*(t_49), &*(t_52));
t_54 = __nm_cat(&*(Arc::<str>::from("the setting takes a whole number from ")), &*(t_53));
t_55 = Tstd_Tuple3_738af0b6 { f_0: t_47, f_1: Arc::<str>::from("setting:value_in_range"), f_2: t_54 };
r_90 = Tstd_Option_930dde03 { v: Arc::new(__nm_Tstd_Option_930dde03::C1(t_55)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_56 = __f0.clone();
t_57 = (((v_11) <= (v_56)) as u8);
t_58 = (((v_56) <= (v_12)) as u8);
t_59 = ((t_57) & (t_58));
if (t_59) != 0 {
r_69 = Tstd_Option_930dde03 { v: Arc::new(__nm_Tstd_Option_930dde03::C0) };
} else {
t_60 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_61 = __nm_bofs(((v_11) as i128));
t_62 = __nm_bdec(t_61);
t_63 = __nm_bofs(((v_12) as i128));
t_64 = __nm_bdec(t_63);
t_65 = __nm_cat(&*(Arc::<str>::from(" to ")), &*(t_64));
t_66 = __nm_cat(&*(t_62), &*(t_65));
t_67 = __nm_cat(&*(Arc::<str>::from("the setting takes a whole number from ")), &*(t_66));
t_68 = Tstd_Tuple3_738af0b6 { f_0: t_60, f_1: Arc::<str>::from("setting:value_in_range"), f_2: t_67 };
r_69 = Tstd_Option_930dde03 { v: Arc::new(__nm_Tstd_Option_930dde03::C1(t_68)) };
}
r_90 = r_69;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_70 = __f0.clone();
t_71 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_72 = __nm_bofs(((v_11) as i128));
t_73 = __nm_bdec(t_72);
t_74 = __nm_bofs(((v_12) as i128));
t_75 = __nm_bdec(t_74);
t_76 = __nm_cat(&*(Arc::<str>::from(" to ")), &*(t_75));
t_77 = __nm_cat(&*(t_73), &*(t_76));
t_78 = __nm_cat(&*(Arc::<str>::from("the setting takes a whole number from ")), &*(t_77));
t_79 = Tstd_Tuple3_738af0b6 { f_0: t_71, f_1: Arc::<str>::from("setting:value_in_range"), f_2: t_78 };
r_90 = Tstd_Option_930dde03 { v: Arc::new(__nm_Tstd_Option_930dde03::C1(t_79)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_80 = __f0.clone();
t_81 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_82 = __nm_bofs(((v_11) as i128));
t_83 = __nm_bdec(t_82);
t_84 = __nm_bofs(((v_12) as i128));
t_85 = __nm_bdec(t_84);
t_86 = __nm_cat(&*(Arc::<str>::from(" to ")), &*(t_85));
t_87 = __nm_cat(&*(t_83), &*(t_86));
t_88 = __nm_cat(&*(Arc::<str>::from("the setting takes a whole number from ")), &*(t_87));
t_89 = Tstd_Tuple3_738af0b6 { f_0: t_81, f_1: Arc::<str>::from("setting:value_in_range"), f_2: t_88 };
r_90 = Tstd_Option_930dde03 { v: Arc::new(__nm_Tstd_Option_930dde03::C1(t_89)) };
}
_ => {
__nm_trap();
}
}
}
r_136 = r_90;
}
__nm_Tstrata_types_SettingAllowed::C2(__f0) => {
v_91 = __f0.clone();
{ let __nm_s = a3;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_92 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C9) };
t_93 = Tstd_Tuple3_738af0b6 { f_0: t_92, f_1: Arc::<str>::from("setting:value_names_a_record"), f_2: Arc::<str>::from("a reference names a record by its whole-number id") };
r_135 = Tstd_Option_930dde03 { v: Arc::new(__nm_Tstd_Option_930dde03::C1(t_93)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_94 = __f0.clone();
t_95 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C9) };
t_96 = Tstd_Tuple3_738af0b6 { f_0: t_95, f_1: Arc::<str>::from("setting:value_names_a_record"), f_2: Arc::<str>::from("a reference names a record by its whole-number id") };
r_135 = Tstd_Option_930dde03 { v: Arc::new(__nm_Tstd_Option_930dde03::C1(t_96)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_97 = __f0.clone();
t_98 = ((((0u64 as i64)) <= (v_97)) as u8);
if (t_98) != 0 {
x_99 = ((v_97) as u64);
t_100 = Tstrata_types_RecordId { f_0: x_99 };
t_101 = k_strata_kernel_state_TenantState_record_0f3416b9_u(a0.clone(), v_91.clone(), t_100);
{ let __nm_s = t_101;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_111 = 0u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_102 = __f0.clone();
t_103 = a0.f_5.clone();
t_104 = a1.f_1.clone();
t_105 = a1.f_3.clone();
t_106 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
t_107 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(v_91.clone())) };
t_108 = k_strata_kernel_rules_Subject_stored_2b30de6e(v_102);
t_109 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) };
t_110 = k_strata_kernel_rules_authorize_6067ffab_u(a0, t_103, t_104, t_105, t_106, t_107, t_108, t_109);
r_111 = t_110.f_0.clone();
}
_ => {
__nm_trap();
}
}
}
r_112 = r_111;
} else {
r_112 = 0u8;
}
if (r_112) != 0 {
r_122 = Tstd_Option_930dde03 { v: Arc::new(__nm_Tstd_Option_930dde03::C0) };
} else {
t_113 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_114 = __nm_bofs(((v_97) as i128));
t_115 = __nm_bdec(t_114);
t_116 = v_91.f_0.clone();
t_117 = __nm_cat(&*(t_116), &*(Arc::<str>::from(" is one the writer may read")));
t_118 = __nm_cat(&*(Arc::<str>::from(" of ")), &*(t_117));
t_119 = __nm_cat(&*(t_115), &*(t_118));
t_120 = __nm_cat(&*(Arc::<str>::from("no record ")), &*(t_119));
t_121 = Tstd_Tuple3_738af0b6 { f_0: t_113, f_1: Arc::<str>::from("setting:record_is_readable"), f_2: t_120 };
r_122 = Tstd_Option_930dde03 { v: Arc::new(__nm_Tstd_Option_930dde03::C1(t_121)) };
}
r_135 = r_122;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_123 = __f0.clone();
t_124 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C9) };
t_125 = Tstd_Tuple3_738af0b6 { f_0: t_124, f_1: Arc::<str>::from("setting:value_names_a_record"), f_2: Arc::<str>::from("a reference names a record by its whole-number id") };
r_135 = Tstd_Option_930dde03 { v: Arc::new(__nm_Tstd_Option_930dde03::C1(t_125)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_126 = __f0.clone();
t_127 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C9) };
t_128 = Tstd_Tuple3_738af0b6 { f_0: t_127, f_1: Arc::<str>::from("setting:value_names_a_record"), f_2: Arc::<str>::from("a reference names a record by its whole-number id") };
r_135 = Tstd_Option_930dde03 { v: Arc::new(__nm_Tstd_Option_930dde03::C1(t_128)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_129 = __f0.clone();
t_130 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C9) };
t_131 = Tstd_Tuple3_738af0b6 { f_0: t_130, f_1: Arc::<str>::from("setting:value_names_a_record"), f_2: Arc::<str>::from("a reference names a record by its whole-number id") };
r_135 = Tstd_Option_930dde03 { v: Arc::new(__nm_Tstd_Option_930dde03::C1(t_131)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_132 = __f0.clone();
t_133 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C9) };
t_134 = Tstd_Tuple3_738af0b6 { f_0: t_133, f_1: Arc::<str>::from("setting:value_names_a_record"), f_2: Arc::<str>::from("a reference names a record by its whole-number id") };
r_135 = Tstd_Option_930dde03 { v: Arc::new(__nm_Tstd_Option_930dde03::C1(t_134)) };
}
_ => {
__nm_trap();
}
}
}
r_136 = r_135;
}
_ => {
__nm_trap();
}
}
}
return r_136;
}

pub fn k_strata_kernel_settings_allowed_problem_a3fa7e2f_u_l_1(mut cp_2: Tstrata_types_Value, mut a0: Tstrata_types_Value) -> u8 {
return k_strata_types_Value_eq_f48447d0_u(a0, cp_2);
}

pub fn k_strata_kernel_settings_refuse_919fcf01_u(mut a0: Arc<Vec<Tstrata_types_Check>>, mut a1: Tstrata_types_ErrorKind, mut a2: Arc<str>, mut a3: Arc<str>) -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_1: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_intent_DomainError_new_996df661_u(a1, a3.clone());
t_1 = k_strata_kernel_intent_Check_fail_a37ca752_u(a2, a3);
t_2 = { let mut __t = a0; let __v = t_1; __nm_push("strata.kernel.settings.refuse", &mut __t, __v); __t };
return k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_0, t_2);
}

pub fn k_strata_kernel_settings_write_setting_0e5ebbcf_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_SettingId, mut a3: Tstrata_types_SettingLevel, mut a4: Tstd_Option_55a4d743, mut a5: Tstd_Option_c822ccc5, mut a6: u64) -> Tstrata_types_Result_f661cfd8 {
let mut t_0: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_3: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_6: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_7: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_8: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_11: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_13: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut x_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut x_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_18: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_19: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_20: u8 = 0u8;
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_23: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_24: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_25: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut t_26: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_30: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_33: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_34: u8 = 0u8;
let mut r_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_37: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_38: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut r_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_43: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_46: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut r_48: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut v_49: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut t_50: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut r_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_55: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut r_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_60: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_61: Tstd_Option_f234e490 = Tstd_Option_f234e490::__nm_zero();
let mut t_62: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_66: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut r_68: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut t_69: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut r_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_74: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut r_75: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut x_76: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut v_77: Arc<str> = Arc::<str>::from("");
let mut v_78: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_79: u8 = 0u8;
let mut t_80: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_81: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_82: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_85: Tstd_Option_94b86190 = Tstd_Option_94b86190::__nm_zero();
let mut t_86: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_89: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_90: Tstrata_types_SettingAllowed = Tstrata_types_SettingAllowed::__nm_zero();
let mut t_91: Tstd_Option_930dde03 = Tstd_Option_930dde03::__nm_zero();
let mut t_92: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_95: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_96: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_99: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_100: Tstd_Tuple3_738af0b6 = Tstd_Tuple3_738af0b6::__nm_zero();
let mut t_101: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_104: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_105: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_113: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut r_114: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut v_115: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut t_116: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_117: Arc<str> = Arc::<str>::from("");
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_123: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut r_124: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut r_125: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut x_126: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut v_127: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_128: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_129: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_130: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_131: Tstd_Map_dc9deafb = Tstd_Map_dc9deafb::__nm_zero();
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut r_133: Tstd_Option_deb35bda = Tstd_Option_deb35bda::__nm_zero();
let mut x_134: Tstd_Option_deb35bda = Tstd_Option_deb35bda::__nm_zero();
let mut v_135: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut r_136: u64 = 0u64;
let mut x_137: u64 = 0u64;
let mut t_138: u8 = 0u8;
let mut t_139: Big = Big::default();
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut t_141: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_142: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_143: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_144: u8 = 0u8;
let mut v_145: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut r_146: u8 = 0u8;
let mut t_147: u8 = 0u8;
let mut t_148: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut t_151: Arc<str> = Arc::<str>::from("");
let mut t_152: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_153: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_154: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_155: Tstd_Map_dc9deafb = Tstd_Map_dc9deafb::__nm_zero();
let mut r_156: Big = Big::default();
let mut x_157: Big = Big::default();
let mut v_158: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_159: u8 = 0u8;
let mut v_160: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut r_161: u8 = 0u8;
let mut t_162: Big = Big::default();
let mut t_163: u8 = 0u8;
let mut t_164: u8 = 0u8;
let mut t_165: u8 = 0u8;
let mut t_166: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_167: Arc<str> = Arc::<str>::from("");
let mut t_168: Big = Big::default();
let mut t_169: Arc<str> = Arc::<str>::from("");
let mut t_170: Arc<str> = Arc::<str>::from("");
let mut t_171: Arc<str> = Arc::<str>::from("");
let mut t_172: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_173: u64 = 0u64;
let mut x_174: u64 = 0u64;
let mut v_175: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_176: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_177: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut r_178: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut x_179: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_180: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_181: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_182: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_183: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_184: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_185: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_186: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_187: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_188: Tstrata_kernel_settings_SettingDecision = Tstrata_kernel_settings_SettingDecision::__nm_zero();
let mut r_189: Tstrata_types_Result_f661cfd8 = Tstrata_types_Result_f661cfd8::__nm_zero();
let mut r_190: Tstrata_types_Result_f661cfd8 = Tstrata_types_Result_f661cfd8::__nm_zero();
let mut t_191: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_192: Arc<str> = Arc::<str>::from("");
let mut t_193: Big = Big::default();
let mut t_194: Arc<str> = Arc::<str>::from("");
let mut t_195: Big = Big::default();
let mut t_196: Arc<str> = Arc::<str>::from("");
let mut t_197: Arc<str> = Arc::<str>::from("");
let mut t_198: Arc<str> = Arc::<str>::from("");
let mut t_199: Arc<str> = Arc::<str>::from("");
let mut t_200: Arc<str> = Arc::<str>::from("");
let mut t_201: Arc<str> = Arc::<str>::from("");
let mut t_202: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_203: Tstrata_types_Result_f661cfd8 = Tstrata_types_Result_f661cfd8::__nm_zero();
let mut v_204: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_205: Tstrata_types_Result_f661cfd8 = Tstrata_types_Result_f661cfd8::__nm_zero();
let mut v_206: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_207: Tstrata_types_Result_f661cfd8 = Tstrata_types_Result_f661cfd8::__nm_zero();
let mut t_208: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_209: Arc<str> = Arc::<str>::from("");
let mut r_210: Arc<str> = Arc::<str>::from("");
let mut t_211: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>);
let mut t_212: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_213: u8 = 0u8;
let mut r_214: Arc<str> = Arc::<str>::from("");
let mut t_215: Arc<str> = Arc::<str>::from("");
let mut t_216: Arc<str> = Arc::<str>::from("");
let mut t_217: Arc<str> = Arc::<str>::from("");
let mut t_218: Arc<str> = Arc::<str>::from("");
let mut t_219: Arc<str> = Arc::<str>::from("");
let mut t_220: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_221: Tstrata_types_Result_f661cfd8 = Tstrata_types_Result_f661cfd8::__nm_zero();
let mut r_222: Tstrata_types_Result_f661cfd8 = Tstrata_types_Result_f661cfd8::__nm_zero();
let mut t_223: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut r_224: Arc<str> = Arc::<str>::from("");
let mut t_225: Arc<str> = Arc::<str>::from("");
let mut t_226: Arc<str> = Arc::<str>::from("");
let mut t_227: Arc<str> = Arc::<str>::from("");
let mut t_228: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_229: Tstrata_types_Result_f661cfd8 = Tstrata_types_Result_f661cfd8::__nm_zero();
let mut x_230: Arc<str> = Arc::<str>::from("");
let mut t_231: Arc<str> = Arc::<str>::from("");
let mut x_232: Arc<str> = Arc::<str>::from("");
let mut t_233: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_234: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_235: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_236: u8 = 0u8;
let mut t_237: Arc<str> = Arc::<str>::from("");
let mut t_238: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_239: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_240: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_241: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut t_242: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_243: Arc<str> = Arc::<str>::from("");
let mut t_244: Arc<str> = Arc::<str>::from("");
let mut t_245: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_246: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_247: Arc<str> = Arc::<str>::from("");
let mut t_248: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_249: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_250: u8 = 0u8;
let mut r_251: Arc<str> = Arc::<str>::from("");
let mut t_252: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_253: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_254: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut r_255: Arc<str> = Arc::<str>::from("");
let mut t_256: Arc<str> = Arc::<str>::from("");
let mut t_257: Arc<str> = Arc::<str>::from("");
let mut t_258: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_259: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_260: Arc<str> = Arc::<str>::from("");
let mut t_261: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_262: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_263: Arc<str> = Arc::<str>::from("");
let mut r_264: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut v_265: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut t_266: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut r_267: Arc<str> = Arc::<str>::from("");
let mut t_268: Arc<str> = Arc::<str>::from("");
let mut t_269: Arc<str> = Arc::<str>::from("");
let mut t_270: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_271: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut r_272: Arc<str> = Arc::<str>::from("");
let mut t_273: Arc<str> = Arc::<str>::from("");
let mut t_274: Arc<str> = Arc::<str>::from("");
let mut t_275: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_276: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_277: Tstd_Option_f234e490 = Tstd_Option_f234e490::__nm_zero();
let mut t_278: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_279: Arc<str> = Arc::<str>::from("");
let mut t_280: Arc<str> = Arc::<str>::from("");
let mut t_281: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_282: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_283: Arc<str> = Arc::<str>::from("");
let mut r_284: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut t_285: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut r_286: Arc<str> = Arc::<str>::from("");
let mut t_287: Arc<str> = Arc::<str>::from("");
let mut t_288: Arc<str> = Arc::<str>::from("");
let mut t_289: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_290: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut r_291: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut x_292: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut v_293: Arc<str> = Arc::<str>::from("");
let mut v_294: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_295: u8 = 0u8;
let mut t_296: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_297: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_298: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_299: Arc<str> = Arc::<str>::from("");
let mut t_300: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_301: Tstd_Option_94b86190 = Tstd_Option_94b86190::__nm_zero();
let mut t_302: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_303: Arc<str> = Arc::<str>::from("");
let mut t_304: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_305: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_306: Tstrata_types_SettingAllowed = Tstrata_types_SettingAllowed::__nm_zero();
let mut t_307: Tstd_Option_930dde03 = Tstd_Option_930dde03::__nm_zero();
let mut t_308: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_309: Arc<str> = Arc::<str>::from("");
let mut t_310: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_311: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_312: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_313: Arc<str> = Arc::<str>::from("");
let mut t_314: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_315: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_316: Tstd_Tuple3_738af0b6 = Tstd_Tuple3_738af0b6::__nm_zero();
let mut t_317: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_318: Arc<str> = Arc::<str>::from("");
let mut t_319: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_320: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_321: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_322: Arc<str> = Arc::<str>::from("");
let mut t_323: Arc<str> = Arc::<str>::from("");
let mut t_324: Arc<str> = Arc::<str>::from("");
let mut t_325: Arc<str> = Arc::<str>::from("");
let mut t_326: Arc<str> = Arc::<str>::from("");
let mut t_327: Arc<str> = Arc::<str>::from("");
let mut t_328: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_329: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut r_330: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut v_331: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut t_332: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_333: Arc<str> = Arc::<str>::from("");
let mut t_334: Arc<str> = Arc::<str>::from("");
let mut t_335: Arc<str> = Arc::<str>::from("");
let mut t_336: Arc<str> = Arc::<str>::from("");
let mut t_337: Arc<str> = Arc::<str>::from("");
let mut t_338: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_339: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut r_340: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut r_341: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut x_342: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut v_343: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_344: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_345: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_346: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_347: Tstd_Map_dc9deafb = Tstd_Map_dc9deafb::__nm_zero();
let mut t_348: Arc<str> = Arc::<str>::from("");
let mut r_349: Tstd_Option_deb35bda = Tstd_Option_deb35bda::__nm_zero();
let mut x_350: Tstd_Option_deb35bda = Tstd_Option_deb35bda::__nm_zero();
let mut v_351: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut r_352: u64 = 0u64;
let mut x_353: u64 = 0u64;
let mut t_354: u8 = 0u8;
let mut t_355: Big = Big::default();
let mut t_356: Arc<str> = Arc::<str>::from("");
let mut t_357: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_358: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_359: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_360: u8 = 0u8;
let mut v_361: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut r_362: u8 = 0u8;
let mut t_363: u8 = 0u8;
let mut t_364: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_365: Arc<str> = Arc::<str>::from("");
let mut t_366: Arc<str> = Arc::<str>::from("");
let mut t_367: Arc<str> = Arc::<str>::from("");
let mut t_368: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_369: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_370: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_371: Tstd_Map_dc9deafb = Tstd_Map_dc9deafb::__nm_zero();
let mut r_372: Big = Big::default();
let mut x_373: Big = Big::default();
let mut v_374: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_375: u8 = 0u8;
let mut v_376: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut r_377: u8 = 0u8;
let mut t_378: Big = Big::default();
let mut t_379: u8 = 0u8;
let mut t_380: u8 = 0u8;
let mut t_381: u8 = 0u8;
let mut t_382: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_383: Arc<str> = Arc::<str>::from("");
let mut t_384: Big = Big::default();
let mut t_385: Arc<str> = Arc::<str>::from("");
let mut t_386: Arc<str> = Arc::<str>::from("");
let mut t_387: Arc<str> = Arc::<str>::from("");
let mut t_388: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_389: u64 = 0u64;
let mut x_390: u64 = 0u64;
let mut v_391: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_392: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_393: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut r_394: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut x_395: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_396: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_397: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_398: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_399: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_400: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_401: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_402: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_403: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_404: Tstrata_kernel_settings_SettingDecision = Tstrata_kernel_settings_SettingDecision::__nm_zero();
let mut r_405: Tstrata_types_Result_f661cfd8 = Tstrata_types_Result_f661cfd8::__nm_zero();
let mut r_406: Tstrata_types_Result_f661cfd8 = Tstrata_types_Result_f661cfd8::__nm_zero();
let mut t_407: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_408: Arc<str> = Arc::<str>::from("");
let mut t_409: Big = Big::default();
let mut t_410: Arc<str> = Arc::<str>::from("");
let mut t_411: Big = Big::default();
let mut t_412: Arc<str> = Arc::<str>::from("");
let mut t_413: Arc<str> = Arc::<str>::from("");
let mut t_414: Arc<str> = Arc::<str>::from("");
let mut t_415: Arc<str> = Arc::<str>::from("");
let mut t_416: Arc<str> = Arc::<str>::from("");
let mut t_417: Arc<str> = Arc::<str>::from("");
let mut t_418: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_419: Tstrata_types_Result_f661cfd8 = Tstrata_types_Result_f661cfd8::__nm_zero();
let mut v_420: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_421: Tstrata_types_Result_f661cfd8 = Tstrata_types_Result_f661cfd8::__nm_zero();
let mut v_422: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_423: Tstrata_types_Result_f661cfd8 = Tstrata_types_Result_f661cfd8::__nm_zero();
let mut t_424: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_425: Arc<str> = Arc::<str>::from("");
let mut r_426: Arc<str> = Arc::<str>::from("");
let mut t_427: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>);
let mut t_428: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_429: u8 = 0u8;
let mut r_430: Arc<str> = Arc::<str>::from("");
let mut t_431: Arc<str> = Arc::<str>::from("");
let mut t_432: Arc<str> = Arc::<str>::from("");
let mut t_433: Arc<str> = Arc::<str>::from("");
let mut t_434: Arc<str> = Arc::<str>::from("");
let mut t_435: Arc<str> = Arc::<str>::from("");
let mut t_436: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_437: Tstrata_types_Result_f661cfd8 = Tstrata_types_Result_f661cfd8::__nm_zero();
let mut r_438: Tstrata_types_Result_f661cfd8 = Tstrata_types_Result_f661cfd8::__nm_zero();
let mut t_439: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut r_440: Arc<str> = Arc::<str>::from("");
let mut t_441: Arc<str> = Arc::<str>::from("");
let mut t_442: Arc<str> = Arc::<str>::from("");
let mut t_443: Arc<str> = Arc::<str>::from("");
let mut t_444: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_445: Tstrata_types_Result_f661cfd8 = Tstrata_types_Result_f661cfd8::__nm_zero();
let mut t_446: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_447: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut t_448: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_449: Arc<str> = Arc::<str>::from("");
let mut t_450: Arc<str> = Arc::<str>::from("");
let mut t_451: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_452: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_453: Arc<str> = Arc::<str>::from("");
let mut t_454: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_455: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_456: u8 = 0u8;
let mut r_457: Arc<str> = Arc::<str>::from("");
let mut t_458: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_459: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_460: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut r_461: Arc<str> = Arc::<str>::from("");
let mut t_462: Arc<str> = Arc::<str>::from("");
let mut t_463: Arc<str> = Arc::<str>::from("");
let mut t_464: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_465: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_466: Arc<str> = Arc::<str>::from("");
let mut t_467: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_468: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_469: Arc<str> = Arc::<str>::from("");
let mut r_470: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut v_471: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut t_472: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut r_473: Arc<str> = Arc::<str>::from("");
let mut t_474: Arc<str> = Arc::<str>::from("");
let mut t_475: Arc<str> = Arc::<str>::from("");
let mut t_476: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_477: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut r_478: Arc<str> = Arc::<str>::from("");
let mut t_479: Arc<str> = Arc::<str>::from("");
let mut t_480: Arc<str> = Arc::<str>::from("");
let mut t_481: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_482: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_483: Tstd_Option_f234e490 = Tstd_Option_f234e490::__nm_zero();
let mut t_484: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_485: Arc<str> = Arc::<str>::from("");
let mut t_486: Arc<str> = Arc::<str>::from("");
let mut t_487: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_488: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_489: Arc<str> = Arc::<str>::from("");
let mut r_490: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut t_491: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut r_492: Arc<str> = Arc::<str>::from("");
let mut t_493: Arc<str> = Arc::<str>::from("");
let mut t_494: Arc<str> = Arc::<str>::from("");
let mut t_495: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_496: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut r_497: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut x_498: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
let mut v_499: Arc<str> = Arc::<str>::from("");
let mut v_500: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_501: u8 = 0u8;
let mut t_502: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_503: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_504: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_505: Arc<str> = Arc::<str>::from("");
let mut t_506: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_507: Tstd_Option_94b86190 = Tstd_Option_94b86190::__nm_zero();
let mut t_508: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_509: Arc<str> = Arc::<str>::from("");
let mut t_510: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_511: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_512: Tstrata_types_SettingAllowed = Tstrata_types_SettingAllowed::__nm_zero();
let mut t_513: Tstd_Option_930dde03 = Tstd_Option_930dde03::__nm_zero();
let mut t_514: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_515: Arc<str> = Arc::<str>::from("");
let mut t_516: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_517: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_518: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_519: Arc<str> = Arc::<str>::from("");
let mut t_520: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_521: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_522: Tstd_Tuple3_738af0b6 = Tstd_Tuple3_738af0b6::__nm_zero();
let mut t_523: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_524: Arc<str> = Arc::<str>::from("");
let mut t_525: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_526: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_527: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_528: Arc<str> = Arc::<str>::from("");
let mut t_529: Arc<str> = Arc::<str>::from("");
let mut t_530: Arc<str> = Arc::<str>::from("");
let mut t_531: Arc<str> = Arc::<str>::from("");
let mut t_532: Arc<str> = Arc::<str>::from("");
let mut t_533: Arc<str> = Arc::<str>::from("");
let mut t_534: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_535: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut r_536: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut v_537: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut t_538: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_539: Arc<str> = Arc::<str>::from("");
let mut t_540: Arc<str> = Arc::<str>::from("");
let mut t_541: Arc<str> = Arc::<str>::from("");
let mut t_542: Arc<str> = Arc::<str>::from("");
let mut t_543: Arc<str> = Arc::<str>::from("");
let mut t_544: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_545: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut r_546: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut r_547: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut x_548: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut v_549: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_550: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_551: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_552: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_553: Tstd_Map_dc9deafb = Tstd_Map_dc9deafb::__nm_zero();
let mut t_554: Arc<str> = Arc::<str>::from("");
let mut r_555: Tstd_Option_deb35bda = Tstd_Option_deb35bda::__nm_zero();
let mut x_556: Tstd_Option_deb35bda = Tstd_Option_deb35bda::__nm_zero();
let mut v_557: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut r_558: u64 = 0u64;
let mut x_559: u64 = 0u64;
let mut t_560: u8 = 0u8;
let mut t_561: Big = Big::default();
let mut t_562: Arc<str> = Arc::<str>::from("");
let mut t_563: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_564: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_565: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_566: u8 = 0u8;
let mut v_567: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut r_568: u8 = 0u8;
let mut t_569: u8 = 0u8;
let mut t_570: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_571: Arc<str> = Arc::<str>::from("");
let mut t_572: Arc<str> = Arc::<str>::from("");
let mut t_573: Arc<str> = Arc::<str>::from("");
let mut t_574: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_575: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_576: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_577: Tstd_Map_dc9deafb = Tstd_Map_dc9deafb::__nm_zero();
let mut r_578: Big = Big::default();
let mut x_579: Big = Big::default();
let mut v_580: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_581: u8 = 0u8;
let mut v_582: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut r_583: u8 = 0u8;
let mut t_584: Big = Big::default();
let mut t_585: u8 = 0u8;
let mut t_586: u8 = 0u8;
let mut t_587: u8 = 0u8;
let mut t_588: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_589: Arc<str> = Arc::<str>::from("");
let mut t_590: Big = Big::default();
let mut t_591: Arc<str> = Arc::<str>::from("");
let mut t_592: Arc<str> = Arc::<str>::from("");
let mut t_593: Arc<str> = Arc::<str>::from("");
let mut t_594: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_595: u64 = 0u64;
let mut x_596: u64 = 0u64;
let mut v_597: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_598: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_599: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut r_600: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut x_601: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_602: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_603: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_604: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_605: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_606: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_607: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_608: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_609: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_610: Tstrata_kernel_settings_SettingDecision = Tstrata_kernel_settings_SettingDecision::__nm_zero();
let mut r_611: Tstrata_types_Result_f661cfd8 = Tstrata_types_Result_f661cfd8::__nm_zero();
let mut r_612: Tstrata_types_Result_f661cfd8 = Tstrata_types_Result_f661cfd8::__nm_zero();
let mut t_613: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_614: Arc<str> = Arc::<str>::from("");
let mut t_615: Big = Big::default();
let mut t_616: Arc<str> = Arc::<str>::from("");
let mut t_617: Big = Big::default();
let mut t_618: Arc<str> = Arc::<str>::from("");
let mut t_619: Arc<str> = Arc::<str>::from("");
let mut t_620: Arc<str> = Arc::<str>::from("");
let mut t_621: Arc<str> = Arc::<str>::from("");
let mut t_622: Arc<str> = Arc::<str>::from("");
let mut t_623: Arc<str> = Arc::<str>::from("");
let mut t_624: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_625: Tstrata_types_Result_f661cfd8 = Tstrata_types_Result_f661cfd8::__nm_zero();
let mut v_626: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_627: Tstrata_types_Result_f661cfd8 = Tstrata_types_Result_f661cfd8::__nm_zero();
let mut v_628: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_629: Tstrata_types_Result_f661cfd8 = Tstrata_types_Result_f661cfd8::__nm_zero();
let mut t_630: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_631: Arc<str> = Arc::<str>::from("");
let mut r_632: Arc<str> = Arc::<str>::from("");
let mut t_633: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>);
let mut t_634: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_635: u8 = 0u8;
let mut r_636: Arc<str> = Arc::<str>::from("");
let mut t_637: Arc<str> = Arc::<str>::from("");
let mut t_638: Arc<str> = Arc::<str>::from("");
let mut t_639: Arc<str> = Arc::<str>::from("");
let mut t_640: Arc<str> = Arc::<str>::from("");
let mut t_641: Arc<str> = Arc::<str>::from("");
let mut t_642: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_643: Tstrata_types_Result_f661cfd8 = Tstrata_types_Result_f661cfd8::__nm_zero();
let mut r_644: Tstrata_types_Result_f661cfd8 = Tstrata_types_Result_f661cfd8::__nm_zero();
let mut r_645: Tstrata_types_Result_f661cfd8 = Tstrata_types_Result_f661cfd8::__nm_zero();
let mut r_646: Tstrata_types_Result_f661cfd8 = Tstrata_types_Result_f661cfd8::__nm_zero();
t_0 = a1.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
t_1 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_2 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_3 = k_strata_kernel_settings_refuse_919fcf01_u(t_1, t_2, Arc::<str>::from("setting:caller_is_a_person"), Arc::<str>::from("only a signed-in person writes a setting"));
r_646 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_3)) };
}
__nm_Tstrata_types_Principal::C1 => {
t_4 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_5 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_6 = k_strata_kernel_settings_refuse_919fcf01_u(t_4, t_5, Arc::<str>::from("setting:caller_is_a_person"), Arc::<str>::from("only a signed-in person writes a setting"));
r_646 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_6)) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_7 = __f0.clone();
t_8 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_9 = v_7.f_0.clone();
t_10 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("setting:caller_is_a_person"), t_9);
x_11 = { let mut __t = t_8; let __v = t_10; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
t_12 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_13 = k_strata_kernel_settings_refuse_919fcf01_u(x_11, t_12, Arc::<str>::from("setting:platform_level_is_the_control_planes"), Arc::<str>::from("the platform level of a setting is written by the control plane"));
r_645 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_13)) };
}
__nm_Tstrata_types_SettingLevel::C1 => {
x_14 = k_strata_kernel_settings_SETTING_WRITE_TEN_d4d4d81c(0u8);
t_15 = k_strata_kernel_settings_SETTING_WRITE_TEN_d4d4d81c(0u8);
x_16 = __nm_cat(&*(Arc::<str>::from("permission:capability:")), &*(t_15));
t_17 = a1.f_1.clone();
t_18 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(x_14.clone())) };
t_19 = k_std_set_singleton_448112f6(t_18);
t_20 = k_strata_kernel_rules_holds_any_eacfda35_u(a0.clone(), t_17, t_19);
if (t_20) != 0 {
t_21 = __nm_cat(&*(Arc::<str>::from("holds ")), &*(x_14));
t_22 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(x_16, t_21);
x_23 = { let mut __t = x_11; let __v = t_22; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_24 = a0.f_5.clone();
t_25 = k_strata_kernel_settings_definition_4873b07d_u(t_24, a2.clone());
{ let __nm_s = t_25;
match &*__nm_s.v {
__nm_Tstd_Option_81423e43::C0 => {
t_26 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
t_27 = a2.f_0.clone();
t_28 = __nm_cat(&*(Arc::<str>::from("no setting ")), &*(t_27));
t_29 = k_strata_kernel_settings_refuse_919fcf01_u(x_23, t_26, Arc::<str>::from("setting:is_defined"), t_28);
r_222 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_29)) };
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
v_30 = __f0.clone();
t_31 = a2.f_0.clone();
t_32 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("setting:is_defined"), t_31);
x_33 = { let mut __t = x_23; let __v = t_32; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_34 = k_strata_kernel_settings_is_open_4b796051_u(v_30.clone(), a3.clone());
if (t_34) != 0 {
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_35 = Arc::<str>::from("platform");
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_35 = Arc::<str>::from("tenant");
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_35 = Arc::<str>::from("team");
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_35 = Arc::<str>::from("person");
}
_ => {
__nm_trap();
}
}
}
t_36 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("setting:level_is_open"), r_35);
x_37 = { let mut __t = x_33; let __v = t_36; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
{ let __nm_s = a4;
match &*__nm_s.v {
__nm_Tstd_Option_55a4d743::C0 => {
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
t_38 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_39 = Arc::<str>::from("platform");
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_39 = Arc::<str>::from("tenant");
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_39 = Arc::<str>::from("team");
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_39 = Arc::<str>::from("person");
}
_ => {
__nm_trap();
}
}
}
t_40 = __nm_cat(&*(r_39), &*(Arc::<str>::from(" level names no team")));
t_41 = __nm_cat(&*(Arc::<str>::from("a write at the ")), &*(t_40));
t_42 = k_strata_kernel_settings_refuse_919fcf01_u(x_37.clone(), t_38, Arc::<str>::from("setting:team_only_at_team_level"), t_41);
r_48 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_42)) };
}
__nm_Tstrata_types_SettingLevel::C1 => {
t_43 = a0.f_0.clone();
t_44 = t_43.f_0.clone();
r_48 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(t_44)) };
}
__nm_Tstrata_types_SettingLevel::C2 => {
t_45 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_46 = k_strata_kernel_settings_refuse_919fcf01_u(x_37.clone(), t_45, Arc::<str>::from("setting:team_named"), Arc::<str>::from("a write at the team level names the team"));
r_48 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_46)) };
}
__nm_Tstrata_types_SettingLevel::C3 => {
t_47 = v_7.f_0.clone();
r_48 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(t_47)) };
}
_ => {
__nm_trap();
}
}
}
r_75 = r_48;
}
__nm_Tstd_Option_55a4d743::C1(__f0) => {
v_49 = __f0.clone();
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
t_50 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_51 = Arc::<str>::from("platform");
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_51 = Arc::<str>::from("tenant");
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_51 = Arc::<str>::from("team");
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_51 = Arc::<str>::from("person");
}
_ => {
__nm_trap();
}
}
}
t_52 = __nm_cat(&*(r_51), &*(Arc::<str>::from(" level names no team")));
t_53 = __nm_cat(&*(Arc::<str>::from("a write at the ")), &*(t_52));
t_54 = k_strata_kernel_settings_refuse_919fcf01_u(x_37.clone(), t_50, Arc::<str>::from("setting:team_only_at_team_level"), t_53);
r_74 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_54)) };
}
__nm_Tstrata_types_SettingLevel::C1 => {
t_55 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_56 = Arc::<str>::from("platform");
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_56 = Arc::<str>::from("tenant");
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_56 = Arc::<str>::from("team");
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_56 = Arc::<str>::from("person");
}
_ => {
__nm_trap();
}
}
}
t_57 = __nm_cat(&*(r_56), &*(Arc::<str>::from(" level names no team")));
t_58 = __nm_cat(&*(Arc::<str>::from("a write at the ")), &*(t_57));
t_59 = k_strata_kernel_settings_refuse_919fcf01_u(x_37.clone(), t_55, Arc::<str>::from("setting:team_only_at_team_level"), t_58);
r_74 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_59)) };
}
__nm_Tstrata_types_SettingLevel::C2 => {
t_60 = a0.f_5.clone();
t_61 = k_strata_kernel_schema_TenantSchema_team_03cda6cd_u(t_60, v_49.clone());
{ let __nm_s = t_61;
match &*__nm_s.v {
__nm_Tstd_Option_f234e490::C0 => {
t_62 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_63 = v_49.f_0.clone();
t_64 = __nm_cat(&*(Arc::<str>::from("no team ")), &*(t_63));
t_65 = k_strata_kernel_settings_refuse_919fcf01_u(x_37.clone(), t_62, Arc::<str>::from("setting:team_exists"), t_64);
r_68 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_65)) };
}
__nm_Tstd_Option_f234e490::C1(__f0) => {
v_66 = __f0.clone();
t_67 = v_49.f_0.clone();
r_68 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(t_67)) };
}
_ => {
__nm_trap();
}
}
}
r_74 = r_68;
}
__nm_Tstrata_types_SettingLevel::C3 => {
t_69 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_70 = Arc::<str>::from("platform");
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_70 = Arc::<str>::from("tenant");
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_70 = Arc::<str>::from("team");
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_70 = Arc::<str>::from("person");
}
_ => {
__nm_trap();
}
}
}
t_71 = __nm_cat(&*(r_70), &*(Arc::<str>::from(" level names no team")));
t_72 = __nm_cat(&*(Arc::<str>::from("a write at the ")), &*(t_71));
t_73 = k_strata_kernel_settings_refuse_919fcf01_u(x_37.clone(), t_69, Arc::<str>::from("setting:team_only_at_team_level"), t_72);
r_74 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_73)) };
}
_ => {
__nm_trap();
}
}
}
r_75 = r_74;
}
_ => {
__nm_trap();
}
}
}
x_76 = r_75;
{ let __nm_s = x_76;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
v_77 = __f0.clone();
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_125 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(x_37)) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_78 = __f0.clone();
t_79 = k_strata_kernel_types_Value_is_null_1f043704(v_78.clone());
if (t_79) != 0 {
t_80 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C9) };
t_81 = k_strata_kernel_settings_refuse_919fcf01_u(x_37, t_80, Arc::<str>::from("setting:value_has_the_type"), Arc::<str>::from("a null is no value of a setting; remove the override instead"));
r_124 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_81)) };
} else {
t_82 = v_30.f_2.clone();
t_83 = t_82.f_0.clone();
t_84 = k_strata_kernel_settings_type_problem_e4ffa5bd_u(t_83, v_78.clone());
{ let __nm_s = t_84;
match &*__nm_s.v {
__nm_Tstd_Option_01f6520e::C0 => {
t_85 = v_30.f_8.clone();
{ let __nm_s = t_85;
match &*__nm_s.v {
__nm_Tstd_Option_94b86190::C0 => {
t_86 = v_30.f_2.clone();
t_87 = t_86.f_0.clone();
t_88 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("setting:value_has_the_type"), t_87);
t_89 = { let mut __t = x_37; let __v = t_88; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
r_114 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(t_89)) };
}
__nm_Tstd_Option_94b86190::C1(__f0) => {
v_90 = __f0.clone();
t_91 = k_strata_kernel_settings_allowed_problem_a3fa7e2f_u(a0.clone(), a1.clone(), v_90, v_78);
{ let __nm_s = t_91;
match &*__nm_s.v {
__nm_Tstd_Option_930dde03::C0 => {
t_92 = v_30.f_2.clone();
t_93 = t_92.f_0.clone();
t_94 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("setting:value_has_the_type"), t_93);
t_95 = { let mut __t = x_37; let __v = t_94; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_96 = v_30.f_2.clone();
t_97 = t_96.f_0.clone();
t_98 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("setting:value_is_allowed"), t_97);
t_99 = { let mut __t = t_95; let __v = t_98; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
r_113 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(t_99)) };
}
__nm_Tstd_Option_930dde03::C1(__f0) => {
v_100 = __f0.clone();
t_101 = v_30.f_2.clone();
t_102 = t_101.f_0.clone();
t_103 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("setting:value_has_the_type"), t_102);
t_104 = { let mut __t = x_37; let __v = t_103; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_105 = v_100.f_0.clone();
t_106 = v_100.f_1.clone();
t_107 = a2.f_0.clone();
t_108 = v_100.f_2.clone();
t_109 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_108));
t_110 = __nm_cat(&*(t_107), &*(t_109));
t_111 = __nm_cat(&*(Arc::<str>::from("setting ")), &*(t_110));
t_112 = k_strata_kernel_settings_refuse_919fcf01_u(t_104, t_105, t_106, t_111);
r_113 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_112)) };
}
_ => {
__nm_trap();
}
}
}
r_114 = r_113;
}
_ => {
__nm_trap();
}
}
}
r_123 = r_114;
}
__nm_Tstd_Option_01f6520e::C1(__f0) => {
v_115 = __f0.clone();
t_116 = v_115.f_0.clone();
t_117 = a2.f_0.clone();
t_118 = v_115.f_1.clone();
t_119 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_118));
t_120 = __nm_cat(&*(t_117), &*(t_119));
t_121 = __nm_cat(&*(Arc::<str>::from("setting ")), &*(t_120));
t_122 = k_strata_kernel_settings_refuse_919fcf01_u(x_37, t_116, Arc::<str>::from("setting:value_has_the_type"), t_121);
r_123 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_122)) };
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
x_126 = r_125;
{ let __nm_s = x_126;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c7820ccb::C0(__f0) => {
v_127 = __f0.clone();
t_128 = a0.f_8.clone();
{ let __nm_s = t_128;
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_133 = Tstd_Option_deb35bda { v: Arc::new(__nm_Tstd_Option_deb35bda::C0) };
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_129 = __f0.clone();
t_130 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_131 = v_129.f_0.clone();
t_132 = k_strata_kernel_settings_override_key_33b5d0f9_u(a2.clone(), a3.clone(), v_77.clone());
r_133 = k_std_map_get_13336c4e_u(t_130, t_131, t_132);
}
_ => {
__nm_trap();
}
}
}
x_134 = r_133;
{ let __nm_s = x_134.clone();
match &*__nm_s.v {
__nm_Tstd_Option_deb35bda::C0 => {
r_136 = 0u64;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
v_135 = __f0.clone();
r_136 = v_135.f_4.clone();
}
_ => {
__nm_trap();
}
}
}
x_137 = r_136;
t_138 = (((a6) == (x_137)) as u8);
if (t_138) != 0 {
t_139 = __nm_bofu(((x_137) as u128));
t_140 = __nm_bdec(t_139);
t_141 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("setting:revision_is_current"), t_140);
x_142 = { let mut __t = v_127; let __v = t_141; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_144 = 1u8;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_143 = __f0.clone();
r_144 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_134.clone();
match &*__nm_s.v {
__nm_Tstd_Option_deb35bda::C0 => {
r_146 = 1u8;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
v_145 = __f0.clone();
r_146 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_147 = ((r_144) & (r_146));
if (t_147) != 0 {
t_148 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_149 = a2.f_0.clone();
t_150 = __nm_cat(&*(t_149), &*(Arc::<str>::from(" to remove")));
t_151 = __nm_cat(&*(Arc::<str>::from("there is no override of ")), &*(t_150));
t_152 = k_strata_kernel_settings_refuse_919fcf01_u(x_142, t_148, Arc::<str>::from("setting:override_exists"), t_151);
r_190 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_152)) };
} else {
t_153 = a0.f_8.clone();
{ let __nm_s = t_153;
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_156 = Big::S(0i64);
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_154 = __f0.clone();
t_155 = v_154.f_0.clone();
r_156 = k_std_map_size_7f8d5389(t_155);
}
_ => {
__nm_trap();
}
}
}
x_157 = r_156;
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_159 = 0u8;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_158 = __f0.clone();
r_159 = 1u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_134;
match &*__nm_s.v {
__nm_Tstd_Option_deb35bda::C0 => {
r_161 = 1u8;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
v_160 = __f0.clone();
r_161 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_162 = k_strata_kernel_limits_MAX_SETTING_OVERRID_cee896eb(0u8);
t_163 = __nm_ble(t_162, x_157.clone());
t_164 = ((r_161) & (t_163));
t_165 = ((r_159) & (t_164));
if (t_165) != 0 {
t_166 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_167 = __nm_bdec(x_157);
t_168 = k_strata_kernel_limits_MAX_SETTING_OVERRID_cee896eb(0u8);
t_169 = __nm_bdec(t_168);
t_170 = __nm_cat(&*(Arc::<str>::from(" overrides is the maximum of ")), &*(t_169));
t_171 = __nm_cat(&*(t_167), &*(t_170));
t_172 = k_strata_kernel_settings_refuse_919fcf01_u(x_142, t_166, Arc::<str>::from("setting:overrides_within_the_maximum"), t_171);
r_189 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_172)) };
} else {
t_173 = k_strata_kernel_settings_tenant_revision_e2978f36_u(a0, a2.clone());
x_174 = (t_173).wrapping_add(1u64);
{ let __nm_s = a5;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_178 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C6(a2.clone(), a3.clone(), v_77.clone())) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_175 = __f0.clone();
t_176 = a1.f_3.clone();
t_177 = Tstrata_types_SettingOverride { f_0: a2.clone(), f_1: a3.clone(), f_2: v_77.clone(), f_3: v_175, f_4: x_174, f_5: v_7, f_6: t_176 };
r_178 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C5(t_177)) };
}
_ => {
__nm_trap();
}
}
}
x_179 = r_178;
t_180 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_181 = { let mut __t = t_180; let __v = x_179; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_182 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C7(a2.clone(), x_174)) };
t_183 = { let mut __t = t_181; let __v = t_182; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_184 = Arc::new(Vec::<Tstrata_types_EventBody>::new());
t_185 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C7(a2.clone(), a3, v_77)) };
t_186 = { let mut __t = t_184; let __v = t_185; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_187 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C7(a2, x_174)) };
t_188 = Tstrata_kernel_settings_SettingDecision { f_0: t_183, f_1: t_186, f_2: x_142, f_3: t_187 };
r_189 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C0(t_188)) };
}
r_190 = r_189;
}
r_203 = r_190;
} else {
t_191 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C16) };
t_192 = a2.f_0.clone();
t_193 = __nm_bofu(((x_137) as u128));
t_194 = __nm_bdec(t_193);
t_195 = __nm_bofu(((a6) as u128));
t_196 = __nm_bdec(t_195);
t_197 = __nm_cat(&*(Arc::<str>::from(", expected ")), &*(t_196));
t_198 = __nm_cat(&*(t_194), &*(t_197));
t_199 = __nm_cat(&*(Arc::<str>::from(" is at revision ")), &*(t_198));
t_200 = __nm_cat(&*(t_192), &*(t_199));
t_201 = __nm_cat(&*(Arc::<str>::from("the override of ")), &*(t_200));
t_202 = k_strata_kernel_settings_refuse_919fcf01_u(v_127, t_191, Arc::<str>::from("setting:revision_is_current"), t_201);
r_203 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_202)) };
}
r_205 = r_203;
}
__nm_Tstrata_types_Result_c7820ccb::C1(__f0) => {
v_204 = __f0.clone();
r_205 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(v_204)) };
}
_ => {
__nm_trap();
}
}
}
r_207 = r_205;
}
__nm_Tstrata_types_Result_e830d00b::C1(__f0) => {
v_206 = __f0.clone();
r_207 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(v_206)) };
}
_ => {
__nm_trap();
}
}
}
r_221 = r_207;
} else {
t_208 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_209 = a2.f_0.clone();
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_210 = Arc::<str>::from("platform");
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_210 = Arc::<str>::from("tenant");
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_210 = Arc::<str>::from("team");
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_210 = Arc::<str>::from("person");
}
_ => {
__nm_trap();
}
}
}
t_211 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_212 = v_30.f_4.clone();
t_213 = k_std_set_has_bc5e3875_u(t_211, t_212, a3);
if (t_213) != 0 {
r_214 = Arc::<str>::from("a lock of the definition closes it");
} else {
r_214 = Arc::<str>::from("the definition does not allow it");
}
t_215 = __nm_cat(&*(Arc::<str>::from(" level: ")), &*(r_214));
t_216 = __nm_cat(&*(r_210), &*(t_215));
t_217 = __nm_cat(&*(Arc::<str>::from(" takes no override at the ")), &*(t_216));
t_218 = __nm_cat(&*(t_209), &*(t_217));
t_219 = __nm_cat(&*(Arc::<str>::from("setting ")), &*(t_218));
t_220 = k_strata_kernel_settings_refuse_919fcf01_u(x_33, t_208, Arc::<str>::from("setting:level_is_open"), t_219);
r_221 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_220)) };
}
r_222 = r_221;
}
_ => {
__nm_trap();
}
}
}
r_229 = r_222;
} else {
t_223 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
{ let __nm_s = a3;
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_224 = Arc::<str>::from("platform");
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_224 = Arc::<str>::from("tenant");
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_224 = Arc::<str>::from("team");
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_224 = Arc::<str>::from("person");
}
_ => {
__nm_trap();
}
}
}
t_225 = __nm_cat(&*(Arc::<str>::from(" level needs the capability ")), &*(x_14));
t_226 = __nm_cat(&*(r_224), &*(t_225));
t_227 = __nm_cat(&*(Arc::<str>::from("a write at the ")), &*(t_226));
t_228 = k_strata_kernel_settings_refuse_919fcf01_u(x_11, t_223, x_16, t_227);
r_229 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_228)) };
}
r_645 = r_229;
}
__nm_Tstrata_types_SettingLevel::C2 => {
x_230 = k_strata_kernel_settings_SETTING_WRITE_TEA_f9fc0caa(0u8);
t_231 = k_strata_kernel_settings_SETTING_WRITE_TEA_f9fc0caa(0u8);
x_232 = __nm_cat(&*(Arc::<str>::from("permission:capability:")), &*(t_231));
t_233 = a1.f_1.clone();
t_234 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(x_230.clone())) };
t_235 = k_std_set_singleton_448112f6(t_234);
t_236 = k_strata_kernel_rules_holds_any_eacfda35_u(a0.clone(), t_233, t_235);
if (t_236) != 0 {
t_237 = __nm_cat(&*(Arc::<str>::from("holds ")), &*(x_230));
t_238 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(x_232, t_237);
x_239 = { let mut __t = x_11; let __v = t_238; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_240 = a0.f_5.clone();
t_241 = k_strata_kernel_settings_definition_4873b07d_u(t_240, a2.clone());
{ let __nm_s = t_241;
match &*__nm_s.v {
__nm_Tstd_Option_81423e43::C0 => {
t_242 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
t_243 = a2.f_0.clone();
t_244 = __nm_cat(&*(Arc::<str>::from("no setting ")), &*(t_243));
t_245 = k_strata_kernel_settings_refuse_919fcf01_u(x_239, t_242, Arc::<str>::from("setting:is_defined"), t_244);
r_438 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_245)) };
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
v_246 = __f0.clone();
t_247 = a2.f_0.clone();
t_248 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("setting:is_defined"), t_247);
x_249 = { let mut __t = x_239; let __v = t_248; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_250 = k_strata_kernel_settings_is_open_4b796051_u(v_246.clone(), a3.clone());
if (t_250) != 0 {
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_251 = Arc::<str>::from("platform");
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_251 = Arc::<str>::from("tenant");
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_251 = Arc::<str>::from("team");
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_251 = Arc::<str>::from("person");
}
_ => {
__nm_trap();
}
}
}
t_252 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("setting:level_is_open"), r_251);
x_253 = { let mut __t = x_249; let __v = t_252; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
{ let __nm_s = a4;
match &*__nm_s.v {
__nm_Tstd_Option_55a4d743::C0 => {
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
t_254 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_255 = Arc::<str>::from("platform");
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_255 = Arc::<str>::from("tenant");
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_255 = Arc::<str>::from("team");
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_255 = Arc::<str>::from("person");
}
_ => {
__nm_trap();
}
}
}
t_256 = __nm_cat(&*(r_255), &*(Arc::<str>::from(" level names no team")));
t_257 = __nm_cat(&*(Arc::<str>::from("a write at the ")), &*(t_256));
t_258 = k_strata_kernel_settings_refuse_919fcf01_u(x_253.clone(), t_254, Arc::<str>::from("setting:team_only_at_team_level"), t_257);
r_264 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_258)) };
}
__nm_Tstrata_types_SettingLevel::C1 => {
t_259 = a0.f_0.clone();
t_260 = t_259.f_0.clone();
r_264 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(t_260)) };
}
__nm_Tstrata_types_SettingLevel::C2 => {
t_261 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_262 = k_strata_kernel_settings_refuse_919fcf01_u(x_253.clone(), t_261, Arc::<str>::from("setting:team_named"), Arc::<str>::from("a write at the team level names the team"));
r_264 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_262)) };
}
__nm_Tstrata_types_SettingLevel::C3 => {
t_263 = v_7.f_0.clone();
r_264 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(t_263)) };
}
_ => {
__nm_trap();
}
}
}
r_291 = r_264;
}
__nm_Tstd_Option_55a4d743::C1(__f0) => {
v_265 = __f0.clone();
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
t_266 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_267 = Arc::<str>::from("platform");
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_267 = Arc::<str>::from("tenant");
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_267 = Arc::<str>::from("team");
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_267 = Arc::<str>::from("person");
}
_ => {
__nm_trap();
}
}
}
t_268 = __nm_cat(&*(r_267), &*(Arc::<str>::from(" level names no team")));
t_269 = __nm_cat(&*(Arc::<str>::from("a write at the ")), &*(t_268));
t_270 = k_strata_kernel_settings_refuse_919fcf01_u(x_253.clone(), t_266, Arc::<str>::from("setting:team_only_at_team_level"), t_269);
r_290 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_270)) };
}
__nm_Tstrata_types_SettingLevel::C1 => {
t_271 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_272 = Arc::<str>::from("platform");
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_272 = Arc::<str>::from("tenant");
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_272 = Arc::<str>::from("team");
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_272 = Arc::<str>::from("person");
}
_ => {
__nm_trap();
}
}
}
t_273 = __nm_cat(&*(r_272), &*(Arc::<str>::from(" level names no team")));
t_274 = __nm_cat(&*(Arc::<str>::from("a write at the ")), &*(t_273));
t_275 = k_strata_kernel_settings_refuse_919fcf01_u(x_253.clone(), t_271, Arc::<str>::from("setting:team_only_at_team_level"), t_274);
r_290 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_275)) };
}
__nm_Tstrata_types_SettingLevel::C2 => {
t_276 = a0.f_5.clone();
t_277 = k_strata_kernel_schema_TenantSchema_team_03cda6cd_u(t_276, v_265.clone());
{ let __nm_s = t_277;
match &*__nm_s.v {
__nm_Tstd_Option_f234e490::C0 => {
t_278 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_279 = v_265.f_0.clone();
t_280 = __nm_cat(&*(Arc::<str>::from("no team ")), &*(t_279));
t_281 = k_strata_kernel_settings_refuse_919fcf01_u(x_253.clone(), t_278, Arc::<str>::from("setting:team_exists"), t_280);
r_284 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_281)) };
}
__nm_Tstd_Option_f234e490::C1(__f0) => {
v_282 = __f0.clone();
t_283 = v_265.f_0.clone();
r_284 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(t_283)) };
}
_ => {
__nm_trap();
}
}
}
r_290 = r_284;
}
__nm_Tstrata_types_SettingLevel::C3 => {
t_285 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_286 = Arc::<str>::from("platform");
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_286 = Arc::<str>::from("tenant");
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_286 = Arc::<str>::from("team");
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_286 = Arc::<str>::from("person");
}
_ => {
__nm_trap();
}
}
}
t_287 = __nm_cat(&*(r_286), &*(Arc::<str>::from(" level names no team")));
t_288 = __nm_cat(&*(Arc::<str>::from("a write at the ")), &*(t_287));
t_289 = k_strata_kernel_settings_refuse_919fcf01_u(x_253.clone(), t_285, Arc::<str>::from("setting:team_only_at_team_level"), t_288);
r_290 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_289)) };
}
_ => {
__nm_trap();
}
}
}
r_291 = r_290;
}
_ => {
__nm_trap();
}
}
}
x_292 = r_291;
{ let __nm_s = x_292;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
v_293 = __f0.clone();
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_341 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(x_253)) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_294 = __f0.clone();
t_295 = k_strata_kernel_types_Value_is_null_1f043704(v_294.clone());
if (t_295) != 0 {
t_296 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C9) };
t_297 = k_strata_kernel_settings_refuse_919fcf01_u(x_253, t_296, Arc::<str>::from("setting:value_has_the_type"), Arc::<str>::from("a null is no value of a setting; remove the override instead"));
r_340 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_297)) };
} else {
t_298 = v_246.f_2.clone();
t_299 = t_298.f_0.clone();
t_300 = k_strata_kernel_settings_type_problem_e4ffa5bd_u(t_299, v_294.clone());
{ let __nm_s = t_300;
match &*__nm_s.v {
__nm_Tstd_Option_01f6520e::C0 => {
t_301 = v_246.f_8.clone();
{ let __nm_s = t_301;
match &*__nm_s.v {
__nm_Tstd_Option_94b86190::C0 => {
t_302 = v_246.f_2.clone();
t_303 = t_302.f_0.clone();
t_304 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("setting:value_has_the_type"), t_303);
t_305 = { let mut __t = x_253; let __v = t_304; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
r_330 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(t_305)) };
}
__nm_Tstd_Option_94b86190::C1(__f0) => {
v_306 = __f0.clone();
t_307 = k_strata_kernel_settings_allowed_problem_a3fa7e2f_u(a0.clone(), a1.clone(), v_306, v_294);
{ let __nm_s = t_307;
match &*__nm_s.v {
__nm_Tstd_Option_930dde03::C0 => {
t_308 = v_246.f_2.clone();
t_309 = t_308.f_0.clone();
t_310 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("setting:value_has_the_type"), t_309);
t_311 = { let mut __t = x_253; let __v = t_310; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_312 = v_246.f_2.clone();
t_313 = t_312.f_0.clone();
t_314 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("setting:value_is_allowed"), t_313);
t_315 = { let mut __t = t_311; let __v = t_314; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
r_329 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(t_315)) };
}
__nm_Tstd_Option_930dde03::C1(__f0) => {
v_316 = __f0.clone();
t_317 = v_246.f_2.clone();
t_318 = t_317.f_0.clone();
t_319 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("setting:value_has_the_type"), t_318);
t_320 = { let mut __t = x_253; let __v = t_319; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_321 = v_316.f_0.clone();
t_322 = v_316.f_1.clone();
t_323 = a2.f_0.clone();
t_324 = v_316.f_2.clone();
t_325 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_324));
t_326 = __nm_cat(&*(t_323), &*(t_325));
t_327 = __nm_cat(&*(Arc::<str>::from("setting ")), &*(t_326));
t_328 = k_strata_kernel_settings_refuse_919fcf01_u(t_320, t_321, t_322, t_327);
r_329 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_328)) };
}
_ => {
__nm_trap();
}
}
}
r_330 = r_329;
}
_ => {
__nm_trap();
}
}
}
r_339 = r_330;
}
__nm_Tstd_Option_01f6520e::C1(__f0) => {
v_331 = __f0.clone();
t_332 = v_331.f_0.clone();
t_333 = a2.f_0.clone();
t_334 = v_331.f_1.clone();
t_335 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_334));
t_336 = __nm_cat(&*(t_333), &*(t_335));
t_337 = __nm_cat(&*(Arc::<str>::from("setting ")), &*(t_336));
t_338 = k_strata_kernel_settings_refuse_919fcf01_u(x_253, t_332, Arc::<str>::from("setting:value_has_the_type"), t_337);
r_339 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_338)) };
}
_ => {
__nm_trap();
}
}
}
r_340 = r_339;
}
r_341 = r_340;
}
_ => {
__nm_trap();
}
}
}
x_342 = r_341;
{ let __nm_s = x_342;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c7820ccb::C0(__f0) => {
v_343 = __f0.clone();
t_344 = a0.f_8.clone();
{ let __nm_s = t_344;
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_349 = Tstd_Option_deb35bda { v: Arc::new(__nm_Tstd_Option_deb35bda::C0) };
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_345 = __f0.clone();
t_346 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_347 = v_345.f_0.clone();
t_348 = k_strata_kernel_settings_override_key_33b5d0f9_u(a2.clone(), a3.clone(), v_293.clone());
r_349 = k_std_map_get_13336c4e_u(t_346, t_347, t_348);
}
_ => {
__nm_trap();
}
}
}
x_350 = r_349;
{ let __nm_s = x_350.clone();
match &*__nm_s.v {
__nm_Tstd_Option_deb35bda::C0 => {
r_352 = 0u64;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
v_351 = __f0.clone();
r_352 = v_351.f_4.clone();
}
_ => {
__nm_trap();
}
}
}
x_353 = r_352;
t_354 = (((a6) == (x_353)) as u8);
if (t_354) != 0 {
t_355 = __nm_bofu(((x_353) as u128));
t_356 = __nm_bdec(t_355);
t_357 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("setting:revision_is_current"), t_356);
x_358 = { let mut __t = v_343; let __v = t_357; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_360 = 1u8;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_359 = __f0.clone();
r_360 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_350.clone();
match &*__nm_s.v {
__nm_Tstd_Option_deb35bda::C0 => {
r_362 = 1u8;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
v_361 = __f0.clone();
r_362 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_363 = ((r_360) & (r_362));
if (t_363) != 0 {
t_364 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_365 = a2.f_0.clone();
t_366 = __nm_cat(&*(t_365), &*(Arc::<str>::from(" to remove")));
t_367 = __nm_cat(&*(Arc::<str>::from("there is no override of ")), &*(t_366));
t_368 = k_strata_kernel_settings_refuse_919fcf01_u(x_358, t_364, Arc::<str>::from("setting:override_exists"), t_367);
r_406 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_368)) };
} else {
t_369 = a0.f_8.clone();
{ let __nm_s = t_369;
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_372 = Big::S(0i64);
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_370 = __f0.clone();
t_371 = v_370.f_0.clone();
r_372 = k_std_map_size_7f8d5389(t_371);
}
_ => {
__nm_trap();
}
}
}
x_373 = r_372;
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_375 = 0u8;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_374 = __f0.clone();
r_375 = 1u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_350;
match &*__nm_s.v {
__nm_Tstd_Option_deb35bda::C0 => {
r_377 = 1u8;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
v_376 = __f0.clone();
r_377 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_378 = k_strata_kernel_limits_MAX_SETTING_OVERRID_cee896eb(0u8);
t_379 = __nm_ble(t_378, x_373.clone());
t_380 = ((r_377) & (t_379));
t_381 = ((r_375) & (t_380));
if (t_381) != 0 {
t_382 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_383 = __nm_bdec(x_373);
t_384 = k_strata_kernel_limits_MAX_SETTING_OVERRID_cee896eb(0u8);
t_385 = __nm_bdec(t_384);
t_386 = __nm_cat(&*(Arc::<str>::from(" overrides is the maximum of ")), &*(t_385));
t_387 = __nm_cat(&*(t_383), &*(t_386));
t_388 = k_strata_kernel_settings_refuse_919fcf01_u(x_358, t_382, Arc::<str>::from("setting:overrides_within_the_maximum"), t_387);
r_405 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_388)) };
} else {
t_389 = k_strata_kernel_settings_tenant_revision_e2978f36_u(a0, a2.clone());
x_390 = (t_389).wrapping_add(1u64);
{ let __nm_s = a5;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_394 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C6(a2.clone(), a3.clone(), v_293.clone())) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_391 = __f0.clone();
t_392 = a1.f_3.clone();
t_393 = Tstrata_types_SettingOverride { f_0: a2.clone(), f_1: a3.clone(), f_2: v_293.clone(), f_3: v_391, f_4: x_390, f_5: v_7, f_6: t_392 };
r_394 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C5(t_393)) };
}
_ => {
__nm_trap();
}
}
}
x_395 = r_394;
t_396 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_397 = { let mut __t = t_396; let __v = x_395; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_398 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C7(a2.clone(), x_390)) };
t_399 = { let mut __t = t_397; let __v = t_398; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_400 = Arc::new(Vec::<Tstrata_types_EventBody>::new());
t_401 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C7(a2.clone(), a3, v_293)) };
t_402 = { let mut __t = t_400; let __v = t_401; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_403 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C7(a2, x_390)) };
t_404 = Tstrata_kernel_settings_SettingDecision { f_0: t_399, f_1: t_402, f_2: x_358, f_3: t_403 };
r_405 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C0(t_404)) };
}
r_406 = r_405;
}
r_419 = r_406;
} else {
t_407 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C16) };
t_408 = a2.f_0.clone();
t_409 = __nm_bofu(((x_353) as u128));
t_410 = __nm_bdec(t_409);
t_411 = __nm_bofu(((a6) as u128));
t_412 = __nm_bdec(t_411);
t_413 = __nm_cat(&*(Arc::<str>::from(", expected ")), &*(t_412));
t_414 = __nm_cat(&*(t_410), &*(t_413));
t_415 = __nm_cat(&*(Arc::<str>::from(" is at revision ")), &*(t_414));
t_416 = __nm_cat(&*(t_408), &*(t_415));
t_417 = __nm_cat(&*(Arc::<str>::from("the override of ")), &*(t_416));
t_418 = k_strata_kernel_settings_refuse_919fcf01_u(v_343, t_407, Arc::<str>::from("setting:revision_is_current"), t_417);
r_419 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_418)) };
}
r_421 = r_419;
}
__nm_Tstrata_types_Result_c7820ccb::C1(__f0) => {
v_420 = __f0.clone();
r_421 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(v_420)) };
}
_ => {
__nm_trap();
}
}
}
r_423 = r_421;
}
__nm_Tstrata_types_Result_e830d00b::C1(__f0) => {
v_422 = __f0.clone();
r_423 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(v_422)) };
}
_ => {
__nm_trap();
}
}
}
r_437 = r_423;
} else {
t_424 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_425 = a2.f_0.clone();
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_426 = Arc::<str>::from("platform");
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_426 = Arc::<str>::from("tenant");
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_426 = Arc::<str>::from("team");
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_426 = Arc::<str>::from("person");
}
_ => {
__nm_trap();
}
}
}
t_427 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_428 = v_246.f_4.clone();
t_429 = k_std_set_has_bc5e3875_u(t_427, t_428, a3);
if (t_429) != 0 {
r_430 = Arc::<str>::from("a lock of the definition closes it");
} else {
r_430 = Arc::<str>::from("the definition does not allow it");
}
t_431 = __nm_cat(&*(Arc::<str>::from(" level: ")), &*(r_430));
t_432 = __nm_cat(&*(r_426), &*(t_431));
t_433 = __nm_cat(&*(Arc::<str>::from(" takes no override at the ")), &*(t_432));
t_434 = __nm_cat(&*(t_425), &*(t_433));
t_435 = __nm_cat(&*(Arc::<str>::from("setting ")), &*(t_434));
t_436 = k_strata_kernel_settings_refuse_919fcf01_u(x_249, t_424, Arc::<str>::from("setting:level_is_open"), t_435);
r_437 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_436)) };
}
r_438 = r_437;
}
_ => {
__nm_trap();
}
}
}
r_445 = r_438;
} else {
t_439 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
{ let __nm_s = a3;
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_440 = Arc::<str>::from("platform");
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_440 = Arc::<str>::from("tenant");
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_440 = Arc::<str>::from("team");
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_440 = Arc::<str>::from("person");
}
_ => {
__nm_trap();
}
}
}
t_441 = __nm_cat(&*(Arc::<str>::from(" level needs the capability ")), &*(x_230));
t_442 = __nm_cat(&*(r_440), &*(t_441));
t_443 = __nm_cat(&*(Arc::<str>::from("a write at the ")), &*(t_442));
t_444 = k_strata_kernel_settings_refuse_919fcf01_u(x_11, t_439, x_232, t_443);
r_445 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_444)) };
}
r_645 = r_445;
}
__nm_Tstrata_types_SettingLevel::C3 => {
t_446 = a0.f_5.clone();
t_447 = k_strata_kernel_settings_definition_4873b07d_u(t_446, a2.clone());
{ let __nm_s = t_447;
match &*__nm_s.v {
__nm_Tstd_Option_81423e43::C0 => {
t_448 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
t_449 = a2.f_0.clone();
t_450 = __nm_cat(&*(Arc::<str>::from("no setting ")), &*(t_449));
t_451 = k_strata_kernel_settings_refuse_919fcf01_u(x_11, t_448, Arc::<str>::from("setting:is_defined"), t_450);
r_644 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_451)) };
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
v_452 = __f0.clone();
t_453 = a2.f_0.clone();
t_454 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("setting:is_defined"), t_453);
x_455 = { let mut __t = x_11; let __v = t_454; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_456 = k_strata_kernel_settings_is_open_4b796051_u(v_452.clone(), a3.clone());
if (t_456) != 0 {
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_457 = Arc::<str>::from("platform");
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_457 = Arc::<str>::from("tenant");
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_457 = Arc::<str>::from("team");
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_457 = Arc::<str>::from("person");
}
_ => {
__nm_trap();
}
}
}
t_458 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("setting:level_is_open"), r_457);
x_459 = { let mut __t = x_455; let __v = t_458; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
{ let __nm_s = a4;
match &*__nm_s.v {
__nm_Tstd_Option_55a4d743::C0 => {
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
t_460 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_461 = Arc::<str>::from("platform");
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_461 = Arc::<str>::from("tenant");
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_461 = Arc::<str>::from("team");
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_461 = Arc::<str>::from("person");
}
_ => {
__nm_trap();
}
}
}
t_462 = __nm_cat(&*(r_461), &*(Arc::<str>::from(" level names no team")));
t_463 = __nm_cat(&*(Arc::<str>::from("a write at the ")), &*(t_462));
t_464 = k_strata_kernel_settings_refuse_919fcf01_u(x_459.clone(), t_460, Arc::<str>::from("setting:team_only_at_team_level"), t_463);
r_470 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_464)) };
}
__nm_Tstrata_types_SettingLevel::C1 => {
t_465 = a0.f_0.clone();
t_466 = t_465.f_0.clone();
r_470 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(t_466)) };
}
__nm_Tstrata_types_SettingLevel::C2 => {
t_467 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_468 = k_strata_kernel_settings_refuse_919fcf01_u(x_459.clone(), t_467, Arc::<str>::from("setting:team_named"), Arc::<str>::from("a write at the team level names the team"));
r_470 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_468)) };
}
__nm_Tstrata_types_SettingLevel::C3 => {
t_469 = v_7.f_0.clone();
r_470 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(t_469)) };
}
_ => {
__nm_trap();
}
}
}
r_497 = r_470;
}
__nm_Tstd_Option_55a4d743::C1(__f0) => {
v_471 = __f0.clone();
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
t_472 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_473 = Arc::<str>::from("platform");
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_473 = Arc::<str>::from("tenant");
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_473 = Arc::<str>::from("team");
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_473 = Arc::<str>::from("person");
}
_ => {
__nm_trap();
}
}
}
t_474 = __nm_cat(&*(r_473), &*(Arc::<str>::from(" level names no team")));
t_475 = __nm_cat(&*(Arc::<str>::from("a write at the ")), &*(t_474));
t_476 = k_strata_kernel_settings_refuse_919fcf01_u(x_459.clone(), t_472, Arc::<str>::from("setting:team_only_at_team_level"), t_475);
r_496 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_476)) };
}
__nm_Tstrata_types_SettingLevel::C1 => {
t_477 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_478 = Arc::<str>::from("platform");
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_478 = Arc::<str>::from("tenant");
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_478 = Arc::<str>::from("team");
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_478 = Arc::<str>::from("person");
}
_ => {
__nm_trap();
}
}
}
t_479 = __nm_cat(&*(r_478), &*(Arc::<str>::from(" level names no team")));
t_480 = __nm_cat(&*(Arc::<str>::from("a write at the ")), &*(t_479));
t_481 = k_strata_kernel_settings_refuse_919fcf01_u(x_459.clone(), t_477, Arc::<str>::from("setting:team_only_at_team_level"), t_480);
r_496 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_481)) };
}
__nm_Tstrata_types_SettingLevel::C2 => {
t_482 = a0.f_5.clone();
t_483 = k_strata_kernel_schema_TenantSchema_team_03cda6cd_u(t_482, v_471.clone());
{ let __nm_s = t_483;
match &*__nm_s.v {
__nm_Tstd_Option_f234e490::C0 => {
t_484 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_485 = v_471.f_0.clone();
t_486 = __nm_cat(&*(Arc::<str>::from("no team ")), &*(t_485));
t_487 = k_strata_kernel_settings_refuse_919fcf01_u(x_459.clone(), t_484, Arc::<str>::from("setting:team_exists"), t_486);
r_490 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_487)) };
}
__nm_Tstd_Option_f234e490::C1(__f0) => {
v_488 = __f0.clone();
t_489 = v_471.f_0.clone();
r_490 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C0(t_489)) };
}
_ => {
__nm_trap();
}
}
}
r_496 = r_490;
}
__nm_Tstrata_types_SettingLevel::C3 => {
t_491 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_492 = Arc::<str>::from("platform");
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_492 = Arc::<str>::from("tenant");
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_492 = Arc::<str>::from("team");
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_492 = Arc::<str>::from("person");
}
_ => {
__nm_trap();
}
}
}
t_493 = __nm_cat(&*(r_492), &*(Arc::<str>::from(" level names no team")));
t_494 = __nm_cat(&*(Arc::<str>::from("a write at the ")), &*(t_493));
t_495 = k_strata_kernel_settings_refuse_919fcf01_u(x_459.clone(), t_491, Arc::<str>::from("setting:team_only_at_team_level"), t_494);
r_496 = Tstrata_types_Result_e830d00b { v: Arc::new(__nm_Tstrata_types_Result_e830d00b::C1(t_495)) };
}
_ => {
__nm_trap();
}
}
}
r_497 = r_496;
}
_ => {
__nm_trap();
}
}
}
x_498 = r_497;
{ let __nm_s = x_498;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
v_499 = __f0.clone();
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_547 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(x_459)) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_500 = __f0.clone();
t_501 = k_strata_kernel_types_Value_is_null_1f043704(v_500.clone());
if (t_501) != 0 {
t_502 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C9) };
t_503 = k_strata_kernel_settings_refuse_919fcf01_u(x_459, t_502, Arc::<str>::from("setting:value_has_the_type"), Arc::<str>::from("a null is no value of a setting; remove the override instead"));
r_546 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_503)) };
} else {
t_504 = v_452.f_2.clone();
t_505 = t_504.f_0.clone();
t_506 = k_strata_kernel_settings_type_problem_e4ffa5bd_u(t_505, v_500.clone());
{ let __nm_s = t_506;
match &*__nm_s.v {
__nm_Tstd_Option_01f6520e::C0 => {
t_507 = v_452.f_8.clone();
{ let __nm_s = t_507;
match &*__nm_s.v {
__nm_Tstd_Option_94b86190::C0 => {
t_508 = v_452.f_2.clone();
t_509 = t_508.f_0.clone();
t_510 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("setting:value_has_the_type"), t_509);
t_511 = { let mut __t = x_459; let __v = t_510; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
r_536 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(t_511)) };
}
__nm_Tstd_Option_94b86190::C1(__f0) => {
v_512 = __f0.clone();
t_513 = k_strata_kernel_settings_allowed_problem_a3fa7e2f_u(a0.clone(), a1.clone(), v_512, v_500);
{ let __nm_s = t_513;
match &*__nm_s.v {
__nm_Tstd_Option_930dde03::C0 => {
t_514 = v_452.f_2.clone();
t_515 = t_514.f_0.clone();
t_516 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("setting:value_has_the_type"), t_515);
t_517 = { let mut __t = x_459; let __v = t_516; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_518 = v_452.f_2.clone();
t_519 = t_518.f_0.clone();
t_520 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("setting:value_is_allowed"), t_519);
t_521 = { let mut __t = t_517; let __v = t_520; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
r_535 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(t_521)) };
}
__nm_Tstd_Option_930dde03::C1(__f0) => {
v_522 = __f0.clone();
t_523 = v_452.f_2.clone();
t_524 = t_523.f_0.clone();
t_525 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("setting:value_has_the_type"), t_524);
t_526 = { let mut __t = x_459; let __v = t_525; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_527 = v_522.f_0.clone();
t_528 = v_522.f_1.clone();
t_529 = a2.f_0.clone();
t_530 = v_522.f_2.clone();
t_531 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_530));
t_532 = __nm_cat(&*(t_529), &*(t_531));
t_533 = __nm_cat(&*(Arc::<str>::from("setting ")), &*(t_532));
t_534 = k_strata_kernel_settings_refuse_919fcf01_u(t_526, t_527, t_528, t_533);
r_535 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_534)) };
}
_ => {
__nm_trap();
}
}
}
r_536 = r_535;
}
_ => {
__nm_trap();
}
}
}
r_545 = r_536;
}
__nm_Tstd_Option_01f6520e::C1(__f0) => {
v_537 = __f0.clone();
t_538 = v_537.f_0.clone();
t_539 = a2.f_0.clone();
t_540 = v_537.f_1.clone();
t_541 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_540));
t_542 = __nm_cat(&*(t_539), &*(t_541));
t_543 = __nm_cat(&*(Arc::<str>::from("setting ")), &*(t_542));
t_544 = k_strata_kernel_settings_refuse_919fcf01_u(x_459, t_538, Arc::<str>::from("setting:value_has_the_type"), t_543);
r_545 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_544)) };
}
_ => {
__nm_trap();
}
}
}
r_546 = r_545;
}
r_547 = r_546;
}
_ => {
__nm_trap();
}
}
}
x_548 = r_547;
{ let __nm_s = x_548;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c7820ccb::C0(__f0) => {
v_549 = __f0.clone();
t_550 = a0.f_8.clone();
{ let __nm_s = t_550;
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_555 = Tstd_Option_deb35bda { v: Arc::new(__nm_Tstd_Option_deb35bda::C0) };
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_551 = __f0.clone();
t_552 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_553 = v_551.f_0.clone();
t_554 = k_strata_kernel_settings_override_key_33b5d0f9_u(a2.clone(), a3.clone(), v_499.clone());
r_555 = k_std_map_get_13336c4e_u(t_552, t_553, t_554);
}
_ => {
__nm_trap();
}
}
}
x_556 = r_555;
{ let __nm_s = x_556.clone();
match &*__nm_s.v {
__nm_Tstd_Option_deb35bda::C0 => {
r_558 = 0u64;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
v_557 = __f0.clone();
r_558 = v_557.f_4.clone();
}
_ => {
__nm_trap();
}
}
}
x_559 = r_558;
t_560 = (((a6) == (x_559)) as u8);
if (t_560) != 0 {
t_561 = __nm_bofu(((x_559) as u128));
t_562 = __nm_bdec(t_561);
t_563 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("setting:revision_is_current"), t_562);
x_564 = { let mut __t = v_549; let __v = t_563; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_566 = 1u8;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_565 = __f0.clone();
r_566 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_556.clone();
match &*__nm_s.v {
__nm_Tstd_Option_deb35bda::C0 => {
r_568 = 1u8;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
v_567 = __f0.clone();
r_568 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_569 = ((r_566) & (r_568));
if (t_569) != 0 {
t_570 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_571 = a2.f_0.clone();
t_572 = __nm_cat(&*(t_571), &*(Arc::<str>::from(" to remove")));
t_573 = __nm_cat(&*(Arc::<str>::from("there is no override of ")), &*(t_572));
t_574 = k_strata_kernel_settings_refuse_919fcf01_u(x_564, t_570, Arc::<str>::from("setting:override_exists"), t_573);
r_612 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_574)) };
} else {
t_575 = a0.f_8.clone();
{ let __nm_s = t_575;
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_578 = Big::S(0i64);
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_576 = __f0.clone();
t_577 = v_576.f_0.clone();
r_578 = k_std_map_size_7f8d5389(t_577);
}
_ => {
__nm_trap();
}
}
}
x_579 = r_578;
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_581 = 0u8;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_580 = __f0.clone();
r_581 = 1u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_556;
match &*__nm_s.v {
__nm_Tstd_Option_deb35bda::C0 => {
r_583 = 1u8;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
v_582 = __f0.clone();
r_583 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_584 = k_strata_kernel_limits_MAX_SETTING_OVERRID_cee896eb(0u8);
t_585 = __nm_ble(t_584, x_579.clone());
t_586 = ((r_583) & (t_585));
t_587 = ((r_581) & (t_586));
if (t_587) != 0 {
t_588 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_589 = __nm_bdec(x_579);
t_590 = k_strata_kernel_limits_MAX_SETTING_OVERRID_cee896eb(0u8);
t_591 = __nm_bdec(t_590);
t_592 = __nm_cat(&*(Arc::<str>::from(" overrides is the maximum of ")), &*(t_591));
t_593 = __nm_cat(&*(t_589), &*(t_592));
t_594 = k_strata_kernel_settings_refuse_919fcf01_u(x_564, t_588, Arc::<str>::from("setting:overrides_within_the_maximum"), t_593);
r_611 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_594)) };
} else {
t_595 = k_strata_kernel_settings_tenant_revision_e2978f36_u(a0, a2.clone());
x_596 = (t_595).wrapping_add(1u64);
{ let __nm_s = a5;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_600 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C6(a2.clone(), a3.clone(), v_499.clone())) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_597 = __f0.clone();
t_598 = a1.f_3.clone();
t_599 = Tstrata_types_SettingOverride { f_0: a2.clone(), f_1: a3.clone(), f_2: v_499.clone(), f_3: v_597, f_4: x_596, f_5: v_7, f_6: t_598 };
r_600 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C5(t_599)) };
}
_ => {
__nm_trap();
}
}
}
x_601 = r_600;
t_602 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_603 = { let mut __t = t_602; let __v = x_601; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_604 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C7(a2.clone(), x_596)) };
t_605 = { let mut __t = t_603; let __v = t_604; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_606 = Arc::new(Vec::<Tstrata_types_EventBody>::new());
t_607 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C7(a2.clone(), a3, v_499)) };
t_608 = { let mut __t = t_606; let __v = t_607; __nm_push("strata.kernel.settings.write_setting", &mut __t, __v); __t };
t_609 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C7(a2, x_596)) };
t_610 = Tstrata_kernel_settings_SettingDecision { f_0: t_605, f_1: t_608, f_2: x_564, f_3: t_609 };
r_611 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C0(t_610)) };
}
r_612 = r_611;
}
r_625 = r_612;
} else {
t_613 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C16) };
t_614 = a2.f_0.clone();
t_615 = __nm_bofu(((x_559) as u128));
t_616 = __nm_bdec(t_615);
t_617 = __nm_bofu(((a6) as u128));
t_618 = __nm_bdec(t_617);
t_619 = __nm_cat(&*(Arc::<str>::from(", expected ")), &*(t_618));
t_620 = __nm_cat(&*(t_616), &*(t_619));
t_621 = __nm_cat(&*(Arc::<str>::from(" is at revision ")), &*(t_620));
t_622 = __nm_cat(&*(t_614), &*(t_621));
t_623 = __nm_cat(&*(Arc::<str>::from("the override of ")), &*(t_622));
t_624 = k_strata_kernel_settings_refuse_919fcf01_u(v_549, t_613, Arc::<str>::from("setting:revision_is_current"), t_623);
r_625 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_624)) };
}
r_627 = r_625;
}
__nm_Tstrata_types_Result_c7820ccb::C1(__f0) => {
v_626 = __f0.clone();
r_627 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(v_626)) };
}
_ => {
__nm_trap();
}
}
}
r_629 = r_627;
}
__nm_Tstrata_types_Result_e830d00b::C1(__f0) => {
v_628 = __f0.clone();
r_629 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(v_628)) };
}
_ => {
__nm_trap();
}
}
}
r_643 = r_629;
} else {
t_630 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_631 = a2.f_0.clone();
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_632 = Arc::<str>::from("platform");
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_632 = Arc::<str>::from("tenant");
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_632 = Arc::<str>::from("team");
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_632 = Arc::<str>::from("person");
}
_ => {
__nm_trap();
}
}
}
t_633 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_634 = v_452.f_4.clone();
t_635 = k_std_set_has_bc5e3875_u(t_633, t_634, a3);
if (t_635) != 0 {
r_636 = Arc::<str>::from("a lock of the definition closes it");
} else {
r_636 = Arc::<str>::from("the definition does not allow it");
}
t_637 = __nm_cat(&*(Arc::<str>::from(" level: ")), &*(r_636));
t_638 = __nm_cat(&*(r_632), &*(t_637));
t_639 = __nm_cat(&*(Arc::<str>::from(" takes no override at the ")), &*(t_638));
t_640 = __nm_cat(&*(t_631), &*(t_639));
t_641 = __nm_cat(&*(Arc::<str>::from("setting ")), &*(t_640));
t_642 = k_strata_kernel_settings_refuse_919fcf01_u(x_455, t_630, Arc::<str>::from("setting:level_is_open"), t_641);
r_643 = Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C1(t_642)) };
}
r_644 = r_643;
}
_ => {
__nm_trap();
}
}
}
r_645 = r_644;
}
_ => {
__nm_trap();
}
}
}
r_646 = r_645;
}
_ => {
__nm_trap();
}
}
}
return r_646;
}

pub fn k_strata_kernel_transition_check_version_a6b09e28_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_Record, mut a2: Tstd_Option_dc91a3d8) -> Tstrata_types_Result_bf6b37d9 {
let mut v_0: u64 = 0u64;
let mut t_1: u64 = 0u64;
let mut t_2: u8 = 0u8;
let mut t_3: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: Big = Big::default();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Big = Big::default();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_13: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_14: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_14 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_0 = __f0.clone();
t_1 = a1.f_2.clone();
t_2 = (((v_0) == (t_1)) as u8);
if (t_2) != 0 {
r_13 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
} else {
t_3 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C16) };
t_4 = a1.f_2.clone();
t_5 = __nm_bofu(((t_4) as u128));
t_6 = __nm_bdec(t_5);
t_7 = __nm_bofu(((v_0) as u128));
t_8 = __nm_bdec(t_7);
t_9 = __nm_cat(&*(Arc::<str>::from(", expected ")), &*(t_8));
t_10 = __nm_cat(&*(t_6), &*(t_9));
t_11 = __nm_cat(&*(Arc::<str>::from("record is at version ")), &*(t_10));
t_12 = k_strata_kernel_transition_Draft_reject_11a534ca_u(a0, t_3, t_11);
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

pub fn k_strata_kernel_transition_create_record_3fbdbfd9_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstd_Map_53439446) -> Tstd_Tuple2_a1f209cb {
let mut t_0: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_1: Tstd_Tuple2_c96303f2 = Tstd_Tuple2_c96303f2::__nm_zero();
let mut t_2: Tstrata_types_Result_da398f44 = Tstrata_types_Result_da398f44::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_4: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut x_5: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut x_6: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_7: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_8: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut x_9: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_10: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_11: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_12: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_13: u8 = 0u8;
let mut x_14: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_15: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_19: Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_dbd99d95| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>);
let mut t_20: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_21: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut x_22: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_23: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_24: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_25: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_26: Tstd_Tuple2_9447b220 = Tstd_Tuple2_9447b220::__nm_zero();
let mut t_27: Tstrata_types_Result_c5f2d6d6 = Tstrata_types_Result_c5f2d6d6::__nm_zero();
let mut t_28: Tstrata_types_Result_c5f2d6d6 = Tstrata_types_Result_c5f2d6d6::__nm_zero();
let mut t_29: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_30: u64 = 0u64;
let mut t_31: u64 = 0u64;
let mut v_33: Tstd_Tuple2_9447b220 = Tstd_Tuple2_9447b220::__nm_zero();
let mut t_34: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_35: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_36: u8 = 0u8;
let mut t_37: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_39: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_40: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_41: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_42: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_43: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut t_44: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_45: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_46: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_47: u8 = 0u8;
let mut t_48: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_49: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_50: Tstd_Tuple2_9447b220 = Tstd_Tuple2_9447b220::__nm_zero();
let mut t_51: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_52: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_53: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_62: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_63: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_64: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_65: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_66: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_67: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_68: Tstd_Tuple2_9447b220 = Tstd_Tuple2_9447b220::__nm_zero();
let mut r_69: Tstrata_types_Result_c5f2d6d6 = Tstrata_types_Result_c5f2d6d6::__nm_zero();
let mut v_70: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_71: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_72: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_73: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_80: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_81: Tstd_Tuple2_d1999c5a = Tstd_Tuple2_d1999c5a::__nm_zero();
let mut r_82: Tstrata_types_Result_c5f2d6d6 = Tstrata_types_Result_c5f2d6d6::__nm_zero();
let mut r_83: Tstrata_types_Result_c5f2d6d6 = Tstrata_types_Result_c5f2d6d6::__nm_zero();
let mut r_84: Tstrata_types_Result_c5f2d6d6 = Tstrata_types_Result_c5f2d6d6::__nm_zero();
let mut v_85: Tstd_Tuple2_d1999c5a = Tstd_Tuple2_d1999c5a::__nm_zero();
let mut r_86: Tstrata_types_Result_c5f2d6d6 = Tstrata_types_Result_c5f2d6d6::__nm_zero();
let mut v_87: Tstd_Tuple2_9447b220 = Tstd_Tuple2_9447b220::__nm_zero();
let mut t_88: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_89: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_90: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut x_91: u64 = 0u64;
let mut x_92: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_93: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_94: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut x_95: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut x_96: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_97: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut v_98: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_99: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_100: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_101: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_102: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_103: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_104: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_105: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_106: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_107: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_108: u8 = 0u8;
let mut t_109: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_110: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_111: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_112: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut t_113: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_114: Tstrata_types_Result_62de3c8c = Tstrata_types_Result_62de3c8c::__nm_zero();
let mut t_115: Tstrata_types_Result_62de3c8c = Tstrata_types_Result_62de3c8c::__nm_zero();
let mut t_116: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_117: u64 = 0u64;
let mut t_118: u64 = 0u64;
let mut v_120: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_121: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_122: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_123: u8 = 0u8;
let mut v_124: i64 = 0i64;
let mut v_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_127: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_128: i64 = 0i64;
let mut v_129: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_130: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_131: u8 = 0u8;
let mut t_132: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_133: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_134: Arc<str> = Arc::<str>::from("");
let mut t_135: Arc<str> = Arc::<str>::from("");
let mut t_136: Arc<str> = Arc::<str>::from("");
let mut t_137: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_138: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_139: u8 = 0u8;
let mut v_140: i64 = 0i64;
let mut v_141: Arc<str> = Arc::<str>::from("");
let mut v_142: i64 = 0i64;
let mut v_143: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_144: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_145: Arc<str> = Arc::<str>::from("");
let mut t_146: Arc<str> = Arc::<str>::from("");
let mut t_147: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_148: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_149: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_150: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_151: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_152: Arc<str> = Arc::<str>::from("");
let mut t_153: Arc<str> = Arc::<str>::from("");
let mut t_154: Arc<str> = Arc::<str>::from("");
let mut t_155: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_156: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_157: Arc<str> = Arc::<str>::from("");
let mut t_158: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_159: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_160: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_161: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_162: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_163: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_164: Arc<str> = Arc::<str>::from("");
let mut t_165: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_166: Arc<str> = Arc::<str>::from("");
let mut t_167: Arc<str> = Arc::<str>::from("");
let mut t_168: Arc<str> = Arc::<str>::from("");
let mut t_169: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_170: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_171: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_172: Arc<str> = Arc::<str>::from("");
let mut t_173: Arc<str> = Arc::<str>::from("");
let mut t_174: Arc<str> = Arc::<str>::from("");
let mut t_175: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_176: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_177: Arc<str> = Arc::<str>::from("");
let mut t_178: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_179: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_180: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_181: Tstd_Tuple2_d1999c5a = Tstd_Tuple2_d1999c5a::__nm_zero();
let mut r_182: Tstrata_types_Result_62de3c8c = Tstrata_types_Result_62de3c8c::__nm_zero();
let mut v_183: Tstd_Tuple2_d1999c5a = Tstd_Tuple2_d1999c5a::__nm_zero();
let mut r_184: Tstrata_types_Result_62de3c8c = Tstrata_types_Result_62de3c8c::__nm_zero();
let mut v_185: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_186: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_187: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_188: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_189: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_190: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_191: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_192: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut t_193: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_194: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_195: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_196: u8 = 0u8;
let mut t_197: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_198: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_199: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_200: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_201: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_202: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_203: u64 = 0u64;
let mut t_204: u64 = 0u64;
let mut x_205: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_206: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_207: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_208: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_209: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_210: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_211: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_212: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_213: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_214: Tstd_Tuple2_d1999c5a = Tstd_Tuple2_d1999c5a::__nm_zero();
let mut t_215: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_216: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_217: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_218: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_219: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_220: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_221: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_222: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_223: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_224: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_225: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_226: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_227: Tstd_Tuple2_d1999c5a = Tstd_Tuple2_d1999c5a::__nm_zero();
let mut t_228: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_229: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_230: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_231: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut t_232: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_233: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_234: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_235: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_236: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_237: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_238: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_239: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_240: u8 = 0u8;
let mut t_241: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_242: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_243: Arc<str> = Arc::<str>::from("");
let mut t_244: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_245: Arc<str> = Arc::<str>::from("");
let mut t_246: Arc<str> = Arc::<str>::from("");
let mut t_247: Arc<str> = Arc::<str>::from("");
let mut t_248: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_249: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_250: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_251: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_252: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_253: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_254: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_255: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_256: Arc<str> = Arc::<str>::from("");
let mut t_257: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_258: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_259: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_260: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_261: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_262: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_263: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_264: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_265: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_266: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
t_0 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C1) };
t_1 = k_strata_kernel_transition_object_def_8a6277c5_u(a0, a2.clone(), t_0);
t_2 = t_1.f_0.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_da398f44::C0(__f0) => {
v_3 = __f0.clone();
t_4 = t_1.f_1.clone();
x_5 = t_4.f_1.clone();
x_6 = x_5.f_1.clone();
x_7 = x_5.f_3.clone();
t_8 = t_1.f_1.clone();
x_9 = t_8.f_0.clone();
t_10 = k_strata_kernel_computed_written_4b12226a_u(v_3.clone(), a3.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_11 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C1) };
t_12 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(a2.clone())) };
t_13 = k_strata_kernel_rules_may_attempt_b0c6b353_u(x_9.clone(), x_6.clone(), t_11, t_12);
if (t_13) != 0 {
x_14 = k_strata_kernel_rules_roles_of_b70b3808_u(x_9, x_6.clone());
t_15 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_19 = { (Arc::new(move |_a0: Tstd_Tuple2_dbd99d95| -> u8 { k_strata_kernel_transition_create_record_3fbdbfd9_u_l_16(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>) };
t_20 = k_std_map_entries_53c3aff2(a3.clone());
t_21 = k_std_array_filter_bed77d41_u(t_19, t_20);
x_22 = k_std_map_of_entries_667078dd_u(t_15, t_21);
t_23 = v_3.f_2.clone();
t_24 = k_std_map_values_e3472a93(t_23);
t_25 = t_1.f_1.clone();
t_26 = Tstd_Tuple2_9447b220 { f_0: t_25, f_1: x_22 };
t_27 = Tstrata_types_Result_c5f2d6d6 { v: Arc::new(__nm_Tstrata_types_Result_c5f2d6d6::C0(t_26)) };
t_28 = t_27;
t_30 = 0u64;
t_31 = (t_24.len() as u64);
'l_L_32: loop {
__nm_tick("strata.kernel.transition.create_record");
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
t_29 = t_24[__nm_ix(t_30)].clone();
{ let __nm_s = t_28.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_c5f2d6d6::C0(__f0) => {
v_33 = __f0.clone();
t_34 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_35 = t_29.f_0.clone();
t_36 = k_std_map_has_2134c802_u(t_34, a3.clone(), t_35);
if (t_36) != 0 {
r_84 = t_28;
} else {
t_37 = t_29.f_5.clone();
{ let __nm_s = t_37;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_83 = t_28;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_38 = __f0.clone();
t_39 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_40 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_41 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_42 = k_std_map_empty_a5915e25();
t_43 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a1.clone())) };
t_44 = Tstrata_kernel_expr_Env { f_0: t_39, f_1: t_40, f_2: t_41, f_3: t_42, f_4: x_7.clone(), f_5: x_6.clone(), f_6: x_14.clone(), f_7: t_43 };
t_45 = k_strata_kernel_expr_eval_1a19cd7b_u(v_38.clone(), t_44);
{ let __nm_s = t_45;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_46 = __f0.clone();
x_47 = k_strata_kernel_types_Value_is_null_1f043704(v_46.clone());
if (x_47) != 0 {
t_48 = v_33.f_0.clone();
t_49 = v_33.f_1.clone();
t_50 = Tstd_Tuple2_9447b220 { f_0: t_48, f_1: t_49 };
r_69 = Tstrata_types_Result_c5f2d6d6 { v: Arc::new(__nm_Tstrata_types_Result_c5f2d6d6::C0(t_50)) };
} else {
t_51 = v_33.f_0.clone();
t_52 = v_33.f_0.clone();
t_53 = t_52.f_6.clone();
t_54 = a2.f_0.clone();
t_55 = t_29.f_0.clone();
t_56 = t_55.f_0.clone();
t_57 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_56));
t_58 = __nm_cat(&*(t_54), &*(t_57));
t_59 = __nm_cat(&*(Arc::<str>::from("default:")), &*(t_58));
t_60 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_38);
t_61 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_59, t_60);
t_62 = { let mut __t = t_53; let __v = t_61; __nm_push("strata.kernel.transition.create_record", &mut __t, __v); __t };
t_63 = Tstrata_kernel_transition_Draft { f_6: t_62, ..t_51 };
t_64 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_65 = v_33.f_1.clone();
t_66 = t_29.f_0.clone();
t_67 = k_std_map_insert_a112722b_u(t_64, t_65, t_66, v_46);
t_68 = Tstd_Tuple2_9447b220 { f_0: t_63, f_1: t_67 };
r_69 = Tstrata_types_Result_c5f2d6d6 { v: Arc::new(__nm_Tstrata_types_Result_c5f2d6d6::C0(t_68)) };
}
r_82 = r_69;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_70 = __f0.clone();
t_71 = v_33.f_0.clone();
t_72 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
t_73 = t_29.f_0.clone();
t_74 = t_73.f_0.clone();
t_75 = k_strata_kernel_model_core_tenant_rule_lan_b91a9241(v_70);
t_76 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_75));
t_77 = __nm_cat(&*(t_74), &*(t_76));
t_78 = __nm_cat(&*(Arc::<str>::from("default of ")), &*(t_77));
t_79 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_71, t_72, t_78);
t_80 = v_33.f_0.clone();
t_81 = Tstd_Tuple2_d1999c5a { f_0: t_79, f_1: t_80 };
r_82 = Tstrata_types_Result_c5f2d6d6 { v: Arc::new(__nm_Tstrata_types_Result_c5f2d6d6::C1(t_81)) };
}
_ => {
__nm_trap();
}
}
}
r_83 = r_82;
}
_ => {
__nm_trap();
}
}
}
r_84 = r_83;
}
r_86 = r_84;
}
__nm_Tstrata_types_Result_c5f2d6d6::C1(__f0) => {
v_85 = __f0.clone();
r_86 = t_28;
}
_ => {
__nm_trap();
}
}
}
t_28 = r_86;
t_30 = (t_30).wrapping_add(1u64);
}
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c5f2d6d6::C0(__f0) => {
v_87 = __f0.clone();
t_88 = v_87.f_1.clone();
x_89 = k_strata_kernel_normalise_normalise_fields_03311fbe_u(v_3.clone(), t_88);
t_90 = v_87.f_0.clone();
x_91 = t_90.f_7.clone();
x_92 = Tstrata_types_RecordId { f_0: x_91 };
{ let __nm_s = x_6.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_94 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Principal::C1 => {
r_94 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_93 = __f0.clone();
r_94 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_93)) };
}
_ => {
__nm_trap();
}
}
}
x_95 = r_94;
x_96 = Tstrata_types_Record { f_0: x_92.clone(), f_1: a2.clone(), f_2: 1u64, f_3: x_95, f_4: x_7.clone(), f_5: x_7.clone(), f_6: x_89 };
x_97 = k_strata_kernel_computed_values_d7eb0ede_u(a1.clone(), v_3.clone(), x_96.clone(), x_6.clone(), x_14, x_7.clone());
{ let __nm_s = x_97;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9baf6166::C0(__f0) => {
v_98 = __f0.clone();
x_99 = k_strata_kernel_computed_store_9b29c6db_u(x_96, v_98);
t_100 = v_87.f_0.clone();
t_101 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C1) };
t_102 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(a2.clone())) };
t_103 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_104 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_99.clone())) };
t_105 = Tstrata_kernel_rules_Subject { f_0: t_103, f_1: t_104 };
t_106 = k_strata_kernel_transition_Draft_require_932cbb15_u(t_100, t_101, t_102, t_105);
t_107 = t_106.f_0.clone();
{ let __nm_s = t_107;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_108 = __f0.clone();
t_109 = t_106.f_1.clone();
t_110 = t_109.f_0.clone();
t_111 = t_110.f_5.clone();
t_112 = k_strata_kernel_schema_TenantSchema_workfl_9b00cdb7_u(t_111, a2.clone());
t_113 = t_106.f_1.clone();
t_114 = Tstrata_types_Result_62de3c8c { v: Arc::new(__nm_Tstrata_types_Result_62de3c8c::C0(t_113)) };
t_115 = t_114;
t_117 = 0u64;
t_118 = (t_112.len() as u64);
'l_L_119: loop {
__nm_tick("strata.kernel.transition.create_record");
if ((((t_117) >= (t_118)) as u8)) != 0 {
break 'l_L_119;
} else {
}
t_116 = t_112[__nm_ix(t_117)].clone();
{ let __nm_s = t_115.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_62de3c8c::C0(__f0) => {
v_120 = __f0.clone();
t_121 = t_116.f_2.clone();
t_122 = k_strata_kernel_state_Record_get_4ef205d7_u(x_99.clone(), t_121);
{ let __nm_s = t_122;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_131 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_123 = __f0.clone();
r_131 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_124 = __f0.clone();
r_131 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_125 = __f0.clone();
t_126 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_127 = t_116.f_3.clone();
r_131 = k_std_set_has_d3ea80de_u(t_126, t_127, v_125);
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_128 = __f0.clone();
r_131 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_129 = __f0.clone();
r_131 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_130 = __f0.clone();
r_131 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_131) != 0 {
t_132 = v_120.f_6.clone();
t_133 = t_116.f_0.clone();
t_134 = t_133.f_0.clone();
t_135 = __nm_cat(&*(t_134), &*(Arc::<str>::from(":initial")));
t_136 = __nm_cat(&*(Arc::<str>::from("workflow:")), &*(t_135));
t_137 = t_116.f_2.clone();
t_138 = k_strata_kernel_state_Record_get_4ef205d7_u(x_99.clone(), t_137);
{ let __nm_s = t_138;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_145 = Arc::<str>::from("");
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_139 = __f0.clone();
r_145 = Arc::<str>::from("");
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_140 = __f0.clone();
r_145 = Arc::<str>::from("");
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_141 = __f0.clone();
r_145 = v_141;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_142 = __f0.clone();
r_145 = Arc::<str>::from("");
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_143 = __f0.clone();
r_145 = Arc::<str>::from("");
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_144 = __f0.clone();
r_145 = Arc::<str>::from("");
}
_ => {
__nm_trap();
}
}
}
t_146 = __nm_cat(&*(Arc::<str>::from("starts in ")), &*(r_145));
t_147 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_136, t_146);
t_148 = { let mut __t = t_132; let __v = t_147; __nm_push("strata.kernel.transition.create_record", &mut __t, __v); __t };
t_149 = Tstrata_kernel_transition_Draft { f_6: t_148, ..v_120 };
r_182 = Tstrata_types_Result_62de3c8c { v: Arc::new(__nm_Tstrata_types_Result_62de3c8c::C0(t_149)) };
} else {
t_150 = v_120.f_6.clone();
t_151 = t_116.f_0.clone();
t_152 = t_151.f_0.clone();
t_153 = __nm_cat(&*(t_152), &*(Arc::<str>::from(":initial")));
t_154 = __nm_cat(&*(Arc::<str>::from("workflow:")), &*(t_153));
t_155 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_156 = t_116.f_3.clone();
t_157 = k_strata_kernel_debug_set_21f093e8_u(t_155, t_156);
t_158 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_154, t_157);
t_159 = { let mut __t = t_150; let __v = t_158; __nm_push("strata.kernel.transition.create_record", &mut __t, __v); __t };
t_160 = Tstrata_kernel_transition_Draft { f_6: t_159, ..v_120.clone() };
t_161 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C15) };
t_162 = t_116.f_2.clone();
t_163 = k_strata_kernel_state_Record_get_4ef205d7_u(x_99.clone(), t_162);
t_164 = k_strata_kernel_debug_types_Value_e585e563(t_163);
t_165 = t_116.f_0.clone();
t_166 = t_165.f_0.clone();
t_167 = __nm_cat(&*(Arc::<str>::from(" is not an initial state of ")), &*(t_166));
t_168 = __nm_cat(&*(t_164), &*(t_167));
t_169 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_160, t_161, t_168);
t_170 = v_120.f_6.clone();
t_171 = t_116.f_0.clone();
t_172 = t_171.f_0.clone();
t_173 = __nm_cat(&*(t_172), &*(Arc::<str>::from(":initial")));
t_174 = __nm_cat(&*(Arc::<str>::from("workflow:")), &*(t_173));
t_175 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_176 = t_116.f_3.clone();
t_177 = k_strata_kernel_debug_set_21f093e8_u(t_175, t_176);
t_178 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_174, t_177);
t_179 = { let mut __t = t_170; let __v = t_178; __nm_push("strata.kernel.transition.create_record", &mut __t, __v); __t };
t_180 = Tstrata_kernel_transition_Draft { f_6: t_179, ..v_120 };
t_181 = Tstd_Tuple2_d1999c5a { f_0: t_169, f_1: t_180 };
r_182 = Tstrata_types_Result_62de3c8c { v: Arc::new(__nm_Tstrata_types_Result_62de3c8c::C1(t_181)) };
}
r_184 = r_182;
}
__nm_Tstrata_types_Result_62de3c8c::C1(__f0) => {
v_183 = __f0.clone();
r_184 = t_115;
}
_ => {
__nm_trap();
}
}
}
t_115 = r_184;
t_117 = (t_117).wrapping_add(1u64);
}
{ let __nm_s = t_115;
match &*__nm_s.v {
__nm_Tstrata_types_Result_62de3c8c::C0(__f0) => {
v_185 = __f0.clone();
t_186 = v_185.f_0.clone();
t_187 = t_186.f_5.clone();
t_188 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_189 = k_strata_kernel_rules_validate_record_0aafab07_u(a1, t_187, v_3, x_99.clone(), t_188, x_6, x_7);
{ let __nm_s = t_189;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_190 = __f0.clone();
t_191 = v_185.f_6.clone();
t_192 = k_strata_kernel_rules_Validation_into_resu_bdd715b0_u(v_190, t_191);
t_193 = t_192.f_1.clone();
x_194 = Tstrata_kernel_transition_Draft { f_6: t_193, ..v_185 };
t_195 = t_192.f_0.clone();
{ let __nm_s = t_195;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_196 = __f0.clone();
t_197 = x_194.f_3.clone();
t_198 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C3(x_99.clone())) };
t_199 = { let mut __t = t_197; let __v = t_198; __nm_push("strata.kernel.transition.create_record", &mut __t, __v); __t };
t_200 = x_194.f_4.clone();
t_201 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C3(x_99)) };
t_202 = { let mut __t = t_200; let __v = t_201; __nm_push("strata.kernel.transition.create_record", &mut __t, __v); __t };
t_203 = x_194.f_7.clone();
t_204 = (t_203).wrapping_add(1u64);
x_205 = Tstrata_kernel_transition_Draft { f_3: t_199, f_4: t_202, f_7: t_204, ..x_194 };
t_206 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C3(a2, x_92, 1u64)) };
t_207 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_206)) };
r_210 = Tstd_Tuple2_a1f209cb { f_0: t_207, f_1: x_205 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_208 = __f0.clone();
t_209 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_208)) };
r_210 = Tstd_Tuple2_a1f209cb { f_0: t_209, f_1: x_194 };
}
_ => {
__nm_trap();
}
}
}
r_213 = r_210;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_211 = __f0.clone();
t_212 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_211)) };
r_213 = Tstd_Tuple2_a1f209cb { f_0: t_212, f_1: v_185 };
}
_ => {
__nm_trap();
}
}
}
r_218 = r_213;
}
__nm_Tstrata_types_Result_62de3c8c::C1(__f0) => {
v_214 = __f0.clone();
t_215 = v_214.f_0.clone();
t_216 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_215)) };
t_217 = v_214.f_1.clone();
r_218 = Tstd_Tuple2_a1f209cb { f_0: t_216, f_1: t_217 };
}
_ => {
__nm_trap();
}
}
}
r_222 = r_218;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_219 = __f0.clone();
t_220 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_219)) };
t_221 = t_106.f_1.clone();
r_222 = Tstd_Tuple2_a1f209cb { f_0: t_220, f_1: t_221 };
}
_ => {
__nm_trap();
}
}
}
r_226 = r_222;
}
__nm_Tstrata_types_Result_9baf6166::C1(__f0) => {
v_223 = __f0.clone();
t_224 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_223)) };
t_225 = v_87.f_0.clone();
r_226 = Tstd_Tuple2_a1f209cb { f_0: t_224, f_1: t_225 };
}
_ => {
__nm_trap();
}
}
}
r_231 = r_226;
}
__nm_Tstrata_types_Result_c5f2d6d6::C1(__f0) => {
v_227 = __f0.clone();
t_228 = v_227.f_0.clone();
t_229 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_228)) };
t_230 = v_227.f_1.clone();
r_231 = Tstd_Tuple2_a1f209cb { f_0: t_229, f_1: t_230 };
}
_ => {
__nm_trap();
}
}
}
r_255 = r_231;
} else {
t_232 = t_1.f_1.clone();
t_233 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C1) };
t_234 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(a2.clone())) };
t_235 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_236 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_237 = Tstrata_kernel_rules_Subject { f_0: t_235, f_1: t_236 };
t_238 = k_strata_kernel_transition_Draft_require_932cbb15_u(t_232, t_233, t_234, t_237);
t_239 = t_238.f_0.clone();
{ let __nm_s = t_239;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_240 = __f0.clone();
t_241 = t_238.f_1.clone();
t_242 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_243 = k_strata_kernel_debug_types_Principal_e782b42d(x_6);
t_244 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(a2)) };
t_245 = k_strata_kernel_debug_types_Resource_2b5dfc2e(t_244);
t_246 = __nm_cat(&*(Arc::<str>::from(" may not Create ")), &*(t_245));
t_247 = __nm_cat(&*(t_243), &*(t_246));
t_248 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_241, t_242, t_247);
t_249 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_248)) };
t_250 = t_238.f_1.clone();
r_254 = Tstd_Tuple2_a1f209cb { f_0: t_249, f_1: t_250 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_251 = __f0.clone();
t_252 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_251)) };
t_253 = t_238.f_1.clone();
r_254 = Tstd_Tuple2_a1f209cb { f_0: t_252, f_1: t_253 };
}
_ => {
__nm_trap();
}
}
}
r_255 = r_254;
}
r_262 = r_255;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_256 = __f0.clone();
t_257 = t_1.f_1.clone();
t_258 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_259 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_257, t_258, v_256);
t_260 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_259)) };
t_261 = t_1.f_1.clone();
r_262 = Tstd_Tuple2_a1f209cb { f_0: t_260, f_1: t_261 };
}
_ => {
__nm_trap();
}
}
}
r_266 = r_262;
}
__nm_Tstrata_types_Result_da398f44::C1(__f0) => {
v_263 = __f0.clone();
t_264 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_263)) };
t_265 = t_1.f_1.clone();
r_266 = Tstd_Tuple2_a1f209cb { f_0: t_264, f_1: t_265 };
}
_ => {
__nm_trap();
}
}
}
return r_266;
}

pub fn k_strata_kernel_transition_create_record_3fbdbfd9_u_l_16(mut a0: Tstd_Tuple2_dbd99d95) -> u8 {
let mut t_17: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_18: u8 = 0u8;
t_17 = a0.f_1.clone();
t_18 = k_strata_kernel_types_Value_is_null_1f043704(t_17);
return ((t_18) ^ (1u8));
}

pub fn k_strata_kernel_transition_delete_record_a6b4552d_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_RecordId, mut a4: Tstd_Option_dc91a3d8) -> Tstd_Tuple2_a1f209cb {
let mut t_0: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_1: Tstd_Tuple2_c96303f2 = Tstd_Tuple2_c96303f2::__nm_zero();
let mut t_2: Tstrata_types_Result_da398f44 = Tstrata_types_Result_da398f44::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_4: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_5: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_6: Tstd_Tuple2_53075dca = Tstd_Tuple2_53075dca::__nm_zero();
let mut t_7: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut v_8: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_9: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_10: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_11: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_12: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_13: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_14: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_15: u8 = 0u8;
let mut t_16: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_17: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_18: u8 = 0u8;
let mut t_19: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_20: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_21: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_22: Arc<Vec<Tstd_Tuple3_1c1ab26c>> = Arc::new(Vec::new());
let mut t_23: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_24: Tstd_Map_398dc52b = Tstd_Map_398dc52b::__nm_zero();
let mut t_25: Tstd_Tuple2_2d7167ec = Tstd_Tuple2_2d7167ec::__nm_zero();
let mut t_26: Tstrata_types_Result_de912c95 = Tstrata_types_Result_de912c95::__nm_zero();
let mut t_27: Tstrata_types_Result_de912c95 = Tstrata_types_Result_de912c95::__nm_zero();
let mut t_28: Tstd_Tuple3_1c1ab26c = Tstd_Tuple3_1c1ab26c::__nm_zero();
let mut t_29: u64 = 0u64;
let mut t_30: u64 = 0u64;
let mut v_32: Tstd_Tuple2_2d7167ec = Tstd_Tuple2_2d7167ec::__nm_zero();
let mut t_33: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_34: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_35: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut r_36: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut v_37: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut r_38: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut x_39: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut x_40: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut r_41: u8 = 0u8;
let mut x_42: u8 = 0u8;
let mut t_43: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_44: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_45: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut x_46: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_47: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut x_48: u8 = 0u8;
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut x_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_55: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_56: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_57: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_58: Tstd_Map_398dc52b = Tstd_Map_398dc52b::__nm_zero();
let mut t_59: Tstd_Tuple2_2d7167ec = Tstd_Tuple2_2d7167ec::__nm_zero();
let mut t_60: Tstrata_types_Result_de912c95 = Tstrata_types_Result_de912c95::__nm_zero();
let mut t_61: Tstrata_types_Result_de912c95 = Tstrata_types_Result_de912c95::__nm_zero();
let mut t_62: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_63: u64 = 0u64;
let mut t_64: u64 = 0u64;
let mut v_66: Tstd_Tuple2_2d7167ec = Tstd_Tuple2_2d7167ec::__nm_zero();
let mut t_67: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_68: u8 = 0u8;
let mut t_69: u8 = 0u8;
let mut t_70: u8 = 0u8;
let mut t_71: u8 = 0u8;
let mut t_72: u8 = 0u8;
let mut t_73: u8 = 0u8;
let mut t_74: u8 = 0u8;
let mut t_75: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_76: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_77: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_80: u64 = 0u64;
let mut t_81: Big = Big::default();
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_87: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_88: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_89: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_92: u64 = 0u64;
let mut t_93: Big = Big::default();
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: u64 = 0u64;
let mut t_97: Big = Big::default();
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_106: Tstd_Tuple2_d1999c5a = Tstd_Tuple2_d1999c5a::__nm_zero();
let mut t_107: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_108: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_109: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_110: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_111: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_112: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_113: Tstd_Map_398dc52b = Tstd_Map_398dc52b::__nm_zero();
let mut t_114: Tstd_Option_9b9e48e7 = Tstd_Option_9b9e48e7::__nm_zero();
let mut v_115: Tstd_Tuple2_2095af4f = Tstd_Tuple2_2095af4f::__nm_zero();
let mut r_116: Tstd_Tuple2_2095af4f = Tstd_Tuple2_2095af4f::__nm_zero();
let mut x_117: Tstd_Tuple2_2095af4f = Tstd_Tuple2_2095af4f::__nm_zero();
let mut x_118: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_119: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_120: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_121: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut x_122: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_123: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut v_124: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_125: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut v_126: u8 = 0u8;
let mut t_127: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut v_128: i64 = 0i64;
let mut t_129: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut v_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut v_132: i64 = 0i64;
let mut t_133: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut v_134: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_135: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut v_136: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_137: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_142: Arc<dyn Fn(Tstrata_types_Value) -> u8> = (Arc::new(|_p0: Tstrata_types_Value| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>);
let mut t_143: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_144: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_145: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut r_146: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_147: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_148: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_149: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_150: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_151: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_152: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_153: Tstd_Map_398dc52b = Tstd_Map_398dc52b::__nm_zero();
let mut t_154: Tstd_Tuple2_2095af4f = Tstd_Tuple2_2095af4f::__nm_zero();
let mut x_155: Tstd_Map_398dc52b = Tstd_Map_398dc52b::__nm_zero();
let mut t_156: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_157: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_158: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_161: u64 = 0u64;
let mut t_162: Big = Big::default();
let mut t_163: Arc<str> = Arc::<str>::from("");
let mut t_164: Arc<str> = Arc::<str>::from("");
let mut t_165: Arc<str> = Arc::<str>::from("");
let mut t_166: Arc<str> = Arc::<str>::from("");
let mut t_167: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_168: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_169: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_170: Tstd_Tuple2_2d7167ec = Tstd_Tuple2_2d7167ec::__nm_zero();
let mut r_171: Tstrata_types_Result_de912c95 = Tstrata_types_Result_de912c95::__nm_zero();
let mut r_172: Tstrata_types_Result_de912c95 = Tstrata_types_Result_de912c95::__nm_zero();
let mut v_173: Tstd_Tuple2_d1999c5a = Tstd_Tuple2_d1999c5a::__nm_zero();
let mut r_174: Tstrata_types_Result_de912c95 = Tstrata_types_Result_de912c95::__nm_zero();
let mut v_175: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_176: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_177: Tstd_Tuple2_d1999c5a = Tstd_Tuple2_d1999c5a::__nm_zero();
let mut r_178: Tstrata_types_Result_de912c95 = Tstrata_types_Result_de912c95::__nm_zero();
let mut v_179: Tstd_Tuple2_d1999c5a = Tstd_Tuple2_d1999c5a::__nm_zero();
let mut r_180: Tstrata_types_Result_de912c95 = Tstrata_types_Result_de912c95::__nm_zero();
let mut v_181: Tstd_Tuple2_2d7167ec = Tstd_Tuple2_2d7167ec::__nm_zero();
let mut t_182: Tstd_Map_398dc52b = Tstd_Map_398dc52b::__nm_zero();
let mut t_183: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut t_184: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_185: Tstrata_types_Result_62de3c8c = Tstrata_types_Result_62de3c8c::__nm_zero();
let mut t_186: Tstrata_types_Result_62de3c8c = Tstrata_types_Result_62de3c8c::__nm_zero();
let mut t_187: Tstd_Tuple2_2095af4f = Tstd_Tuple2_2095af4f::__nm_zero();
let mut t_188: u64 = 0u64;
let mut t_189: u64 = 0u64;
let mut v_191: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_192: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_193: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_194: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_195: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_196: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut x_197: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_198: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut x_199: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_200: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_201: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_202: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_203: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_204: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_205: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_206: u64 = 0u64;
let mut t_207: u64 = 0u64;
let mut x_208: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_209: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_210: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_211: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_212: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_213: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_214: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut t_215: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_216: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_217: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_218: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_219: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_220: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_221: u8 = 0u8;
let mut t_222: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_223: Arc<str> = Arc::<str>::from("");
let mut t_224: Arc<str> = Arc::<str>::from("");
let mut t_225: Arc<str> = Arc::<str>::from("");
let mut t_226: u64 = 0u64;
let mut t_227: Big = Big::default();
let mut t_228: Arc<str> = Arc::<str>::from("");
let mut t_229: Arc<str> = Arc::<str>::from("");
let mut t_230: Arc<str> = Arc::<str>::from("");
let mut t_231: Arc<str> = Arc::<str>::from("");
let mut t_232: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_233: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_234: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_235: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_236: Arc<str> = Arc::<str>::from("");
let mut t_237: u64 = 0u64;
let mut t_238: Big = Big::default();
let mut t_239: Arc<str> = Arc::<str>::from("");
let mut t_240: Arc<str> = Arc::<str>::from("");
let mut t_241: u64 = 0u64;
let mut t_242: Big = Big::default();
let mut t_243: Arc<str> = Arc::<str>::from("");
let mut t_244: Arc<str> = Arc::<str>::from("");
let mut t_245: Arc<str> = Arc::<str>::from("");
let mut t_246: Arc<str> = Arc::<str>::from("");
let mut t_247: Arc<str> = Arc::<str>::from("");
let mut t_248: Arc<str> = Arc::<str>::from("");
let mut t_249: Arc<str> = Arc::<str>::from("");
let mut t_250: Arc<str> = Arc::<str>::from("");
let mut t_251: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_252: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_253: Arc<str> = Arc::<str>::from("");
let mut t_254: Arc<str> = Arc::<str>::from("");
let mut t_255: Arc<str> = Arc::<str>::from("");
let mut t_256: u64 = 0u64;
let mut t_257: Big = Big::default();
let mut t_258: Arc<str> = Arc::<str>::from("");
let mut t_259: Arc<str> = Arc::<str>::from("");
let mut t_260: Arc<str> = Arc::<str>::from("");
let mut t_261: Arc<str> = Arc::<str>::from("");
let mut t_262: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_263: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_264: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_265: Tstd_Tuple2_d1999c5a = Tstd_Tuple2_d1999c5a::__nm_zero();
let mut t_266: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_267: u64 = 0u64;
let mut t_268: u64 = 0u64;
let mut x_269: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_270: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_271: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_272: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_273: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_274: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_275: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut t_276: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_277: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_278: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_279: Tstrata_types_Result_62de3c8c = Tstrata_types_Result_62de3c8c::__nm_zero();
let mut v_280: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_281: Tstd_Tuple2_d1999c5a = Tstd_Tuple2_d1999c5a::__nm_zero();
let mut r_282: Tstrata_types_Result_62de3c8c = Tstrata_types_Result_62de3c8c::__nm_zero();
let mut r_283: Tstrata_types_Result_62de3c8c = Tstrata_types_Result_62de3c8c::__nm_zero();
let mut v_284: Tstd_Tuple2_d1999c5a = Tstd_Tuple2_d1999c5a::__nm_zero();
let mut r_285: Tstrata_types_Result_62de3c8c = Tstrata_types_Result_62de3c8c::__nm_zero();
let mut v_286: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_287: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_288: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_289: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_290: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_291: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_292: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut x_293: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_294: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_295: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_296: Tstd_Tuple2_d1999c5a = Tstd_Tuple2_d1999c5a::__nm_zero();
let mut t_297: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_298: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_299: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_300: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_301: Tstd_Tuple2_d1999c5a = Tstd_Tuple2_d1999c5a::__nm_zero();
let mut t_302: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_303: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_304: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_305: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_306: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_307: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_308: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_309: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_310: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_311: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_312: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_313: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_314: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_315: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_316: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_317: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_318: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_319: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_320: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_321: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
t_0 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C3) };
t_1 = k_strata_kernel_transition_object_def_8a6277c5_u(a0, a2.clone(), t_0);
t_2 = t_1.f_0.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_da398f44::C0(__f0) => {
v_3 = __f0.clone();
t_4 = t_1.f_1.clone();
t_5 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C3) };
t_6 = k_strata_kernel_transition_stored_92b5147f_u(t_4, a1.clone(), a2.clone(), a3.clone(), t_5);
t_7 = t_6.f_0.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstrata_types_Result_41d419d2::C0(__f0) => {
v_8 = __f0.clone();
t_9 = t_6.f_1.clone();
t_10 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C3) };
t_11 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(a2.clone())) };
t_12 = k_strata_kernel_rules_Subject_stored_2b30de6e(v_8.clone());
t_13 = k_strata_kernel_transition_Draft_require_932cbb15_u(t_9, t_10, t_11, t_12);
t_14 = t_13.f_0.clone();
{ let __nm_s = t_14;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_15 = __f0.clone();
t_16 = t_13.f_1.clone();
t_17 = k_strata_kernel_transition_check_version_a6b09e28_u(t_16, v_8.clone(), a4);
{ let __nm_s = t_17;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_18 = __f0.clone();
t_19 = t_13.f_1.clone();
t_20 = t_19.f_0.clone();
t_21 = t_20.f_5.clone();
t_22 = k_strata_kernel_schema_TenantSchema_referr_3cb62d2c_u(t_21, a2.clone());
t_23 = t_13.f_1.clone();
t_24 = k_std_map_empty_bb8edb68();
t_25 = Tstd_Tuple2_2d7167ec { f_0: t_23, f_1: t_24 };
t_26 = Tstrata_types_Result_de912c95 { v: Arc::new(__nm_Tstrata_types_Result_de912c95::C0(t_25)) };
t_27 = t_26;
t_29 = 0u64;
t_30 = (t_22.len() as u64);
'l_L_31: loop {
__nm_tick("strata.kernel.transition.delete_record");
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = t_22[__nm_ix(t_29)].clone();
{ let __nm_s = t_27.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_de912c95::C0(__f0) => {
v_32 = __f0.clone();
t_33 = t_28.f_1.clone();
t_34 = t_33.f_2.clone();
t_35 = k_strata_kernel_types_FieldType_ref_target_01044950(t_34);
{ let __nm_s = t_35;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
__nm_fail("strata.kernel.transition.delete_record", &*(Arc::<str>::from("referrers are reference fields")));
r_38 = r_36;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_37 = __f0.clone();
r_38 = v_37;
}
_ => {
__nm_trap();
}
}
}
x_39 = r_38;
x_40 = x_39.f_1.clone();
{ let __nm_s = x_40;
match &*__nm_s.v {
__nm_Tstrata_types_OnDelete::C0 => {
r_41 = 1u8;
}
__nm_Tstrata_types_OnDelete::C1 => {
r_41 = 0u8;
}
_ => {
__nm_trap();
}
}
}
x_42 = r_41;
t_43 = t_28.f_0.clone();
x_44 = t_43.f_0.clone();
t_45 = t_28.f_1.clone();
x_46 = t_45.f_0.clone();
t_47 = t_28.f_1.clone();
x_48 = t_47.f_3.clone();
t_49 = x_44.f_0.clone();
t_50 = x_46.f_0.clone();
t_51 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_50));
t_52 = __nm_cat(&*(t_49), &*(t_51));
x_53 = __nm_cat(&*(Arc::<str>::from("reference:")), &*(t_52));
t_54 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(a3.clone())) };
x_55 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u(a1.clone(), x_44.clone(), x_46.clone(), t_54);
{ let __nm_s = x_55;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_56 = __f0.clone();
t_57 = v_32.f_0.clone();
t_58 = v_32.f_1.clone();
t_59 = Tstd_Tuple2_2d7167ec { f_0: t_57, f_1: t_58 };
t_60 = Tstrata_types_Result_de912c95 { v: Arc::new(__nm_Tstrata_types_Result_de912c95::C0(t_59)) };
t_61 = t_60;
t_63 = 0u64;
t_64 = (v_56.len() as u64);
'l_L_65: loop {
__nm_tick("strata.kernel.transition.delete_record");
if ((((t_63) >= (t_64)) as u8)) != 0 {
break 'l_L_65;
} else {
}
t_62 = v_56[__nm_ix(t_63)].clone();
{ let __nm_s = t_61.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_de912c95::C0(__f0) => {
v_66 = __f0.clone();
t_67 = t_62.f_0.clone();
t_68 = k_strata_types_RecordId_eq_5262f089_u(t_67, a3.clone());
t_69 = k_strata_types_ObjectTypeId_eq_ee014195_u(x_44.clone(), a2.clone());
t_70 = ((t_68) & (t_69));
if (t_70) != 0 {
r_172 = t_61;
} else {
t_71 = t_28.f_2.clone();
t_72 = ((t_71) ^ (1u8));
t_73 = ((x_48) & (t_72));
t_74 = ((x_42) | (t_73));
if (t_74) != 0 {
t_75 = v_66.f_0.clone();
t_76 = v_66.f_0.clone();
t_77 = t_76.f_6.clone();
t_78 = x_44.f_0.clone();
t_79 = t_62.f_0.clone();
t_80 = t_79.f_0.clone();
t_81 = __nm_bofu(((t_80) as u128));
t_82 = __nm_bdec(t_81);
t_83 = __nm_cat(&*(t_82), &*(Arc::<str>::from(" still refers to this record")));
t_84 = __nm_cat(&*(Arc::<str>::from(" ")), &*(t_83));
t_85 = __nm_cat(&*(t_78), &*(t_84));
t_86 = k_strata_kernel_intent_Check_fail_a37ca752_u(x_53.clone(), t_85);
t_87 = { let mut __t = t_77; let __v = t_86; __nm_push("strata.kernel.transition.delete_record", &mut __t, __v); __t };
x_88 = Tstrata_kernel_transition_Draft { f_6: t_87, ..t_75 };
t_89 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C14) };
t_90 = x_44.f_0.clone();
t_91 = t_62.f_0.clone();
t_92 = t_91.f_0.clone();
t_93 = __nm_bofu(((t_92) as u128));
t_94 = __nm_bdec(t_93);
t_95 = a2.f_0.clone();
t_96 = a3.f_0.clone();
t_97 = __nm_bofu(((t_96) as u128));
t_98 = __nm_bdec(t_97);
t_99 = __nm_cat(&*(Arc::<str>::from(" ")), &*(t_98));
t_100 = __nm_cat(&*(t_95), &*(t_99));
t_101 = __nm_cat(&*(Arc::<str>::from(" refers to ")), &*(t_100));
t_102 = __nm_cat(&*(t_94), &*(t_101));
t_103 = __nm_cat(&*(Arc::<str>::from(" ")), &*(t_102));
t_104 = __nm_cat(&*(t_90), &*(t_103));
t_105 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_88.clone(), t_89, t_104);
t_106 = Tstd_Tuple2_d1999c5a { f_0: t_105, f_1: x_88 };
r_171 = Tstrata_types_Result_de912c95 { v: Arc::new(__nm_Tstrata_types_Result_de912c95::C1(t_106)) };
} else {
t_107 = t_62.f_0.clone();
x_108 = Tstd_Tuple2_da862ef4 { f_0: x_44.clone(), f_1: t_107 };
t_109 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_110 = k_std_Tuple2_cmp_5f72b2af(t_109);
t_111 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_112 = (&*(t_110))(t_111);
t_113 = v_66.f_1.clone();
t_114 = k_std_map_get_20cbbf7e_u(t_112, t_113, x_108.clone());
{ let __nm_s = t_114;
match &*__nm_s.v {
__nm_Tstd_Option_9b9e48e7::C0 => {
r_116 = Tstd_Tuple2_2095af4f { f_0: t_62.clone(), f_1: t_62.clone() };
}
__nm_Tstd_Option_9b9e48e7::C1(__f0) => {
v_115 = __f0.clone();
r_116 = v_115;
}
_ => {
__nm_trap();
}
}
}
x_117 = r_116;
x_118 = x_117.f_0.clone();
x_119 = x_117.f_1.clone();
x_120 = x_119.f_6.clone();
t_121 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_122 = k_std_map_get_3d9cea3a_u(t_121, x_120.clone(), x_46.clone());
{ let __nm_s = x_122;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
t_123 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_146 = k_std_map_remove_2e3a8cee_u(t_123, x_120, x_46.clone());
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_124 = __f0.clone();
{ let __nm_s = v_124;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_125 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_145 = k_std_map_remove_2e3a8cee_u(t_125, x_120, x_46.clone());
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_126 = __f0.clone();
t_127 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_145 = k_std_map_remove_2e3a8cee_u(t_127, x_120, x_46.clone());
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_128 = __f0.clone();
t_129 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_145 = k_std_map_remove_2e3a8cee_u(t_129, x_120, x_46.clone());
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_130 = __f0.clone();
t_131 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_145 = k_std_map_remove_2e3a8cee_u(t_131, x_120, x_46.clone());
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_132 = __f0.clone();
t_133 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_145 = k_std_map_remove_2e3a8cee_u(t_133, x_120, x_46.clone());
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_134 = __f0.clone();
t_135 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_145 = k_std_map_remove_2e3a8cee_u(t_135, x_120, x_46.clone());
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_136 = __f0.clone();
t_137 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_142 = { let __c0 = a3.clone(); (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_transition_delete_record_a6b4552d_u_l_138(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
t_143 = k_std_array_filter_f017a75d_u(t_142, v_136);
t_144 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C6(t_143)) };
r_145 = k_std_map_insert_a112722b_u(t_137, x_120, x_46.clone(), t_144);
}
_ => {
__nm_trap();
}
}
}
r_146 = r_145;
}
_ => {
__nm_trap();
}
}
}
x_147 = r_146;
x_148 = Tstrata_types_Record { f_6: x_147, ..x_119 };
t_149 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_150 = k_std_Tuple2_cmp_5f72b2af(t_149);
t_151 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_152 = (&*(t_150))(t_151);
t_153 = v_66.f_1.clone();
t_154 = Tstd_Tuple2_2095af4f { f_0: x_118, f_1: x_148 };
x_155 = k_std_map_insert_f6068566_u(t_152, t_153, x_108, t_154);
t_156 = v_66.f_0.clone();
t_157 = v_66.f_0.clone();
t_158 = t_157.f_6.clone();
t_159 = x_44.f_0.clone();
t_160 = t_62.f_0.clone();
t_161 = t_160.f_0.clone();
t_162 = __nm_bofu(((t_161) as u128));
t_163 = __nm_bdec(t_162);
t_164 = __nm_cat(&*(Arc::<str>::from(" ")), &*(t_163));
t_165 = __nm_cat(&*(t_159), &*(t_164));
t_166 = __nm_cat(&*(Arc::<str>::from("cleared on ")), &*(t_165));
t_167 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(x_53.clone(), t_166);
t_168 = { let mut __t = t_158; let __v = t_167; __nm_push("strata.kernel.transition.delete_record", &mut __t, __v); __t };
t_169 = Tstrata_kernel_transition_Draft { f_6: t_168, ..t_156 };
t_170 = Tstd_Tuple2_2d7167ec { f_0: t_169, f_1: x_155 };
r_171 = Tstrata_types_Result_de912c95 { v: Arc::new(__nm_Tstrata_types_Result_de912c95::C0(t_170)) };
}
r_172 = r_171;
}
r_174 = r_172;
}
__nm_Tstrata_types_Result_de912c95::C1(__f0) => {
v_173 = __f0.clone();
r_174 = t_61;
}
_ => {
__nm_trap();
}
}
}
t_61 = r_174;
t_63 = (t_63).wrapping_add(1u64);
}
r_178 = t_61;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_175 = __f0.clone();
t_176 = v_32.f_0.clone();
t_177 = Tstd_Tuple2_d1999c5a { f_0: v_175, f_1: t_176 };
r_178 = Tstrata_types_Result_de912c95 { v: Arc::new(__nm_Tstrata_types_Result_de912c95::C1(t_177)) };
}
_ => {
__nm_trap();
}
}
}
r_180 = r_178;
}
__nm_Tstrata_types_Result_de912c95::C1(__f0) => {
v_179 = __f0.clone();
r_180 = t_27;
}
_ => {
__nm_trap();
}
}
}
t_27 = r_180;
t_29 = (t_29).wrapping_add(1u64);
}
{ let __nm_s = t_27;
match &*__nm_s.v {
__nm_Tstrata_types_Result_de912c95::C0(__f0) => {
v_181 = __f0.clone();
t_182 = v_181.f_1.clone();
t_183 = k_std_map_values_e3a0eb98(t_182);
t_184 = v_181.f_0.clone();
t_185 = Tstrata_types_Result_62de3c8c { v: Arc::new(__nm_Tstrata_types_Result_62de3c8c::C0(t_184)) };
t_186 = t_185;
t_188 = 0u64;
t_189 = (t_183.len() as u64);
'l_L_190: loop {
__nm_tick("strata.kernel.transition.delete_record");
if ((((t_188) >= (t_189)) as u8)) != 0 {
break 'l_L_190;
} else {
}
t_187 = t_183[__nm_ix(t_188)].clone();
{ let __nm_s = t_186.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_62de3c8c::C0(__f0) => {
v_191 = __f0.clone();
t_192 = t_187.f_0.clone();
x_193 = t_192.f_1.clone();
t_194 = t_187.f_1.clone();
x_195 = t_194.f_0.clone();
t_196 = v_191.f_1.clone();
x_197 = t_196.f_3.clone();
t_198 = v_191.f_1.clone();
x_199 = t_198.f_1.clone();
t_200 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_201 = v_191.f_0.clone();
t_202 = t_201.f_5.clone();
t_203 = t_202.f_1.clone();
x_204 = k_std_map_get_72d7be2b_u(t_200, t_203, x_193.clone());
{ let __nm_s = x_204;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_205 = t_187.f_1.clone();
t_206 = t_205.f_2.clone();
t_207 = (t_206).wrapping_add(1u64);
x_208 = Tstrata_types_Record { f_2: t_207, f_5: x_197, ..t_205 };
t_209 = v_191.f_3.clone();
t_210 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C3(x_208.clone())) };
t_211 = { let mut __t = t_209; let __v = t_210; __nm_push("strata.kernel.transition.delete_record", &mut __t, __v); __t };
t_212 = v_191.f_4.clone();
t_213 = t_187.f_0.clone();
t_214 = Tstd_Option_ccceeea5 { v: Arc::new(__nm_Tstd_Option_ccceeea5::C0) };
t_215 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C4(t_213, x_208, t_214)) };
t_216 = { let mut __t = t_212; let __v = t_215; __nm_push("strata.kernel.transition.delete_record", &mut __t, __v); __t };
t_217 = Tstrata_kernel_transition_Draft { f_3: t_211, f_4: t_216, ..v_191 };
r_283 = Tstrata_types_Result_62de3c8c { v: Arc::new(__nm_Tstrata_types_Result_62de3c8c::C0(t_217)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_218 = __f0.clone();
t_219 = t_187.f_1.clone();
t_220 = k_strata_kernel_rules_constraint_breaks_6382ccc4_u(a1.clone(), v_218, t_219, x_199, x_197.clone());
{ let __nm_s = t_220;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_221 = __f0.clone();
if (v_221) != 0 {
t_222 = v_191.f_6.clone();
t_223 = x_193.f_0.clone();
t_224 = __nm_cat(&*(Arc::<str>::from("constraint:")), &*(t_223));
t_225 = x_193.f_0.clone();
t_226 = x_195.f_0.clone();
t_227 = __nm_bofu(((t_226) as u128));
t_228 = __nm_bdec(t_227);
t_229 = __nm_cat(&*(t_228), &*(Arc::<str>::from(" would violate a constraint once cleared")));
t_230 = __nm_cat(&*(Arc::<str>::from(" ")), &*(t_229));
t_231 = __nm_cat(&*(t_225), &*(t_230));
t_232 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_224, t_231);
t_233 = { let mut __t = t_222; let __v = t_232; __nm_push("strata.kernel.transition.delete_record", &mut __t, __v); __t };
t_234 = Tstrata_kernel_transition_Draft { f_6: t_233, ..v_191.clone() };
t_235 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
t_236 = x_193.f_0.clone();
t_237 = x_195.f_0.clone();
t_238 = __nm_bofu(((t_237) as u128));
t_239 = __nm_bdec(t_238);
t_240 = a2.f_0.clone();
t_241 = a3.f_0.clone();
t_242 = __nm_bofu(((t_241) as u128));
t_243 = __nm_bdec(t_242);
t_244 = __nm_cat(&*(t_243), &*(Arc::<str>::from(" is deleted")));
t_245 = __nm_cat(&*(Arc::<str>::from(" ")), &*(t_244));
t_246 = __nm_cat(&*(t_240), &*(t_245));
t_247 = __nm_cat(&*(Arc::<str>::from(" would violate a constraint when ")), &*(t_246));
t_248 = __nm_cat(&*(t_239), &*(t_247));
t_249 = __nm_cat(&*(Arc::<str>::from(" ")), &*(t_248));
t_250 = __nm_cat(&*(t_236), &*(t_249));
t_251 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_234, t_235, t_250);
t_252 = v_191.f_6.clone();
t_253 = x_193.f_0.clone();
t_254 = __nm_cat(&*(Arc::<str>::from("constraint:")), &*(t_253));
t_255 = x_193.f_0.clone();
t_256 = x_195.f_0.clone();
t_257 = __nm_bofu(((t_256) as u128));
t_258 = __nm_bdec(t_257);
t_259 = __nm_cat(&*(t_258), &*(Arc::<str>::from(" would violate a constraint once cleared")));
t_260 = __nm_cat(&*(Arc::<str>::from(" ")), &*(t_259));
t_261 = __nm_cat(&*(t_255), &*(t_260));
t_262 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_254, t_261);
t_263 = { let mut __t = t_252; let __v = t_262; __nm_push("strata.kernel.transition.delete_record", &mut __t, __v); __t };
t_264 = Tstrata_kernel_transition_Draft { f_6: t_263, ..v_191 };
t_265 = Tstd_Tuple2_d1999c5a { f_0: t_251, f_1: t_264 };
r_279 = Tstrata_types_Result_62de3c8c { v: Arc::new(__nm_Tstrata_types_Result_62de3c8c::C1(t_265)) };
} else {
t_266 = t_187.f_1.clone();
t_267 = t_266.f_2.clone();
t_268 = (t_267).wrapping_add(1u64);
x_269 = Tstrata_types_Record { f_2: t_268, f_5: x_197, ..t_266 };
t_270 = v_191.f_3.clone();
t_271 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C3(x_269.clone())) };
t_272 = { let mut __t = t_270; let __v = t_271; __nm_push("strata.kernel.transition.delete_record", &mut __t, __v); __t };
t_273 = v_191.f_4.clone();
t_274 = t_187.f_0.clone();
t_275 = Tstd_Option_ccceeea5 { v: Arc::new(__nm_Tstd_Option_ccceeea5::C0) };
t_276 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C4(t_274, x_269, t_275)) };
t_277 = { let mut __t = t_273; let __v = t_276; __nm_push("strata.kernel.transition.delete_record", &mut __t, __v); __t };
t_278 = Tstrata_kernel_transition_Draft { f_3: t_272, f_4: t_277, ..v_191 };
r_279 = Tstrata_types_Result_62de3c8c { v: Arc::new(__nm_Tstrata_types_Result_62de3c8c::C0(t_278)) };
}
r_282 = r_279;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_280 = __f0.clone();
t_281 = Tstd_Tuple2_d1999c5a { f_0: v_280, f_1: v_191 };
r_282 = Tstrata_types_Result_62de3c8c { v: Arc::new(__nm_Tstrata_types_Result_62de3c8c::C1(t_281)) };
}
_ => {
__nm_trap();
}
}
}
r_283 = r_282;
}
_ => {
__nm_trap();
}
}
}
r_285 = r_283;
}
__nm_Tstrata_types_Result_62de3c8c::C1(__f0) => {
v_284 = __f0.clone();
r_285 = t_186;
}
_ => {
__nm_trap();
}
}
}
t_186 = r_285;
t_188 = (t_188).wrapping_add(1u64);
}
{ let __nm_s = t_186;
match &*__nm_s.v {
__nm_Tstrata_types_Result_62de3c8c::C0(__f0) => {
v_286 = __f0.clone();
t_287 = v_286.f_3.clone();
t_288 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C4(a2.clone(), a3.clone())) };
t_289 = { let mut __t = t_287; let __v = t_288; __nm_push("strata.kernel.transition.delete_record", &mut __t, __v); __t };
t_290 = v_286.f_4.clone();
t_291 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C5(v_8)) };
t_292 = { let mut __t = t_290; let __v = t_291; __nm_push("strata.kernel.transition.delete_record", &mut __t, __v); __t };
x_293 = Tstrata_kernel_transition_Draft { f_3: t_289, f_4: t_292, ..v_286 };
t_294 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C4(a2, a3)) };
t_295 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_294)) };
r_300 = Tstd_Tuple2_a1f209cb { f_0: t_295, f_1: x_293 };
}
__nm_Tstrata_types_Result_62de3c8c::C1(__f0) => {
v_296 = __f0.clone();
t_297 = v_296.f_0.clone();
t_298 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_297)) };
t_299 = v_296.f_1.clone();
r_300 = Tstd_Tuple2_a1f209cb { f_0: t_298, f_1: t_299 };
}
_ => {
__nm_trap();
}
}
}
r_305 = r_300;
}
__nm_Tstrata_types_Result_de912c95::C1(__f0) => {
v_301 = __f0.clone();
t_302 = v_301.f_0.clone();
t_303 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_302)) };
t_304 = v_301.f_1.clone();
r_305 = Tstd_Tuple2_a1f209cb { f_0: t_303, f_1: t_304 };
}
_ => {
__nm_trap();
}
}
}
r_309 = r_305;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_306 = __f0.clone();
t_307 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_306)) };
t_308 = t_13.f_1.clone();
r_309 = Tstd_Tuple2_a1f209cb { f_0: t_307, f_1: t_308 };
}
_ => {
__nm_trap();
}
}
}
r_313 = r_309;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_310 = __f0.clone();
t_311 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_310)) };
t_312 = t_13.f_1.clone();
r_313 = Tstd_Tuple2_a1f209cb { f_0: t_311, f_1: t_312 };
}
_ => {
__nm_trap();
}
}
}
r_317 = r_313;
}
__nm_Tstrata_types_Result_41d419d2::C1(__f0) => {
v_314 = __f0.clone();
t_315 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_314)) };
t_316 = t_6.f_1.clone();
r_317 = Tstd_Tuple2_a1f209cb { f_0: t_315, f_1: t_316 };
}
_ => {
__nm_trap();
}
}
}
r_321 = r_317;
}
__nm_Tstrata_types_Result_da398f44::C1(__f0) => {
v_318 = __f0.clone();
t_319 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_318)) };
t_320 = t_1.f_1.clone();
r_321 = Tstd_Tuple2_a1f209cb { f_0: t_319, f_1: t_320 };
}
_ => {
__nm_trap();
}
}
}
return r_321;
}

pub fn k_strata_kernel_transition_delete_record_a6b4552d_u_l_138(mut cp_139: Tstrata_types_RecordId, mut a0: Tstrata_types_Value) -> u8 {
let mut t_140: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_141: u8 = 0u8;
t_140 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(cp_139)) };
t_141 = k_strata_types_Value_eq_f48447d0_u(a0, t_140);
return ((t_141) ^ (1u8));
}

pub fn k_strata_kernel_transition_erase_subject_394e9604_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_PrincipalId, mut a3: Tstd_Option_e247e6e2, mut a4: Tstd_Option_9c2dd50d, mut a5: Arc<Vec<Tstrata_types_ObjectTypeId>>, mut a6: Arc<Vec<Tstrata_types_InvitationId>>) -> Tstd_Tuple2_a1f209cb {
let mut t_0: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_1: Tstrata_types_Result_af80b2a2 = Tstrata_types_Result_af80b2a2::__nm_zero();
let mut v_2: Tstrata_kernel_erasure_Erasure = Tstrata_kernel_erasure_Erasure::__nm_zero();
let mut t_3: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_4: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_8: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_11: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_12: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_13: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_16: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_17: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_20: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_21: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_22: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_23: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
t_0 = a0.f_1.clone();
t_1 = k_strata_kernel_erasure_decide_9c35ae9c_u(a1, t_0, a2, a3, a4, a5, a6);
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstrata_types_Result_af80b2a2::C0(__f0) => {
v_2 = __f0.clone();
t_3 = v_2.f_4.clone();
t_4 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_3)) };
t_5 = a0.f_3.clone();
t_6 = v_2.f_0.clone();
t_7 = k_std_array_concat_a6e108f0_u(t_5, t_6);
t_8 = Tstrata_kernel_transition_Draft { f_3: t_7, ..a0.clone() };
t_9 = a0.f_4.clone();
t_10 = v_2.f_1.clone();
t_11 = k_std_array_concat_9aadabf5_u(t_9, t_10);
t_12 = Tstrata_kernel_transition_Draft { f_4: t_11, ..t_8 };
t_13 = a0.f_5.clone();
t_14 = v_2.f_2.clone();
t_15 = k_std_array_concat_2bf125dc_u(t_13, t_14);
t_16 = Tstrata_kernel_transition_Draft { f_5: t_15, ..t_12 };
t_17 = a0.f_6.clone();
t_18 = v_2.f_3.clone();
t_19 = k_std_array_concat_a022c4f7_u(t_17, t_18);
t_20 = Tstrata_kernel_transition_Draft { f_6: t_19, ..t_16 };
r_23 = Tstd_Tuple2_a1f209cb { f_0: t_4, f_1: t_20 };
}
__nm_Tstrata_types_Result_af80b2a2::C1(__f0) => {
v_21 = __f0.clone();
t_22 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_21)) };
r_23 = Tstd_Tuple2_a1f209cb { f_0: t_22, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_23;
}

pub fn k_strata_kernel_transition_object_def_8a6277c5_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_Action) -> Tstd_Tuple2_c96303f2 {
let mut t_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_1: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_4: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: Big = Big::default();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Big = Big::default();
let mut t_12: u8 = 0u8;
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Big = Big::default();
let mut t_15: u32 = 0u32;
let mut t_16: u8 = 0u8;
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut t_24: u8 = 0u8;
let mut r_25: u8 = 0u8;
let mut r_26: u8 = 0u8;
let mut t_27: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>);
let mut t_28: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_31: u8 = 0u8;
let mut t_32: u8 = 0u8;
let mut t_33: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_37: Tstrata_types_Result_da398f44 = Tstrata_types_Result_da398f44::__nm_zero();
let mut t_38: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_39: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_40: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_41: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_42: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_43: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_44: u8 = 0u8;
let mut t_45: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_46: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_50: Tstrata_types_Result_da398f44 = Tstrata_types_Result_da398f44::__nm_zero();
let mut t_51: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_52: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_53: Tstrata_types_Result_da398f44 = Tstrata_types_Result_da398f44::__nm_zero();
let mut t_54: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_55: Tstd_Tuple2_c96303f2 = Tstd_Tuple2_c96303f2::__nm_zero();
let mut r_56: Tstd_Tuple2_c96303f2 = Tstd_Tuple2_c96303f2::__nm_zero();
let mut v_57: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_58: Tstrata_types_Result_da398f44 = Tstrata_types_Result_da398f44::__nm_zero();
let mut r_59: Tstd_Tuple2_c96303f2 = Tstd_Tuple2_c96303f2::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = t_0.f_5.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_3 = t_1.f_1.clone();
t_4 = k_std_map_get_72d7be2b_u(t_2, t_3, a1.clone());
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_5 = a1.f_0.clone();
t_6 = k_std_str_char_len_96e96389(t_5);
t_7 = Big::S(64i64);
t_8 = __nm_ble(t_6, t_7);
if (t_8) != 0 {
t_9 = Big::S(1i64);
t_10 = a1.f_0.clone();
t_11 = k_std_str_char_len_96e96389(t_10);
t_12 = __nm_ble(t_9, t_11);
if (t_12) != 0 {
t_13 = a1.f_0.clone();
t_14 = Big::S(0i64);
t_15 = k_std_str_char_at_1cb2f1fd_u(t_13, t_14);
t_16 = k_std_char_is_ascii_lower_bf9a6c9e(t_15);
t_17 = a1.f_0.clone();
t_23 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_transition_object_def_8a6277c5_u_l_18(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
t_24 = k_std_str_all_chars_2cab6ee1_u(t_17, t_23);
r_25 = ((t_16) & (t_24));
} else {
r_25 = 0u8;
}
r_26 = r_25;
} else {
r_26 = 0u8;
}
t_27 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_28 = t_1.f_9.clone();
t_29 = a1.f_0.clone();
t_30 = Tstrata_types_ViewId { f_0: t_29 };
t_31 = k_std_map_has_eacd6021_u(t_27, t_28, t_30);
t_32 = ((r_26) & (t_31));
if (t_32) != 0 {
t_33 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C29) };
t_34 = a1.f_0.clone();
t_35 = __nm_cat(&*(t_34), &*(Arc::<str>::from(" is a view, which is read-only and cannot be written")));
t_36 = k_strata_kernel_transition_Draft_reject_11a534ca_u(a0.clone(), t_33, t_35);
t_37 = Tstrata_types_Result_da398f44 { v: Arc::new(__nm_Tstrata_types_Result_da398f44::C1(t_36)) };
r_56 = Tstd_Tuple2_c96303f2 { f_0: t_37, f_1: a0 };
} else {
t_38 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(a1.clone())) };
t_39 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_40 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_41 = Tstrata_kernel_rules_Subject { f_0: t_39, f_1: t_40 };
t_42 = k_strata_kernel_transition_Draft_require_932cbb15_u(a0, a2, t_38, t_41);
t_43 = t_42.f_0.clone();
{ let __nm_s = t_43;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_44 = __f0.clone();
t_45 = t_42.f_1.clone();
t_46 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
t_47 = a1.f_0.clone();
t_48 = __nm_cat(&*(Arc::<str>::from("no object type ")), &*(t_47));
t_49 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_45, t_46, t_48);
t_50 = Tstrata_types_Result_da398f44 { v: Arc::new(__nm_Tstrata_types_Result_da398f44::C1(t_49)) };
t_51 = t_42.f_1.clone();
r_55 = Tstd_Tuple2_c96303f2 { f_0: t_50, f_1: t_51 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_52 = __f0.clone();
t_53 = Tstrata_types_Result_da398f44 { v: Arc::new(__nm_Tstrata_types_Result_da398f44::C1(v_52)) };
t_54 = t_42.f_1.clone();
r_55 = Tstd_Tuple2_c96303f2 { f_0: t_53, f_1: t_54 };
}
_ => {
__nm_trap();
}
}
}
r_56 = r_55;
}
r_59 = r_56;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_57 = __f0.clone();
t_58 = Tstrata_types_Result_da398f44 { v: Arc::new(__nm_Tstrata_types_Result_da398f44::C0(v_57)) };
r_59 = Tstd_Tuple2_c96303f2 { f_0: t_58, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_59;
}

pub fn k_strata_kernel_transition_object_def_8a6277c5_u_l_18(mut a0: u32) -> u8 {
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
t_19 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
t_20 = k_std_char_is_ascii_digit_17c11b4a(a0);
t_21 = (((a0) == (95u32)) as u8);
t_22 = ((t_20) | (t_21));
return ((t_19) | (t_22));
}

pub fn k_strata_kernel_transition_redeem_invitati_c8abee67_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_InvitationId) -> Tstd_Tuple2_a1f209cb {
let mut t_0: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_1: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_5: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_6: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_7: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_8: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_10: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_11: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_12: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_13: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_14: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_15: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_16: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_17: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_18: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_19: Tstd_Option_03224bf2 = Tstd_Option_03224bf2::__nm_zero();
let mut t_20: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_24: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_25: Tstrata_types_InvitationDef = Tstrata_types_InvitationDef::__nm_zero();
let mut t_26: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_27: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_28: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_29: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_30: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_31: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_32: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_33: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_34: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_35: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_36: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: u8 = 0u8;
let mut t_41: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_42: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_43: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_44: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_45: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_46: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_47: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_48: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_49: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_50: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_51: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_52: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_53: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut r_54: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_55: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_56: u8 = 0u8;
let mut t_57: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_58: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_59: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_60: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_61: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_62: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_63: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_64: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_65: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_66: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_70: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_71: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_72: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_73: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_74: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_75: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_76: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_77: u8 = 0u8;
let mut t_78: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_79: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_80: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_81: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_82: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_83: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_84: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_85: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_86: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_87: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_91: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_92: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_93: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_94: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_95: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_96: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_97: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_98: u8 = 0u8;
let mut t_99: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_100: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_101: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_102: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_103: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_104: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_105: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_106: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_107: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_108: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_109: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_110: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_111: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_112: i64 = 0i64;
let mut t_113: Big = Big::default();
let mut t_114: i64 = 0i64;
let mut t_115: Big = Big::default();
let mut t_116: u8 = 0u8;
let mut t_117: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_118: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_119: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_120: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_121: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_122: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_123: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_124: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_125: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_126: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_127: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_128: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_129: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_130: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_131: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut r_132: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_133: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_134: u8 = 0u8;
let mut t_135: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_136: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_137: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_138: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_139: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_140: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_141: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_142: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_143: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_144: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_145: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_146: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_147: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_148: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut t_149: Tstd_Tuple2_2c640bef = Tstd_Tuple2_2c640bef::__nm_zero();
let mut t_150: u8 = 0u8;
let mut t_151: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_152: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_153: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_154: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_155: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_156: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_157: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_158: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_159: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_160: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_161: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_162: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_163: u8 = 0u8;
let mut t_164: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_165: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_166: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_167: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_168: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_169: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_170: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_171: u64 = 0u64;
let mut t_172: u64 = 0u64;
let mut t_174: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_175: u8 = 0u8;
let mut t_176: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_177: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_178: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_179: u8 = 0u8;
let mut t_180: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_181: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_182: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_183: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_184: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_185: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_186: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_187: Arc<str> = Arc::<str>::from("");
let mut t_188: Arc<str> = Arc::<str>::from("");
let mut t_189: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_190: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_191: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_192: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_193: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_194: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_195: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_196: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_197: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_198: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_199: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_200: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_201: u8 = 0u8;
let mut t_202: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_203: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_204: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_205: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_206: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_207: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_208: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_209: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_210: u8 = 0u8;
let mut t_211: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_212: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_213: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_214: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_215: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
let mut v_216: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_217: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut x_218: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_219: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_220: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_221: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_222: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_223: u64 = 0u64;
let mut t_224: u64 = 0u64;
let mut t_226: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut x_227: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_228: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_229: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_230: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_231: Tstd_Option_03224bf2 = Tstd_Option_03224bf2::__nm_zero();
let mut v_232: Tstrata_types_InvitationDef = Tstrata_types_InvitationDef::__nm_zero();
let mut t_233: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_234: Tstrata_types_InvitationDef = Tstrata_types_InvitationDef::__nm_zero();
let mut r_235: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_236: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_237: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_238: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_239: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_240: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut x_241: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_242: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_243: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_244: u8 = 0u8;
let mut t_245: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_246: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_247: u8 = 0u8;
let mut x_248: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_249: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_250: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_251: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_252: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut x_253: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_254: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_255: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_256: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut x_257: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_258: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_259: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_260: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut x_261: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_262: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_263: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_264: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_265: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_266: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_267: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_268: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_269: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_270: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_271: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_272: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_273: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_274: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_275: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_276: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_277: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_278: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_279: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_280: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_281: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_282: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_283: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_284: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_285: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_286: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_287: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_288: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_289: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_290: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_291: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_292: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_293: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_294: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_295: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_296: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_297: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_298: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_299: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_300: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_301: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
t_0 = a0.f_1.clone();
t_1 = t_0.f_1.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
t_2 = a0.f_6.clone();
t_3 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("invitation:redeemer_is_person"), Arc::<str>::from("only a signed-in person redeems an invitation"));
t_4 = { let mut __t = t_2; let __v = t_3; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
x_5 = Tstrata_kernel_transition_Draft { f_6: t_4, ..a0 };
t_6 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_7 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_5.clone(), t_6, Arc::<str>::from("only a signed-in person redeems an invitation"));
t_8 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_7)) };
r_301 = Tstd_Tuple2_a1f209cb { f_0: t_8, f_1: x_5 };
}
__nm_Tstrata_types_Principal::C1 => {
t_9 = a0.f_6.clone();
t_10 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("invitation:redeemer_is_person"), Arc::<str>::from("only a signed-in person redeems an invitation"));
t_11 = { let mut __t = t_9; let __v = t_10; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
x_12 = Tstrata_kernel_transition_Draft { f_6: t_11, ..a0 };
t_13 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_14 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_12.clone(), t_13, Arc::<str>::from("only a signed-in person redeems an invitation"));
t_15 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_14)) };
r_301 = Tstd_Tuple2_a1f209cb { f_0: t_15, f_1: x_12 };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_16 = __f0.clone();
t_17 = a0.f_0.clone();
t_18 = t_17.f_5.clone();
x_19 = k_strata_kernel_schema_TenantSchema_invita_4d0bd579_u(t_18, a1.clone());
{ let __nm_s = x_19;
match &*__nm_s.v {
__nm_Tstd_Option_03224bf2::C0 => {
t_20 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_21 = a1.f_0.clone();
t_22 = __nm_cat(&*(Arc::<str>::from("no invitation ")), &*(t_21));
t_23 = k_strata_kernel_transition_Draft_reject_11a534ca_u(a0.clone(), t_20, t_22);
t_24 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_23)) };
r_300 = Tstd_Tuple2_a1f209cb { f_0: t_24, f_1: a0 };
}
__nm_Tstd_Option_03224bf2::C1(__f0) => {
v_25 = __f0.clone();
t_26 = v_25.f_3.clone();
x_27 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(t_26)) };
t_28 = a0.f_1.clone();
t_29 = t_28.f_5.clone();
{ let __nm_s = t_29;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_30 = a0.f_6.clone();
t_31 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("invitation:address_matches"), Arc::<str>::from("the redeemer has no verified address"));
t_32 = { let mut __t = t_30; let __v = t_31; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
x_33 = Tstrata_kernel_transition_Draft { f_6: t_32, ..a0 };
t_34 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_35 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_33.clone(), t_34, Arc::<str>::from("the invitation needs a verified address"));
t_36 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_35)) };
r_54 = Tstd_Tuple2_3701589a { f_0: t_36, f_1: x_33 };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_37 = __f0.clone();
t_38 = k_strata_kernel_schema_normalise_address_cdfb9eaa(v_37);
t_39 = v_25.f_1.clone();
t_40 = __nm_seq(&*(t_38), &*(t_39));
if (t_40) != 0 {
t_41 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_42 = a0.f_6.clone();
t_43 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("invitation:address_matches"), Arc::<str>::from("the verified address is the one the invitation names"));
t_44 = { let mut __t = t_42; let __v = t_43; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
t_45 = Tstrata_kernel_transition_Draft { f_6: t_44, ..a0 };
r_53 = Tstd_Tuple2_3701589a { f_0: t_41, f_1: t_45 };
} else {
t_46 = a0.f_6.clone();
t_47 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("invitation:address_matches"), Arc::<str>::from("the redeemer's verified address is not the address the invitation names"));
t_48 = { let mut __t = t_46; let __v = t_47; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
x_49 = Tstrata_kernel_transition_Draft { f_6: t_48, ..a0 };
t_50 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_51 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_49.clone(), t_50, Arc::<str>::from("the invitation names another address"));
t_52 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_51)) };
r_53 = Tstd_Tuple2_3701589a { f_0: t_52, f_1: x_49 };
}
r_54 = r_53;
}
_ => {
__nm_trap();
}
}
}
t_55 = r_54.f_0.clone();
{ let __nm_s = t_55;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_56 = __f0.clone();
t_57 = v_25.f_4.clone();
{ let __nm_s = t_57;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
t_58 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_59 = r_54.f_1.clone();
t_60 = t_59.f_6.clone();
t_61 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("invitation:redeemed_once"), Arc::<str>::from("not redeemed before"));
t_62 = { let mut __t = t_60; let __v = t_61; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
t_63 = Tstrata_kernel_transition_Draft { f_6: t_62, ..t_59 };
r_75 = Tstd_Tuple2_3701589a { f_0: t_58, f_1: t_63 };
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_64 = __f0.clone();
t_65 = r_54.f_1.clone();
t_66 = t_65.f_6.clone();
t_67 = v_64.f_0.clone();
t_68 = __nm_cat(&*(Arc::<str>::from("already redeemed by ")), &*(t_67));
t_69 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("invitation:redeemed_once"), t_68);
t_70 = { let mut __t = t_66; let __v = t_69; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
x_71 = Tstrata_kernel_transition_Draft { f_6: t_70, ..t_65 };
t_72 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_73 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_71.clone(), t_72, Arc::<str>::from("the invitation was already redeemed"));
t_74 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_73)) };
r_75 = Tstd_Tuple2_3701589a { f_0: t_74, f_1: x_71 };
}
_ => {
__nm_trap();
}
}
}
t_76 = r_75.f_0.clone();
{ let __nm_s = t_76;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_77 = __f0.clone();
t_78 = v_25.f_6.clone();
{ let __nm_s = t_78;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
t_79 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_80 = r_75.f_1.clone();
t_81 = t_80.f_6.clone();
t_82 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("invitation:not_revoked"), Arc::<str>::from("not revoked"));
t_83 = { let mut __t = t_81; let __v = t_82; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
t_84 = Tstrata_kernel_transition_Draft { f_6: t_83, ..t_80 };
r_96 = Tstd_Tuple2_3701589a { f_0: t_79, f_1: t_84 };
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_85 = __f0.clone();
t_86 = r_75.f_1.clone();
t_87 = t_86.f_6.clone();
t_88 = v_85.f_0.clone();
t_89 = __nm_cat(&*(Arc::<str>::from("revoked by ")), &*(t_88));
t_90 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("invitation:not_revoked"), t_89);
t_91 = { let mut __t = t_87; let __v = t_90; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
x_92 = Tstrata_kernel_transition_Draft { f_6: t_91, ..t_86 };
t_93 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_94 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_92.clone(), t_93, Arc::<str>::from("the invitation was revoked"));
t_95 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_94)) };
r_96 = Tstd_Tuple2_3701589a { f_0: t_95, f_1: x_92 };
}
_ => {
__nm_trap();
}
}
}
t_97 = r_96.f_0.clone();
{ let __nm_s = t_97;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_98 = __f0.clone();
t_99 = v_25.f_5.clone();
{ let __nm_s = t_99;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
t_100 = r_96.f_1.clone();
t_101 = t_100.f_6.clone();
t_102 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("invitation:not_expired"), Arc::<str>::from("the invitation has expired"));
t_103 = { let mut __t = t_101; let __v = t_102; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
x_104 = Tstrata_kernel_transition_Draft { f_6: t_103, ..t_100 };
t_105 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_106 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_104.clone(), t_105, Arc::<str>::from("the invitation has expired"));
t_107 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_106)) };
r_132 = Tstd_Tuple2_3701589a { f_0: t_107, f_1: x_104 };
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_108 = __f0.clone();
t_109 = r_96.f_1.clone();
t_110 = t_109.f_1.clone();
t_111 = t_110.f_3.clone();
t_112 = t_111.f_0.clone();
t_113 = __nm_bofs(((t_112) as i128));
t_114 = v_108.f_0.clone();
t_115 = __nm_bofs(((t_114) as i128));
t_116 = __nm_blt(t_113, t_115);
if (t_116) != 0 {
t_117 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_118 = r_96.f_1.clone();
t_119 = t_118.f_6.clone();
t_120 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("invitation:not_expired"), Arc::<str>::from("not expired"));
t_121 = { let mut __t = t_119; let __v = t_120; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
t_122 = Tstrata_kernel_transition_Draft { f_6: t_121, ..t_118 };
r_131 = Tstd_Tuple2_3701589a { f_0: t_117, f_1: t_122 };
} else {
t_123 = r_96.f_1.clone();
t_124 = t_123.f_6.clone();
t_125 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("invitation:not_expired"), Arc::<str>::from("the invitation has expired"));
t_126 = { let mut __t = t_124; let __v = t_125; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
x_127 = Tstrata_kernel_transition_Draft { f_6: t_126, ..t_123 };
t_128 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_129 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_127.clone(), t_128, Arc::<str>::from("the invitation has expired"));
t_130 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_129)) };
r_131 = Tstd_Tuple2_3701589a { f_0: t_130, f_1: x_127 };
}
r_132 = r_131;
}
_ => {
__nm_trap();
}
}
}
t_133 = r_132.f_0.clone();
{ let __nm_s = t_133;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_134 = __f0.clone();
t_135 = r_132.f_1.clone();
t_136 = t_135.f_0.clone();
t_137 = r_132.f_1.clone();
t_138 = t_137.f_0.clone();
t_139 = t_138.f_5.clone();
t_140 = r_132.f_1.clone();
t_141 = t_140.f_1.clone();
t_142 = t_141.f_3.clone();
t_143 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C4) };
t_144 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C3) };
t_145 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_146 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_147 = Tstrata_kernel_rules_Subject { f_0: t_145, f_1: t_146 };
t_148 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) };
t_149 = k_strata_kernel_rules_authorize_6067ffab_u(t_136, t_139, x_27.clone(), t_142, t_143, t_144, t_147, t_148);
t_150 = t_149.f_0.clone();
if (t_150) != 0 {
t_151 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_152 = r_132.f_1.clone();
r_161 = Tstd_Tuple2_3701589a { f_0: t_151, f_1: t_152 };
} else {
t_153 = r_132.f_1.clone();
t_154 = t_153.f_6.clone();
t_155 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("invitation:issuer_authority"), Arc::<str>::from("the issuer may no longer manage members"));
t_156 = { let mut __t = t_154; let __v = t_155; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
x_157 = Tstrata_kernel_transition_Draft { f_6: t_156, ..t_153 };
t_158 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_159 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_157.clone(), t_158, Arc::<str>::from("the invitation's issuer no longer holds the authority to issue it"));
t_160 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_159)) };
r_161 = Tstd_Tuple2_3701589a { f_0: t_160, f_1: x_157 };
}
t_162 = r_161.f_0.clone();
{ let __nm_s = t_162;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_163 = __f0.clone();
t_164 = v_25.f_2.clone();
t_165 = k_std_set_elements_7ed4fff1(t_164);
t_166 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_167 = r_161.f_1.clone();
t_168 = Tstd_Tuple2_3701589a { f_0: t_166, f_1: t_167 };
t_169 = t_168;
t_171 = 0u64;
t_172 = (t_165.len() as u64);
'l_L_173: loop {
__nm_tick("strata.kernel.transition.redeem_invitation");
if ((((t_171) >= (t_172)) as u8)) != 0 {
break 'l_L_173;
} else {
}
t_170 = t_165[__nm_ix(t_171)].clone();
t_174 = t_169.f_0.clone();
{ let __nm_s = t_174;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_175 = __f0.clone();
t_176 = t_169.f_1.clone();
t_177 = t_176.f_0.clone();
x_178 = k_strata_kernel_rules_may_confer_3bddaea8_u(t_177, x_27.clone(), t_170.clone());
t_179 = x_178.f_1.clone();
if (t_179) != 0 {
t_180 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_181 = t_169.f_1.clone();
r_195 = Tstd_Tuple2_3701589a { f_0: t_180, f_1: t_181 };
} else {
t_182 = t_169.f_1.clone();
t_183 = t_182.f_6.clone();
t_184 = { let mut __t = t_183; let __v = x_178; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
x_185 = Tstrata_kernel_transition_Draft { f_6: t_184, ..t_182 };
t_186 = x_185.f_6.clone();
t_187 = t_170.f_0.clone();
t_188 = __nm_cat(&*(Arc::<str>::from("the issuer may no longer confer ")), &*(t_187));
t_189 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("invitation:issuer_authority"), t_188);
t_190 = { let mut __t = t_186; let __v = t_189; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
x_191 = Tstrata_kernel_transition_Draft { f_6: t_190, ..x_185 };
t_192 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_193 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_191.clone(), t_192, Arc::<str>::from("the invitation's issuer no longer holds the authority to issue it"));
t_194 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_193)) };
r_195 = Tstd_Tuple2_3701589a { f_0: t_194, f_1: x_191 };
}
r_199 = r_195;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_196 = __f0.clone();
t_197 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_196)) };
t_198 = t_169.f_1.clone();
r_199 = Tstd_Tuple2_3701589a { f_0: t_197, f_1: t_198 };
}
_ => {
__nm_trap();
}
}
}
t_169 = r_199;
t_171 = (t_171).wrapping_add(1u64);
}
t_200 = t_169.f_0.clone();
{ let __nm_s = t_200;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_201 = __f0.clone();
t_202 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
t_203 = t_169.f_1.clone();
t_204 = t_203.f_6.clone();
t_205 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("invitation:issuer_authority"), Arc::<str>::from("the issuer still holds the authority to issue it"));
t_206 = { let mut __t = t_204; let __v = t_205; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
t_207 = Tstrata_kernel_transition_Draft { f_6: t_206, ..t_203 };
t_208 = Tstd_Tuple2_3701589a { f_0: t_202, f_1: t_207 };
t_209 = t_208.f_0.clone();
{ let __nm_s = t_209;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_210 = __f0.clone();
t_211 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_212 = t_208.f_1.clone();
t_213 = t_212.f_0.clone();
t_214 = t_213.f_6.clone();
t_215 = k_std_map_get_30473c54_u(t_211, t_214, v_16.clone());
{ let __nm_s = t_215;
match &*__nm_s.v {
__nm_Tstd_Option_c3522f9c::C0 => {
r_217 = k_std_set_empty_1c7e9b02();
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
v_216 = __f0.clone();
r_217 = v_216;
}
_ => {
__nm_trap();
}
}
}
x_218 = r_217;
t_219 = v_25.f_2.clone();
t_220 = k_std_set_elements_7ed4fff1(t_219);
t_221 = x_218;
t_223 = 0u64;
t_224 = (t_220.len() as u64);
'l_L_225: loop {
__nm_tick("strata.kernel.transition.redeem_invitation");
if ((((t_223) >= (t_224)) as u8)) != 0 {
break 'l_L_225;
} else {
}
t_222 = t_220[__nm_ix(t_223)].clone();
t_226 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_221 = k_std_set_insert_d807bca6_u(t_226, t_221, t_222);
t_223 = (t_223).wrapping_add(1u64);
}
x_227 = t_221;
t_228 = t_208.f_1.clone();
t_229 = t_228.f_0.clone();
x_230 = t_229.f_5.clone();
x_231 = k_strata_kernel_schema_TenantSchema_invita_d937a4e4_u(x_230.clone(), a1.clone());
{ let __nm_s = x_231;
match &*__nm_s.v {
__nm_Tstd_Option_03224bf2::C0 => {
r_235 = x_230;
}
__nm_Tstd_Option_03224bf2::C1(__f0) => {
v_232 = __f0.clone();
t_233 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_16.clone())) };
t_234 = Tstrata_types_InvitationDef { f_4: t_233, ..v_232 };
r_235 = k_strata_kernel_schema_TenantSchema_invita_241ceb39_u(x_230, a1, t_234);
}
_ => {
__nm_trap();
}
}
}
x_236 = r_235;
t_237 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_238 = t_208.f_1.clone();
t_239 = t_238.f_0.clone();
t_240 = t_239.f_6.clone();
x_241 = k_std_map_insert_ab8055dc_u(t_237, t_240, v_16.clone(), x_227.clone());
t_242 = t_208.f_1.clone();
t_243 = k_strata_kernel_transition_require_duties__361bdafa_u(t_242, x_241.clone(), x_236.clone());
{ let __nm_s = t_243;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_244 = __f0.clone();
t_245 = t_208.f_1.clone();
t_246 = k_strata_kernel_transition_require_an_owne_0cfe2d36_u(t_245, x_241.clone(), x_236.clone());
{ let __nm_s = t_246;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_247 = __f0.clone();
x_248 = k_strata_kernel_rules_assigned_roles_a8e09eeb_u(x_241, x_236.clone(), v_16.clone());
t_249 = t_208.f_1.clone();
t_250 = t_249.f_3.clone();
t_251 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(x_236)) };
t_252 = { let mut __t = t_250; let __v = t_251; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
x_253 = Tstrata_kernel_transition_Draft { f_3: t_252, ..t_249 };
t_254 = x_253.f_3.clone();
t_255 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C2(v_16.clone(), x_227)) };
t_256 = { let mut __t = t_254; let __v = t_255; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
x_257 = Tstrata_kernel_transition_Draft { f_3: t_256, ..x_253 };
t_258 = x_257.f_4.clone();
t_259 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C2(v_16, x_248)) };
t_260 = { let mut __t = t_258; let __v = t_259; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
x_261 = Tstrata_kernel_transition_Draft { f_4: t_260, ..x_257 };
t_262 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C2) };
t_263 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_262)) };
r_267 = Tstd_Tuple2_a1f209cb { f_0: t_263, f_1: x_261 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_264 = __f0.clone();
t_265 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_264)) };
t_266 = t_208.f_1.clone();
r_267 = Tstd_Tuple2_a1f209cb { f_0: t_265, f_1: t_266 };
}
_ => {
__nm_trap();
}
}
}
r_271 = r_267;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_268 = __f0.clone();
t_269 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_268)) };
t_270 = t_208.f_1.clone();
r_271 = Tstd_Tuple2_a1f209cb { f_0: t_269, f_1: t_270 };
}
_ => {
__nm_trap();
}
}
}
r_275 = r_271;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_272 = __f0.clone();
t_273 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_272)) };
t_274 = t_208.f_1.clone();
r_275 = Tstd_Tuple2_a1f209cb { f_0: t_273, f_1: t_274 };
}
_ => {
__nm_trap();
}
}
}
r_279 = r_275;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_276 = __f0.clone();
t_277 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_276)) };
t_278 = t_169.f_1.clone();
r_279 = Tstd_Tuple2_a1f209cb { f_0: t_277, f_1: t_278 };
}
_ => {
__nm_trap();
}
}
}
r_283 = r_279;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_280 = __f0.clone();
t_281 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_280)) };
t_282 = r_161.f_1.clone();
r_283 = Tstd_Tuple2_a1f209cb { f_0: t_281, f_1: t_282 };
}
_ => {
__nm_trap();
}
}
}
r_287 = r_283;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_284 = __f0.clone();
t_285 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_284)) };
t_286 = r_132.f_1.clone();
r_287 = Tstd_Tuple2_a1f209cb { f_0: t_285, f_1: t_286 };
}
_ => {
__nm_trap();
}
}
}
r_291 = r_287;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_288 = __f0.clone();
t_289 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_288)) };
t_290 = r_96.f_1.clone();
r_291 = Tstd_Tuple2_a1f209cb { f_0: t_289, f_1: t_290 };
}
_ => {
__nm_trap();
}
}
}
r_295 = r_291;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_292 = __f0.clone();
t_293 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_292)) };
t_294 = r_75.f_1.clone();
r_295 = Tstd_Tuple2_a1f209cb { f_0: t_293, f_1: t_294 };
}
_ => {
__nm_trap();
}
}
}
r_299 = r_295;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_296 = __f0.clone();
t_297 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_296)) };
t_298 = r_54.f_1.clone();
r_299 = Tstd_Tuple2_a1f209cb { f_0: t_297, f_1: t_298 };
}
_ => {
__nm_trap();
}
}
}
r_300 = r_299;
}
_ => {
__nm_trap();
}
}
}
r_301 = r_300;
}
_ => {
__nm_trap();
}
}
}
return r_301;
}

pub fn k_strata_kernel_transition_revoke_invitati_de52533c_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_InvitationId) -> Tstd_Tuple2_a1f209cb {
let mut t_0: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_1: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_2: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_3: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_4: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_5: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_6: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_7: u8 = 0u8;
let mut t_8: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_9: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_10: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_11: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_12: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_13: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_14: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_15: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_16: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_17: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_18: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_19: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_20: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_21: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_22: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_23: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_24: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_25: Tstd_Option_03224bf2 = Tstd_Option_03224bf2::__nm_zero();
let mut t_26: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_27: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_31: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_32: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_33: Tstrata_types_InvitationDef = Tstrata_types_InvitationDef::__nm_zero();
let mut t_34: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_35: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_36: u8 = 0u8;
let mut t_37: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_38: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_39: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_40: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_41: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_42: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_43: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_44: u8 = 0u8;
let mut t_45: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_46: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_47: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_48: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_49: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_50: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_51: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_52: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_53: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_54: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_55: u8 = 0u8;
let mut t_56: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_57: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_58: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_59: Tstd_Option_03224bf2 = Tstd_Option_03224bf2::__nm_zero();
let mut v_60: Tstrata_types_InvitationDef = Tstrata_types_InvitationDef::__nm_zero();
let mut t_61: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_62: Tstrata_types_InvitationDef = Tstrata_types_InvitationDef::__nm_zero();
let mut r_63: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_64: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_65: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_66: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_67: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_68: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut x_69: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_70: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_71: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_72: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_73: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_74: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_75: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_76: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_77: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_78: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_79: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_80: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_81: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_82: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_83: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
t_0 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C4) };
t_1 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C3) };
t_2 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_3 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_4 = Tstrata_kernel_rules_Subject { f_0: t_2, f_1: t_3 };
t_5 = k_strata_kernel_transition_Draft_require_932cbb15_u(a0, t_0, t_1, t_4);
t_6 = t_5.f_0.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_7 = __f0.clone();
t_8 = t_5.f_1.clone();
t_9 = t_8.f_1.clone();
t_10 = t_9.f_1.clone();
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
t_11 = t_5.f_1.clone();
t_12 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_13 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_11, t_12, Arc::<str>::from("a person revokes an invitation"));
t_14 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_13)) };
t_15 = t_5.f_1.clone();
r_79 = Tstd_Tuple2_a1f209cb { f_0: t_14, f_1: t_15 };
}
__nm_Tstrata_types_Principal::C1 => {
t_16 = t_5.f_1.clone();
t_17 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_18 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_16, t_17, Arc::<str>::from("a person revokes an invitation"));
t_19 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_18)) };
t_20 = t_5.f_1.clone();
r_79 = Tstd_Tuple2_a1f209cb { f_0: t_19, f_1: t_20 };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_21 = __f0.clone();
t_22 = t_5.f_1.clone();
t_23 = t_22.f_0.clone();
t_24 = t_23.f_5.clone();
x_25 = k_strata_kernel_schema_TenantSchema_invita_4d0bd579_u(t_24, a1.clone());
{ let __nm_s = x_25;
match &*__nm_s.v {
__nm_Tstd_Option_03224bf2::C0 => {
t_26 = t_5.f_1.clone();
t_27 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_28 = a1.f_0.clone();
t_29 = __nm_cat(&*(Arc::<str>::from("no invitation ")), &*(t_28));
t_30 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_26, t_27, t_29);
t_31 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_30)) };
t_32 = t_5.f_1.clone();
r_78 = Tstd_Tuple2_a1f209cb { f_0: t_31, f_1: t_32 };
}
__nm_Tstd_Option_03224bf2::C1(__f0) => {
v_33 = __f0.clone();
t_34 = v_33.f_4.clone();
{ let __nm_s = t_34;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_36 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_35 = __f0.clone();
r_36 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_36) != 0 {
t_37 = t_5.f_1.clone();
t_38 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_39 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_37, t_38, Arc::<str>::from("the invitation was already redeemed"));
t_40 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_39)) };
t_41 = t_5.f_1.clone();
r_77 = Tstd_Tuple2_a1f209cb { f_0: t_40, f_1: t_41 };
} else {
t_42 = v_33.f_6.clone();
{ let __nm_s = t_42;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_44 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_43 = __f0.clone();
r_44 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_44) != 0 {
t_45 = t_5.f_1.clone();
t_46 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_47 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_45, t_46, Arc::<str>::from("the invitation was already revoked"));
t_48 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_47)) };
t_49 = t_5.f_1.clone();
r_76 = Tstd_Tuple2_a1f209cb { f_0: t_48, f_1: t_49 };
} else {
t_50 = t_5.f_1.clone();
t_51 = v_33.f_2.clone();
t_52 = k_std_set_elements_7ed4fff1(t_51);
t_53 = k_strata_kernel_transition_require_conferr_c2af8fb6_u(t_50, t_52);
t_54 = t_53.f_0.clone();
{ let __nm_s = t_54;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_55 = __f0.clone();
t_56 = t_53.f_1.clone();
t_57 = t_56.f_0.clone();
x_58 = t_57.f_5.clone();
x_59 = k_strata_kernel_schema_TenantSchema_invita_d937a4e4_u(x_58.clone(), a1.clone());
{ let __nm_s = x_59;
match &*__nm_s.v {
__nm_Tstd_Option_03224bf2::C0 => {
r_63 = x_58;
}
__nm_Tstd_Option_03224bf2::C1(__f0) => {
v_60 = __f0.clone();
t_61 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_21)) };
t_62 = Tstrata_types_InvitationDef { f_6: t_61, ..v_60 };
r_63 = k_strata_kernel_schema_TenantSchema_invita_241ceb39_u(x_58, a1, t_62);
}
_ => {
__nm_trap();
}
}
}
x_64 = r_63;
t_65 = t_53.f_1.clone();
t_66 = t_65.f_3.clone();
t_67 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(x_64)) };
t_68 = { let mut __t = t_66; let __v = t_67; __nm_push("strata.kernel.transition.revoke_invitation", &mut __t, __v); __t };
x_69 = Tstrata_kernel_transition_Draft { f_3: t_68, ..t_65 };
t_70 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C2) };
t_71 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_70)) };
r_75 = Tstd_Tuple2_a1f209cb { f_0: t_71, f_1: x_69 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_72 = __f0.clone();
t_73 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_72)) };
t_74 = t_53.f_1.clone();
r_75 = Tstd_Tuple2_a1f209cb { f_0: t_73, f_1: t_74 };
}
_ => {
__nm_trap();
}
}
}
r_76 = r_75;
}
r_77 = r_76;
}
r_78 = r_77;
}
_ => {
__nm_trap();
}
}
}
r_79 = r_78;
}
_ => {
__nm_trap();
}
}
}
r_83 = r_79;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_80 = __f0.clone();
t_81 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_80)) };
t_82 = t_5.f_1.clone();
r_83 = Tstd_Tuple2_a1f209cb { f_0: t_81, f_1: t_82 };
}
_ => {
__nm_trap();
}
}
}
return r_83;
}

pub fn k_strata_kernel_transition_stored_92b5147f_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_RecordId, mut a4: Tstrata_types_Action) -> Tstd_Tuple2_53075dca {
let mut t_0: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_1: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_2: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_3: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_4: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_5: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_6: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_7: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_8: u8 = 0u8;
let mut t_9: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_10: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: u64 = 0u64;
let mut t_13: Big = Big::default();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_19: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut t_20: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_21: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_22: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut t_23: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_24: Tstd_Tuple2_53075dca = Tstd_Tuple2_53075dca::__nm_zero();
let mut v_25: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_26: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut r_27: Tstd_Tuple2_53075dca = Tstd_Tuple2_53075dca::__nm_zero();
let mut v_28: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_29: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut r_30: Tstd_Tuple2_53075dca = Tstd_Tuple2_53075dca::__nm_zero();
t_0 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a1, a2.clone(), a3.clone());
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_1 = __f0.clone();
{ let __nm_s = v_1;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_2 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(a2.clone())) };
t_3 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_4 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_5 = Tstrata_kernel_rules_Subject { f_0: t_3, f_1: t_4 };
t_6 = k_strata_kernel_transition_Draft_require_932cbb15_u(a0, a4, t_2, t_5);
t_7 = t_6.f_0.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_8 = __f0.clone();
t_9 = t_6.f_1.clone();
t_10 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_11 = a2.f_0.clone();
t_12 = a3.f_0.clone();
t_13 = __nm_bofu(((t_12) as u128));
t_14 = __nm_bdec(t_13);
t_15 = __nm_cat(&*(Arc::<str>::from(" ")), &*(t_14));
t_16 = __nm_cat(&*(t_11), &*(t_15));
t_17 = __nm_cat(&*(Arc::<str>::from("no ")), &*(t_16));
t_18 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_9, t_10, t_17);
t_19 = Tstrata_types_Result_41d419d2 { v: Arc::new(__nm_Tstrata_types_Result_41d419d2::C1(t_18)) };
t_20 = t_6.f_1.clone();
r_24 = Tstd_Tuple2_53075dca { f_0: t_19, f_1: t_20 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_21 = __f0.clone();
t_22 = Tstrata_types_Result_41d419d2 { v: Arc::new(__nm_Tstrata_types_Result_41d419d2::C1(v_21)) };
t_23 = t_6.f_1.clone();
r_24 = Tstd_Tuple2_53075dca { f_0: t_22, f_1: t_23 };
}
_ => {
__nm_trap();
}
}
}
r_27 = r_24;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_25 = __f0.clone();
t_26 = Tstrata_types_Result_41d419d2 { v: Arc::new(__nm_Tstrata_types_Result_41d419d2::C0(v_25)) };
r_27 = Tstd_Tuple2_53075dca { f_0: t_26, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_30 = r_27;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_28 = __f0.clone();
t_29 = Tstrata_types_Result_41d419d2 { v: Arc::new(__nm_Tstrata_types_Result_41d419d2::C1(v_28)) };
r_30 = Tstd_Tuple2_53075dca { f_0: t_29, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_30;
}

pub fn k_strata_kernel_transition_update_record_207d0249_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_RecordId, mut a4: Tstd_Map_53439446, mut a5: Tstd_Option_dc91a3d8) -> Tstd_Tuple2_a1f209cb {
let mut t_0: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_1: Tstd_Tuple2_c96303f2 = Tstd_Tuple2_c96303f2::__nm_zero();
let mut t_2: Tstrata_types_Result_da398f44 = Tstrata_types_Result_da398f44::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_4: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut x_5: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut x_6: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_7: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_8: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_9: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_10: Tstd_Tuple2_53075dca = Tstd_Tuple2_53075dca::__nm_zero();
let mut t_11: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut v_12: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_13: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_14: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_15: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_16: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_17: u64 = 0u64;
let mut t_18: u64 = 0u64;
let mut t_20: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_21: u8 = 0u8;
let mut t_22: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_23: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_24: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_25: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_26: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_27: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_28: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_29: u64 = 0u64;
let mut t_30: u64 = 0u64;
let mut x_31: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_32: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_33: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_34: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_35: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut v_36: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_37: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_38: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_39: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_40: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_41: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_42: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_43: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_44: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_45: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_46: u8 = 0u8;
let mut t_47: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_48: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_49: u8 = 0u8;
let mut t_50: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_51: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_52: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_53: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut t_54: Big = Big::default();
let mut t_55: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_56: Tstd_Map_8ccc5199 = Tstd_Map_8ccc5199::__nm_zero();
let mut t_57: Tstd_Tuple4_f68b2802 = Tstd_Tuple4_f68b2802::__nm_zero();
let mut t_58: Tstd_Tuple2_3e8245b2 = Tstd_Tuple2_3e8245b2::__nm_zero();
let mut t_59: Tstrata_types_Result_c0ca0c52 = Tstrata_types_Result_c0ca0c52::__nm_zero();
let mut v_60: Tstd_Tuple2_020fa183 = Tstd_Tuple2_020fa183::__nm_zero();
let mut t_61: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_62: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut v_63: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_64: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_65: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_66: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_67: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>);
let mut t_68: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_69: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_70: u8 = 0u8;
let mut t_71: u8 = 0u8;
let mut t_72: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_73: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_74: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_75: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_76: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_77: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_78: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_79: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_80: u8 = 0u8;
let mut t_81: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_82: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_83: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_84: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_85: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_86: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_87: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_88: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_89: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_90: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_91: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_92: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut t_93: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_94: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_95: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_96: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_97: u8 = 0u8;
let mut t_98: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_99: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_100: Tstrata_types_Result_17930b3c = Tstrata_types_Result_17930b3c::__nm_zero();
let mut v_101: Tstrata_kernel_computed_Recomputed = Tstrata_kernel_computed_Recomputed::__nm_zero();
let mut t_102: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_103: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_104: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_105: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_106: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_107: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_108: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_109: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_110: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_111: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_112: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_113: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_114: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut x_115: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_116: Tstd_Map_8ccc5199 = Tstd_Map_8ccc5199::__nm_zero();
let mut t_117: Big = Big::default();
let mut t_118: Big = Big::default();
let mut t_119: u8 = 0u8;
let mut t_120: Tstd_Map_8ccc5199 = Tstd_Map_8ccc5199::__nm_zero();
let mut r_121: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut x_122: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut t_123: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_124: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_125: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut x_126: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_127: u64 = 0u64;
let mut t_128: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_129: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_130: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_131: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_132: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_133: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_134: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_135: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_136: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_137: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_138: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_139: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_140: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_141: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_142: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_143: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut t_144: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_145: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_146: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_147: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_148: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_149: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_150: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_151: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_152: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_153: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_154: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_155: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut t_156: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_157: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_158: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_159: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_160: u8 = 0u8;
let mut t_161: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_162: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_163: Tstrata_types_Result_17930b3c = Tstrata_types_Result_17930b3c::__nm_zero();
let mut v_164: Tstrata_kernel_computed_Recomputed = Tstrata_kernel_computed_Recomputed::__nm_zero();
let mut t_165: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_166: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_167: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_168: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_169: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_170: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_171: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_172: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_173: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_174: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_175: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_176: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_177: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut x_178: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_179: Tstd_Map_8ccc5199 = Tstd_Map_8ccc5199::__nm_zero();
let mut t_180: Big = Big::default();
let mut t_181: Big = Big::default();
let mut t_182: u8 = 0u8;
let mut t_183: Tstd_Map_8ccc5199 = Tstd_Map_8ccc5199::__nm_zero();
let mut r_184: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut x_185: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut t_186: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_187: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_188: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut x_189: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_190: u64 = 0u64;
let mut t_191: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_192: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_193: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_194: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_195: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_196: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_197: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_198: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_199: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_200: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_201: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_202: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_203: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_204: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_205: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_206: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_207: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_208: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_209: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_210: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_211: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_212: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_213: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_214: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_215: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_216: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_217: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_218: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_219: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_220: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_221: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_222: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_223: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_224: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_225: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_226: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_227: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_228: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_229: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_230: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_231: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
t_0 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C2) };
t_1 = k_strata_kernel_transition_object_def_8a6277c5_u(a0, a2.clone(), t_0);
t_2 = t_1.f_0.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_da398f44::C0(__f0) => {
v_3 = __f0.clone();
t_4 = t_1.f_1.clone();
x_5 = t_4.f_1.clone();
x_6 = x_5.f_1.clone();
x_7 = x_5.f_3.clone();
t_8 = t_1.f_1.clone();
t_9 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C2) };
t_10 = k_strata_kernel_transition_stored_92b5147f_u(t_8, a1.clone(), a2.clone(), a3.clone(), t_9);
t_11 = t_10.f_0.clone();
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstrata_types_Result_41d419d2::C0(__f0) => {
v_12 = __f0.clone();
t_13 = k_std_map_entries_53c3aff2(a4);
t_14 = v_12.f_6.clone();
t_15 = t_14;
t_17 = 0u64;
t_18 = (t_13.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.transition.update_record");
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
t_16 = t_13[__nm_ix(t_17)].clone();
t_20 = t_16.f_1.clone();
t_21 = k_strata_kernel_types_Value_is_null_1f043704(t_20);
if (t_21) != 0 {
t_22 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_23 = t_16.f_0.clone();
r_27 = k_std_map_remove_2e3a8cee_u(t_22, t_15, t_23);
} else {
t_24 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_25 = t_16.f_0.clone();
t_26 = t_16.f_1.clone();
r_27 = k_std_map_insert_a112722b_u(t_24, t_15, t_25, t_26);
}
t_15 = r_27;
t_17 = (t_17).wrapping_add(1u64);
}
x_28 = t_15;
t_29 = v_12.f_2.clone();
t_30 = (t_29).wrapping_add(1u64);
x_31 = Tstrata_types_Record { f_2: t_30, f_5: x_7.clone(), f_6: x_28, ..v_12.clone() };
t_32 = t_10.f_1.clone();
t_33 = t_32.f_0.clone();
x_34 = k_strata_kernel_rules_roles_of_b70b3808_u(t_33, x_6.clone());
t_35 = k_strata_kernel_computed_values_d7eb0ede_u(a1.clone(), v_3.clone(), x_31.clone(), x_6.clone(), x_34.clone(), x_7.clone());
{ let __nm_s = t_35;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9baf6166::C0(__f0) => {
v_36 = __f0.clone();
x_37 = k_strata_kernel_computed_store_9b29c6db_u(x_31, v_36);
t_38 = t_10.f_1.clone();
t_39 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C2) };
t_40 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(a2.clone())) };
t_41 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_12.clone())) };
t_42 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_37.clone())) };
t_43 = Tstrata_kernel_rules_Subject { f_0: t_41, f_1: t_42 };
t_44 = k_strata_kernel_transition_Draft_require_932cbb15_u(t_38, t_39, t_40, t_43);
t_45 = t_44.f_0.clone();
{ let __nm_s = t_45;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_46 = __f0.clone();
t_47 = t_44.f_1.clone();
t_48 = k_strata_kernel_transition_check_version_a6b09e28_u(t_47, v_12.clone(), a5);
{ let __nm_s = t_48;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_49 = __f0.clone();
t_50 = t_44.f_1.clone();
t_51 = t_50.f_0.clone();
t_52 = t_51.f_5.clone();
x_53 = k_strata_kernel_schema_TenantSchema_workfl_9b00cdb7_u(t_52, a2.clone());
t_54 = Big::S(0i64);
t_55 = t_44.f_1.clone();
t_56 = k_std_map_empty_2a184246();
t_57 = Tstd_Tuple4_f68b2802 { f_0: t_54, f_1: t_55, f_2: x_37.clone(), f_3: t_56 };
t_58 = k_strata_kernel_transition_update_record_l_981b729d_u(x_53, x_34.clone(), v_12.clone(), x_7.clone(), x_6.clone(), a1.clone(), t_57);
t_59 = t_58.f_0.clone();
{ let __nm_s = t_59;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c0ca0c52::C0(__f0) => {
v_60 = __f0.clone();
t_61 = v_60.f_0.clone();
t_62 = k_strata_kernel_computed_values_d7eb0ede_u(a1.clone(), v_3.clone(), t_61, x_6.clone(), x_34.clone(), x_7.clone());
{ let __nm_s = t_62;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9baf6166::C0(__f0) => {
v_63 = __f0.clone();
t_64 = v_60.f_0.clone();
x_65 = k_strata_kernel_computed_store_9b29c6db_u(t_64, v_63);
t_66 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_67 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> u8> { k_strata_types_Value_eq_f48447d0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>) };
t_68 = x_65.f_6.clone();
t_69 = x_37.f_6.clone();
t_70 = k_std_Map_eq_827d1900_u(t_66, t_67, t_68, t_69);
t_71 = ((t_70) ^ (1u8));
if (t_71) != 0 {
t_72 = t_58.f_1.clone();
t_73 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C2) };
t_74 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(a2.clone())) };
t_75 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_12.clone())) };
t_76 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_65.clone())) };
t_77 = Tstrata_kernel_rules_Subject { f_0: t_75, f_1: t_76 };
t_78 = k_strata_kernel_transition_Draft_require_932cbb15_u(t_72, t_73, t_74, t_77);
t_79 = t_78.f_0.clone();
{ let __nm_s = t_79;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_80 = __f0.clone();
t_81 = x_65.f_6.clone();
x_82 = k_strata_kernel_normalise_normalise_fields_03311fbe_u(v_3.clone(), t_81);
x_83 = Tstrata_types_Record { f_6: x_82, ..x_65 };
t_84 = t_78.f_1.clone();
t_85 = t_84.f_0.clone();
t_86 = t_85.f_5.clone();
t_87 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_12.clone())) };
t_88 = k_strata_kernel_rules_validate_record_0aafab07_u(a1.clone(), t_86, v_3, x_83.clone(), t_87, x_6.clone(), x_7.clone());
{ let __nm_s = t_88;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_89 = __f0.clone();
t_90 = t_78.f_1.clone();
t_91 = t_90.f_6.clone();
t_92 = k_strata_kernel_rules_Validation_into_resu_bdd715b0_u(v_89, t_91);
t_93 = t_78.f_1.clone();
t_94 = t_92.f_1.clone();
x_95 = Tstrata_kernel_transition_Draft { f_6: t_94, ..t_93 };
t_96 = t_92.f_0.clone();
{ let __nm_s = t_96;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_97 = __f0.clone();
t_98 = x_95.f_0.clone();
t_99 = t_98.f_5.clone();
t_100 = k_strata_kernel_computed_refer_9b2d4aeb_u(t_99, a1, a2.clone(), v_12.clone(), x_83.clone(), x_6, x_34, x_7);
{ let __nm_s = t_100;
match &*__nm_s.v {
__nm_Tstrata_types_Result_17930b3c::C0(__f0) => {
v_101 = __f0.clone();
t_102 = x_95.f_3.clone();
t_103 = v_101.f_0.clone();
t_104 = k_std_array_concat_a6e108f0_u(t_102, t_103);
t_105 = x_95.f_4.clone();
t_106 = v_101.f_1.clone();
t_107 = k_std_array_concat_9aadabf5_u(t_105, t_106);
t_108 = x_95.f_6.clone();
t_109 = v_101.f_2.clone();
t_110 = k_std_array_concat_a022c4f7_u(t_108, t_109);
x_111 = Tstrata_kernel_transition_Draft { f_3: t_104, f_4: t_107, f_6: t_110, ..x_95 };
t_112 = x_111.f_3.clone();
t_113 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C3(x_83.clone())) };
t_114 = { let mut __t = t_112; let __v = t_113; __nm_push("strata.kernel.transition.update_record", &mut __t, __v); __t };
x_115 = Tstrata_kernel_transition_Draft { f_3: t_114, ..x_111 };
t_116 = v_60.f_1.clone();
t_117 = k_std_map_size_1cb8330d(t_116);
t_118 = Big::S(0i64);
t_119 = __nm_beq(t_117, t_118);
if (t_119) != 0 {
r_121 = Tstd_Option_ccceeea5 { v: Arc::new(__nm_Tstd_Option_ccceeea5::C0) };
} else {
t_120 = v_60.f_1.clone();
r_121 = Tstd_Option_ccceeea5 { v: Arc::new(__nm_Tstd_Option_ccceeea5::C1(t_120)) };
}
x_122 = r_121;
t_123 = x_115.f_4.clone();
t_124 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C4(v_12, x_83.clone(), x_122)) };
t_125 = { let mut __t = t_123; let __v = t_124; __nm_push("strata.kernel.transition.update_record", &mut __t, __v); __t };
x_126 = Tstrata_kernel_transition_Draft { f_4: t_125, ..x_115 };
t_127 = x_83.f_2.clone();
t_128 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C3(a2, a3, t_127)) };
t_129 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_128)) };
r_132 = Tstd_Tuple2_a1f209cb { f_0: t_129, f_1: x_126 };
}
__nm_Tstrata_types_Result_17930b3c::C1(__f0) => {
v_130 = __f0.clone();
t_131 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_130)) };
r_132 = Tstd_Tuple2_a1f209cb { f_0: t_131, f_1: x_95 };
}
_ => {
__nm_trap();
}
}
}
r_135 = r_132;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_133 = __f0.clone();
t_134 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_133)) };
r_135 = Tstd_Tuple2_a1f209cb { f_0: t_134, f_1: x_95 };
}
_ => {
__nm_trap();
}
}
}
r_139 = r_135;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_136 = __f0.clone();
t_137 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_136)) };
t_138 = t_78.f_1.clone();
r_139 = Tstd_Tuple2_a1f209cb { f_0: t_137, f_1: t_138 };
}
_ => {
__nm_trap();
}
}
}
r_143 = r_139;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_140 = __f0.clone();
t_141 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_140)) };
t_142 = t_78.f_1.clone();
r_143 = Tstd_Tuple2_a1f209cb { f_0: t_141, f_1: t_142 };
}
_ => {
__nm_trap();
}
}
}
r_203 = r_143;
} else {
t_144 = x_65.f_6.clone();
x_145 = k_strata_kernel_normalise_normalise_fields_03311fbe_u(v_3.clone(), t_144);
x_146 = Tstrata_types_Record { f_6: x_145, ..x_65 };
t_147 = t_58.f_1.clone();
t_148 = t_147.f_0.clone();
t_149 = t_148.f_5.clone();
t_150 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_12.clone())) };
t_151 = k_strata_kernel_rules_validate_record_0aafab07_u(a1.clone(), t_149, v_3, x_146.clone(), t_150, x_6.clone(), x_7.clone());
{ let __nm_s = t_151;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_152 = __f0.clone();
t_153 = t_58.f_1.clone();
t_154 = t_153.f_6.clone();
t_155 = k_strata_kernel_rules_Validation_into_resu_bdd715b0_u(v_152, t_154);
t_156 = t_58.f_1.clone();
t_157 = t_155.f_1.clone();
x_158 = Tstrata_kernel_transition_Draft { f_6: t_157, ..t_156 };
t_159 = t_155.f_0.clone();
{ let __nm_s = t_159;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_160 = __f0.clone();
t_161 = x_158.f_0.clone();
t_162 = t_161.f_5.clone();
t_163 = k_strata_kernel_computed_refer_9b2d4aeb_u(t_162, a1, a2.clone(), v_12.clone(), x_146.clone(), x_6, x_34, x_7);
{ let __nm_s = t_163;
match &*__nm_s.v {
__nm_Tstrata_types_Result_17930b3c::C0(__f0) => {
v_164 = __f0.clone();
t_165 = x_158.f_3.clone();
t_166 = v_164.f_0.clone();
t_167 = k_std_array_concat_a6e108f0_u(t_165, t_166);
t_168 = x_158.f_4.clone();
t_169 = v_164.f_1.clone();
t_170 = k_std_array_concat_9aadabf5_u(t_168, t_169);
t_171 = x_158.f_6.clone();
t_172 = v_164.f_2.clone();
t_173 = k_std_array_concat_a022c4f7_u(t_171, t_172);
x_174 = Tstrata_kernel_transition_Draft { f_3: t_167, f_4: t_170, f_6: t_173, ..x_158 };
t_175 = x_174.f_3.clone();
t_176 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C3(x_146.clone())) };
t_177 = { let mut __t = t_175; let __v = t_176; __nm_push("strata.kernel.transition.update_record", &mut __t, __v); __t };
x_178 = Tstrata_kernel_transition_Draft { f_3: t_177, ..x_174 };
t_179 = v_60.f_1.clone();
t_180 = k_std_map_size_1cb8330d(t_179);
t_181 = Big::S(0i64);
t_182 = __nm_beq(t_180, t_181);
if (t_182) != 0 {
r_184 = Tstd_Option_ccceeea5 { v: Arc::new(__nm_Tstd_Option_ccceeea5::C0) };
} else {
t_183 = v_60.f_1.clone();
r_184 = Tstd_Option_ccceeea5 { v: Arc::new(__nm_Tstd_Option_ccceeea5::C1(t_183)) };
}
x_185 = r_184;
t_186 = x_178.f_4.clone();
t_187 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C4(v_12, x_146.clone(), x_185)) };
t_188 = { let mut __t = t_186; let __v = t_187; __nm_push("strata.kernel.transition.update_record", &mut __t, __v); __t };
x_189 = Tstrata_kernel_transition_Draft { f_4: t_188, ..x_178 };
t_190 = x_146.f_2.clone();
t_191 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C3(a2, a3, t_190)) };
t_192 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_191)) };
r_195 = Tstd_Tuple2_a1f209cb { f_0: t_192, f_1: x_189 };
}
__nm_Tstrata_types_Result_17930b3c::C1(__f0) => {
v_193 = __f0.clone();
t_194 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_193)) };
r_195 = Tstd_Tuple2_a1f209cb { f_0: t_194, f_1: x_158 };
}
_ => {
__nm_trap();
}
}
}
r_198 = r_195;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_196 = __f0.clone();
t_197 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_196)) };
r_198 = Tstd_Tuple2_a1f209cb { f_0: t_197, f_1: x_158 };
}
_ => {
__nm_trap();
}
}
}
r_202 = r_198;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_199 = __f0.clone();
t_200 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_199)) };
t_201 = t_58.f_1.clone();
r_202 = Tstd_Tuple2_a1f209cb { f_0: t_200, f_1: t_201 };
}
_ => {
__nm_trap();
}
}
}
r_203 = r_202;
}
r_207 = r_203;
}
__nm_Tstrata_types_Result_9baf6166::C1(__f0) => {
v_204 = __f0.clone();
t_205 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_204)) };
t_206 = t_58.f_1.clone();
r_207 = Tstd_Tuple2_a1f209cb { f_0: t_205, f_1: t_206 };
}
_ => {
__nm_trap();
}
}
}
r_211 = r_207;
}
__nm_Tstrata_types_Result_c0ca0c52::C1(__f0) => {
v_208 = __f0.clone();
t_209 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_208)) };
t_210 = t_58.f_1.clone();
r_211 = Tstd_Tuple2_a1f209cb { f_0: t_209, f_1: t_210 };
}
_ => {
__nm_trap();
}
}
}
r_215 = r_211;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_212 = __f0.clone();
t_213 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_212)) };
t_214 = t_44.f_1.clone();
r_215 = Tstd_Tuple2_a1f209cb { f_0: t_213, f_1: t_214 };
}
_ => {
__nm_trap();
}
}
}
r_219 = r_215;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_216 = __f0.clone();
t_217 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_216)) };
t_218 = t_44.f_1.clone();
r_219 = Tstd_Tuple2_a1f209cb { f_0: t_217, f_1: t_218 };
}
_ => {
__nm_trap();
}
}
}
r_223 = r_219;
}
__nm_Tstrata_types_Result_9baf6166::C1(__f0) => {
v_220 = __f0.clone();
t_221 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_220)) };
t_222 = t_10.f_1.clone();
r_223 = Tstd_Tuple2_a1f209cb { f_0: t_221, f_1: t_222 };
}
_ => {
__nm_trap();
}
}
}
r_227 = r_223;
}
__nm_Tstrata_types_Result_41d419d2::C1(__f0) => {
v_224 = __f0.clone();
t_225 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_224)) };
t_226 = t_10.f_1.clone();
r_227 = Tstd_Tuple2_a1f209cb { f_0: t_225, f_1: t_226 };
}
_ => {
__nm_trap();
}
}
}
r_231 = r_227;
}
__nm_Tstrata_types_Result_da398f44::C1(__f0) => {
v_228 = __f0.clone();
t_229 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_228)) };
t_230 = t_1.f_1.clone();
r_231 = Tstd_Tuple2_a1f209cb { f_0: t_229, f_1: t_230 };
}
_ => {
__nm_trap();
}
}
}
return r_231;
}

pub fn k_strata_kernel_transition_update_record_l_981b729d_u(mut a0: Arc<Vec<Tstrata_types_WorkflowDef>>, mut a1: Tstd_Set_a4e5261e, mut a2: Tstrata_types_Record, mut a3: Tstrata_types_Timestamp, mut a4: Tstrata_types_Principal, mut a5: Tstrata_kernel_rules_Lookup, mut a6: Tstd_Tuple4_f68b2802) -> Tstd_Tuple2_3e8245b2 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_4: Tstd_Map_8ccc5199 = Tstd_Map_8ccc5199::__nm_zero();
let mut t_5: Tstd_Tuple2_020fa183 = Tstd_Tuple2_020fa183::__nm_zero();
let mut t_6: Tstrata_types_Result_c0ca0c52 = Tstrata_types_Result_c0ca0c52::__nm_zero();
let mut t_7: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut x_10: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut x_11: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut x_12: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_13: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut x_14: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_15: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_16: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_17: u8 = 0u8;
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_22: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_23: Tstd_Map_8ccc5199 = Tstd_Map_8ccc5199::__nm_zero();
let mut t_24: Tstd_Tuple4_f68b2802 = Tstd_Tuple4_f68b2802::__nm_zero();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut x_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_28: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_29: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_30: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_31: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_32: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_33: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_34: Big = Big::default();
let mut t_35: Tstd_Option_f2911ac7 = Tstd_Option_f2911ac7::__nm_zero();
let mut t_36: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_37: Tstd_Tuple3_4ee3b64b = Tstd_Tuple3_4ee3b64b::__nm_zero();
let mut x_38: Tstrata_types_Result_8a7c19ee = Tstrata_types_Result_8a7c19ee::__nm_zero();
let mut v_39: Tstd_Tuple2_f84b82fa = Tstd_Tuple2_f84b82fa::__nm_zero();
let mut t_40: Tstd_Option_f2911ac7 = Tstd_Option_f2911ac7::__nm_zero();
let mut t_41: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: u8 = 0u8;
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_50: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_51: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: u64 = 0u64;
let mut t_54: u64 = 0u64;
let mut v_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut r_59: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_60: Arc<str> = Arc::<str>::from("");
let mut r_61: Arc<str> = Arc::<str>::from("");
let mut r_62: Arc<str> = Arc::<str>::from("");
let mut x_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_65: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_66: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_67: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_68: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_69: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_70: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_71: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_72: Tstrata_types_Result_c0ca0c52 = Tstrata_types_Result_c0ca0c52::__nm_zero();
let mut v_73: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_74: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_75: Big = Big::default();
let mut t_76: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_77: Tstd_Tuple2_29092c41 = Tstd_Tuple2_29092c41::__nm_zero();
let mut x_78: Tstrata_types_Result_b424fc29 = Tstrata_types_Result_b424fc29::__nm_zero();
let mut v_79: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_80: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_81: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_82: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_83: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_84: u64 = 0u64;
let mut t_85: u64 = 0u64;
let mut t_87: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_88: u8 = 0u8;
let mut t_89: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_90: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_91: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_92: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_93: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_94: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_95: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_96: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_97: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_98: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_99: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_100: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Arc<str> = Arc::<str>::from("");
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_109: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_110: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_111: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_112: Tstd_Map_8ccc5199 = Tstd_Map_8ccc5199::__nm_zero();
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut x_114: Tstd_Map_8ccc5199 = Tstd_Map_8ccc5199::__nm_zero();
let mut t_115: Big = Big::default();
let mut t_116: Big = Big::default();
let mut t_117: Big = Big::default();
let mut t_118: Tstd_Tuple4_f68b2802 = Tstd_Tuple4_f68b2802::__nm_zero();
let mut v_119: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_120: Tstrata_types_Result_c0ca0c52 = Tstrata_types_Result_c0ca0c52::__nm_zero();
let mut t_121: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_122: Tstd_Tuple2_3e8245b2 = Tstd_Tuple2_3e8245b2::__nm_zero();
let mut r_123: Tstd_Tuple2_3e8245b2 = Tstd_Tuple2_3e8245b2::__nm_zero();
let mut v_124: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_125: Tstrata_types_Result_c0ca0c52 = Tstrata_types_Result_c0ca0c52::__nm_zero();
let mut t_126: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_127: Tstd_Tuple2_3e8245b2 = Tstd_Tuple2_3e8245b2::__nm_zero();
let mut r_128: Tstd_Tuple2_3e8245b2 = Tstd_Tuple2_3e8245b2::__nm_zero();
let mut r_129: Tstd_Tuple2_3e8245b2 = Tstd_Tuple2_3e8245b2::__nm_zero();
let mut tcp_a0: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut tcp_a1: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut tcp_a2: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut tcp_a3: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut tcp_a4: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut tcp_a5: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut tcp_a6: Tstd_Tuple4_f68b2802 = Tstd_Tuple4_f68b2802::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.transition.update_record/loop0");
t_0 = __nm_bofu((((a0.len() as u64)) as u128));
t_1 = a6.f_0.clone();
t_2 = __nm_ble(t_0, t_1);
if (t_2) != 0 {
t_3 = a6.f_2.clone();
t_4 = a6.f_3.clone();
t_5 = Tstd_Tuple2_020fa183 { f_0: t_3, f_1: t_4 };
t_6 = Tstrata_types_Result_c0ca0c52 { v: Arc::new(__nm_Tstrata_types_Result_c0ca0c52::C0(t_5)) };
t_7 = a6.f_1.clone();
r_129 = Tstd_Tuple2_3e8245b2 { f_0: t_6, f_1: t_7 };
} else {
t_8 = a6.f_0.clone();
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_8.clone(), Big::S(0i64))) | (__nm_ble(t_9, t_8.clone())))) != 0 {
__nm_fail("strata.kernel.transition.update_record/loop0", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_10 = a0[__nm_ix(((__nm_btos(t_8)) as u64))].clone();
x_11 = x_10.f_0.clone();
x_12 = x_10.f_2.clone();
x_13 = x_10.f_4.clone();
x_14 = k_strata_kernel_state_Record_get_4ef205d7_u(a2.clone(), x_12.clone());
t_15 = a6.f_2.clone();
x_16 = k_strata_kernel_state_Record_get_4ef205d7_u(t_15, x_12);
t_17 = k_strata_types_Value_eq_f48447d0_u(x_14.clone(), x_16.clone());
if (t_17) != 0 {
t_18 = a6.f_0.clone();
t_19 = Big::S(1i64);
t_20 = __nm_badd(t_18, t_19);
t_21 = a6.f_1.clone();
t_22 = a6.f_2.clone();
t_23 = a6.f_3.clone();
t_24 = Tstd_Tuple4_f68b2802 { f_0: t_20, f_1: t_21, f_2: t_22, f_3: t_23 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = a5;
tcp_a6 = t_24;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
a6 = tcp_a6;
continue 'l_tail;
} else {
t_25 = x_11.f_0.clone();
x_26 = __nm_cat(&*(Arc::<str>::from("workflow:")), &*(t_25));
t_27 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a2.clone())) };
t_28 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a2.clone())) };
t_29 = a6.f_2.clone();
t_30 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_29)) };
t_31 = k_std_map_empty_a5915e25();
t_32 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a5.clone())) };
x_33 = Tstrata_kernel_expr_Env { f_0: t_27, f_1: t_28, f_2: t_30, f_3: t_31, f_4: a3.clone(), f_5: a4.clone(), f_6: a1.clone(), f_7: t_32 };
t_34 = Big::S(0i64);
t_35 = Tstd_Option_f2911ac7 { v: Arc::new(__nm_Tstd_Option_f2911ac7::C0) };
t_36 = Arc::new(Vec::<Arc<str>>::new());
t_37 = Tstd_Tuple3_4ee3b64b { f_0: t_34, f_1: t_35, f_2: t_36 };
x_38 = k_strata_kernel_transition_update_record_l_c19f7220_u(x_33.clone(), x_16.clone(), x_14.clone(), x_13, t_37);
{ let __nm_s = x_38;
match &*__nm_s.v {
__nm_Tstrata_types_Result_8a7c19ee::C0(__f0) => {
v_39 = __f0.clone();
t_40 = v_39.f_0.clone();
{ let __nm_s = t_40;
match &*__nm_s.v {
__nm_Tstd_Option_f2911ac7::C0 => {
t_41 = v_39.f_1.clone();
t_42 = __nm_bofu((((t_41.len() as u64)) as u128));
t_43 = Big::S(0i64);
t_44 = __nm_beq(t_42, t_43);
if (t_44) != 0 {
t_45 = k_strata_kernel_debug_types_Value_e585e563(x_14);
t_46 = __nm_cat(&*(Arc::<str>::from("no transition from ")), &*(t_45));
t_47 = __nm_cat(&*(t_46), &*(Arc::<str>::from(" to ")));
t_48 = k_strata_kernel_debug_types_Value_e585e563(x_16);
r_62 = __nm_cat(&*(t_47), &*(t_48));
} else {
t_49 = v_39.f_1.clone();
t_50 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_51 = t_50;
t_53 = 0u64;
t_54 = (t_49.len() as u64);
'l_L_55: loop {
__nm_tick("strata.kernel.transition.update_record/loop0");
if ((((t_53) >= (t_54)) as u8)) != 0 {
break 'l_L_55;
} else {
}
t_52 = t_49[__nm_ix(t_53)].clone();
{ let __nm_s = t_51;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_59 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_52)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_56 = __f0.clone();
t_57 = __nm_cat(&*(Arc::<str>::from("; ")), &*(t_52));
t_58 = __nm_cat(&*(v_56), &*(t_57));
r_59 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_58)) };
}
_ => {
__nm_trap();
}
}
}
t_51 = r_59;
t_53 = (t_53).wrapping_add(1u64);
}
{ let __nm_s = t_51;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_61 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_60 = __f0.clone();
r_61 = v_60;
}
_ => {
__nm_trap();
}
}
}
r_62 = r_61;
}
x_63 = r_62;
t_64 = a6.f_1.clone();
t_65 = a6.f_1.clone();
t_66 = t_65.f_6.clone();
t_67 = k_strata_kernel_intent_Check_fail_a37ca752_u(x_26, x_63.clone());
t_68 = { let mut __t = t_66; let __v = t_67; __nm_push("strata.kernel.transition.update_record/loop0", &mut __t, __v); __t };
x_69 = Tstrata_kernel_transition_Draft { f_6: t_68, ..t_64 };
t_70 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C15) };
t_71 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_69.clone(), t_70, x_63);
t_72 = Tstrata_types_Result_c0ca0c52 { v: Arc::new(__nm_Tstrata_types_Result_c0ca0c52::C1(t_71)) };
r_123 = Tstd_Tuple2_3e8245b2 { f_0: t_72, f_1: x_69 };
}
__nm_Tstd_Option_f2911ac7::C1(__f0) => {
v_73 = __f0.clone();
t_74 = a6.f_1.clone();
t_75 = Big::S(0i64);
t_76 = Arc::new(Vec::<Tstd_Tuple2_dbd99d95>::new());
t_77 = Tstd_Tuple2_29092c41 { f_0: t_75, f_1: t_76 };
x_78 = k_strata_kernel_transition_update_record_l_f6c2f177_u(v_73.clone(), x_33, t_74, t_77);
{ let __nm_s = x_78;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b424fc29::C0(__f0) => {
v_79 = __f0.clone();
t_80 = a6.f_2.clone();
t_81 = t_80.f_6.clone();
t_82 = t_81;
t_84 = 0u64;
t_85 = (v_79.len() as u64);
'l_L_86: loop {
__nm_tick("strata.kernel.transition.update_record/loop0");
if ((((t_84) >= (t_85)) as u8)) != 0 {
break 'l_L_86;
} else {
}
t_83 = v_79[__nm_ix(t_84)].clone();
t_87 = t_83.f_1.clone();
t_88 = k_strata_kernel_types_Value_is_null_1f043704(t_87);
if (t_88) != 0 {
t_89 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_90 = t_83.f_0.clone();
r_94 = k_std_map_remove_2e3a8cee_u(t_89, t_82, t_90);
} else {
t_91 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_92 = t_83.f_0.clone();
t_93 = t_83.f_1.clone();
r_94 = k_std_map_insert_a112722b_u(t_91, t_82, t_92, t_93);
}
t_82 = r_94;
t_84 = (t_84).wrapping_add(1u64);
}
x_95 = t_82;
t_96 = a6.f_2.clone();
x_97 = Tstrata_types_Record { f_6: x_95, ..t_96 };
t_98 = a6.f_1.clone();
t_99 = a6.f_1.clone();
t_100 = t_99.f_6.clone();
t_101 = __nm_cat(&*(x_26), &*(Arc::<str>::from(":")));
t_102 = v_73.f_0.clone();
t_103 = __nm_cat(&*(t_101), &*(t_102));
t_104 = v_73.f_1.clone();
t_105 = __nm_cat(&*(t_104), &*(Arc::<str>::from(" -> ")));
t_106 = v_73.f_2.clone();
t_107 = __nm_cat(&*(t_105), &*(t_106));
t_108 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_103, t_107);
t_109 = { let mut __t = t_100; let __v = t_108; __nm_push("strata.kernel.transition.update_record/loop0", &mut __t, __v); __t };
x_110 = Tstrata_kernel_transition_Draft { f_6: t_109, ..t_98 };
t_111 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_112 = a6.f_3.clone();
t_113 = v_73.f_0.clone();
x_114 = k_std_map_insert_02cf1193_u(t_111, t_112, x_11, t_113);
t_115 = a6.f_0.clone();
t_116 = Big::S(1i64);
t_117 = __nm_badd(t_115, t_116);
t_118 = Tstd_Tuple4_f68b2802 { f_0: t_117, f_1: x_110, f_2: x_97, f_3: x_114 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = a5;
tcp_a6 = t_118;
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
v_119 = __f0.clone();
t_120 = Tstrata_types_Result_c0ca0c52 { v: Arc::new(__nm_Tstrata_types_Result_c0ca0c52::C1(v_119)) };
t_121 = a6.f_1.clone();
r_122 = Tstd_Tuple2_3e8245b2 { f_0: t_120, f_1: t_121 };
}
_ => {
__nm_trap();
}
}
}
r_123 = r_122;
}
_ => {
__nm_trap();
}
}
}
r_127 = r_123;
}
__nm_Tstrata_types_Result_8a7c19ee::C1(__f0) => {
v_124 = __f0.clone();
t_125 = Tstrata_types_Result_c0ca0c52 { v: Arc::new(__nm_Tstrata_types_Result_c0ca0c52::C1(v_124)) };
t_126 = a6.f_1.clone();
r_127 = Tstd_Tuple2_3e8245b2 { f_0: t_125, f_1: t_126 };
}
_ => {
__nm_trap();
}
}
}
r_128 = r_127;
}
r_129 = r_128;
}
return r_129;
}
}

pub fn k_strata_kernel_transition_update_record_l_c19f7220_u(mut a0: Tstrata_kernel_expr_Env, mut a1: Tstrata_types_Value, mut a2: Tstrata_types_Value, mut a3: Arc<Vec<Tstrata_types_WorkflowTransition>>, mut a4: Tstd_Tuple3_4ee3b64b) -> Tstrata_types_Result_8a7c19ee {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Tstd_Option_f2911ac7 = Tstd_Option_f2911ac7::__nm_zero();
let mut v_4: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut r_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: Tstd_Option_f2911ac7 = Tstd_Option_f2911ac7::__nm_zero();
let mut t_8: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_9: Tstd_Tuple2_f84b82fa = Tstd_Tuple2_f84b82fa::__nm_zero();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut x_12: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>);
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_16: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut t_19: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>);
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_22: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: Tstd_Option_f2911ac7 = Tstd_Option_f2911ac7::__nm_zero();
let mut t_30: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_31: Tstd_Tuple3_4ee3b64b = Tstd_Tuple3_4ee3b64b::__nm_zero();
let mut t_32: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_33: Tstd_Option_f2911ac7 = Tstd_Option_f2911ac7::__nm_zero();
let mut t_34: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_35: Tstd_Tuple2_f84b82fa = Tstd_Tuple2_f84b82fa::__nm_zero();
let mut v_36: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_37: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_38: u8 = 0u8;
let mut t_39: Tstd_Option_f2911ac7 = Tstd_Option_f2911ac7::__nm_zero();
let mut t_40: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_41: Tstd_Tuple2_f84b82fa = Tstd_Tuple2_f84b82fa::__nm_zero();
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut t_45: Tstd_Option_f2911ac7 = Tstd_Option_f2911ac7::__nm_zero();
let mut t_46: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_50: Tstd_Tuple3_4ee3b64b = Tstd_Tuple3_4ee3b64b::__nm_zero();
let mut r_51: Tstrata_types_Result_8a7c19ee = Tstrata_types_Result_8a7c19ee::__nm_zero();
let mut v_52: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_53: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut t_56: Big = Big::default();
let mut t_57: Tstd_Option_f2911ac7 = Tstd_Option_f2911ac7::__nm_zero();
let mut t_58: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_64: Tstd_Tuple3_4ee3b64b = Tstd_Tuple3_4ee3b64b::__nm_zero();
let mut v_65: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_66: Tstrata_types_Result_8a7c19ee = Tstrata_types_Result_8a7c19ee::__nm_zero();
let mut r_67: Tstrata_types_Result_8a7c19ee = Tstrata_types_Result_8a7c19ee::__nm_zero();
let mut r_68: Tstrata_types_Result_8a7c19ee = Tstrata_types_Result_8a7c19ee::__nm_zero();
let mut r_69: Tstrata_types_Result_8a7c19ee = Tstrata_types_Result_8a7c19ee::__nm_zero();
let mut r_70: Tstrata_types_Result_8a7c19ee = Tstrata_types_Result_8a7c19ee::__nm_zero();
let mut tcp_a0: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut tcp_a1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut tcp_a2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut tcp_a3: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut tcp_a4: Tstd_Tuple3_4ee3b64b = Tstd_Tuple3_4ee3b64b::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.transition.update_record/loop0/loop0");
t_0 = __nm_bofu((((a3.len() as u64)) as u128));
t_1 = a4.f_0.clone();
t_2 = __nm_ble(t_0, t_1);
t_3 = a4.f_1.clone();
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_f2911ac7::C0 => {
r_5 = 0u8;
}
__nm_Tstd_Option_f2911ac7::C1(__f0) => {
v_4 = __f0.clone();
r_5 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_6 = ((t_2) | (r_5));
if (t_6) != 0 {
t_7 = a4.f_1.clone();
t_8 = a4.f_2.clone();
t_9 = Tstd_Tuple2_f84b82fa { f_0: t_7, f_1: t_8 };
r_70 = Tstrata_types_Result_8a7c19ee { v: Arc::new(__nm_Tstrata_types_Result_8a7c19ee::C0(t_9)) };
} else {
t_10 = a4.f_0.clone();
t_11 = __nm_bofu((((a3.len() as u64)) as u128));
if (((__nm_blt(t_10.clone(), Big::S(0i64))) | (__nm_ble(t_11, t_10.clone())))) != 0 {
__nm_fail("strata.kernel.transition.update_record/loop0/loop0", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_12 = a3[__nm_ix(((__nm_btos(t_10)) as u64))].clone();
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>) };
t_14 = x_12.f_1.clone();
t_15 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_14)) };
t_16 = k_strata_kernel_types_Value_as_str_0cf6370d(a2.clone());
t_17 = k_std_Option_eq_63c8ca36_u(t_13, t_15, t_16);
t_18 = ((t_17) ^ (1u8));
t_19 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>) };
t_20 = x_12.f_2.clone();
t_21 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_20)) };
t_22 = k_strata_kernel_types_Value_as_str_0cf6370d(a1.clone());
t_23 = k_std_Option_eq_63c8ca36_u(t_19, t_21, t_22);
t_24 = ((t_23) ^ (1u8));
t_25 = ((t_18) | (t_24));
if (t_25) != 0 {
t_26 = a4.f_0.clone();
t_27 = Big::S(1i64);
t_28 = __nm_badd(t_26, t_27);
t_29 = a4.f_1.clone();
t_30 = a4.f_2.clone();
t_31 = Tstd_Tuple3_4ee3b64b { f_0: t_28, f_1: t_29, f_2: t_30 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_31;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
continue 'l_tail;
} else {
t_32 = x_12.f_3.clone();
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_33 = Tstd_Option_f2911ac7 { v: Arc::new(__nm_Tstd_Option_f2911ac7::C1(x_12)) };
t_34 = a4.f_2.clone();
t_35 = Tstd_Tuple2_f84b82fa { f_0: t_33, f_1: t_34 };
r_68 = Tstrata_types_Result_8a7c19ee { v: Arc::new(__nm_Tstrata_types_Result_8a7c19ee::C0(t_35)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_36 = __f0.clone();
t_37 = k_strata_kernel_expr_holds_7b3c8b1f_u(v_36.clone(), a0.clone());
{ let __nm_s = t_37;
match &*__nm_s.v {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_38 = __f0.clone();
if (v_38) != 0 {
t_39 = Tstd_Option_f2911ac7 { v: Arc::new(__nm_Tstd_Option_f2911ac7::C1(x_12)) };
t_40 = a4.f_2.clone();
t_41 = Tstd_Tuple2_f84b82fa { f_0: t_39, f_1: t_40 };
r_51 = Tstrata_types_Result_8a7c19ee { v: Arc::new(__nm_Tstrata_types_Result_8a7c19ee::C0(t_41)) };
} else {
t_42 = a4.f_0.clone();
t_43 = Big::S(1i64);
t_44 = __nm_badd(t_42, t_43);
t_45 = a4.f_1.clone();
t_46 = a4.f_2.clone();
t_47 = x_12.f_0.clone();
t_48 = __nm_cat(&*(t_47), &*(Arc::<str>::from(": guard is not true")));
t_49 = { let mut __t = t_46; let __v = t_48; __nm_push("strata.kernel.transition.update_record/loop0/loop0", &mut __t, __v); __t };
t_50 = Tstd_Tuple3_4ee3b64b { f_0: t_44, f_1: t_45, f_2: t_49 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_50;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
continue 'l_tail;
}
r_67 = r_51;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_52 = __f0.clone();
t_53 = k_strata_kernel_rules_missing_error_4c4b271b_u(v_36, a0.clone());
{ let __nm_s = t_53;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_54 = a4.f_0.clone();
t_55 = Big::S(1i64);
t_56 = __nm_badd(t_54, t_55);
t_57 = a4.f_1.clone();
t_58 = a4.f_2.clone();
t_59 = x_12.f_0.clone();
t_60 = __nm_cat(&*(t_59), &*(Arc::<str>::from(": ")));
t_61 = k_strata_kernel_model_core_tenant_rule_lan_b91a9241(v_52);
t_62 = __nm_cat(&*(t_60), &*(t_61));
t_63 = { let mut __t = t_58; let __v = t_62; __nm_push("strata.kernel.transition.update_record/loop0/loop0", &mut __t, __v); __t };
t_64 = Tstd_Tuple3_4ee3b64b { f_0: t_56, f_1: t_57, f_2: t_63 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_64;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
continue 'l_tail;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_65 = __f0.clone();
r_66 = Tstrata_types_Result_8a7c19ee { v: Arc::new(__nm_Tstrata_types_Result_8a7c19ee::C1(v_65)) };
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
r_68 = r_67;
}
_ => {
__nm_trap();
}
}
}
r_69 = r_68;
}
r_70 = r_69;
}
return r_70;
}
}

pub fn k_strata_kernel_transition_update_record_l_f6c2f177_u(mut a0: Tstrata_types_WorkflowTransition, mut a1: Tstrata_kernel_expr_Env, mut a2: Tstrata_kernel_transition_Draft, mut a3: Tstd_Tuple2_29092c41) -> Tstrata_types_Result_b424fc29 {
let mut t_0: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_1: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_6: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_7: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut x_10: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_11: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_12: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_13: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_18: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_19: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_20: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_21: Tstd_Tuple2_29092c41 = Tstd_Tuple2_29092c41::__nm_zero();
let mut v_22: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_23: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_24: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_25: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_35: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_36: Tstrata_types_Result_b424fc29 = Tstrata_types_Result_b424fc29::__nm_zero();
let mut r_37: Tstrata_types_Result_b424fc29 = Tstrata_types_Result_b424fc29::__nm_zero();
let mut r_38: Tstrata_types_Result_b424fc29 = Tstrata_types_Result_b424fc29::__nm_zero();
let mut tcp_a0: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut tcp_a1: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut tcp_a2: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut tcp_a3: Tstd_Tuple2_29092c41 = Tstd_Tuple2_29092c41::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.transition.update_record/loop0/loop1");
t_0 = a0.f_4.clone();
t_1 = k_std_map_entries_72a575c4(t_0);
t_2 = __nm_bofu((((t_1.len() as u64)) as u128));
t_3 = a3.f_0.clone();
t_4 = __nm_ble(t_2, t_3);
if (t_4) != 0 {
t_5 = a3.f_1.clone();
r_38 = Tstrata_types_Result_b424fc29 { v: Arc::new(__nm_Tstrata_types_Result_b424fc29::C0(t_5)) };
} else {
t_6 = a0.f_4.clone();
t_7 = k_std_map_entries_72a575c4(t_6);
t_8 = a3.f_0.clone();
t_9 = __nm_bofu((((t_7.len() as u64)) as u128));
if (((__nm_blt(t_8.clone(), Big::S(0i64))) | (__nm_ble(t_9, t_8.clone())))) != 0 {
__nm_fail("strata.kernel.transition.update_record/loop0/loop1", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_10 = t_7[__nm_ix(((__nm_btos(t_8)) as u64))].clone();
t_11 = x_10.f_1.clone();
x_12 = k_strata_kernel_expr_eval_1a19cd7b_u(t_11, a1.clone());
{ let __nm_s = x_12;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_13 = __f0.clone();
t_14 = a3.f_0.clone();
t_15 = Big::S(1i64);
t_16 = __nm_badd(t_14, t_15);
t_17 = a3.f_1.clone();
t_18 = x_10.f_0.clone();
t_19 = Tstd_Tuple2_dbd99d95 { f_0: t_18, f_1: v_13 };
t_20 = { let mut __t = t_17; let __v = t_19; __nm_push("strata.kernel.transition.update_record/loop0/loop1", &mut __t, __v); __t };
t_21 = Tstd_Tuple2_29092c41 { f_0: t_16, f_1: t_20 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = t_21;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_22 = __f0.clone();
t_23 = x_10.f_1.clone();
t_24 = k_strata_kernel_rules_missing_error_4c4b271b_u(t_23, a1);
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_25 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
t_26 = a0.f_0.clone();
t_27 = __nm_cat(&*(t_26), &*(Arc::<str>::from(": set ")));
t_28 = x_10.f_0.clone();
t_29 = t_28.f_0.clone();
t_30 = __nm_cat(&*(t_27), &*(t_29));
t_31 = __nm_cat(&*(t_30), &*(Arc::<str>::from(": ")));
t_32 = k_strata_kernel_model_core_tenant_rule_lan_b91a9241(v_22);
t_33 = __nm_cat(&*(t_31), &*(t_32));
t_34 = k_strata_kernel_transition_Draft_reject_11a534ca_u(a2, t_25, t_33);
r_36 = Tstrata_types_Result_b424fc29 { v: Arc::new(__nm_Tstrata_types_Result_b424fc29::C1(t_34)) };
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_35 = __f0.clone();
r_36 = Tstrata_types_Result_b424fc29 { v: Arc::new(__nm_Tstrata_types_Result_b424fc29::C1(v_35)) };
}
_ => {
__nm_trap();
}
}
}
r_37 = r_36;
}
_ => {
__nm_trap();
}
}
}
r_38 = r_37;
}
return r_38;
}
}

