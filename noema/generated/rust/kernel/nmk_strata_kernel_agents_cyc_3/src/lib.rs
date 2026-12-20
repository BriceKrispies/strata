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
use nmk_strata_kernel_agents_cyc_1::*;
use nmk_strata_kernel_agents_cyc_2::*;
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_blocks::*;
use nmk_strata_kernel_canon::*;
use nmk_strata_kernel_capabilities::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_debug_cyc_2::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_json::*;
use nmk_strata_kernel_json_de::*;
use nmk_strata_kernel_json_str::*;
use nmk_strata_kernel_json_types_1::*;
use nmk_strata_kernel_limits::*;
use nmk_strata_kernel_model::*;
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

#[derive(Clone)]
pub struct Tstd_Map_3fb0a56e {
pub f_0: Arc<Vec<Tstd_Tuple2_295394a8>>,
}

impl Tstd_Map_3fb0a56e {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_3fb0a56e { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Map_f6f6da5f {
pub f_0: Arc<Vec<Tstd_Tuple2_7892ccf0>>,
}

impl Tstd_Map_f6f6da5f {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_f6f6da5f { f_0: Arc::new(Vec::new()) } }
}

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
pub enum __nm_Tstd_Option_db2de815 {
C0,
C1(Tstrata_types_Result_0c0a3f10),
}
#[derive(Clone)]
pub struct Tstd_Option_db2de815 { pub v: Arc<__nm_Tstd_Option_db2de815> }

impl Tstd_Option_db2de815 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_db2de815 { v: Arc::new(__nm_Tstd_Option_db2de815::C0) } }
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
pub struct Tstd_Tuple2_295394a8 {
pub f_0: Tstrata_kernel_dependencies_DependentId,
pub f_1: Tstd_Map_59c400e5,
}

impl Tstd_Tuple2_295394a8 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_295394a8 { f_0: Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(Tstrata_types_QueryId { f_0: Arc::new(String::new()) })) }, f_1: Tstd_Map_59c400e5 { f_0: Arc::new(Vec::new()) } } }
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
pub struct Tstd_Tuple2_4c634254 {
pub f_0: Tstrata_types_TransitionResult,
pub f_1: Tstrata_kernel_evolution_PinBook,
}

impl Tstd_Tuple2_4c634254 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_4c634254 { f_0: Tstrata_types_TransitionResult { f_0: Tstrata_types_StateDelta { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C0) }, f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Arc::new(Vec::new()), f_4: Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C0) } }, f_1: Tstrata_kernel_evolution_PinBook { f_0: Tstd_Map_59c400e5 { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Map_3fb0a56e { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_f6f6da5f { f_0: Arc::new(Vec::new()) } } } }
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
pub struct Tstd_Tuple2_7892ccf0 {
pub f_0: Tstd_Tuple2_8c5ecf16,
pub f_1: Tstrata_kernel_evolution_Projection,
}

impl Tstd_Tuple2_7892ccf0 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_7892ccf0 { f_0: Tstd_Tuple2_8c5ecf16 { f_0: Tstd_Tuple2_8f02d251 { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_FieldId { f_0: Arc::new(String::new()) } }, f_1: 0u64 }, f_1: Tstrata_kernel_evolution_Projection { f_0: Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) }, f_1: Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) }, f_2: Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_a1f209cb {
pub f_0: Tstrata_types_Result_a3dd50c8,
pub f_1: Tstrata_kernel_transition_Draft,
}

impl Tstd_Tuple2_a1f209cb {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_a1f209cb { f_0: Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C0) })) }, f_1: Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple3_181949d9 {
pub f_0: Tstrata_types_Result_a3dd50c8,
pub f_1: Tstrata_kernel_transition_Draft,
pub f_2: Tstrata_kernel_evolution_PinBook,
}

impl Tstd_Tuple3_181949d9 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple3_181949d9 { f_0: Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C0) })) }, f_1: Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 }, f_2: Tstrata_kernel_evolution_PinBook { f_0: Tstd_Map_59c400e5 { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Map_3fb0a56e { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_f6f6da5f { f_0: Arc::new(Vec::new()) } } } }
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
pub struct Tstd_Tuple3_62490a0d {
pub f_0: Tstrata_kernel_dependencies_DependentId,
pub f_1: Tstrata_kernel_dependencies_Reads,
pub f_2: Tstrata_kernel_dependencies_Reads,
}

impl Tstd_Tuple3_62490a0d {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple3_62490a0d { f_0: Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(Tstrata_types_QueryId { f_0: Arc::new(String::new()) })) }, f_1: Tstrata_kernel_dependencies_Reads { f_0: Tstd_Set_ea0251ef { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Set_bdc8c710 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Set_af8caed9 { f_0: Arc::new(Vec::new()) } }, f_2: Tstrata_kernel_dependencies_Reads { f_0: Tstd_Set_ea0251ef { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Set_bdc8c710 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Set_af8caed9 { f_0: Arc::new(Vec::new()) } } } }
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
pub enum __nm_Tstrata_kernel_agents_Gate {
C0,
C1(Tstrata_types_CapabilityName),
}
#[derive(Clone)]
pub struct Tstrata_kernel_agents_Gate { pub v: Arc<__nm_Tstrata_kernel_agents_Gate> }

impl Tstrata_kernel_agents_Gate {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_agents_Gate { v: Arc::new(__nm_Tstrata_kernel_agents_Gate::C0) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_computed_Recomputed {
pub f_0: Arc<Vec<Tstrata_types_DeltaOp>>,
pub f_1: Arc<Vec<Tstrata_types_EventBody>>,
pub f_2: Arc<Vec<Tstrata_types_Check>>,
}

impl Tstrata_kernel_computed_Recomputed {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_computed_Recomputed { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_computed_Refresh {
pub f_0: Tstrata_kernel_computed_Recomputed,
pub f_1: Tstrata_types_Output,
}

impl Tstrata_kernel_computed_Refresh {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_computed_Refresh { f_0: Tstrata_kernel_computed_Recomputed { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()) }, f_1: Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C0) } } }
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
pub struct Tstrata_kernel_evolution_PinBook {
pub f_0: Tstd_Map_59c400e5,
pub f_1: Tstd_Map_3fb0a56e,
pub f_2: Tstd_Map_f6f6da5f,
}

impl Tstrata_kernel_evolution_PinBook {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_evolution_PinBook { f_0: Tstd_Map_59c400e5 { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Map_3fb0a56e { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_f6f6da5f { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_evolution_Projection {
pub f_0: Tstrata_types_Expr,
pub f_1: Tstrata_types_Expr,
pub f_2: Tstd_Option_b2614e51,
}

impl Tstrata_kernel_evolution_Projection {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_evolution_Projection { f_0: Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) }, f_1: Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) }, f_2: Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) } } }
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
pub struct Tstrata_kernel_ledger_Decided {
pub f_0: Arc<Vec<Tstrata_types_DeltaOp>>,
pub f_1: Arc<Vec<Tstrata_types_EventBody>>,
pub f_2: Arc<Vec<Tstrata_types_Check>>,
pub f_3: Tstrata_types_Output,
}

impl Tstrata_kernel_ledger_Decided {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_ledger_Decided { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_retention_Expiry {
pub f_0: Arc<Vec<Tstrata_types_DeltaOp>>,
pub f_1: Arc<Vec<Tstrata_types_EventBody>>,
pub f_2: Arc<Vec<Tstrata_types_Check>>,
pub f_3: Tstrata_types_Output,
}

impl Tstrata_kernel_retention_Expiry {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_retention_Expiry { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C0) } } }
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
pub struct Tstrata_kernel_settings_SettingDecision {
pub f_0: Arc<Vec<Tstrata_types_DeltaOp>>,
pub f_1: Arc<Vec<Tstrata_types_EventBody>>,
pub f_2: Arc<Vec<Tstrata_types_Check>>,
pub f_3: Tstrata_types_Output,
}

impl Tstrata_kernel_settings_SettingDecision {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_settings_SettingDecision { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_transition_Draft {
pub f_0: Tstrata_types_TenantState,
pub f_1: Tstrata_types_Context,
pub f_2: Tstrata_kernel_rules_Lookup,
pub f_3: Arc<Vec<Tstrata_types_DeltaOp>>,
pub f_4: Arc<Vec<Tstrata_types_EventBody>>,
pub f_5: Arc<Vec<Tstrata_types_Effect>>,
pub f_6: Arc<Vec<Tstrata_types_Check>>,
pub f_7: u64,
}

impl Tstrata_kernel_transition_Draft {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 } }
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
pub enum __nm_Tstrata_types_Result_0c0a3f10 {
C0(Tstd_Tuple2_4c634254),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_0c0a3f10 { pub v: Arc<__nm_Tstrata_types_Result_0c0a3f10> }

impl Tstrata_types_Result_0c0a3f10 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(Tstd_Tuple2_4c634254 { f_0: Tstrata_types_TransitionResult { f_0: Tstrata_types_StateDelta { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C0) }, f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Arc::new(Vec::new()), f_4: Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C0) } }, f_1: Tstrata_kernel_evolution_PinBook { f_0: Tstd_Map_59c400e5 { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Map_3fb0a56e { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_f6f6da5f { f_0: Arc::new(Vec::new()) } } })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_43d5a869 {
C0(Tstrata_kernel_agents_Gate),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_43d5a869 { pub v: Arc<__nm_Tstrata_types_Result_43d5a869> }

impl Tstrata_types_Result_43d5a869 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_43d5a869 { v: Arc::new(__nm_Tstrata_types_Result_43d5a869::C0(Tstrata_kernel_agents_Gate { v: Arc::new(__nm_Tstrata_kernel_agents_Gate::C0) })) } }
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
pub enum __nm_Tstrata_types_Result_8e5aa5ab {
C0(Tstrata_kernel_retention_Expiry),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_8e5aa5ab { pub v: Arc<__nm_Tstrata_types_Result_8e5aa5ab> }

impl Tstrata_types_Result_8e5aa5ab {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_8e5aa5ab { v: Arc::new(__nm_Tstrata_types_Result_8e5aa5ab::C0(Tstrata_kernel_retention_Expiry { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C0) } })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_c341a8c7 {
C0(Tstrata_kernel_computed_Refresh),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_c341a8c7 { pub v: Arc<__nm_Tstrata_types_Result_c341a8c7> }

impl Tstrata_types_Result_c341a8c7 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_c341a8c7 { v: Arc::new(__nm_Tstrata_types_Result_c341a8c7::C0(Tstrata_kernel_computed_Refresh { f_0: Tstrata_kernel_computed_Recomputed { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()) }, f_1: Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C0) } })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_cbcfbeac {
C0(Tstrata_kernel_ledger_Decided),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_cbcfbeac { pub v: Arc<__nm_Tstrata_types_Result_cbcfbeac> }

impl Tstrata_types_Result_cbcfbeac {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_cbcfbeac { v: Arc::new(__nm_Tstrata_types_Result_cbcfbeac::C0(Tstrata_kernel_ledger_Decided { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C0) } })) } }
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
pub enum __nm_Tstrata_types_Result_f661cfd8 {
C0(Tstrata_kernel_settings_SettingDecision),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_f661cfd8 { pub v: Arc<__nm_Tstrata_types_Result_f661cfd8> }

impl Tstrata_types_Result_f661cfd8 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_f661cfd8 { v: Arc::new(__nm_Tstrata_types_Result_f661cfd8::C0(Tstrata_kernel_settings_SettingDecision { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C0) } })) } }
}

pub fn k_std_array_any_5533c468_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>, mut a1: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut r_5: u8 = 0u8;
t_0 = 0u8;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.any");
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

pub fn k_std_array_bsearch_c132e0b8_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId>, mut a2: Arc<Vec<Tstd_Tuple2_295394a8>>, mut a3: Tstrata_kernel_dependencies_DependentId) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_6bb949e5_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_go_6bb949e5_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId>, mut a2: Arc<Vec<Tstd_Tuple2_295394a8>>, mut a3: Tstrata_kernel_dependencies_DependentId, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_295394a8 = Tstd_Tuple2_295394a8::__nm_zero();
let mut t_8: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId> = (Arc::new(|_p0: Tstd_Tuple2_295394a8| -> Tstrata_kernel_dependencies_DependentId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
let mut tcp_a3: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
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

pub fn k_std_fst_c149a84f(mut a0: Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId {
return a0.f_0;
}

fn k_std_map_empty_1508a53d__nm_init() -> Tstd_Map_3fb0a56e {
return k_std_map_empty_1508a53d_k95e4a31b();
}

pub fn k_std_map_empty_1508a53d() -> Tstd_Map_3fb0a56e { __nm_konst(7513827818150238600u64, "k_std_map_empty_1508a53d", k_std_map_empty_1508a53d__nm_init) }

fn k_std_map_empty_1508a53d_k95e4a31b__nm_init() -> Tstd_Map_3fb0a56e {
let mut t_0: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_295394a8>::new());
return Tstd_Map_3fb0a56e { f_0: t_0 };
}

pub fn k_std_map_empty_1508a53d_k95e4a31b() -> Tstd_Map_3fb0a56e { __nm_konst(15891876924159351939u64, "k_std_map_empty_1508a53d_k95e4a31b", k_std_map_empty_1508a53d_k95e4a31b__nm_init) }

fn k_std_map_empty_4822490b__nm_init() -> Tstd_Map_f6f6da5f {
return k_std_map_empty_4822490b_k2da6d582();
}

pub fn k_std_map_empty_4822490b() -> Tstd_Map_f6f6da5f { __nm_konst(12373283832440655488u64, "k_std_map_empty_4822490b", k_std_map_empty_4822490b__nm_init) }

fn k_std_map_empty_4822490b_k2da6d582__nm_init() -> Tstd_Map_f6f6da5f {
let mut t_0: Arc<Vec<Tstd_Tuple2_7892ccf0>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_7892ccf0>::new());
return Tstd_Map_f6f6da5f { f_0: t_0 };
}

pub fn k_std_map_empty_4822490b_k2da6d582() -> Tstd_Map_f6f6da5f { __nm_konst(6995129744235582119u64, "k_std_map_empty_4822490b_k2da6d582", k_std_map_empty_4822490b_k2da6d582__nm_init) }

pub fn k_std_map_entries_ea108baa(mut a0: Tstd_Map_3fb0a56e) -> Arc<Vec<Tstd_Tuple2_295394a8>> {
return a0.f_0;
}

pub fn k_std_map_has_0415908f_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_3fb0a56e, mut a2: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = k_std_map_search_da43d36e_u(a0, a1, a2);
return __nm_ble(t_0, t_1);
}

pub fn k_std_map_search_da43d36e_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_3fb0a56e, mut a2: Tstrata_kernel_dependencies_DependentId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId> = (Arc::new(|_p0: Tstd_Tuple2_295394a8| -> Tstrata_kernel_dependencies_DependentId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId>);
let mut t_1: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_295394a8| -> Tstrata_kernel_dependencies_DependentId { k_std_fst_c149a84f(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId>) };
t_1 = k_std_map_entries_ea108baa(a1);
return k_std_array_bsearch_c132e0b8_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_size_4fa37540(mut a0: Tstd_Map_3fb0a56e) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_ea108baa(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_std_set_inter_0cc153b5_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Set_af8caed9, mut a2: Tstd_Set_af8caed9) -> Tstd_Set_af8caed9 {
let mut t_3: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>);
let mut t_4: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
t_3 = { let __c0 = a0; let __c1 = a2; (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> u8 { k_std_set_inter_0cc153b5_u_l_0(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>) };
t_4 = k_std_set_elements_1e0e2f82(a1);
t_5 = k_std_array_filter_c2822460_u(t_3, t_4);
return Tstd_Set_af8caed9 { f_0: t_5 };
}

pub fn k_std_set_inter_0cc153b5_u_l_0(mut cp_1: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut cp_2: Tstd_Set_af8caed9, mut a0: Tstrata_kernel_dependencies_DependentId) -> u8 {
return k_std_set_has_e18df56a_u(cp_1, cp_2, a0);
}

pub fn k_strata_kernel_agents_AGENT_PREFIX_3d92b43c(mut a0: u8) -> Arc<String> {
return k_strata_kernel_agents_AGENT_PREFIX_3d92b43c_k9b6f8455();
}

fn k_strata_kernel_agents_AGENT_PREFIX_3d92b43c_k9b6f8455__nm_init() -> Arc<String> {
return Arc::new(String::from("agent:"));
}

pub fn k_strata_kernel_agents_AGENT_PREFIX_3d92b43c_k9b6f8455() -> Arc<String> { __nm_konst(10430985045002641959u64, "k_strata_kernel_agents_AGENT_PREFIX_3d92b43c_k9b6f8455", k_strata_kernel_agents_AGENT_PREFIX_3d92b43c_k9b6f8455__nm_init) }

pub fn k_strata_kernel_agents_admin_scope_fc12d2aa(mut a0: Arc<Vec<Arc<String>>>) -> Tstd_Option_ac72a09a {
let mut t_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Arc<String> = Arc::new(String::new());
let mut x_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: u8 = 0u8;
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: u64 = 0u64;
let mut x_13: Arc<String> = Arc::new(String::new());
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: u64 = 0u64;
let mut x_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: u8 = 0u8;
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: u8 = 0u8;
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: u8 = 0u8;
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: u8 = 0u8;
let mut t_31: u8 = 0u8;
let mut t_32: u8 = 0u8;
let mut t_33: u8 = 0u8;
let mut t_34: u8 = 0u8;
let mut t_35: Big = Big::default();
let mut t_36: Big = Big::default();
let mut t_37: u8 = 0u8;
let mut r_38: u8 = 0u8;
let mut r_39: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_40: Arc<String> = Arc::new(String::new());
let mut r_41: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = k_strata_kernel_agents_admin_scope_fc12d2aa_keda57d20();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.agents.admin_scope");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_6 = k_strata_kernel_agents_admin_scope_fc12d2aa_k0d379ce5();
x_7 = k_std_str_find_f01bda8b_u(t_2.clone(), t_6);
t_8 = Big::S(0i64);
t_9 = __nm_blt(x_7.clone(), t_8);
if (t_9) != 0 {
r_38 = 1u8;
} else {
t_10 = Big::S(0i64);
t_11 = __nm_bofu(((__nm_sblen(&*{t_2.clone()})) as u128));
if (((__nm_blt(t_10.clone(), Big::S(0i64))) | (((__nm_blt(x_7.clone(), Big::S(0i64))) | (((__nm_blt(t_11.clone(), t_10.clone())) | (__nm_blt(__nm_bsub(t_11.clone(), t_10.clone()), x_7.clone())))))))) != 0 {
__nm_fail("strata.kernel.agents.admin_scope", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_12 = (((__nm_btos(t_10.clone())) as u64)).wrapping_add(((__nm_btos(x_7.clone())) as u64));
if ((((((__nm_sbound(&*{t_2.clone()}, ((__nm_btos(t_10.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_2.clone()}, t_12)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.agents.admin_scope", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_13 = __nm_sslice(&*{t_2.clone()}, ((__nm_btos(t_10)) as u64), ((__nm_btos(x_7.clone())) as u64));
t_14 = Big::S(1i64);
t_15 = __nm_badd(x_7.clone(), t_14);
t_16 = __nm_bofu(((__nm_sblen(&*{t_2.clone()})) as u128));
t_17 = __nm_bsub(t_16, x_7);
t_18 = Big::S(1i64);
t_19 = __nm_bsub(t_17, t_18);
t_20 = __nm_bofu(((__nm_sblen(&*{t_2.clone()})) as u128));
if (((__nm_blt(t_15.clone(), Big::S(0i64))) | (((__nm_blt(t_19.clone(), Big::S(0i64))) | (((__nm_blt(t_20.clone(), t_15.clone())) | (__nm_blt(__nm_bsub(t_20.clone(), t_15.clone()), t_19.clone())))))))) != 0 {
__nm_fail("strata.kernel.agents.admin_scope", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_21 = (((__nm_btos(t_15.clone())) as u64)).wrapping_add(((__nm_btos(t_19.clone())) as u64));
if ((((((__nm_sbound(&*{t_2.clone()}, ((__nm_btos(t_15.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_2.clone()}, t_21)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.agents.admin_scope", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_22 = __nm_sslice(&*{t_2.clone()}, ((__nm_btos(t_15)) as u64), ((__nm_btos(t_19)) as u64));
t_23 = k_strata_kernel_agents_admin_scope_fc12d2aa_k8e44e079();
t_24 = __nm_seq(&*{x_13.clone()}, &*{t_23});
t_25 = k_strata_kernel_agents_admin_scope_fc12d2aa_k9d324724();
t_26 = __nm_seq(&*{x_13.clone()}, &*{t_25});
t_27 = k_strata_kernel_agents_admin_scope_fc12d2aa_kc0bac71b();
t_28 = __nm_seq(&*{x_13.clone()}, &*{t_27});
t_29 = k_strata_kernel_agents_admin_scope_fc12d2aa_kcfc37e37();
t_30 = __nm_seq(&*{x_13}, &*{t_29});
t_31 = ((t_28) | (t_30));
t_32 = ((t_26) | (t_31));
t_33 = ((t_24) | (t_32));
t_34 = ((t_33) ^ (1u8));
t_35 = __nm_bofu(((__nm_sblen(&*{x_22})) as u128));
t_36 = Big::S(0i64);
t_37 = __nm_beq(t_35, t_36);
r_38 = ((t_34) | (t_37));
}
if (r_38) != 0 {
r_39 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_2)) };
} else {
r_39 = k_strata_kernel_agents_admin_scope_fc12d2aa_keda57d20();
}
r_41 = r_39;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_40 = __f0;
r_41 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_40)) };
}
_ => {
__nm_trap();
}
}
}
t_1 = r_41;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_kernel_agents_admin_scope_fc12d2aa_k0d379ce5__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_kernel_agents_admin_scope_fc12d2aa_k0d379ce5() -> Arc<String> { __nm_konst(3440808710145650379u64, "k_strata_kernel_agents_admin_scope_fc12d2aa_k0d379ce5", k_strata_kernel_agents_admin_scope_fc12d2aa_k0d379ce5__nm_init) }

fn k_strata_kernel_agents_admin_scope_fc12d2aa_k8e44e079__nm_init() -> Arc<String> {
return Arc::new(String::from("read"));
}

pub fn k_strata_kernel_agents_admin_scope_fc12d2aa_k8e44e079() -> Arc<String> { __nm_konst(7113709827701375303u64, "k_strata_kernel_agents_admin_scope_fc12d2aa_k8e44e079", k_strata_kernel_agents_admin_scope_fc12d2aa_k8e44e079__nm_init) }

fn k_strata_kernel_agents_admin_scope_fc12d2aa_k9d324724__nm_init() -> Arc<String> {
return Arc::new(String::from("create"));
}

pub fn k_strata_kernel_agents_admin_scope_fc12d2aa_k9d324724() -> Arc<String> { __nm_konst(13314068088910094928u64, "k_strata_kernel_agents_admin_scope_fc12d2aa_k9d324724", k_strata_kernel_agents_admin_scope_fc12d2aa_k9d324724__nm_init) }

fn k_strata_kernel_agents_admin_scope_fc12d2aa_kc0bac71b__nm_init() -> Arc<String> {
return Arc::new(String::from("update"));
}

pub fn k_strata_kernel_agents_admin_scope_fc12d2aa_kc0bac71b() -> Arc<String> { __nm_konst(9155040774938253053u64, "k_strata_kernel_agents_admin_scope_fc12d2aa_kc0bac71b", k_strata_kernel_agents_admin_scope_fc12d2aa_kc0bac71b__nm_init) }

fn k_strata_kernel_agents_admin_scope_fc12d2aa_kcfc37e37__nm_init() -> Arc<String> {
return Arc::new(String::from("delete"));
}

pub fn k_strata_kernel_agents_admin_scope_fc12d2aa_kcfc37e37() -> Arc<String> { __nm_konst(10257717203870185520u64, "k_strata_kernel_agents_admin_scope_fc12d2aa_kcfc37e37", k_strata_kernel_agents_admin_scope_fc12d2aa_kcfc37e37__nm_init) }

fn k_strata_kernel_agents_admin_scope_fc12d2aa_keda57d20__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_agents_admin_scope_fc12d2aa_keda57d20() -> Tstd_Option_ac72a09a { __nm_konst(6683004088370541165u64, "k_strata_kernel_agents_admin_scope_fc12d2aa_keda57d20", k_strata_kernel_agents_admin_scope_fc12d2aa_keda57d20__nm_init) }

pub fn k_strata_kernel_agents_agent_named_60dd6bb0(mut a0: Tstrata_types_PrincipalId) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: u64 = 0u64;
let mut t_10: Arc<String> = Arc::new(String::new());
let mut r_11: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = k_strata_kernel_agents_AGENT_PREFIX_3d92b43c(0u8);
t_1 = k_std_str_starts_with_27c40306_u(a0.f_0.clone(), t_0);
if (t_1) != 0 {
t_2 = k_strata_kernel_agents_AGENT_PREFIX_3d92b43c(0u8);
t_3 = __nm_bofu(((__nm_sblen(&*{t_2})) as u128));
t_4 = __nm_bofu(((__nm_sblen(&*{a0.f_0.clone()})) as u128));
t_5 = k_strata_kernel_agents_AGENT_PREFIX_3d92b43c(0u8);
t_6 = __nm_bofu(((__nm_sblen(&*{t_5})) as u128));
t_7 = __nm_bsub(t_4, t_6);
t_8 = __nm_bofu(((__nm_sblen(&*{a0.f_0.clone()})) as u128));
if (((__nm_blt(t_3.clone(), Big::S(0i64))) | (((__nm_blt(t_7.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), t_3.clone())) | (__nm_blt(__nm_bsub(t_8.clone(), t_3.clone()), t_7.clone())))))))) != 0 {
__nm_fail("strata.kernel.agents.agent_named", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_9 = (((__nm_btos(t_3.clone())) as u64)).wrapping_add(((__nm_btos(t_7.clone())) as u64));
if ((((((__nm_sbound(&*{a0.f_0.clone()}, ((__nm_btos(t_3.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.f_0.clone()}, t_9)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.agents.agent_named", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_10 = __nm_sslice(&*{a0.f_0}, ((__nm_btos(t_3)) as u64), ((__nm_btos(t_7)) as u64));
r_11 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_10)) };
} else {
r_11 = k_strata_kernel_agents_agent_named_60dd6bb0_kbb57c4ea();
}
return r_11;
}

fn k_strata_kernel_agents_agent_named_60dd6bb0_kbb57c4ea__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_agents_agent_named_60dd6bb0_kbb57c4ea() -> Tstd_Option_ac72a09a { __nm_konst(11944174941807294929u64, "k_strata_kernel_agents_agent_named_60dd6bb0_kbb57c4ea", k_strata_kernel_agents_agent_named_60dd6bb0_kbb57c4ea__nm_init) }

pub fn k_strata_kernel_agents_approver_of_d0501944_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_HeldChange) -> Tstrata_types_CapabilityName {
let mut t_0: Tstd_Option_e1c79640 = Tstd_Option_e1c79640::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut v_2: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut r_3: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
t_0 = k_strata_kernel_holds_rule_holding_1b376d7c_u(a0, a1, a2);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e1c79640::C0 => {
t_1 = k_strata_kernel_agents_AGENT_APPROVE_16b40a8b(0u8);
r_3 = Tstrata_types_CapabilityName { f_0: t_1 };
}
__nm_Tstd_Option_e1c79640::C1(__f0) => {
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

pub fn k_strata_kernel_agents_ceiling_problem_3b7f6427_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_types_Intent) -> Tstd_Option_ac72a09a {
let mut v_0: Arc<String> = Arc::new(String::new());
let mut v_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut v_8: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_9: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_10: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut v_17: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_18: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut v_25: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_26: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_27: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_28: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut v_35: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_36: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut v_43: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut v_51: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_52: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut v_59: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_60: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut v_67: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_68: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut v_75: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_76: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut v_83: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_84: Arc<String> = Arc::new(String::new());
let mut v_85: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Arc<String> = Arc::new(String::new());
let mut v_92: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut v_99: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut v_106: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_107: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_108: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_109: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_110: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_111: u8 = 0u8;
let mut t_112: u8 = 0u8;
let mut t_113: Arc<String> = Arc::new(String::new());
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut r_118: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_119: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_120: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_121: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_122: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_123: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_124: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_125: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_126: u8 = 0u8;
let mut t_127: u8 = 0u8;
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<String> = Arc::new(String::new());
let mut t_130: Arc<String> = Arc::new(String::new());
let mut t_131: Arc<String> = Arc::new(String::new());
let mut t_132: Arc<String> = Arc::new(String::new());
let mut r_133: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_134: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_135: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_136: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_137: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_138: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_139: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_140: u8 = 0u8;
let mut t_141: u8 = 0u8;
let mut t_142: Arc<String> = Arc::new(String::new());
let mut t_143: Arc<String> = Arc::new(String::new());
let mut t_144: Arc<String> = Arc::new(String::new());
let mut t_145: Arc<String> = Arc::new(String::new());
let mut t_146: Arc<String> = Arc::new(String::new());
let mut r_147: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_148: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_149: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_150: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_151: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_152: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut t_153: Arc<String> = Arc::new(String::new());
let mut t_154: Arc<String> = Arc::new(String::new());
let mut t_155: Arc<String> = Arc::new(String::new());
let mut t_156: Arc<String> = Arc::new(String::new());
let mut t_157: Arc<String> = Arc::new(String::new());
let mut t_158: Arc<String> = Arc::new(String::new());
let mut v_159: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_160: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_161: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_162: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_163: u64 = 0u64;
let mut t_164: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_165: Arc<String> = Arc::new(String::new());
let mut t_166: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_167: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_168: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_169: u8 = 0u8;
let mut t_170: u8 = 0u8;
let mut t_171: Arc<String> = Arc::new(String::new());
let mut t_172: Arc<String> = Arc::new(String::new());
let mut t_173: Arc<String> = Arc::new(String::new());
let mut t_174: Arc<String> = Arc::new(String::new());
let mut t_175: Arc<String> = Arc::new(String::new());
let mut r_176: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_177: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_178: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_179: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_180: Arc<String> = Arc::new(String::new());
let mut t_181: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut v_182: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_183: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut r_184: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut t_185: Arc<String> = Arc::new(String::new());
let mut t_186: Arc<String> = Arc::new(String::new());
let mut t_187: Arc<String> = Arc::new(String::new());
let mut t_188: Arc<String> = Arc::new(String::new());
let mut t_189: Arc<String> = Arc::new(String::new());
let mut v_190: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_191: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_192: u8 = 0u8;
let mut t_193: Arc<String> = Arc::new(String::new());
let mut t_194: Arc<String> = Arc::new(String::new());
let mut t_195: Arc<String> = Arc::new(String::new());
let mut t_196: Arc<String> = Arc::new(String::new());
let mut t_197: Arc<String> = Arc::new(String::new());
let mut r_198: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_199: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_200: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut t_201: Arc<String> = Arc::new(String::new());
let mut t_202: Arc<String> = Arc::new(String::new());
let mut t_203: Arc<String> = Arc::new(String::new());
let mut t_204: Arc<String> = Arc::new(String::new());
let mut t_205: Arc<String> = Arc::new(String::new());
let mut t_206: Arc<String> = Arc::new(String::new());
let mut v_207: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut t_208: Arc<String> = Arc::new(String::new());
let mut t_209: Arc<String> = Arc::new(String::new());
let mut t_210: Arc<String> = Arc::new(String::new());
let mut t_211: Arc<String> = Arc::new(String::new());
let mut t_212: Arc<String> = Arc::new(String::new());
let mut t_213: Arc<String> = Arc::new(String::new());
let mut v_214: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_215: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_216: Arc<String> = Arc::new(String::new());
let mut t_217: Arc<String> = Arc::new(String::new());
let mut t_218: Arc<String> = Arc::new(String::new());
let mut t_219: Arc<String> = Arc::new(String::new());
let mut t_220: Arc<String> = Arc::new(String::new());
let mut t_221: Arc<String> = Arc::new(String::new());
let mut v_222: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_223: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_224: Arc<String> = Arc::new(String::new());
let mut t_225: Arc<String> = Arc::new(String::new());
let mut t_226: Arc<String> = Arc::new(String::new());
let mut t_227: Arc<String> = Arc::new(String::new());
let mut t_228: Arc<String> = Arc::new(String::new());
let mut t_229: Arc<String> = Arc::new(String::new());
let mut v_230: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_231: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_232: Arc<String> = Arc::new(String::new());
let mut t_233: Arc<String> = Arc::new(String::new());
let mut t_234: Arc<String> = Arc::new(String::new());
let mut t_235: Arc<String> = Arc::new(String::new());
let mut t_236: Arc<String> = Arc::new(String::new());
let mut t_237: Arc<String> = Arc::new(String::new());
let mut v_238: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_239: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_240: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_241: Arc<String> = Arc::new(String::new());
let mut t_242: Arc<String> = Arc::new(String::new());
let mut t_243: Arc<String> = Arc::new(String::new());
let mut t_244: Arc<String> = Arc::new(String::new());
let mut t_245: Arc<String> = Arc::new(String::new());
let mut t_246: Arc<String> = Arc::new(String::new());
let mut v_247: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_248: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_249: u64 = 0u64;
let mut v_250: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_251: Arc<String> = Arc::new(String::new());
let mut t_252: Arc<String> = Arc::new(String::new());
let mut t_253: Arc<String> = Arc::new(String::new());
let mut t_254: Arc<String> = Arc::new(String::new());
let mut t_255: Arc<String> = Arc::new(String::new());
let mut t_256: Arc<String> = Arc::new(String::new());
let mut v_257: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_258: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_259: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_260: Arc<String> = Arc::new(String::new());
let mut t_261: Arc<String> = Arc::new(String::new());
let mut t_262: Arc<String> = Arc::new(String::new());
let mut t_263: Arc<String> = Arc::new(String::new());
let mut t_264: Arc<String> = Arc::new(String::new());
let mut t_265: Arc<String> = Arc::new(String::new());
let mut r_266: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k25f7ad6a();
t_3 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k6a007975();
t_4 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_5 = __nm_cat(t_3, &*{t_4});
t_6 = __nm_cat(a1.f_0, &*{t_5});
t_7 = __nm_cat(t_2, &*{t_6});
r_266 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_7)) };
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
v_10 = __f2.clone();
t_11 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k25f7ad6a();
t_12 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k6a007975();
t_13 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = __nm_cat(a1.f_0, &*{t_14});
t_16 = __nm_cat(t_11, &*{t_15});
r_266 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_16)) };
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
t_19 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k25f7ad6a();
t_20 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k6a007975();
t_21 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_22 = __nm_cat(t_20, &*{t_21});
t_23 = __nm_cat(a1.f_0, &*{t_22});
t_24 = __nm_cat(t_19, &*{t_23});
r_266 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_24)) };
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
v_27 = __f2.clone();
v_28 = __f3.clone();
t_29 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k25f7ad6a();
t_30 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k6a007975();
t_31 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_32 = __nm_cat(t_30, &*{t_31});
t_33 = __nm_cat(a1.f_0, &*{t_32});
t_34 = __nm_cat(t_29, &*{t_33});
r_266 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_34)) };
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
t_37 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k25f7ad6a();
t_38 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k6a007975();
t_39 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_40 = __nm_cat(t_38, &*{t_39});
t_41 = __nm_cat(a1.f_0, &*{t_40});
t_42 = __nm_cat(t_37, &*{t_41});
r_266 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_42)) };
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_43 = __f0.clone();
v_44 = __f1.clone();
t_45 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k25f7ad6a();
t_46 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k6a007975();
t_47 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_48 = __nm_cat(t_46, &*{t_47});
t_49 = __nm_cat(a1.f_0, &*{t_48});
t_50 = __nm_cat(t_45, &*{t_49});
r_266 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_50)) };
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_51 = __f0.clone();
v_52 = __f1.clone();
t_53 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k25f7ad6a();
t_54 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k6a007975();
t_55 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_56 = __nm_cat(t_54, &*{t_55});
t_57 = __nm_cat(a1.f_0, &*{t_56});
t_58 = __nm_cat(t_53, &*{t_57});
r_266 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_58)) };
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_59 = __f0.clone();
v_60 = __f1.clone();
t_61 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k25f7ad6a();
t_62 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k6a007975();
t_63 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_64 = __nm_cat(t_62, &*{t_63});
t_65 = __nm_cat(a1.f_0, &*{t_64});
t_66 = __nm_cat(t_61, &*{t_65});
r_266 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_66)) };
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_67 = __f0.clone();
v_68 = __f1.clone();
t_69 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k25f7ad6a();
t_70 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k6a007975();
t_71 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_72 = __nm_cat(t_70, &*{t_71});
t_73 = __nm_cat(a1.f_0, &*{t_72});
t_74 = __nm_cat(t_69, &*{t_73});
r_266 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_74)) };
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_75 = __f0.clone();
v_76 = __f1.clone();
t_77 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k25f7ad6a();
t_78 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k6a007975();
t_79 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_80 = __nm_cat(t_78, &*{t_79});
t_81 = __nm_cat(a1.f_0, &*{t_80});
t_82 = __nm_cat(t_77, &*{t_81});
r_266 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_82)) };
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_83 = __f0.clone();
v_84 = __f1.clone();
v_85 = __f2.clone();
t_86 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k25f7ad6a();
t_87 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k6a007975();
t_88 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_89 = __nm_cat(t_87, &*{t_88});
t_90 = __nm_cat(a1.f_0, &*{t_89});
t_91 = __nm_cat(t_86, &*{t_90});
r_266 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_91)) };
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_92 = __f0.clone();
t_93 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k25f7ad6a();
t_94 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k6a007975();
t_95 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_96 = __nm_cat(t_94, &*{t_95});
t_97 = __nm_cat(a1.f_0, &*{t_96});
t_98 = __nm_cat(t_93, &*{t_97});
r_266 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_98)) };
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_99 = __f0.clone();
t_100 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k25f7ad6a();
t_101 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k6a007975();
t_102 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_103 = __nm_cat(t_101, &*{t_102});
t_104 = __nm_cat(a1.f_0, &*{t_103});
t_105 = __nm_cat(t_100, &*{t_104});
r_266 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_105)) };
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_106 = __f0.clone();
v_107 = __f1.clone();
t_108 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(a1.clone())) };
t_109 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_kbdd7065c();
t_110 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(v_106.clone())) };
t_111 = k_strata_kernel_rules_may_attempt_b0c6b353_u(a0, t_108, t_109, t_110);
t_112 = ((t_111) ^ (1u8));
if (t_112) != 0 {
t_113 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k25f7ad6a();
t_114 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k0dc40a06();
t_115 = __nm_cat(t_114, &*{v_106.f_0});
t_116 = __nm_cat(a1.f_0, &*{t_115});
t_117 = __nm_cat(t_113, &*{t_116});
r_118 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_117)) };
} else {
r_118 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k57cadc5a();
}
r_266 = r_118;
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_119 = __f0.clone();
v_120 = __f1.clone();
v_121 = __f2.clone();
v_122 = __f3.clone();
t_123 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(a1.clone())) };
t_124 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k28518b35();
t_125 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(v_119.clone())) };
t_126 = k_strata_kernel_rules_may_attempt_b0c6b353_u(a0, t_123, t_124, t_125);
t_127 = ((t_126) ^ (1u8));
if (t_127) != 0 {
t_128 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k25f7ad6a();
t_129 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k1ae9f5fc();
t_130 = __nm_cat(t_129, &*{v_119.f_0});
t_131 = __nm_cat(a1.f_0, &*{t_130});
t_132 = __nm_cat(t_128, &*{t_131});
r_133 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_132)) };
} else {
r_133 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k57cadc5a();
}
r_266 = r_133;
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_134 = __f0.clone();
v_135 = __f1.clone();
v_136 = __f2.clone();
t_137 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(a1.clone())) };
t_138 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k68769a48();
t_139 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(v_134.clone())) };
t_140 = k_strata_kernel_rules_may_attempt_b0c6b353_u(a0, t_137, t_138, t_139);
t_141 = ((t_140) ^ (1u8));
if (t_141) != 0 {
t_142 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k25f7ad6a();
t_143 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k9db3e286();
t_144 = __nm_cat(t_143, &*{v_134.f_0});
t_145 = __nm_cat(a1.f_0, &*{t_144});
t_146 = __nm_cat(t_142, &*{t_145});
r_147 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_146)) };
} else {
r_147 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k57cadc5a();
}
r_266 = r_147;
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_148 = __f0.clone();
v_149 = __f1.clone();
v_150 = __f2.clone();
v_151 = __f3.clone();
v_152 = __f4.clone();
t_153 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k25f7ad6a();
t_154 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k6a007975();
t_155 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_156 = __nm_cat(t_154, &*{t_155});
t_157 = __nm_cat(a1.f_0, &*{t_156});
t_158 = __nm_cat(t_153, &*{t_157});
r_266 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_158)) };
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_159 = __f0.clone();
v_160 = __f1.clone();
v_161 = __f2.clone();
v_162 = __f3.clone();
v_163 = __f4.clone();
t_164 = k_strata_kernel_agents_setting_capability_57ddfc6d(v_160);
{ let __nm_s = t_164;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_177 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k57cadc5a();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_165 = __f0;
t_166 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(a1.clone())) };
t_167 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(v_165.clone())) };
t_168 = k_std_set_singleton_448112f6(t_167);
t_169 = k_strata_kernel_rules_holds_any_eacfda35_u(a0, t_166, t_168);
t_170 = ((t_169) ^ (1u8));
if (t_170) != 0 {
t_171 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k25f7ad6a();
t_172 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_ka367c1a0();
t_173 = __nm_cat(t_172, &*{v_165});
t_174 = __nm_cat(a1.f_0, &*{t_173});
t_175 = __nm_cat(t_171, &*{t_174});
r_176 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_175)) };
} else {
r_176 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k57cadc5a();
}
r_177 = r_176;
}
_ => {
__nm_trap();
}
}
}
r_266 = r_177;
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_178 = __f0.clone();
v_179 = __f1.clone();
v_180 = __f2.clone();
t_181 = a0.f_5.f_12.clone();
{ let __nm_s = t_181;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_184 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_kde461244();
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_182 = __f0;
t_183 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
r_184 = k_std_map_get_086d788b_u(t_183, v_182, v_178.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_184;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_113152d7::C0 => {
t_185 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k25f7ad6a();
t_186 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_ka176b15e();
t_187 = __nm_cat(t_186, &*{v_178.f_0});
t_188 = __nm_cat(a1.f_0, &*{t_187});
t_189 = __nm_cat(t_185, &*{t_188});
r_199 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_189)) };
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
v_190 = __f0;
t_191 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(a1.clone())) };
t_192 = k_strata_kernel_agents_may_invoke_d72525f1_u(a0, t_191, v_190);
if (t_192) != 0 {
r_198 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k57cadc5a();
} else {
t_193 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k25f7ad6a();
t_194 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_ka176b15e();
t_195 = __nm_cat(t_194, &*{v_178.f_0});
t_196 = __nm_cat(a1.f_0, &*{t_195});
t_197 = __nm_cat(t_193, &*{t_196});
r_198 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_197)) };
}
r_199 = r_198;
}
_ => {
__nm_trap();
}
}
}
r_266 = r_199;
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_200 = __f0.clone();
t_201 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k25f7ad6a();
t_202 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k6a007975();
t_203 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_204 = __nm_cat(t_202, &*{t_203});
t_205 = __nm_cat(a1.f_0, &*{t_204});
t_206 = __nm_cat(t_201, &*{t_205});
r_266 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_206)) };
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_207 = __f0.clone();
t_208 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k25f7ad6a();
t_209 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k6a007975();
t_210 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_211 = __nm_cat(t_209, &*{t_210});
t_212 = __nm_cat(a1.f_0, &*{t_211});
t_213 = __nm_cat(t_208, &*{t_212});
r_266 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_213)) };
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_214 = __f0.clone();
v_215 = __f1.clone();
t_216 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k25f7ad6a();
t_217 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k6a007975();
t_218 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_219 = __nm_cat(t_217, &*{t_218});
t_220 = __nm_cat(a1.f_0, &*{t_219});
t_221 = __nm_cat(t_216, &*{t_220});
r_266 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_221)) };
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_222 = __f0.clone();
v_223 = __f1.clone();
t_224 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k25f7ad6a();
t_225 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k6a007975();
t_226 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_227 = __nm_cat(t_225, &*{t_226});
t_228 = __nm_cat(a1.f_0, &*{t_227});
t_229 = __nm_cat(t_224, &*{t_228});
r_266 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_229)) };
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_230 = __f0.clone();
v_231 = __f1.clone();
t_232 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k25f7ad6a();
t_233 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k6a007975();
t_234 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_235 = __nm_cat(t_233, &*{t_234});
t_236 = __nm_cat(a1.f_0, &*{t_235});
t_237 = __nm_cat(t_232, &*{t_236});
r_266 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_237)) };
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_238 = __f0.clone();
v_239 = __f1.clone();
v_240 = __f2.clone();
t_241 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k25f7ad6a();
t_242 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k6a007975();
t_243 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_244 = __nm_cat(t_242, &*{t_243});
t_245 = __nm_cat(a1.f_0, &*{t_244});
t_246 = __nm_cat(t_241, &*{t_245});
r_266 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_246)) };
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_247 = __f0.clone();
v_248 = __f1.clone();
v_249 = __f2.clone();
v_250 = __f3.clone();
t_251 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k25f7ad6a();
t_252 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k6a007975();
t_253 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_254 = __nm_cat(t_252, &*{t_253});
t_255 = __nm_cat(a1.f_0, &*{t_254});
t_256 = __nm_cat(t_251, &*{t_255});
r_266 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_256)) };
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_257 = __f0.clone();
v_258 = __f1.clone();
v_259 = __f2.clone();
t_260 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k25f7ad6a();
t_261 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k6a007975();
t_262 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_263 = __nm_cat(t_261, &*{t_262});
t_264 = __nm_cat(a1.f_0, &*{t_263});
t_265 = __nm_cat(t_260, &*{t_264});
r_266 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_265)) };
}
_ => {
__nm_trap();
}
}
}
return r_266;
}

fn k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k0dc40a06__nm_init() -> Arc<String> {
return Arc::new(String::from(" does not allow creating a record of "));
}

pub fn k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k0dc40a06() -> Arc<String> { __nm_konst(477463950672905296u64, "k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k0dc40a06", k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k0dc40a06__nm_init) }

fn k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k1ae9f5fc__nm_init() -> Arc<String> {
return Arc::new(String::from(" does not allow updating a record of "));
}

pub fn k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k1ae9f5fc() -> Arc<String> { __nm_konst(5810755053474475781u64, "k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k1ae9f5fc", k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k1ae9f5fc__nm_init) }

fn k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k25f7ad6a__nm_init() -> Arc<String> {
return Arc::new(String::from("the ceiling of "));
}

pub fn k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k25f7ad6a() -> Arc<String> { __nm_konst(9247888000846743396u64, "k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k25f7ad6a", k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k25f7ad6a__nm_init) }

fn k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k28518b35__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C2) };
}

pub fn k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k28518b35() -> Tstrata_types_Action { __nm_konst(12008120670938003014u64, "k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k28518b35", k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k28518b35__nm_init) }

fn k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k57cadc5a__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k57cadc5a() -> Tstd_Option_ac72a09a { __nm_konst(13950427114184508414u64, "k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k57cadc5a", k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k57cadc5a__nm_init) }

fn k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k68769a48__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C3) };
}

pub fn k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k68769a48() -> Tstrata_types_Action { __nm_konst(11101500128973612793u64, "k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k68769a48", k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k68769a48__nm_init) }

fn k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k6a007975__nm_init() -> Arc<String> {
return Arc::new(String::from(" allows no "));
}

pub fn k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k6a007975() -> Arc<String> { __nm_konst(1931739379503611827u64, "k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k6a007975", k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k6a007975__nm_init) }

fn k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k9db3e286__nm_init() -> Arc<String> {
return Arc::new(String::from(" does not allow deleting a record of "));
}

pub fn k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k9db3e286() -> Arc<String> { __nm_konst(4844879349769354557u64, "k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k9db3e286", k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k9db3e286__nm_init) }

fn k_strata_kernel_agents_ceiling_problem_3b7f6427_u_ka176b15e__nm_init() -> Arc<String> {
return Arc::new(String::from(" does not allow invoking operation "));
}

pub fn k_strata_kernel_agents_ceiling_problem_3b7f6427_u_ka176b15e() -> Arc<String> { __nm_konst(926285837796932307u64, "k_strata_kernel_agents_ceiling_problem_3b7f6427_u_ka176b15e", k_strata_kernel_agents_ceiling_problem_3b7f6427_u_ka176b15e__nm_init) }

fn k_strata_kernel_agents_ceiling_problem_3b7f6427_u_ka367c1a0__nm_init() -> Arc<String> {
return Arc::new(String::from(" does not hold the capability "));
}

pub fn k_strata_kernel_agents_ceiling_problem_3b7f6427_u_ka367c1a0() -> Arc<String> { __nm_konst(12522408072792727972u64, "k_strata_kernel_agents_ceiling_problem_3b7f6427_u_ka367c1a0", k_strata_kernel_agents_ceiling_problem_3b7f6427_u_ka367c1a0__nm_init) }

fn k_strata_kernel_agents_ceiling_problem_3b7f6427_u_kbdd7065c__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C1) };
}

pub fn k_strata_kernel_agents_ceiling_problem_3b7f6427_u_kbdd7065c() -> Tstrata_types_Action { __nm_konst(12406251212606144166u64, "k_strata_kernel_agents_ceiling_problem_3b7f6427_u_kbdd7065c", k_strata_kernel_agents_ceiling_problem_3b7f6427_u_kbdd7065c__nm_init) }

fn k_strata_kernel_agents_ceiling_problem_3b7f6427_u_kde461244__nm_init() -> Tstd_Option_113152d7 {
return Tstd_Option_113152d7 { v: Arc::new(__nm_Tstd_Option_113152d7::C0) };
}

pub fn k_strata_kernel_agents_ceiling_problem_3b7f6427_u_kde461244() -> Tstd_Option_113152d7 { __nm_konst(4217541248022376700u64, "k_strata_kernel_agents_ceiling_problem_3b7f6427_u_kde461244", k_strata_kernel_agents_ceiling_problem_3b7f6427_u_kde461244__nm_init) }

pub fn k_strata_kernel_agents_gate_3956e953_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_AgentCall, mut a3: Tstrata_types_Intent) -> Tstrata_types_Result_43d5a869 {
let mut t_0: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_6: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_10: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_11: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_12: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_13: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_15: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_27: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_28: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_29: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_30: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_31: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_32: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: u64 = 0u64;
let mut t_35: u64 = 0u64;
let mut v_37: Arc<String> = Arc::new(String::new());
let mut r_38: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_41: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_42: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut t_43: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut t_44: u8 = 0u8;
let mut t_45: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_56: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_57: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_58: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_59: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut t_60: u8 = 0u8;
let mut t_61: Tstd_Option_78041ebc = Tstd_Option_78041ebc::__nm_zero();
let mut t_62: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_66: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut t_67: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_68: Tstrata_kernel_agents_Gate = Tstrata_kernel_agents_Gate::__nm_zero();
let mut r_69: Tstrata_types_Result_43d5a869 = Tstrata_types_Result_43d5a869::__nm_zero();
let mut r_70: Tstrata_types_Result_43d5a869 = Tstrata_types_Result_43d5a869::__nm_zero();
let mut v_71: Arc<String> = Arc::new(String::new());
let mut t_72: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_75: Tstrata_types_Result_43d5a869 = Tstrata_types_Result_43d5a869::__nm_zero();
let mut v_76: Arc<String> = Arc::new(String::new());
let mut t_77: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_80: Tstrata_types_Result_43d5a869 = Tstrata_types_Result_43d5a869::__nm_zero();
let mut r_81: Tstrata_types_Result_43d5a869 = Tstrata_types_Result_43d5a869::__nm_zero();
let mut v_82: Arc<String> = Arc::new(String::new());
let mut t_83: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_91: Tstrata_types_Result_43d5a869 = Tstrata_types_Result_43d5a869::__nm_zero();
let mut v_92: Arc<String> = Arc::new(String::new());
let mut t_93: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_103: Tstrata_types_Result_43d5a869 = Tstrata_types_Result_43d5a869::__nm_zero();
let mut r_104: Tstrata_types_Result_43d5a869 = Tstrata_types_Result_43d5a869::__nm_zero();
let mut r_105: Tstrata_types_Result_43d5a869 = Tstrata_types_Result_43d5a869::__nm_zero();
{ let __nm_s = a1.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
t_0 = k_strata_kernel_agents_gate_3956e953_u_k44b1cee6();
t_1 = k_strata_kernel_agents_gate_3956e953_u_k9c0bd87d();
t_2 = k_strata_kernel_agents_gate_3956e953_u_kc409b8be();
t_3 = k_strata_kernel_agents_gate_3956e953_u_k5de0ebe2();
t_4 = k_strata_kernel_agents_refuse_765ed80c_u(t_0, t_1, t_2, t_3);
r_105 = Tstrata_types_Result_43d5a869 { v: Arc::new(__nm_Tstrata_types_Result_43d5a869::C1(t_4)) };
}
__nm_Tstrata_types_Principal::C1 => {
t_5 = k_strata_kernel_agents_gate_3956e953_u_k44b1cee6();
t_6 = k_strata_kernel_agents_gate_3956e953_u_k9c0bd87d();
t_7 = k_strata_kernel_agents_gate_3956e953_u_kc409b8be();
t_8 = k_strata_kernel_agents_gate_3956e953_u_k5de0ebe2();
t_9 = k_strata_kernel_agents_refuse_765ed80c_u(t_5, t_6, t_7, t_8);
r_105 = Tstrata_types_Result_43d5a869 { v: Arc::new(__nm_Tstrata_types_Result_43d5a869::C1(t_9)) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_10 = __f0.clone();
x_11 = a2.f_0;
x_12 = a2.f_1;
t_13 = k_strata_kernel_agents_agent_named_60dd6bb0(x_11.clone());
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_14 = k_strata_kernel_agents_gate_3956e953_u_k44b1cee6();
t_15 = k_strata_kernel_agents_gate_3956e953_u_k9c0bd87d();
t_16 = k_strata_kernel_agents_gate_3956e953_u_k45e251c6();
t_17 = k_strata_kernel_agents_gate_3956e953_u_k8ad09786();
t_18 = __nm_cat(x_11.f_0, &*{t_17});
t_19 = k_strata_kernel_agents_refuse_765ed80c_u(t_14, t_15, t_16, t_18);
r_104 = Tstrata_types_Result_43d5a869 { v: Arc::new(__nm_Tstrata_types_Result_43d5a869::C1(t_19)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_20 = __f0;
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
x_29 = k_strata_kernel_agents_admin_powers_9aa32daf_u(a0.f_6.clone(), a0.f_5.clone(), x_11.clone());
t_30 = k_std_set_elements_d9bfcab4(x_29);
t_31 = k_strata_kernel_agents_gate_3956e953_u_k8a43ee64();
t_32 = t_31;
t_34 = 0u64;
t_35 = (t_30.len() as u64);
'l_L_36: loop {
__nm_tick("strata.kernel.agents.gate");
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
v_37 = __f0.clone();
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
t_39 = k_strata_kernel_agents_gate_3956e953_u_kb05a9b58();
t_40 = Tstrata_types_Check { f_0: t_39, f_1: 1u8, f_2: x_11.f_0.clone() };
x_41 = { let mut __t = x_27; let __v = t_40; __nm_push("strata.kernel.agents.gate", &mut __t, __v); __t };
x_42 = k_strata_kernel_agents_policy_of_ae46c8a6_u(a0.clone(), a3.clone());
t_43 = k_strata_kernel_agents_gate_3956e953_u_k829ae7e3();
t_44 = k_strata_types_AgentPolicy_eq_8cc71127_u(x_42.clone(), t_43);
if (t_44) != 0 {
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
t_53 = k_strata_kernel_agents_gate_3956e953_u_kbd23e159();
t_54 = k_strata_kernel_debug_types_AgentPolicy_52f85771(x_42.clone());
t_55 = Tstrata_types_Check { f_0: t_53, f_1: 1u8, f_2: t_54 };
x_56 = { let mut __t = x_41; let __v = t_55; __nm_push("strata.kernel.agents.gate", &mut __t, __v); __t };
t_57 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u(a0.clone(), x_11, a3.clone());
{ let __nm_s = t_57;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_58 = k_strata_kernel_agents_scope_problem_e5050292_u(a0.clone(), x_12, a3.clone());
{ let __nm_s = t_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_59 = k_strata_kernel_agents_gate_3956e953_u_k5e38db63();
t_60 = k_strata_types_AgentPolicy_eq_8cc71127_u(x_42, t_59);
if (t_60) != 0 {
t_61 = k_strata_kernel_holds_change_of_433a459d(a3);
{ let __nm_s = t_61;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_78041ebc::C0 => {
t_62 = k_strata_kernel_agents_gate_3956e953_u_k3b9506a6();
t_63 = k_strata_kernel_agents_gate_3956e953_u_kbd23e159();
t_64 = k_strata_kernel_agents_gate_3956e953_u_k76aca835();
t_65 = k_strata_kernel_agents_refuse_765ed80c_u(x_56, t_62, t_63, t_64);
r_69 = Tstrata_types_Result_43d5a869 { v: Arc::new(__nm_Tstrata_types_Result_43d5a869::C1(t_65)) };
}
__nm_Tstd_Option_78041ebc::C1(__f0) => {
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
}
_ => {
__nm_trap();
}
}
}
return r_105;
}

fn k_strata_kernel_agents_gate_3956e953_u_k02d51f42__nm_init() -> Arc<String> {
return Arc::new(String::from(" names the scope "));
}

pub fn k_strata_kernel_agents_gate_3956e953_u_k02d51f42() -> Arc<String> { __nm_konst(10875224534047154496u64, "k_strata_kernel_agents_gate_3956e953_u_k02d51f42", k_strata_kernel_agents_gate_3956e953_u_k02d51f42__nm_init) }

fn k_strata_kernel_agents_gate_3956e953_u_k13e27497__nm_init() -> Arc<String> {
return Arc::new(String::from("agent:token_scope"));
}

pub fn k_strata_kernel_agents_gate_3956e953_u_k13e27497() -> Arc<String> { __nm_konst(13430762132974719787u64, "k_strata_kernel_agents_gate_3956e953_u_k13e27497", k_strata_kernel_agents_gate_3956e953_u_k13e27497__nm_init) }

fn k_strata_kernel_agents_gate_3956e953_u_k279f165a__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C36) };
}

pub fn k_strata_kernel_agents_gate_3956e953_u_k279f165a() -> Tstrata_types_ErrorKind { __nm_konst(8093096028175320299u64, "k_strata_kernel_agents_gate_3956e953_u_k279f165a", k_strata_kernel_agents_gate_3956e953_u_k279f165a__nm_init) }

fn k_strata_kernel_agents_gate_3956e953_u_k2e4fe34a__nm_init() -> Arc<String> {
return Arc::new(String::from("the agent policy of "));
}

pub fn k_strata_kernel_agents_gate_3956e953_u_k2e4fe34a() -> Arc<String> { __nm_konst(8393421304985805917u64, "k_strata_kernel_agents_gate_3956e953_u_k2e4fe34a", k_strata_kernel_agents_gate_3956e953_u_k2e4fe34a__nm_init) }

fn k_strata_kernel_agents_gate_3956e953_u_k38e22084__nm_init() -> Tstrata_types_Result_43d5a869 {
let mut t_0: Tstrata_kernel_agents_Gate = Tstrata_kernel_agents_Gate::__nm_zero();
t_0 = Tstrata_kernel_agents_Gate { v: Arc::new(__nm_Tstrata_kernel_agents_Gate::C0) };
return Tstrata_types_Result_43d5a869 { v: Arc::new(__nm_Tstrata_types_Result_43d5a869::C0(t_0)) };
}

pub fn k_strata_kernel_agents_gate_3956e953_u_k38e22084() -> Tstrata_types_Result_43d5a869 { __nm_konst(12398813718487917297u64, "k_strata_kernel_agents_gate_3956e953_u_k38e22084", k_strata_kernel_agents_gate_3956e953_u_k38e22084__nm_init) }

fn k_strata_kernel_agents_gate_3956e953_u_k3b9506a6__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C35) };
}

pub fn k_strata_kernel_agents_gate_3956e953_u_k3b9506a6() -> Tstrata_types_ErrorKind { __nm_konst(10928771194442259023u64, "k_strata_kernel_agents_gate_3956e953_u_k3b9506a6", k_strata_kernel_agents_gate_3956e953_u_k3b9506a6__nm_init) }

fn k_strata_kernel_agents_gate_3956e953_u_k3de2cccd__nm_init() -> Arc<String> {
return Arc::new(String::from(" for "));
}

pub fn k_strata_kernel_agents_gate_3956e953_u_k3de2cccd() -> Arc<String> { __nm_konst(15718323422640897384u64, "k_strata_kernel_agents_gate_3956e953_u_k3de2cccd", k_strata_kernel_agents_gate_3956e953_u_k3de2cccd__nm_init) }

fn k_strata_kernel_agents_gate_3956e953_u_k44b1cee6__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_agents_gate_3956e953_u_k44b1cee6() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(14039539457762977722u64, "k_strata_kernel_agents_gate_3956e953_u_k44b1cee6", k_strata_kernel_agents_gate_3956e953_u_k44b1cee6__nm_init) }

fn k_strata_kernel_agents_gate_3956e953_u_k45e251c6__nm_init() -> Arc<String> {
return Arc::new(String::from("agent:is_an_agent_principal"));
}

pub fn k_strata_kernel_agents_gate_3956e953_u_k45e251c6() -> Arc<String> { __nm_konst(12348967683582192914u64, "k_strata_kernel_agents_gate_3956e953_u_k45e251c6", k_strata_kernel_agents_gate_3956e953_u_k45e251c6__nm_init) }

fn k_strata_kernel_agents_gate_3956e953_u_k5de0ebe2__nm_init() -> Arc<String> {
return Arc::new(String::from("an agent acts only for a signed-in person"));
}

pub fn k_strata_kernel_agents_gate_3956e953_u_k5de0ebe2() -> Arc<String> { __nm_konst(9341459008640998836u64, "k_strata_kernel_agents_gate_3956e953_u_k5de0ebe2", k_strata_kernel_agents_gate_3956e953_u_k5de0ebe2__nm_init) }

fn k_strata_kernel_agents_gate_3956e953_u_k5e38db63__nm_init() -> Tstrata_types_AgentPolicy {
return Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C2) };
}

pub fn k_strata_kernel_agents_gate_3956e953_u_k5e38db63() -> Tstrata_types_AgentPolicy { __nm_konst(15142890345951970650u64, "k_strata_kernel_agents_gate_3956e953_u_k5e38db63", k_strata_kernel_agents_gate_3956e953_u_k5e38db63__nm_init) }

fn k_strata_kernel_agents_gate_3956e953_u_k66fb4ce0__nm_init() -> Arc<String> {
return Arc::new(String::from(" is deny"));
}

pub fn k_strata_kernel_agents_gate_3956e953_u_k66fb4ce0() -> Arc<String> { __nm_konst(6456185026681646734u64, "k_strata_kernel_agents_gate_3956e953_u_k66fb4ce0", k_strata_kernel_agents_gate_3956e953_u_k66fb4ce0__nm_init) }

fn k_strata_kernel_agents_gate_3956e953_u_k76aca835__nm_init() -> Arc<String> {
return Arc::new(String::from("this call cannot be held for approval"));
}

pub fn k_strata_kernel_agents_gate_3956e953_u_k76aca835() -> Arc<String> { __nm_konst(10102320381924359741u64, "k_strata_kernel_agents_gate_3956e953_u_k76aca835", k_strata_kernel_agents_gate_3956e953_u_k76aca835__nm_init) }

fn k_strata_kernel_agents_gate_3956e953_u_k824872cf__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is no record scope"));
}

pub fn k_strata_kernel_agents_gate_3956e953_u_k824872cf() -> Arc<String> { __nm_konst(10479094000012049191u64, "k_strata_kernel_agents_gate_3956e953_u_k824872cf", k_strata_kernel_agents_gate_3956e953_u_k824872cf__nm_init) }

fn k_strata_kernel_agents_gate_3956e953_u_k829ae7e3__nm_init() -> Tstrata_types_AgentPolicy {
return Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) };
}

pub fn k_strata_kernel_agents_gate_3956e953_u_k829ae7e3() -> Tstrata_types_AgentPolicy { __nm_konst(17743259583947297744u64, "k_strata_kernel_agents_gate_3956e953_u_k829ae7e3", k_strata_kernel_agents_gate_3956e953_u_k829ae7e3__nm_init) }

fn k_strata_kernel_agents_gate_3956e953_u_k8a43ee64__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_agents_gate_3956e953_u_k8a43ee64() -> Tstd_Option_ac72a09a { __nm_konst(3477648796450068362u64, "k_strata_kernel_agents_gate_3956e953_u_k8a43ee64", k_strata_kernel_agents_gate_3956e953_u_k8a43ee64__nm_init) }

fn k_strata_kernel_agents_gate_3956e953_u_k8ad09786__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not an agent principal id"));
}

pub fn k_strata_kernel_agents_gate_3956e953_u_k8ad09786() -> Arc<String> { __nm_konst(17437555496208623110u64, "k_strata_kernel_agents_gate_3956e953_u_k8ad09786", k_strata_kernel_agents_gate_3956e953_u_k8ad09786__nm_init) }

fn k_strata_kernel_agents_gate_3956e953_u_k97120c42__nm_init() -> Arc<String> {
return Arc::new(String::from("agent:acts_for"));
}

pub fn k_strata_kernel_agents_gate_3956e953_u_k97120c42() -> Arc<String> { __nm_konst(2828590714696612882u64, "k_strata_kernel_agents_gate_3956e953_u_k97120c42", k_strata_kernel_agents_gate_3956e953_u_k97120c42__nm_init) }

fn k_strata_kernel_agents_gate_3956e953_u_k9c0bd87d__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C34) };
}

pub fn k_strata_kernel_agents_gate_3956e953_u_k9c0bd87d() -> Tstrata_types_ErrorKind { __nm_konst(9861575048023642214u64, "k_strata_kernel_agents_gate_3956e953_u_k9c0bd87d", k_strata_kernel_agents_gate_3956e953_u_k9c0bd87d__nm_init) }

fn k_strata_kernel_agents_gate_3956e953_u_ka369a1c5__nm_init() -> Arc<String> {
return Arc::new(String::from("the agent "));
}

pub fn k_strata_kernel_agents_gate_3956e953_u_ka369a1c5() -> Arc<String> { __nm_konst(11954337108233170888u64, "k_strata_kernel_agents_gate_3956e953_u_ka369a1c5", k_strata_kernel_agents_gate_3956e953_u_ka369a1c5__nm_init) }

fn k_strata_kernel_agents_gate_3956e953_u_kb05a9b58__nm_init() -> Arc<String> {
return Arc::new(String::from("agent:no_admin_power"));
}

pub fn k_strata_kernel_agents_gate_3956e953_u_kb05a9b58() -> Arc<String> { __nm_konst(1814990836210843211u64, "k_strata_kernel_agents_gate_3956e953_u_kb05a9b58", k_strata_kernel_agents_gate_3956e953_u_kb05a9b58__nm_init) }

fn k_strata_kernel_agents_gate_3956e953_u_kbd23e159__nm_init() -> Arc<String> {
return Arc::new(String::from("agent:policy"));
}

pub fn k_strata_kernel_agents_gate_3956e953_u_kbd23e159() -> Arc<String> { __nm_konst(5521988400009370553u64, "k_strata_kernel_agents_gate_3956e953_u_kbd23e159", k_strata_kernel_agents_gate_3956e953_u_kbd23e159__nm_init) }

fn k_strata_kernel_agents_gate_3956e953_u_kbd5b5d1f__nm_init() -> Arc<String> {
return Arc::new(String::from("the token of "));
}

pub fn k_strata_kernel_agents_gate_3956e953_u_kbd5b5d1f() -> Arc<String> { __nm_konst(983228976554084197u64, "k_strata_kernel_agents_gate_3956e953_u_kbd5b5d1f", k_strata_kernel_agents_gate_3956e953_u_kbd5b5d1f__nm_init) }

fn k_strata_kernel_agents_gate_3956e953_u_kc409b8be__nm_init() -> Arc<String> {
return Arc::new(String::from("agent:acts_for_a_person"));
}

pub fn k_strata_kernel_agents_gate_3956e953_u_kc409b8be() -> Arc<String> { __nm_konst(14465769980864205244u64, "k_strata_kernel_agents_gate_3956e953_u_kc409b8be", k_strata_kernel_agents_gate_3956e953_u_kc409b8be__nm_init) }

fn k_strata_kernel_agents_gate_3956e953_u_kd013c399__nm_init() -> Arc<String> {
return Arc::new(String::from("agent:no_admin_scope"));
}

pub fn k_strata_kernel_agents_gate_3956e953_u_kd013c399() -> Arc<String> { __nm_konst(11527759533011894976u64, "k_strata_kernel_agents_gate_3956e953_u_kd013c399", k_strata_kernel_agents_gate_3956e953_u_kd013c399__nm_init) }

fn k_strata_kernel_agents_gate_3956e953_u_kd0bdd7e5__nm_init() -> Arc<String> {
return Arc::new(String::from("agent:ceiling"));
}

pub fn k_strata_kernel_agents_gate_3956e953_u_kd0bdd7e5() -> Arc<String> { __nm_konst(16626630199580815744u64, "k_strata_kernel_agents_gate_3956e953_u_kd0bdd7e5", k_strata_kernel_agents_gate_3956e953_u_kd0bdd7e5__nm_init) }

fn k_strata_kernel_agents_gate_3956e953_u_kfdefd156__nm_init() -> Arc<String> {
return Arc::new(String::from(" holds an administration power: "));
}

pub fn k_strata_kernel_agents_gate_3956e953_u_kfdefd156() -> Arc<String> { __nm_konst(15301354800252181919u64, "k_strata_kernel_agents_gate_3956e953_u_kfdefd156", k_strata_kernel_agents_gate_3956e953_u_kfdefd156__nm_init) }

pub fn k_strata_kernel_agents_policy_of_ae46c8a6_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Intent) -> Tstrata_types_AgentPolicy {
let mut v_0: Arc<String> = Arc::new(String::new());
let mut v_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_2: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_3: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_4: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut v_5: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_6: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_7: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_8: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_11: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_12: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_13: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_14: Arc<String> = Arc::new(String::new());
let mut v_15: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_16: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_17: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_18: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_19: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_20: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_21: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_23: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_24: Arc<String> = Arc::new(String::new());
let mut v_25: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_26: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_27: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_31: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_32: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_33: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_34: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_35: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_36: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_37: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_38: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_39: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_40: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_41: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut v_42: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_43: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_44: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_45: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_46: u64 = 0u64;
let mut v_47: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_48: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_49: Arc<String> = Arc::new(String::new());
let mut t_50: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut v_51: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_52: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut t_53: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut v_54: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_55: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut r_56: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut r_57: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut r_58: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
let mut v_59: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut v_60: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut v_61: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_62: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_63: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_64: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_65: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_66: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_67: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_68: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_69: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_70: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_71: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_72: u64 = 0u64;
let mut v_73: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_74: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_75: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_76: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_77: Tstrata_types_AgentPolicy = Tstrata_types_AgentPolicy::__nm_zero();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_77 = k_strata_kernel_agents_policy_of_ae46c8a6_u_ke58d7a4a();
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_2 = __f0;
v_3 = __f1;
v_4 = __f2;
r_77 = k_strata_kernel_agents_policy_of_ae46c8a6_u_ke58d7a4a();
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_5 = __f0;
v_6 = __f1;
r_77 = k_strata_kernel_agents_policy_of_ae46c8a6_u_ke58d7a4a();
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_7 = __f0;
v_8 = __f1;
v_9 = __f2;
v_10 = __f3;
r_77 = k_strata_kernel_agents_policy_of_ae46c8a6_u_ke58d7a4a();
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_11 = __f0;
v_12 = __f1;
r_77 = k_strata_kernel_agents_policy_of_ae46c8a6_u_ke58d7a4a();
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_13 = __f0;
v_14 = __f1;
r_77 = k_strata_kernel_agents_policy_of_ae46c8a6_u_ke58d7a4a();
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_15 = __f0;
v_16 = __f1;
r_77 = k_strata_kernel_agents_policy_of_ae46c8a6_u_ke58d7a4a();
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_17 = __f0;
v_18 = __f1;
r_77 = k_strata_kernel_agents_policy_of_ae46c8a6_u_ke58d7a4a();
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_19 = __f0;
v_20 = __f1;
r_77 = k_strata_kernel_agents_policy_of_ae46c8a6_u_ke58d7a4a();
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_21 = __f0;
v_22 = __f1;
r_77 = k_strata_kernel_agents_policy_of_ae46c8a6_u_ke58d7a4a();
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_23 = __f0;
v_24 = __f1;
v_25 = __f2;
r_77 = k_strata_kernel_agents_policy_of_ae46c8a6_u_ke58d7a4a();
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_26 = __f0;
r_77 = k_strata_kernel_agents_policy_of_ae46c8a6_u_ke58d7a4a();
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_27 = __f0;
r_77 = k_strata_kernel_agents_policy_of_ae46c8a6_u_ke58d7a4a();
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_28 = __f0;
v_29 = __f1;
r_77 = k_strata_kernel_agents_policy_of_ae46c8a6_u_kf519fd1d();
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_30 = __f0;
v_31 = __f1;
v_32 = __f2;
v_33 = __f3;
r_77 = k_strata_kernel_agents_policy_of_ae46c8a6_u_kf519fd1d();
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_34 = __f0;
v_35 = __f1;
v_36 = __f2;
r_77 = k_strata_kernel_agents_policy_of_ae46c8a6_u_kf519fd1d();
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_37 = __f0;
v_38 = __f1;
v_39 = __f2;
v_40 = __f3;
v_41 = __f4;
r_77 = k_strata_kernel_agents_policy_of_ae46c8a6_u_ke58d7a4a();
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_42 = __f0;
v_43 = __f1;
v_44 = __f2;
v_45 = __f3;
v_46 = __f4;
r_77 = k_strata_kernel_agents_policy_of_ae46c8a6_u_k4ca53f83();
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_47 = __f0;
v_48 = __f1;
v_49 = __f2;
t_50 = a0.f_5.f_12;
{ let __nm_s = t_50;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_58 = k_strata_kernel_agents_policy_of_ae46c8a6_u_ke58d7a4a();
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_51 = __f0;
t_52 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
t_53 = k_std_map_get_086d788b_u(t_52, v_51, v_47);
{ let __nm_s = t_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_113152d7::C0 => {
r_57 = k_strata_kernel_agents_policy_of_ae46c8a6_u_ke58d7a4a();
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
v_54 = __f0;
{ let __nm_s = v_54.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2a84d40::C0 => {
r_56 = k_strata_kernel_agents_policy_of_ae46c8a6_u_ke58d7a4a();
}
__nm_Tstd_Option_f2a84d40::C1(__f0) => {
v_55 = __f0;
r_56 = v_55;
}
_ => {
__nm_trap();
}
}
}
r_57 = r_56;
}
_ => {
__nm_trap();
}
}
}
r_58 = r_57;
}
_ => {
__nm_trap();
}
}
}
r_77 = r_58;
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_59 = __f0;
r_77 = k_strata_kernel_agents_policy_of_ae46c8a6_u_ke58d7a4a();
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_60 = __f0;
r_77 = k_strata_kernel_agents_policy_of_ae46c8a6_u_ke58d7a4a();
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_61 = __f0;
v_62 = __f1;
r_77 = k_strata_kernel_agents_policy_of_ae46c8a6_u_ke58d7a4a();
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_63 = __f0;
v_64 = __f1;
r_77 = k_strata_kernel_agents_policy_of_ae46c8a6_u_ke58d7a4a();
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_65 = __f0;
v_66 = __f1;
r_77 = k_strata_kernel_agents_policy_of_ae46c8a6_u_ke58d7a4a();
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_67 = __f0;
v_68 = __f1;
v_69 = __f2;
r_77 = k_strata_kernel_agents_policy_of_ae46c8a6_u_ke58d7a4a();
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_70 = __f0;
v_71 = __f1;
v_72 = __f2;
v_73 = __f3;
r_77 = k_strata_kernel_agents_policy_of_ae46c8a6_u_ke58d7a4a();
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_74 = __f0;
v_75 = __f1;
v_76 = __f2;
r_77 = k_strata_kernel_agents_policy_of_ae46c8a6_u_ke58d7a4a();
}
_ => {
__nm_trap();
}
}
}
return r_77;
}

fn k_strata_kernel_agents_policy_of_ae46c8a6_u_k4ca53f83__nm_init() -> Tstrata_types_AgentPolicy {
return Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C2) };
}

pub fn k_strata_kernel_agents_policy_of_ae46c8a6_u_k4ca53f83() -> Tstrata_types_AgentPolicy { __nm_konst(14977777804899763486u64, "k_strata_kernel_agents_policy_of_ae46c8a6_u_k4ca53f83", k_strata_kernel_agents_policy_of_ae46c8a6_u_k4ca53f83__nm_init) }

fn k_strata_kernel_agents_policy_of_ae46c8a6_u_ke58d7a4a__nm_init() -> Tstrata_types_AgentPolicy {
return Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) };
}

pub fn k_strata_kernel_agents_policy_of_ae46c8a6_u_ke58d7a4a() -> Tstrata_types_AgentPolicy { __nm_konst(18269364026289663136u64, "k_strata_kernel_agents_policy_of_ae46c8a6_u_ke58d7a4a", k_strata_kernel_agents_policy_of_ae46c8a6_u_ke58d7a4a__nm_init) }

fn k_strata_kernel_agents_policy_of_ae46c8a6_u_kf519fd1d__nm_init() -> Tstrata_types_AgentPolicy {
return Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C0) };
}

pub fn k_strata_kernel_agents_policy_of_ae46c8a6_u_kf519fd1d() -> Tstrata_types_AgentPolicy { __nm_konst(7530923444220003031u64, "k_strata_kernel_agents_policy_of_ae46c8a6_u_kf519fd1d", k_strata_kernel_agents_policy_of_ae46c8a6_u_kf519fd1d__nm_init) }

pub fn k_strata_kernel_agents_refuse_765ed80c_u(mut a0: Arc<Vec<Tstrata_types_Check>>, mut a1: Tstrata_types_ErrorKind, mut a2: Arc<String>, mut a3: Arc<String>) -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_intent_DomainError_new_996df661_u(a1, a3.clone());
t_1 = k_strata_kernel_agents_refuse_765ed80c_u_k893a4389();
t_2 = k_strata_kernel_intent_Check_fail_a37ca752_u(a2, a3);
t_3 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.agents.refuse", &mut __t, __v); __t };
t_4 = k_std_array_concat_a022c4f7_u(a0, t_3);
return k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_0, t_4);
}

fn k_strata_kernel_agents_refuse_765ed80c_u_k893a4389__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_agents_refuse_765ed80c_u_k893a4389() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(303966595148694017u64, "k_strata_kernel_agents_refuse_765ed80c_u_k893a4389", k_strata_kernel_agents_refuse_765ed80c_u_k893a4389__nm_init) }

pub fn k_strata_kernel_agents_scope_covers_d271e7a8_u(mut a0: Arc<Vec<Arc<String>>>, mut a1: Arc<String>, mut a2: Tstd_Option_e247e6e2) -> u8 {
let mut t_27: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
t_27 = { let __c0 = a1; let __c1 = a2; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_agents_scope_covers_d271e7a8_u_l_0(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
return k_std_array_any_2cbde623_u(t_27, a0);
}

fn k_strata_kernel_agents_scope_covers_d271e7a8_u_k20317325__nm_init() -> Arc<String> {
return Arc::new(String::from("*"));
}

pub fn k_strata_kernel_agents_scope_covers_d271e7a8_u_k20317325() -> Arc<String> { __nm_konst(442588660478288494u64, "k_strata_kernel_agents_scope_covers_d271e7a8_u_k20317325", k_strata_kernel_agents_scope_covers_d271e7a8_u_k20317325__nm_init) }

fn k_strata_kernel_agents_scope_covers_d271e7a8_u_k41853312__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_kernel_agents_scope_covers_d271e7a8_u_k41853312() -> Arc<String> { __nm_konst(12936146810903121349u64, "k_strata_kernel_agents_scope_covers_d271e7a8_u_k41853312", k_strata_kernel_agents_scope_covers_d271e7a8_u_k41853312__nm_init) }

pub fn k_strata_kernel_agents_scope_covers_d271e7a8_u_l_0(mut cp_18: Arc<String>, mut cp_22: Tstd_Option_e247e6e2, mut a0: Arc<String>) -> u8 {
let mut t_1: Arc<String> = Arc::new(String::new());
let mut x_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: u64 = 0u64;
let mut x_8: Arc<String> = Arc::new(String::new());
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u64 = 0u64;
let mut x_17: Arc<String> = Arc::new(String::new());
let mut t_19: u8 = 0u8;
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: u8 = 0u8;
let mut v_23: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut r_26: u8 = 0u8;
t_1 = k_strata_kernel_agents_scope_covers_d271e7a8_u_k41853312();
x_2 = k_std_str_find_f01bda8b_u(a0.clone(), t_1);
t_3 = Big::S(0i64);
t_4 = __nm_blt(x_2.clone(), t_3);
if (t_4) != 0 {
r_26 = 0u8;
} else {
t_5 = Big::S(0i64);
t_6 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(x_2.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), t_5.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), t_5.clone()), x_2.clone())))))))) != 0 {
__nm_fail("strata.kernel.agents.scope_covers", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_7 = (((__nm_btos(t_5.clone())) as u64)).wrapping_add(((__nm_btos(x_2.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_5.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_7)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.agents.scope_covers", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_8 = __nm_sslice(&*{a0.clone()}, ((__nm_btos(t_5)) as u64), ((__nm_btos(x_2.clone())) as u64));
t_9 = Big::S(1i64);
t_10 = __nm_badd(x_2.clone(), t_9);
t_11 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_12 = __nm_bsub(t_11, x_2);
t_13 = Big::S(1i64);
t_14 = __nm_bsub(t_12, t_13);
t_15 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_10.clone(), Big::S(0i64))) | (((__nm_blt(t_14.clone(), Big::S(0i64))) | (((__nm_blt(t_15.clone(), t_10.clone())) | (__nm_blt(__nm_bsub(t_15.clone(), t_10.clone()), t_14.clone())))))))) != 0 {
__nm_fail("strata.kernel.agents.scope_covers", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_16 = (((__nm_btos(t_10.clone())) as u64)).wrapping_add(((__nm_btos(t_14.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_10.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_16)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.agents.scope_covers", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_17 = __nm_sslice(&*{a0}, ((__nm_btos(t_10)) as u64), ((__nm_btos(t_14)) as u64));
t_19 = __nm_seq(&*{x_8}, &*{cp_18});
t_20 = k_strata_kernel_agents_scope_covers_d271e7a8_u_k20317325();
t_21 = __nm_seq(&*{x_17.clone()}, &*{t_20});
{ let __nm_s = cp_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_24 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_23 = __f0;
r_24 = __nm_seq(&*{x_17}, &*{v_23.f_0});
}
_ => {
__nm_trap();
}
}
}
t_25 = ((t_21) | (r_24));
r_26 = ((t_19) & (t_25));
}
return r_26;
}

pub fn k_strata_kernel_agents_scope_problem_e5050292_u(mut a0: Tstrata_types_TenantState, mut a1: Arc<Vec<Arc<String>>>, mut a2: Tstrata_types_Intent) -> Tstd_Option_ac72a09a {
let mut v_0: Arc<String> = Arc::new(String::new());
let mut v_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_2: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_3: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_4: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut v_5: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_6: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_7: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_8: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_11: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_12: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_13: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_14: Arc<String> = Arc::new(String::new());
let mut v_15: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_16: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_17: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_18: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_19: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_20: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_21: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_23: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_24: Arc<String> = Arc::new(String::new());
let mut v_25: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_26: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_27: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_32: u8 = 0u8;
let mut t_33: u8 = 0u8;
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut r_38: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_39: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_40: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_41: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_42: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_45: u8 = 0u8;
let mut t_46: u8 = 0u8;
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut r_51: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_52: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_53: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_54: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_57: u8 = 0u8;
let mut t_58: u8 = 0u8;
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut r_63: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_64: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_65: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_66: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_67: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_68: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut v_69: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_70: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_71: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_72: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_73: u64 = 0u64;
let mut t_74: u8 = 0u8;
let mut t_75: u8 = 0u8;
let mut r_76: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_77: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_78: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_79: Arc<String> = Arc::new(String::new());
let mut t_80: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut v_81: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_82: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut r_83: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut v_84: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_85: Tstrata_types_TenantOperationSubject = Tstrata_types_TenantOperationSubject::__nm_zero();
let mut r_86: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_87: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_88: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_91: u8 = 0u8;
let mut t_92: u8 = 0u8;
let mut r_93: u8 = 0u8;
let mut x_94: u8 = 0u8;
let mut t_95: u8 = 0u8;
let mut r_96: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_97: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut v_98: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut v_99: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_100: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_101: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_102: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_103: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_104: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_105: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_106: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_107: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_108: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_109: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_110: u64 = 0u64;
let mut v_111: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_112: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_113: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_114: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_115: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_115 = k_strata_kernel_agents_scope_problem_e5050292_u_k0562ca92();
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_2 = __f0;
v_3 = __f1;
v_4 = __f2;
r_115 = k_strata_kernel_agents_scope_problem_e5050292_u_k0562ca92();
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_5 = __f0;
v_6 = __f1;
r_115 = k_strata_kernel_agents_scope_problem_e5050292_u_k0562ca92();
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_7 = __f0;
v_8 = __f1;
v_9 = __f2;
v_10 = __f3;
r_115 = k_strata_kernel_agents_scope_problem_e5050292_u_k0562ca92();
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_11 = __f0;
v_12 = __f1;
r_115 = k_strata_kernel_agents_scope_problem_e5050292_u_k0562ca92();
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_13 = __f0;
v_14 = __f1;
r_115 = k_strata_kernel_agents_scope_problem_e5050292_u_k0562ca92();
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_15 = __f0;
v_16 = __f1;
r_115 = k_strata_kernel_agents_scope_problem_e5050292_u_k0562ca92();
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_17 = __f0;
v_18 = __f1;
r_115 = k_strata_kernel_agents_scope_problem_e5050292_u_k0562ca92();
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_19 = __f0;
v_20 = __f1;
r_115 = k_strata_kernel_agents_scope_problem_e5050292_u_k0562ca92();
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_21 = __f0;
v_22 = __f1;
r_115 = k_strata_kernel_agents_scope_problem_e5050292_u_k0562ca92();
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_23 = __f0;
v_24 = __f1;
v_25 = __f2;
r_115 = k_strata_kernel_agents_scope_problem_e5050292_u_k0562ca92();
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_26 = __f0;
r_115 = k_strata_kernel_agents_scope_problem_e5050292_u_k0562ca92();
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_27 = __f0;
r_115 = k_strata_kernel_agents_scope_problem_e5050292_u_k0562ca92();
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_28 = __f0;
v_29 = __f1;
t_30 = k_strata_kernel_agents_scope_problem_e5050292_u_k367da563();
t_31 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_28.clone())) };
t_32 = k_strata_kernel_agents_scope_covers_d271e7a8_u(a1, t_30, t_31);
t_33 = ((t_32) ^ (1u8));
if (t_33) != 0 {
t_34 = k_strata_kernel_agents_scope_problem_e5050292_u_k8b5a7701();
t_35 = k_strata_kernel_agents_scope_problem_e5050292_u_kcffe34bf();
t_36 = __nm_cat(t_35, &*{v_28.f_0});
t_37 = __nm_cat(t_34, &*{t_36});
r_38 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_37)) };
} else {
r_38 = k_strata_kernel_agents_scope_problem_e5050292_u_k9744851b();
}
r_115 = r_38;
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_39 = __f0;
v_40 = __f1;
v_41 = __f2;
v_42 = __f3;
t_43 = k_strata_kernel_agents_scope_problem_e5050292_u_kf0686ad0();
t_44 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_39.clone())) };
t_45 = k_strata_kernel_agents_scope_covers_d271e7a8_u(a1, t_43, t_44);
t_46 = ((t_45) ^ (1u8));
if (t_46) != 0 {
t_47 = k_strata_kernel_agents_scope_problem_e5050292_u_k8b5a7701();
t_48 = k_strata_kernel_agents_scope_problem_e5050292_u_kdd1727b3();
t_49 = __nm_cat(t_48, &*{v_39.f_0});
t_50 = __nm_cat(t_47, &*{t_49});
r_51 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_50)) };
} else {
r_51 = k_strata_kernel_agents_scope_problem_e5050292_u_k9744851b();
}
r_115 = r_51;
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_52 = __f0;
v_53 = __f1;
v_54 = __f2;
t_55 = k_strata_kernel_agents_scope_problem_e5050292_u_k3fde0b6e();
t_56 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_52.clone())) };
t_57 = k_strata_kernel_agents_scope_covers_d271e7a8_u(a1, t_55, t_56);
t_58 = ((t_57) ^ (1u8));
if (t_58) != 0 {
t_59 = k_strata_kernel_agents_scope_problem_e5050292_u_k8b5a7701();
t_60 = k_strata_kernel_agents_scope_problem_e5050292_u_k83e5a4ff();
t_61 = __nm_cat(t_60, &*{v_52.f_0});
t_62 = __nm_cat(t_59, &*{t_61});
r_63 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_62)) };
} else {
r_63 = k_strata_kernel_agents_scope_problem_e5050292_u_k9744851b();
}
r_115 = r_63;
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_64 = __f0;
v_65 = __f1;
v_66 = __f2;
v_67 = __f3;
v_68 = __f4;
r_115 = k_strata_kernel_agents_scope_problem_e5050292_u_k0562ca92();
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_69 = __f0;
v_70 = __f1;
v_71 = __f2;
v_72 = __f3;
v_73 = __f4;
t_74 = k_strata_kernel_agents_scope_writes_4201444a(a1);
t_75 = ((t_74) ^ (1u8));
if (t_75) != 0 {
r_76 = k_strata_kernel_agents_scope_problem_e5050292_u_k7feadfcc();
} else {
r_76 = k_strata_kernel_agents_scope_problem_e5050292_u_k9744851b();
}
r_115 = r_76;
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_77 = __f0;
v_78 = __f1;
v_79 = __f2;
t_80 = a0.f_5.f_12;
{ let __nm_s = t_80;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_83 = k_strata_kernel_agents_scope_problem_e5050292_u_kcec894a0();
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_81 = __f0;
t_82 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
r_83 = k_std_map_get_086d788b_u(t_82, v_81, v_77);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_83;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_113152d7::C0 => {
r_87 = k_strata_kernel_agents_scope_problem_e5050292_u_kdb04dc4c();
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
v_84 = __f0;
{ let __nm_s = v_84.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_36a743c9::C0 => {
r_86 = k_strata_kernel_agents_scope_problem_e5050292_u_kdb04dc4c();
}
__nm_Tstd_Option_36a743c9::C1(__f0) => {
v_85 = __f0;
r_86 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_85.f_0)) };
}
_ => {
__nm_trap();
}
}
}
r_87 = r_86;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_87;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_93 = k_strata_kernel_agents_scope_writes_4201444a(a1);
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_88 = __f0;
t_89 = k_strata_kernel_agents_scope_problem_e5050292_u_kf0686ad0();
t_90 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_88)) };
t_91 = k_strata_kernel_agents_scope_covers_d271e7a8_u(a1.clone(), t_89, t_90);
t_92 = k_strata_kernel_agents_scope_writes_4201444a(a1);
r_93 = ((t_91) | (t_92));
}
_ => {
__nm_trap();
}
}
}
x_94 = r_93;
t_95 = ((x_94) ^ (1u8));
if (t_95) != 0 {
r_96 = k_strata_kernel_agents_scope_problem_e5050292_u_k7feadfcc();
} else {
r_96 = k_strata_kernel_agents_scope_problem_e5050292_u_k9744851b();
}
r_115 = r_96;
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_97 = __f0;
r_115 = k_strata_kernel_agents_scope_problem_e5050292_u_k0562ca92();
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_98 = __f0;
r_115 = k_strata_kernel_agents_scope_problem_e5050292_u_k0562ca92();
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_99 = __f0;
v_100 = __f1;
r_115 = k_strata_kernel_agents_scope_problem_e5050292_u_k0562ca92();
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_101 = __f0;
v_102 = __f1;
r_115 = k_strata_kernel_agents_scope_problem_e5050292_u_k0562ca92();
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_103 = __f0;
v_104 = __f1;
r_115 = k_strata_kernel_agents_scope_problem_e5050292_u_k0562ca92();
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_105 = __f0;
v_106 = __f1;
v_107 = __f2;
r_115 = k_strata_kernel_agents_scope_problem_e5050292_u_k0562ca92();
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_108 = __f0;
v_109 = __f1;
v_110 = __f2;
v_111 = __f3;
r_115 = k_strata_kernel_agents_scope_problem_e5050292_u_k0562ca92();
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_112 = __f0;
v_113 = __f1;
v_114 = __f2;
r_115 = k_strata_kernel_agents_scope_problem_e5050292_u_k0562ca92();
}
_ => {
__nm_trap();
}
}
}
return r_115;
}

fn k_strata_kernel_agents_scope_problem_e5050292_u_k0562ca92__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("the scope of the token does not hold no scope")))) };
}

pub fn k_strata_kernel_agents_scope_problem_e5050292_u_k0562ca92() -> Tstd_Option_ac72a09a { __nm_konst(6412555470431755052u64, "k_strata_kernel_agents_scope_problem_e5050292_u_k0562ca92", k_strata_kernel_agents_scope_problem_e5050292_u_k0562ca92__nm_init) }

fn k_strata_kernel_agents_scope_problem_e5050292_u_k367da563__nm_init() -> Arc<String> {
return Arc::new(String::from("create"));
}

pub fn k_strata_kernel_agents_scope_problem_e5050292_u_k367da563() -> Arc<String> { __nm_konst(14492055234763987601u64, "k_strata_kernel_agents_scope_problem_e5050292_u_k367da563", k_strata_kernel_agents_scope_problem_e5050292_u_k367da563__nm_init) }

fn k_strata_kernel_agents_scope_problem_e5050292_u_k3fde0b6e__nm_init() -> Arc<String> {
return Arc::new(String::from("delete"));
}

pub fn k_strata_kernel_agents_scope_problem_e5050292_u_k3fde0b6e() -> Arc<String> { __nm_konst(4985063582739190237u64, "k_strata_kernel_agents_scope_problem_e5050292_u_k3fde0b6e", k_strata_kernel_agents_scope_problem_e5050292_u_k3fde0b6e__nm_init) }

fn k_strata_kernel_agents_scope_problem_e5050292_u_k7feadfcc__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("the scope of the token does not hold a scope that writes")))) };
}

pub fn k_strata_kernel_agents_scope_problem_e5050292_u_k7feadfcc() -> Tstd_Option_ac72a09a { __nm_konst(11023071169703230851u64, "k_strata_kernel_agents_scope_problem_e5050292_u_k7feadfcc", k_strata_kernel_agents_scope_problem_e5050292_u_k7feadfcc__nm_init) }

fn k_strata_kernel_agents_scope_problem_e5050292_u_k83e5a4ff__nm_init() -> Arc<String> {
return Arc::new(String::from("delete:"));
}

pub fn k_strata_kernel_agents_scope_problem_e5050292_u_k83e5a4ff() -> Arc<String> { __nm_konst(18366515306500035790u64, "k_strata_kernel_agents_scope_problem_e5050292_u_k83e5a4ff", k_strata_kernel_agents_scope_problem_e5050292_u_k83e5a4ff__nm_init) }

fn k_strata_kernel_agents_scope_problem_e5050292_u_k8b5a7701__nm_init() -> Arc<String> {
return Arc::new(String::from("the scope of the token does not hold "));
}

pub fn k_strata_kernel_agents_scope_problem_e5050292_u_k8b5a7701() -> Arc<String> { __nm_konst(17424493876321840239u64, "k_strata_kernel_agents_scope_problem_e5050292_u_k8b5a7701", k_strata_kernel_agents_scope_problem_e5050292_u_k8b5a7701__nm_init) }

fn k_strata_kernel_agents_scope_problem_e5050292_u_k9744851b__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_agents_scope_problem_e5050292_u_k9744851b() -> Tstd_Option_ac72a09a { __nm_konst(2731727137277360301u64, "k_strata_kernel_agents_scope_problem_e5050292_u_k9744851b", k_strata_kernel_agents_scope_problem_e5050292_u_k9744851b__nm_init) }

fn k_strata_kernel_agents_scope_problem_e5050292_u_kcec894a0__nm_init() -> Tstd_Option_113152d7 {
return Tstd_Option_113152d7 { v: Arc::new(__nm_Tstd_Option_113152d7::C0) };
}

pub fn k_strata_kernel_agents_scope_problem_e5050292_u_kcec894a0() -> Tstd_Option_113152d7 { __nm_konst(1082469895910459530u64, "k_strata_kernel_agents_scope_problem_e5050292_u_kcec894a0", k_strata_kernel_agents_scope_problem_e5050292_u_kcec894a0__nm_init) }

fn k_strata_kernel_agents_scope_problem_e5050292_u_kcffe34bf__nm_init() -> Arc<String> {
return Arc::new(String::from("create:"));
}

pub fn k_strata_kernel_agents_scope_problem_e5050292_u_kcffe34bf() -> Arc<String> { __nm_konst(16774391963216937834u64, "k_strata_kernel_agents_scope_problem_e5050292_u_kcffe34bf", k_strata_kernel_agents_scope_problem_e5050292_u_kcffe34bf__nm_init) }

fn k_strata_kernel_agents_scope_problem_e5050292_u_kdb04dc4c__nm_init() -> Tstd_Option_e247e6e2 {
return Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}

pub fn k_strata_kernel_agents_scope_problem_e5050292_u_kdb04dc4c() -> Tstd_Option_e247e6e2 { __nm_konst(15800522730049315962u64, "k_strata_kernel_agents_scope_problem_e5050292_u_kdb04dc4c", k_strata_kernel_agents_scope_problem_e5050292_u_kdb04dc4c__nm_init) }

fn k_strata_kernel_agents_scope_problem_e5050292_u_kdd1727b3__nm_init() -> Arc<String> {
return Arc::new(String::from("update:"));
}

pub fn k_strata_kernel_agents_scope_problem_e5050292_u_kdd1727b3() -> Arc<String> { __nm_konst(10514129347688146735u64, "k_strata_kernel_agents_scope_problem_e5050292_u_kdd1727b3", k_strata_kernel_agents_scope_problem_e5050292_u_kdd1727b3__nm_init) }

fn k_strata_kernel_agents_scope_problem_e5050292_u_kf0686ad0__nm_init() -> Arc<String> {
return Arc::new(String::from("update"));
}

pub fn k_strata_kernel_agents_scope_problem_e5050292_u_kf0686ad0() -> Arc<String> { __nm_konst(11380902180732615579u64, "k_strata_kernel_agents_scope_problem_e5050292_u_kf0686ad0", k_strata_kernel_agents_scope_problem_e5050292_u_kf0686ad0__nm_init) }

pub fn k_strata_kernel_agents_scope_writes_4201444a(mut a0: Arc<Vec<Arc<String>>>) -> u8 {
let mut t_26: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
t_26 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_agents_scope_writes_4201444a_l_0(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
return k_std_array_any_2cbde623_u(t_26, a0);
}

fn k_strata_kernel_agents_scope_writes_4201444a_k32d83434__nm_init() -> Arc<String> {
return Arc::new(String::from("delete"));
}

pub fn k_strata_kernel_agents_scope_writes_4201444a_k32d83434() -> Arc<String> { __nm_konst(4994312761948788586u64, "k_strata_kernel_agents_scope_writes_4201444a_k32d83434", k_strata_kernel_agents_scope_writes_4201444a_k32d83434__nm_init) }

fn k_strata_kernel_agents_scope_writes_4201444a_k3bae1336__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_kernel_agents_scope_writes_4201444a_k3bae1336() -> Arc<String> { __nm_konst(13896785556930264595u64, "k_strata_kernel_agents_scope_writes_4201444a_k3bae1336", k_strata_kernel_agents_scope_writes_4201444a_k3bae1336__nm_init) }

fn k_strata_kernel_agents_scope_writes_4201444a_kabc3f619__nm_init() -> Arc<String> {
return Arc::new(String::from("update"));
}

pub fn k_strata_kernel_agents_scope_writes_4201444a_kabc3f619() -> Arc<String> { __nm_konst(12332486882974005729u64, "k_strata_kernel_agents_scope_writes_4201444a_kabc3f619", k_strata_kernel_agents_scope_writes_4201444a_kabc3f619__nm_init) }

fn k_strata_kernel_agents_scope_writes_4201444a_kd6707e6e__nm_init() -> Arc<String> {
return Arc::new(String::from("create"));
}

pub fn k_strata_kernel_agents_scope_writes_4201444a_kd6707e6e() -> Arc<String> { __nm_konst(10774029167802964900u64, "k_strata_kernel_agents_scope_writes_4201444a_kd6707e6e", k_strata_kernel_agents_scope_writes_4201444a_kd6707e6e__nm_init) }

pub fn k_strata_kernel_agents_scope_writes_4201444a_l_0(mut a0: Arc<String>) -> u8 {
let mut t_1: Arc<String> = Arc::new(String::new());
let mut x_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: u64 = 0u64;
let mut x_8: Arc<String> = Arc::new(String::new());
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u64 = 0u64;
let mut x_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: u8 = 0u8;
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: u8 = 0u8;
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut r_25: u8 = 0u8;
t_1 = k_strata_kernel_agents_scope_writes_4201444a_k3bae1336();
x_2 = k_std_str_find_f01bda8b_u(a0.clone(), t_1);
t_3 = Big::S(0i64);
t_4 = __nm_blt(x_2.clone(), t_3);
if (t_4) != 0 {
r_25 = 0u8;
} else {
t_5 = Big::S(0i64);
t_6 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(x_2.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), t_5.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), t_5.clone()), x_2.clone())))))))) != 0 {
__nm_fail("strata.kernel.agents.scope_writes", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_7 = (((__nm_btos(t_5.clone())) as u64)).wrapping_add(((__nm_btos(x_2.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_5.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_7)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.agents.scope_writes", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_8 = __nm_sslice(&*{a0.clone()}, ((__nm_btos(t_5)) as u64), ((__nm_btos(x_2.clone())) as u64));
t_9 = Big::S(1i64);
t_10 = __nm_badd(x_2.clone(), t_9);
t_11 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_12 = __nm_bsub(t_11, x_2);
t_13 = Big::S(1i64);
t_14 = __nm_bsub(t_12, t_13);
t_15 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_10.clone(), Big::S(0i64))) | (((__nm_blt(t_14.clone(), Big::S(0i64))) | (((__nm_blt(t_15.clone(), t_10.clone())) | (__nm_blt(__nm_bsub(t_15.clone(), t_10.clone()), t_14.clone())))))))) != 0 {
__nm_fail("strata.kernel.agents.scope_writes", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_16 = (((__nm_btos(t_10.clone())) as u64)).wrapping_add(((__nm_btos(t_14.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_10.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_16)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.agents.scope_writes", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_17 = __nm_sslice(&*{a0}, ((__nm_btos(t_10)) as u64), ((__nm_btos(t_14)) as u64));
t_18 = k_strata_kernel_agents_scope_writes_4201444a_kd6707e6e();
t_19 = __nm_seq(&*{x_8.clone()}, &*{t_18});
t_20 = k_strata_kernel_agents_scope_writes_4201444a_kabc3f619();
t_21 = __nm_seq(&*{x_8.clone()}, &*{t_20});
t_22 = k_strata_kernel_agents_scope_writes_4201444a_k32d83434();
t_23 = __nm_seq(&*{x_8}, &*{t_22});
t_24 = ((t_21) | (t_23));
r_25 = ((t_19) | (t_24));
}
return r_25;
}

pub fn k_strata_kernel_agents_setting_capability_57ddfc6d(mut a0: Tstrata_types_SettingLevel) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut r_3: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingLevel::C0 => {
t_0 = k_strata_kernel_settings_SETTING_WRITE_PLA_9224edbb(0u8);
r_3 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_0)) };
}
__nm_Tstrata_types_SettingLevel::C1 => {
t_1 = k_strata_kernel_settings_SETTING_WRITE_TEN_d4d4d81c(0u8);
r_3 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_1)) };
}
__nm_Tstrata_types_SettingLevel::C2 => {
t_2 = k_strata_kernel_settings_SETTING_WRITE_TEA_f9fc0caa(0u8);
r_3 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_2)) };
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_3 = k_strata_kernel_agents_setting_capability_57ddfc6d_ke5385017();
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

fn k_strata_kernel_agents_setting_capability_57ddfc6d_ke5385017__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_agents_setting_capability_57ddfc6d_ke5385017() -> Tstd_Option_ac72a09a { __nm_konst(10996390273967314916u64, "k_strata_kernel_agents_setting_capability_57ddfc6d_ke5385017", k_strata_kernel_agents_setting_capability_57ddfc6d_ke5385017__nm_init) }

pub fn k_strata_kernel_computed_dependents_75365040_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId) -> Arc<Vec<Tstrata_kernel_computed_Dependent>> {
let mut t_0: Arc<Vec<Tstrata_types_ObjectTypeDef>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_kernel_computed_Dependent>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_kernel_computed_Dependent>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Tstrata_kernel_computed_Dependent>> = Arc::new(Vec::new());
let mut t_9: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_14: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_15: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_16: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_17: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_18: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_19: u64 = 0u64;
let mut t_20: u64 = 0u64;
let mut v_22: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_23: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_24: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_25: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_26: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_27: u8 = 0u8;
let mut t_28: u8 = 0u8;
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: u8 = 0u8;
let mut t_32: Tstrata_kernel_computed_Dependent = Tstrata_kernel_computed_Dependent::__nm_zero();
let mut r_33: Arc<Vec<Tstrata_kernel_computed_Dependent>> = Arc::new(Vec::new());
let mut r_34: Arc<Vec<Tstrata_kernel_computed_Dependent>> = Arc::new(Vec::new());
let mut r_35: Arc<Vec<Tstrata_kernel_computed_Dependent>> = Arc::new(Vec::new());
let mut r_36: Arc<Vec<Tstrata_kernel_computed_Dependent>> = Arc::new(Vec::new());
t_0 = k_std_map_values_0e7cc881(a0.f_1);
t_1 = k_strata_kernel_computed_dependents_75365040_u_k5366d154();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.computed.dependents");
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
v_14 = __f0;
t_15 = k_std_map_values_e3472a93(t_3.f_2.clone());
t_16 = k_std_set_empty_f00da84b();
t_17 = t_16;
t_19 = 0u64;
t_20 = (t_15.len() as u64);
'l_L_21: loop {
__nm_tick("strata.kernel.computed.dependents");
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
t_28 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_14.f_0, a1.clone());
if (t_28) != 0 {
t_29 = Big::S(0i64);
t_30 = k_std_set_size_09cafd70(x_26.clone());
t_31 = __nm_blt(t_29, t_30);
if (t_31) != 0 {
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

pub fn k_strata_kernel_computed_nodes_bcc8bc0d(mut a0: Tstrata_types_Expr) -> Arc<Vec<Tstrata_types_Expr>> {
let mut t_0: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_operations_children_211c9cc2(a0.clone());
t_1 = k_strata_kernel_computed_nodes_bcc8bc0d_k07c898cc();
t_2 = { let mut __t = t_1; let __v = a0; __nm_push("strata.kernel.computed.nodes", &mut __t, __v); __t };
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_0.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.computed.nodes");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_0[__nm_ix(t_5)].clone();
t_8 = k_strata_kernel_computed_nodes_bcc8bc0d(t_4);
t_3 = k_std_array_concat_19007941_u(t_3, t_8);
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

fn k_strata_kernel_computed_nodes_bcc8bc0d_k07c898cc__nm_init() -> Arc<Vec<Tstrata_types_Expr>> {
return Arc::new(Vec::<Tstrata_types_Expr>::new());
}

pub fn k_strata_kernel_computed_nodes_bcc8bc0d_k07c898cc() -> Arc<Vec<Tstrata_types_Expr>> { __nm_konst(297171945827582246u64, "k_strata_kernel_computed_nodes_bcc8bc0d_k07c898cc", k_strata_kernel_computed_nodes_bcc8bc0d_k07c898cc__nm_init) }

pub fn k_strata_kernel_computed_through_names_7ccd5451_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_types_FieldId) -> Tstd_Set_284063f7 {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_1: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut v_8: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_9: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_10: Arc<String> = Arc::new(String::new());
let mut v_11: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_12: Arc<String> = Arc::new(String::new());
let mut v_13: Arc<String> = Arc::new(String::new());
let mut t_14: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut r_18: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_19: Arc<String> = Arc::new(String::new());
let mut v_20: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_21: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_22: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_23: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_24: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_25: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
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
let mut v_46: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_47: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_50: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_51: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_52: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_53: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_54: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_55: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_56: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_computed_nodes_bcc8bc0d(a0);
t_2 = k_strata_kernel_computed_through_names_7ccd5451_u_kddcbfb44();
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_8 = __f0;
r_56 = t_3;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_9 = __f0;
v_10 = __f1;
r_56 = t_3;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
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
__nm_Tstrata_types_Expr::C3(__f0) => {
v_19 = __f0;
r_56 = t_3;
}
__nm_Tstrata_types_Expr::C4 => {
r_56 = t_3;
}
__nm_Tstrata_types_Expr::C5 => {
r_56 = t_3;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_20 = __f0;
r_56 = t_3;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_21 = __f0;
r_56 = t_3;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_22 = __f0;
r_56 = t_3;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_23 = __f0;
r_56 = t_3;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_24 = __f0;
v_25 = __f1;
v_26 = __f2;
r_56 = t_3;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_27 = __f0;
v_28 = __f1;
r_56 = t_3;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_29 = __f0;
r_56 = t_3;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_30 = __f0;
r_56 = t_3;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_31 = __f0;
r_56 = t_3;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_32 = __f0;
v_33 = __f1;
r_56 = t_3;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_34 = __f0;
v_35 = __f1;
r_56 = t_3;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_36 = __f0;
r_56 = t_3;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_37 = __f0;
r_56 = t_3;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_38 = __f0;
r_56 = t_3;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_39 = __f0;
v_40 = __f1;
v_41 = __f2;
v_42 = __f3;
r_56 = t_3;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_43 = __f0;
v_44 = __f1;
v_45 = __f2;
r_56 = t_3;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_46 = __f0;
v_47 = __f1;
v_48 = __f2;
r_56 = t_3;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_49 = __f0;
v_50 = __f1;
r_56 = t_3;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_51 = __f0;
v_52 = __f1;
r_56 = t_3;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_53 = __f0;
v_54 = __f1;
r_56 = t_3;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_55 = __f0;
r_56 = t_3;
}
_ => {
__nm_trap();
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

pub fn k_strata_kernel_dependencies_ChangeClass_n_6e857d2e(mut a0: Tstrata_kernel_dependencies_ChangeClass) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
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

pub fn k_strata_kernel_dependencies_classify_e5e4b57f_u(mut a0: Tstrata_types_SchemaChange, mut a1: Tstrata_types_TenantSchema) -> Tstrata_kernel_dependencies_ChangeClass {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_4: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_6: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_7: Arc<String> = Arc::new(String::new());
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_10: u8 = 0u8;
let mut t_11: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_12: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_18: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_19: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_20: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_21: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_22: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_23: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_24: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_25: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_26: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_27: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_28: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_29: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_30: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_31: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_32: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_33: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_34: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_35: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_36: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_37: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_38: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_39: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_40: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_41: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_42: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_43: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_44: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_45: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_46: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_47: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_48: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_49: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_50: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_51: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_52: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_53: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_54: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_55: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_57: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_58: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_59: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_60: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_61: u8 = 0u8;
let mut v_62: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_63: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_64: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_65: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_66: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_67: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_68: Arc<String> = Arc::new(String::new());
let mut v_69: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_70: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_71: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_72: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_73: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_74: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_75: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_76: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_77: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_79: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_80: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_81: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_83: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_84: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_85: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_86: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_87: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_88: Arc<String> = Arc::new(String::new());
let mut v_89: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_90: Arc<String> = Arc::new(String::new());
let mut v_91: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_92: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_93: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_94: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_95: Tstrata_kernel_dependencies_ChangeClass = Tstrata_kernel_dependencies_ChangeClass::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_2 = __f0;
v_3 = __f1;
t_4 = k_strata_kernel_dependencies_existing_fiel_baf0d425_u(a1, v_2, v_3.f_0);
r_95 = k_strata_kernel_dependencies_field_class_4d8fae92_u(t_4, v_3.f_2);
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_5 = __f0;
v_6 = __f1;
v_7 = __f2;
v_8 = __f3;
v_9 = __f4;
v_10 = __f5;
t_11 = k_strata_kernel_dependencies_existing_fiel_baf0d425_u(a1, v_5, v_6);
t_12 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C4(v_8, v_9)) };
r_95 = k_strata_kernel_dependencies_field_class_4d8fae92_u(t_11, t_12);
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_13 = __f0;
v_14 = __f1;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_15 = __f0;
v_16 = __f1;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_17 = __f0;
v_18 = __f1;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_19 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_20 = __f0;
v_21 = __f1;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_22 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_23 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_24 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_25 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_26 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_27 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_28 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_29 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_30 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_31 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_32 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_33 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_34 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_35 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_36 = __f0;
v_37 = __f1;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_38 = __f0;
v_39 = __f1;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_40 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_41 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_42 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_43 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_44 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_45 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_46 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_47 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_48 = __f0;
v_49 = __f1;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_50 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_51 = __f0;
v_52 = __f1;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_53 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_54 = __f0;
v_55 = __f1;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_56 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_57 = __f0;
v_58 = __f1;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_59 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_60 = __f0;
v_61 = __f1;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_62 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_63 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_64 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_65 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_66 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_67 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_68 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_69 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_70 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_71 = __f0;
v_72 = __f1;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_73 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_74 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_75 = __f0;
v_76 = __f1;
v_77 = __f2;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k813ac01a();
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_78 = __f0;
v_79 = __f1;
v_80 = __f2;
v_81 = __f3;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k813ac01a();
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_82 = __f0;
v_83 = __f1;
v_84 = __f2;
v_85 = __f3;
v_86 = __f4;
v_87 = __f5;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_88 = __f0;
v_89 = __f1;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_90 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k270a0887();
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_91 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_92 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_93 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_94 = __f0;
r_95 = k_strata_kernel_dependencies_classify_e5e4b57f_u_k5c0d05e7();
}
_ => {
__nm_trap();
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
let mut t_14: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_17: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut v_18: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_19: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_20: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_21: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_22: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut v_23: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_24: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut v_25: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_26: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut v_27: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_28: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut v_29: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_30: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut v_31: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_32: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut v_33: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_34: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut v_35: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_36: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut v_37: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_38: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut v_39: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_40: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut v_41: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_42: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut v_43: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_44: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut v_45: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_46: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_47: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_48: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_49: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut v_50: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_51: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_52: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut v_53: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_54: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_55: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_56: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_57: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_58: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_59: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_60: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_61: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_62: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_63: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_64: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_65: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_66: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_67: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_68: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_69: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_70: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_71: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_72: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_73: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_74: u8 = 0u8;
let mut v_75: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_76: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_77: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_78: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_79: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_80: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_81: Arc<String> = Arc::new(String::new());
let mut v_82: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_83: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_84: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_85: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_86: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_87: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_88: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_89: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_90: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_91: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_92: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_93: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_94: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_95: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_96: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_97: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_98: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_99: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_100: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_101: Arc<String> = Arc::new(String::new());
let mut v_102: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_103: Arc<String> = Arc::new(String::new());
let mut v_104: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_105: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_106: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_107: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_108: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_2 = __f0;
v_3 = __f1;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_4 = __f0;
v_5 = __f1;
v_6 = __f2;
v_7 = __f3;
v_8 = __f4;
v_9 = __f5;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_10 = __f0;
v_11 = __f1;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_12 = __f0;
v_13 = __f1;
t_14 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C6(v_12, v_13.f_0)) };
r_108 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_14)) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_15 = __f0;
v_16 = __f1;
t_17 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C6(v_15, v_16)) };
r_108 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_17)) };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_18 = __f0;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_19 = __f0;
v_20 = __f1;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_21 = __f0;
t_22 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C1(v_21.f_0)) };
r_108 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_22)) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_23 = __f0;
t_24 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C1(v_23)) };
r_108 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_24)) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_25 = __f0;
t_26 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C2(v_25.f_0)) };
r_108 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_26)) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_27 = __f0;
t_28 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C2(v_27)) };
r_108 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_28)) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_29 = __f0;
t_30 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(v_29.f_0)) };
r_108 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_30)) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_31 = __f0;
t_32 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(v_31)) };
r_108 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_32)) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_33 = __f0;
t_34 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C5(v_33.f_0)) };
r_108 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_34)) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_35 = __f0;
t_36 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C5(v_35)) };
r_108 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_36)) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_37 = __f0;
t_38 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C3(v_37.f_0)) };
r_108 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_38)) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_39 = __f0;
t_40 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C3(v_39)) };
r_108 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_40)) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_41 = __f0;
t_42 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C4(v_41.f_0)) };
r_108 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_42)) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_43 = __f0;
t_44 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C4(v_43)) };
r_108 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_44)) };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_45 = __f0;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_46 = __f0;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_47 = __f0;
v_48 = __f1;
t_49 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C7(v_47, v_48.f_0)) };
r_108 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_49)) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_50 = __f0;
v_51 = __f1;
t_52 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C7(v_50, v_51)) };
r_108 = Tstd_Option_2c93d708 { v: Arc::new(__nm_Tstd_Option_2c93d708::C1(t_52)) };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_53 = __f0;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_54 = __f0;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_55 = __f0;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_56 = __f0;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_57 = __f0;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_58 = __f0;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_59 = __f0;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_60 = __f0;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_61 = __f0;
v_62 = __f1;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_63 = __f0;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_64 = __f0;
v_65 = __f1;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_66 = __f0;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_67 = __f0;
v_68 = __f1;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_69 = __f0;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_70 = __f0;
v_71 = __f1;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_72 = __f0;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_73 = __f0;
v_74 = __f1;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_75 = __f0;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_76 = __f0;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_77 = __f0;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_78 = __f0;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_79 = __f0;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_80 = __f0;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_81 = __f0;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_82 = __f0;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_83 = __f0;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_84 = __f0;
v_85 = __f1;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_86 = __f0;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_87 = __f0;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_88 = __f0;
v_89 = __f1;
v_90 = __f2;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_91 = __f0;
v_92 = __f1;
v_93 = __f2;
v_94 = __f3;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_95 = __f0;
v_96 = __f1;
v_97 = __f2;
v_98 = __f3;
v_99 = __f4;
v_100 = __f5;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_101 = __f0;
v_102 = __f1;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_103 = __f0;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_104 = __f0;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_105 = __f0;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_106 = __f0;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_107 = __f0;
r_108 = k_strata_kernel_dependencies_entity_of_3712c0fe_k2b43c906();
}
_ => {
__nm_trap();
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
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_2: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_3: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut r_4: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_72d7be2b_u(t_0, a0.f_1, a1);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_4 = k_strata_kernel_dependencies_existing_fiel_baf0d425_u_k96786936();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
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
let mut v_0: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_1: u8 = 0u8;
let mut r_2: Tstrata_kernel_dependencies_ChangeClass = Tstrata_kernel_dependencies_ChangeClass::__nm_zero();
let mut r_3: Tstrata_kernel_dependencies_ChangeClass = Tstrata_kernel_dependencies_ChangeClass::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_3 = k_strata_kernel_dependencies_field_class_4d8fae92_u_kb11d2cf3();
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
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
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut t_2: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_3: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_4: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_5: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_6: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_7: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_8: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_9: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_10: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_11: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_12: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_13: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_14: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_17: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_18: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_19: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_20: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_21: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_22: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_26: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_27: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_28: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_29: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_30: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_31: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_32: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_33: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_34: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_35: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_36: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_37: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_38: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_39: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut r_40: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_41: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_42: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_43: Arc<String> = Arc::new(String::new());
let mut v_44: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_45: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_46: u8 = 0u8;
let mut t_47: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_48: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_49: u8 = 0u8;
let mut t_50: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_51: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_52: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_53: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_54: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_55: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_56: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_57: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_58: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_59: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_60: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_61: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_62: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_63: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_64: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_65: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_66: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_67: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_68: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_69: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_70: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_71: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_72: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_73: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_74: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_75: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_76: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_78: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_79: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_80: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_81: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_82: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_83: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_84: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_85: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_86: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_87: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_88: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_89: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_90: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_91: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_92: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_93: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_94: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_95: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_96: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_97: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_98: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_99: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_100: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_101: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_102: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_103: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_104: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_105: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_106: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_107: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_108: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_109: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_110: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_111: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_112: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_113: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_114: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_115: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_116: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_117: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_118: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_119: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_120: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_121: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_122: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_123: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_124: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_125: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_126: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_127: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_128: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_129: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_130: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_131: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_132: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_133: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_134: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_135: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_136: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_137: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_138: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_139: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_140: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_141: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_142: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_143: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_144: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_145: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_146: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_147: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_148: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_149: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_150: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_151: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_152: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_153: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_154: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_155: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_156: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_157: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_158: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_159: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_160: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_161: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_162: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_163: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_164: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_165: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_166: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_167: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_168: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_169: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_170: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_171: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_172: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_173: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_174: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_175: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_176: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_177: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_178: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_179: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_180: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_181: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_182: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_183: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_184: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_185: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_186: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_187: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_188: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_189: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_190: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_191: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_192: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_193: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_194: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_195: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_196: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_197: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_198: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_199: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_200: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_201: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_202: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_203: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_204: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_205: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_206: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_207: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_208: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_209: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_210: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_211: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_212: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_213: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_214: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_215: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_216: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_217: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_218: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_219: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_220: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_221: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_222: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_223: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_224: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_225: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_226: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_227: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_228: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_229: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_230: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_231: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_232: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_233: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_234: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_235: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_236: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_237: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_238: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_239: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_240: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_241: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_242: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_243: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_244: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_245: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_246: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_247: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_248: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_249: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_250: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_251: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_252: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_253: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_254: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_255: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_256: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_257: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_258: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_259: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_260: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_261: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_262: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_263: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_264: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_265: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_266: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_267: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_268: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_269: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_270: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_271: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_272: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_273: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_274: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_275: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_276: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_277: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_278: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_279: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_280: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_281: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_282: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_283: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_284: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_285: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_286: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_287: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_288: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_289: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_290: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_291: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_292: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_293: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_294: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_295: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_296: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_297: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_298: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_299: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_300: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_301: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_302: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_303: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_304: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_305: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_306: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_307: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_308: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_309: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_310: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_311: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_312: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_313: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_314: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_315: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_316: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_317: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_318: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_319: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_320: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_321: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_322: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_323: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_324: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_325: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_326: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_327: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_328: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_329: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_330: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_331: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_332: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_333: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_334: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_335: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_336: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_337: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_338: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_339: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_340: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_341: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_342: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_343: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_344: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_345: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_346: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_347: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_348: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_349: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_350: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_351: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_352: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_353: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_354: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_355: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_356: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_357: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_358: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_359: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_360: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_361: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_362: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_363: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_364: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_365: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_366: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_367: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_368: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_369: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_370: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_371: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_372: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_373: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_374: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_375: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_376: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_377: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_378: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_379: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_380: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_381: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_382: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_383: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_384: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_385: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_386: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_387: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_388: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_389: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_390: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_391: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_392: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_393: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_394: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_395: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_396: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_397: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_398: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_399: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_400: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_401: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_402: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_403: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_404: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_405: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_406: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_407: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_408: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_409: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_410: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_411: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_412: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_413: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_414: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_415: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_416: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_417: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_418: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_419: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_420: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_421: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_422: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_423: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_424: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_425: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_426: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_427: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_428: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_429: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_430: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_431: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_432: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_433: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_434: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_435: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_436: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_437: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_438: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_439: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_440: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_441: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_442: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_443: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_444: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_445: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_446: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_447: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_448: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_449: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_450: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_451: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_452: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_453: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_454: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_455: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_456: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_457: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_458: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_459: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_460: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_461: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_462: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_463: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_464: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_465: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_466: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_467: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_468: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_469: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_470: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_471: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_472: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_473: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_474: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_475: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_476: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_477: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_478: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_479: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_480: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_481: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_482: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_483: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_484: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_485: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_486: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_487: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_488: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_489: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_490: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_491: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_492: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_493: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_494: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_495: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_496: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_497: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_498: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_499: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_500: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_501: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_502: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_503: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_504: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_505: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_506: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_507: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_508: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_509: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_510: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_511: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_512: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_513: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_514: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_515: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_516: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_517: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_518: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_519: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_520: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_521: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_522: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_523: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_524: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_525: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_526: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_527: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_528: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_529: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_530: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_531: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_532: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_533: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_534: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_535: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_536: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_537: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_538: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_539: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_540: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_541: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_542: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_543: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_544: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_545: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_546: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_547: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_548: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_549: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_550: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_551: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_552: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_553: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_554: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_555: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_556: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_557: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_558: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_559: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_560: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_561: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_562: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_563: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_564: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_565: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_566: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_567: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_568: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_569: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_570: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_571: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_572: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_573: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_574: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_575: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_576: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_577: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_578: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_579: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_580: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_581: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_582: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_583: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_584: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_585: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_586: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_587: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_588: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_589: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_590: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_591: u8 = 0u8;
let mut t_592: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_593: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_594: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_595: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_596: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_597: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_598: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_599: u64 = 0u64;
let mut t_600: u64 = 0u64;
let mut t_602: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_603: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_604: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_605: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_606: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut r_607: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_608: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_609: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_610: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_611: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_612: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_613: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_614: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_615: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_616: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_617: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_618: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_619: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_620: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_621: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_622: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_623: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_624: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_625: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_626: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_627: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_628: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_629: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_630: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_631: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_632: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_633: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_634: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_635: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_636: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_637: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_638: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_639: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_640: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_641: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_642: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_643: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_644: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_645: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_646: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_647: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_648: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_649: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_650: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_651: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_652: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_653: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_654: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_655: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_656: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_657: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_658: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_659: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_660: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_661: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_662: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_663: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_664: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_665: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_666: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_667: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_668: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_669: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_670: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_671: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_672: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_673: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_674: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_675: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_676: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_677: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_678: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_679: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_680: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_681: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_682: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_683: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_684: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_685: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_686: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_687: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_688: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_689: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_690: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_691: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_692: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_693: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_694: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_695: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_696: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_697: Arc<String> = Arc::new(String::new());
let mut t_698: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_699: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_700: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_701: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_702: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_703: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_704: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_705: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_706: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_707: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_708: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_709: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_710: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_711: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_712: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_713: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_714: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_715: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_716: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_717: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_718: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_719: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_720: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_721: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_722: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_723: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_724: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_725: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_726: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_727: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_728: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_729: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_730: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_731: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_732: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_733: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_734: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_735: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_736: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_737: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_738: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_739: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_740: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_741: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_742: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_743: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_744: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_745: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_746: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_747: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_748: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_749: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_750: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_751: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_752: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_753: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_754: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_755: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_756: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_757: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_758: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_759: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_760: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_761: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_762: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_763: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_764: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_765: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_766: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_767: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_768: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_769: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_770: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_771: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_772: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_773: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_774: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_775: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_776: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_777: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_778: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_779: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_780: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_781: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_782: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_783: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_784: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_785: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_786: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_787: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_788: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_789: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_790: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_791: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_792: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_793: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_794: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_795: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_796: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_797: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_798: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_799: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_800: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_801: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_802: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_803: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_804: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_805: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_806: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_807: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_808: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_809: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_810: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_811: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_812: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_813: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_814: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_815: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_816: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_817: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_818: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_819: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_820: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_821: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_822: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_823: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut r_824: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_825: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_826: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_827: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_828: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_829: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_830: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_831: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_832: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_833: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_834: u8 = 0u8;
let mut t_835: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_836: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_837: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_838: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_839: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_840: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_841: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_842: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_843: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_844: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_845: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_846: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_847: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_848: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_849: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_850: Arc<String> = Arc::new(String::new());
let mut v_851: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_852: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_853: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_854: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_855: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_856: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_857: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_858: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_859: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_860: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_861: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_862: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_863: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_864: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_865: Arc<String> = Arc::new(String::new());
let mut t_866: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_867: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_868: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_869: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_870: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_871: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_872: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_873: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_874: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_875: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_876: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_877: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_878: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_879: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_880: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_881: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_882: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_883: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_884: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_885: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_886: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_887: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_888: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_889: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_890: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_891: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_892: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_893: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_894: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_895: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_896: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_897: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_898: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_899: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_900: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_901: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_902: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_903: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_904: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_905: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_906: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_907: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_908: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_909: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_910: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_911: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_912: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_913: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_914: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_915: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_916: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_917: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_918: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_919: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_920: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut v_921: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_922: Tstd_Option_2c93d708 = Tstd_Option_2c93d708::__nm_zero();
let mut t_923: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_924: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_925: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_926: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut v_927: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_928: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_929: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_930: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_931: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_932: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_933: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_934: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut r_935: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_3 = k_std_set_empty_3e935d9a();
t_4 = k_std_set_empty_a40026b3();
t_5 = k_std_set_empty_d71be67b();
t_6 = k_std_set_empty_3e935d9a();
r_14 = Tstrata_kernel_dependencies_Footprint { f_0: t_3, f_1: t_4, f_2: t_5, f_3: t_6 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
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
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
t_17 = k_strata_kernel_dependencies_existing_fiel_baf0d425_u(a1, v_15.clone(), v_16.f_0.clone());
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_18 = k_std_set_empty_3e935d9a();
t_19 = k_std_set_empty_a40026b3();
t_20 = k_std_set_empty_d71be67b();
t_21 = k_std_set_empty_3e935d9a();
r_40 = Tstrata_kernel_dependencies_Footprint { f_0: t_18, f_1: t_19, f_2: t_20, f_3: t_21 };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_22 = __f0;
t_23 = k_strata_types_FieldDef_eq_2d64e660_u(v_22, v_16.clone());
t_24 = ((t_23) ^ (1u8));
if (t_24) != 0 {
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
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_41 = __f0.clone();
v_42 = __f1.clone();
v_43 = __f2.clone();
v_44 = __f3.clone();
v_45 = __f4.clone();
v_46 = __f5.clone();
t_47 = k_strata_kernel_dependencies_existing_fiel_baf0d425_u(a1, v_41.clone(), v_42.clone());
{ let __nm_s = t_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_49 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_48 = __f0;
r_49 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_49) != 0 {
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
t_60 = k_std_set_empty_3e935d9a();
t_61 = k_std_set_empty_a40026b3();
t_62 = k_std_set_empty_d71be67b();
t_63 = k_std_set_empty_3e935d9a();
r_64 = Tstrata_kernel_dependencies_Footprint { f_0: t_60, f_1: t_61, f_2: t_62, f_3: t_63 };
}
r_935 = r_64;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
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
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_77 = __f0.clone();
v_78 = __f1.clone();
t_79 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_79;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_80 = k_std_set_empty_3e935d9a();
t_81 = k_std_set_empty_a40026b3();
t_82 = k_std_set_empty_d71be67b();
t_83 = k_std_set_empty_3e935d9a();
r_91 = Tstrata_kernel_dependencies_Footprint { f_0: t_80, f_1: t_81, f_2: t_82, f_3: t_83 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_84 = __f0;
t_85 = k_std_set_empty_3e935d9a();
t_86 = k_std_set_empty_a40026b3();
t_87 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_88 = k_std_set_empty_d71be67b();
t_89 = k_std_set_insert_a9d5ad60_u(t_87, t_88, v_84);
t_90 = k_std_set_empty_3e935d9a();
r_91 = Tstrata_kernel_dependencies_Footprint { f_0: t_85, f_1: t_86, f_2: t_89, f_3: t_90 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_91;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_92 = __f0.clone();
v_93 = __f1.clone();
t_94 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_94;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_95 = k_std_set_empty_3e935d9a();
t_96 = k_std_set_empty_a40026b3();
t_97 = k_std_set_empty_d71be67b();
t_98 = k_std_set_empty_3e935d9a();
r_106 = Tstrata_kernel_dependencies_Footprint { f_0: t_95, f_1: t_96, f_2: t_97, f_3: t_98 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_99 = __f0;
t_100 = k_std_set_empty_3e935d9a();
t_101 = k_std_set_empty_a40026b3();
t_102 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_103 = k_std_set_empty_d71be67b();
t_104 = k_std_set_insert_a9d5ad60_u(t_102, t_103, v_99);
t_105 = k_std_set_empty_3e935d9a();
r_106 = Tstrata_kernel_dependencies_Footprint { f_0: t_100, f_1: t_101, f_2: t_104, f_3: t_105 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_106;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_107 = __f0.clone();
t_108 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_108;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_109 = k_std_set_empty_3e935d9a();
t_110 = k_std_set_empty_a40026b3();
t_111 = k_std_set_empty_d71be67b();
t_112 = k_std_set_empty_3e935d9a();
r_120 = Tstrata_kernel_dependencies_Footprint { f_0: t_109, f_1: t_110, f_2: t_111, f_3: t_112 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_113 = __f0;
t_114 = k_std_set_empty_3e935d9a();
t_115 = k_std_set_empty_a40026b3();
t_116 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_117 = k_std_set_empty_d71be67b();
t_118 = k_std_set_insert_a9d5ad60_u(t_116, t_117, v_113);
t_119 = k_std_set_empty_3e935d9a();
r_120 = Tstrata_kernel_dependencies_Footprint { f_0: t_114, f_1: t_115, f_2: t_118, f_3: t_119 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_120;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_121 = __f0.clone();
v_122 = __f1.clone();
t_123 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_123;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_124 = k_std_set_empty_3e935d9a();
t_125 = k_std_set_empty_a40026b3();
t_126 = k_std_set_empty_d71be67b();
t_127 = k_std_set_empty_3e935d9a();
r_135 = Tstrata_kernel_dependencies_Footprint { f_0: t_124, f_1: t_125, f_2: t_126, f_3: t_127 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_128 = __f0;
t_129 = k_std_set_empty_3e935d9a();
t_130 = k_std_set_empty_a40026b3();
t_131 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_132 = k_std_set_empty_d71be67b();
t_133 = k_std_set_insert_a9d5ad60_u(t_131, t_132, v_128);
t_134 = k_std_set_empty_3e935d9a();
r_135 = Tstrata_kernel_dependencies_Footprint { f_0: t_129, f_1: t_130, f_2: t_133, f_3: t_134 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_135;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_136 = __f0.clone();
t_137 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_137;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_138 = k_std_set_empty_3e935d9a();
t_139 = k_std_set_empty_a40026b3();
t_140 = k_std_set_empty_d71be67b();
t_141 = k_std_set_empty_3e935d9a();
r_149 = Tstrata_kernel_dependencies_Footprint { f_0: t_138, f_1: t_139, f_2: t_140, f_3: t_141 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_142 = __f0;
t_143 = k_std_set_empty_3e935d9a();
t_144 = k_std_set_empty_a40026b3();
t_145 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_146 = k_std_set_empty_d71be67b();
t_147 = k_std_set_insert_a9d5ad60_u(t_145, t_146, v_142);
t_148 = k_std_set_empty_3e935d9a();
r_149 = Tstrata_kernel_dependencies_Footprint { f_0: t_143, f_1: t_144, f_2: t_147, f_3: t_148 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_149;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_150 = __f0.clone();
t_151 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_151;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_152 = k_std_set_empty_3e935d9a();
t_153 = k_std_set_empty_a40026b3();
t_154 = k_std_set_empty_d71be67b();
t_155 = k_std_set_empty_3e935d9a();
r_163 = Tstrata_kernel_dependencies_Footprint { f_0: t_152, f_1: t_153, f_2: t_154, f_3: t_155 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_156 = __f0;
t_157 = k_std_set_empty_3e935d9a();
t_158 = k_std_set_empty_a40026b3();
t_159 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_160 = k_std_set_empty_d71be67b();
t_161 = k_std_set_insert_a9d5ad60_u(t_159, t_160, v_156);
t_162 = k_std_set_empty_3e935d9a();
r_163 = Tstrata_kernel_dependencies_Footprint { f_0: t_157, f_1: t_158, f_2: t_161, f_3: t_162 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_163;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_164 = __f0.clone();
t_165 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_165;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_166 = k_std_set_empty_3e935d9a();
t_167 = k_std_set_empty_a40026b3();
t_168 = k_std_set_empty_d71be67b();
t_169 = k_std_set_empty_3e935d9a();
r_177 = Tstrata_kernel_dependencies_Footprint { f_0: t_166, f_1: t_167, f_2: t_168, f_3: t_169 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_170 = __f0;
t_171 = k_std_set_empty_3e935d9a();
t_172 = k_std_set_empty_a40026b3();
t_173 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_174 = k_std_set_empty_d71be67b();
t_175 = k_std_set_insert_a9d5ad60_u(t_173, t_174, v_170);
t_176 = k_std_set_empty_3e935d9a();
r_177 = Tstrata_kernel_dependencies_Footprint { f_0: t_171, f_1: t_172, f_2: t_175, f_3: t_176 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_177;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_178 = __f0.clone();
t_179 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_179;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_180 = k_std_set_empty_3e935d9a();
t_181 = k_std_set_empty_a40026b3();
t_182 = k_std_set_empty_d71be67b();
t_183 = k_std_set_empty_3e935d9a();
r_191 = Tstrata_kernel_dependencies_Footprint { f_0: t_180, f_1: t_181, f_2: t_182, f_3: t_183 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_184 = __f0;
t_185 = k_std_set_empty_3e935d9a();
t_186 = k_std_set_empty_a40026b3();
t_187 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_188 = k_std_set_empty_d71be67b();
t_189 = k_std_set_insert_a9d5ad60_u(t_187, t_188, v_184);
t_190 = k_std_set_empty_3e935d9a();
r_191 = Tstrata_kernel_dependencies_Footprint { f_0: t_185, f_1: t_186, f_2: t_189, f_3: t_190 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_191;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_192 = __f0.clone();
t_193 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_193;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_194 = k_std_set_empty_3e935d9a();
t_195 = k_std_set_empty_a40026b3();
t_196 = k_std_set_empty_d71be67b();
t_197 = k_std_set_empty_3e935d9a();
r_205 = Tstrata_kernel_dependencies_Footprint { f_0: t_194, f_1: t_195, f_2: t_196, f_3: t_197 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_198 = __f0;
t_199 = k_std_set_empty_3e935d9a();
t_200 = k_std_set_empty_a40026b3();
t_201 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_202 = k_std_set_empty_d71be67b();
t_203 = k_std_set_insert_a9d5ad60_u(t_201, t_202, v_198);
t_204 = k_std_set_empty_3e935d9a();
r_205 = Tstrata_kernel_dependencies_Footprint { f_0: t_199, f_1: t_200, f_2: t_203, f_3: t_204 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_205;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_206 = __f0.clone();
t_207 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_207;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_208 = k_std_set_empty_3e935d9a();
t_209 = k_std_set_empty_a40026b3();
t_210 = k_std_set_empty_d71be67b();
t_211 = k_std_set_empty_3e935d9a();
r_219 = Tstrata_kernel_dependencies_Footprint { f_0: t_208, f_1: t_209, f_2: t_210, f_3: t_211 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_212 = __f0;
t_213 = k_std_set_empty_3e935d9a();
t_214 = k_std_set_empty_a40026b3();
t_215 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_216 = k_std_set_empty_d71be67b();
t_217 = k_std_set_insert_a9d5ad60_u(t_215, t_216, v_212);
t_218 = k_std_set_empty_3e935d9a();
r_219 = Tstrata_kernel_dependencies_Footprint { f_0: t_213, f_1: t_214, f_2: t_217, f_3: t_218 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_219;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_220 = __f0.clone();
t_221 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_221;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_222 = k_std_set_empty_3e935d9a();
t_223 = k_std_set_empty_a40026b3();
t_224 = k_std_set_empty_d71be67b();
t_225 = k_std_set_empty_3e935d9a();
r_233 = Tstrata_kernel_dependencies_Footprint { f_0: t_222, f_1: t_223, f_2: t_224, f_3: t_225 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_226 = __f0;
t_227 = k_std_set_empty_3e935d9a();
t_228 = k_std_set_empty_a40026b3();
t_229 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_230 = k_std_set_empty_d71be67b();
t_231 = k_std_set_insert_a9d5ad60_u(t_229, t_230, v_226);
t_232 = k_std_set_empty_3e935d9a();
r_233 = Tstrata_kernel_dependencies_Footprint { f_0: t_227, f_1: t_228, f_2: t_231, f_3: t_232 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_233;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_234 = __f0.clone();
t_235 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_235;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_236 = k_std_set_empty_3e935d9a();
t_237 = k_std_set_empty_a40026b3();
t_238 = k_std_set_empty_d71be67b();
t_239 = k_std_set_empty_3e935d9a();
r_247 = Tstrata_kernel_dependencies_Footprint { f_0: t_236, f_1: t_237, f_2: t_238, f_3: t_239 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_240 = __f0;
t_241 = k_std_set_empty_3e935d9a();
t_242 = k_std_set_empty_a40026b3();
t_243 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_244 = k_std_set_empty_d71be67b();
t_245 = k_std_set_insert_a9d5ad60_u(t_243, t_244, v_240);
t_246 = k_std_set_empty_3e935d9a();
r_247 = Tstrata_kernel_dependencies_Footprint { f_0: t_241, f_1: t_242, f_2: t_245, f_3: t_246 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_247;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_248 = __f0.clone();
t_249 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_249;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_250 = k_std_set_empty_3e935d9a();
t_251 = k_std_set_empty_a40026b3();
t_252 = k_std_set_empty_d71be67b();
t_253 = k_std_set_empty_3e935d9a();
r_261 = Tstrata_kernel_dependencies_Footprint { f_0: t_250, f_1: t_251, f_2: t_252, f_3: t_253 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_254 = __f0;
t_255 = k_std_set_empty_3e935d9a();
t_256 = k_std_set_empty_a40026b3();
t_257 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_258 = k_std_set_empty_d71be67b();
t_259 = k_std_set_insert_a9d5ad60_u(t_257, t_258, v_254);
t_260 = k_std_set_empty_3e935d9a();
r_261 = Tstrata_kernel_dependencies_Footprint { f_0: t_255, f_1: t_256, f_2: t_259, f_3: t_260 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_261;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_262 = __f0.clone();
t_263 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_263;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_264 = k_std_set_empty_3e935d9a();
t_265 = k_std_set_empty_a40026b3();
t_266 = k_std_set_empty_d71be67b();
t_267 = k_std_set_empty_3e935d9a();
r_275 = Tstrata_kernel_dependencies_Footprint { f_0: t_264, f_1: t_265, f_2: t_266, f_3: t_267 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_268 = __f0;
t_269 = k_std_set_empty_3e935d9a();
t_270 = k_std_set_empty_a40026b3();
t_271 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_272 = k_std_set_empty_d71be67b();
t_273 = k_std_set_insert_a9d5ad60_u(t_271, t_272, v_268);
t_274 = k_std_set_empty_3e935d9a();
r_275 = Tstrata_kernel_dependencies_Footprint { f_0: t_269, f_1: t_270, f_2: t_273, f_3: t_274 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_275;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_276 = __f0.clone();
t_277 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_277;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_278 = k_std_set_empty_3e935d9a();
t_279 = k_std_set_empty_a40026b3();
t_280 = k_std_set_empty_d71be67b();
t_281 = k_std_set_empty_3e935d9a();
r_289 = Tstrata_kernel_dependencies_Footprint { f_0: t_278, f_1: t_279, f_2: t_280, f_3: t_281 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_282 = __f0;
t_283 = k_std_set_empty_3e935d9a();
t_284 = k_std_set_empty_a40026b3();
t_285 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_286 = k_std_set_empty_d71be67b();
t_287 = k_std_set_insert_a9d5ad60_u(t_285, t_286, v_282);
t_288 = k_std_set_empty_3e935d9a();
r_289 = Tstrata_kernel_dependencies_Footprint { f_0: t_283, f_1: t_284, f_2: t_287, f_3: t_288 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_289;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_290 = __f0.clone();
t_291 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_291;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_292 = k_std_set_empty_3e935d9a();
t_293 = k_std_set_empty_a40026b3();
t_294 = k_std_set_empty_d71be67b();
t_295 = k_std_set_empty_3e935d9a();
r_303 = Tstrata_kernel_dependencies_Footprint { f_0: t_292, f_1: t_293, f_2: t_294, f_3: t_295 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_296 = __f0;
t_297 = k_std_set_empty_3e935d9a();
t_298 = k_std_set_empty_a40026b3();
t_299 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_300 = k_std_set_empty_d71be67b();
t_301 = k_std_set_insert_a9d5ad60_u(t_299, t_300, v_296);
t_302 = k_std_set_empty_3e935d9a();
r_303 = Tstrata_kernel_dependencies_Footprint { f_0: t_297, f_1: t_298, f_2: t_301, f_3: t_302 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_303;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_304 = __f0.clone();
t_305 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_305;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_306 = k_std_set_empty_3e935d9a();
t_307 = k_std_set_empty_a40026b3();
t_308 = k_std_set_empty_d71be67b();
t_309 = k_std_set_empty_3e935d9a();
r_317 = Tstrata_kernel_dependencies_Footprint { f_0: t_306, f_1: t_307, f_2: t_308, f_3: t_309 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_310 = __f0;
t_311 = k_std_set_empty_3e935d9a();
t_312 = k_std_set_empty_a40026b3();
t_313 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_314 = k_std_set_empty_d71be67b();
t_315 = k_std_set_insert_a9d5ad60_u(t_313, t_314, v_310);
t_316 = k_std_set_empty_3e935d9a();
r_317 = Tstrata_kernel_dependencies_Footprint { f_0: t_311, f_1: t_312, f_2: t_315, f_3: t_316 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_317;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_318 = __f0.clone();
t_319 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_319;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_320 = k_std_set_empty_3e935d9a();
t_321 = k_std_set_empty_a40026b3();
t_322 = k_std_set_empty_d71be67b();
t_323 = k_std_set_empty_3e935d9a();
r_331 = Tstrata_kernel_dependencies_Footprint { f_0: t_320, f_1: t_321, f_2: t_322, f_3: t_323 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_324 = __f0;
t_325 = k_std_set_empty_3e935d9a();
t_326 = k_std_set_empty_a40026b3();
t_327 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_328 = k_std_set_empty_d71be67b();
t_329 = k_std_set_insert_a9d5ad60_u(t_327, t_328, v_324);
t_330 = k_std_set_empty_3e935d9a();
r_331 = Tstrata_kernel_dependencies_Footprint { f_0: t_325, f_1: t_326, f_2: t_329, f_3: t_330 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_331;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_332 = __f0.clone();
v_333 = __f1.clone();
t_334 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_334;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_335 = k_std_set_empty_3e935d9a();
t_336 = k_std_set_empty_a40026b3();
t_337 = k_std_set_empty_d71be67b();
t_338 = k_std_set_empty_3e935d9a();
r_346 = Tstrata_kernel_dependencies_Footprint { f_0: t_335, f_1: t_336, f_2: t_337, f_3: t_338 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_339 = __f0;
t_340 = k_std_set_empty_3e935d9a();
t_341 = k_std_set_empty_a40026b3();
t_342 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_343 = k_std_set_empty_d71be67b();
t_344 = k_std_set_insert_a9d5ad60_u(t_342, t_343, v_339);
t_345 = k_std_set_empty_3e935d9a();
r_346 = Tstrata_kernel_dependencies_Footprint { f_0: t_340, f_1: t_341, f_2: t_344, f_3: t_345 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_346;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_347 = __f0.clone();
v_348 = __f1.clone();
t_349 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_349;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_350 = k_std_set_empty_3e935d9a();
t_351 = k_std_set_empty_a40026b3();
t_352 = k_std_set_empty_d71be67b();
t_353 = k_std_set_empty_3e935d9a();
r_361 = Tstrata_kernel_dependencies_Footprint { f_0: t_350, f_1: t_351, f_2: t_352, f_3: t_353 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_354 = __f0;
t_355 = k_std_set_empty_3e935d9a();
t_356 = k_std_set_empty_a40026b3();
t_357 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_358 = k_std_set_empty_d71be67b();
t_359 = k_std_set_insert_a9d5ad60_u(t_357, t_358, v_354);
t_360 = k_std_set_empty_3e935d9a();
r_361 = Tstrata_kernel_dependencies_Footprint { f_0: t_355, f_1: t_356, f_2: t_359, f_3: t_360 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_361;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_362 = __f0.clone();
t_363 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_363;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_364 = k_std_set_empty_3e935d9a();
t_365 = k_std_set_empty_a40026b3();
t_366 = k_std_set_empty_d71be67b();
t_367 = k_std_set_empty_3e935d9a();
r_375 = Tstrata_kernel_dependencies_Footprint { f_0: t_364, f_1: t_365, f_2: t_366, f_3: t_367 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_368 = __f0;
t_369 = k_std_set_empty_3e935d9a();
t_370 = k_std_set_empty_a40026b3();
t_371 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_372 = k_std_set_empty_d71be67b();
t_373 = k_std_set_insert_a9d5ad60_u(t_371, t_372, v_368);
t_374 = k_std_set_empty_3e935d9a();
r_375 = Tstrata_kernel_dependencies_Footprint { f_0: t_369, f_1: t_370, f_2: t_373, f_3: t_374 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_375;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_376 = __f0.clone();
t_377 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_377;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_378 = k_std_set_empty_3e935d9a();
t_379 = k_std_set_empty_a40026b3();
t_380 = k_std_set_empty_d71be67b();
t_381 = k_std_set_empty_3e935d9a();
r_389 = Tstrata_kernel_dependencies_Footprint { f_0: t_378, f_1: t_379, f_2: t_380, f_3: t_381 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_382 = __f0;
t_383 = k_std_set_empty_3e935d9a();
t_384 = k_std_set_empty_a40026b3();
t_385 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_386 = k_std_set_empty_d71be67b();
t_387 = k_std_set_insert_a9d5ad60_u(t_385, t_386, v_382);
t_388 = k_std_set_empty_3e935d9a();
r_389 = Tstrata_kernel_dependencies_Footprint { f_0: t_383, f_1: t_384, f_2: t_387, f_3: t_388 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_389;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_390 = __f0.clone();
t_391 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_391;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_392 = k_std_set_empty_3e935d9a();
t_393 = k_std_set_empty_a40026b3();
t_394 = k_std_set_empty_d71be67b();
t_395 = k_std_set_empty_3e935d9a();
r_403 = Tstrata_kernel_dependencies_Footprint { f_0: t_392, f_1: t_393, f_2: t_394, f_3: t_395 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_396 = __f0;
t_397 = k_std_set_empty_3e935d9a();
t_398 = k_std_set_empty_a40026b3();
t_399 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_400 = k_std_set_empty_d71be67b();
t_401 = k_std_set_insert_a9d5ad60_u(t_399, t_400, v_396);
t_402 = k_std_set_empty_3e935d9a();
r_403 = Tstrata_kernel_dependencies_Footprint { f_0: t_397, f_1: t_398, f_2: t_401, f_3: t_402 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_403;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_404 = __f0.clone();
t_405 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_405;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_406 = k_std_set_empty_3e935d9a();
t_407 = k_std_set_empty_a40026b3();
t_408 = k_std_set_empty_d71be67b();
t_409 = k_std_set_empty_3e935d9a();
r_417 = Tstrata_kernel_dependencies_Footprint { f_0: t_406, f_1: t_407, f_2: t_408, f_3: t_409 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_410 = __f0;
t_411 = k_std_set_empty_3e935d9a();
t_412 = k_std_set_empty_a40026b3();
t_413 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_414 = k_std_set_empty_d71be67b();
t_415 = k_std_set_insert_a9d5ad60_u(t_413, t_414, v_410);
t_416 = k_std_set_empty_3e935d9a();
r_417 = Tstrata_kernel_dependencies_Footprint { f_0: t_411, f_1: t_412, f_2: t_415, f_3: t_416 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_417;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_418 = __f0.clone();
t_419 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_419;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_420 = k_std_set_empty_3e935d9a();
t_421 = k_std_set_empty_a40026b3();
t_422 = k_std_set_empty_d71be67b();
t_423 = k_std_set_empty_3e935d9a();
r_431 = Tstrata_kernel_dependencies_Footprint { f_0: t_420, f_1: t_421, f_2: t_422, f_3: t_423 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_424 = __f0;
t_425 = k_std_set_empty_3e935d9a();
t_426 = k_std_set_empty_a40026b3();
t_427 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_428 = k_std_set_empty_d71be67b();
t_429 = k_std_set_insert_a9d5ad60_u(t_427, t_428, v_424);
t_430 = k_std_set_empty_3e935d9a();
r_431 = Tstrata_kernel_dependencies_Footprint { f_0: t_425, f_1: t_426, f_2: t_429, f_3: t_430 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_431;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_432 = __f0.clone();
t_433 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_433;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_434 = k_std_set_empty_3e935d9a();
t_435 = k_std_set_empty_a40026b3();
t_436 = k_std_set_empty_d71be67b();
t_437 = k_std_set_empty_3e935d9a();
r_445 = Tstrata_kernel_dependencies_Footprint { f_0: t_434, f_1: t_435, f_2: t_436, f_3: t_437 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_438 = __f0;
t_439 = k_std_set_empty_3e935d9a();
t_440 = k_std_set_empty_a40026b3();
t_441 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_442 = k_std_set_empty_d71be67b();
t_443 = k_std_set_insert_a9d5ad60_u(t_441, t_442, v_438);
t_444 = k_std_set_empty_3e935d9a();
r_445 = Tstrata_kernel_dependencies_Footprint { f_0: t_439, f_1: t_440, f_2: t_443, f_3: t_444 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_445;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_446 = __f0.clone();
t_447 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_447;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_448 = k_std_set_empty_3e935d9a();
t_449 = k_std_set_empty_a40026b3();
t_450 = k_std_set_empty_d71be67b();
t_451 = k_std_set_empty_3e935d9a();
r_459 = Tstrata_kernel_dependencies_Footprint { f_0: t_448, f_1: t_449, f_2: t_450, f_3: t_451 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_452 = __f0;
t_453 = k_std_set_empty_3e935d9a();
t_454 = k_std_set_empty_a40026b3();
t_455 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_456 = k_std_set_empty_d71be67b();
t_457 = k_std_set_insert_a9d5ad60_u(t_455, t_456, v_452);
t_458 = k_std_set_empty_3e935d9a();
r_459 = Tstrata_kernel_dependencies_Footprint { f_0: t_453, f_1: t_454, f_2: t_457, f_3: t_458 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_459;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_460 = __f0.clone();
t_461 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_461;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_462 = k_std_set_empty_3e935d9a();
t_463 = k_std_set_empty_a40026b3();
t_464 = k_std_set_empty_d71be67b();
t_465 = k_std_set_empty_3e935d9a();
r_473 = Tstrata_kernel_dependencies_Footprint { f_0: t_462, f_1: t_463, f_2: t_464, f_3: t_465 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_466 = __f0;
t_467 = k_std_set_empty_3e935d9a();
t_468 = k_std_set_empty_a40026b3();
t_469 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_470 = k_std_set_empty_d71be67b();
t_471 = k_std_set_insert_a9d5ad60_u(t_469, t_470, v_466);
t_472 = k_std_set_empty_3e935d9a();
r_473 = Tstrata_kernel_dependencies_Footprint { f_0: t_467, f_1: t_468, f_2: t_471, f_3: t_472 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_473;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_474 = __f0.clone();
v_475 = __f1.clone();
t_476 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_476;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_477 = k_std_set_empty_3e935d9a();
t_478 = k_std_set_empty_a40026b3();
t_479 = k_std_set_empty_d71be67b();
t_480 = k_std_set_empty_3e935d9a();
r_488 = Tstrata_kernel_dependencies_Footprint { f_0: t_477, f_1: t_478, f_2: t_479, f_3: t_480 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_481 = __f0;
t_482 = k_std_set_empty_3e935d9a();
t_483 = k_std_set_empty_a40026b3();
t_484 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_485 = k_std_set_empty_d71be67b();
t_486 = k_std_set_insert_a9d5ad60_u(t_484, t_485, v_481);
t_487 = k_std_set_empty_3e935d9a();
r_488 = Tstrata_kernel_dependencies_Footprint { f_0: t_482, f_1: t_483, f_2: t_486, f_3: t_487 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_488;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_489 = __f0.clone();
t_490 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_490;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_491 = k_std_set_empty_3e935d9a();
t_492 = k_std_set_empty_a40026b3();
t_493 = k_std_set_empty_d71be67b();
t_494 = k_std_set_empty_3e935d9a();
r_502 = Tstrata_kernel_dependencies_Footprint { f_0: t_491, f_1: t_492, f_2: t_493, f_3: t_494 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_495 = __f0;
t_496 = k_std_set_empty_3e935d9a();
t_497 = k_std_set_empty_a40026b3();
t_498 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_499 = k_std_set_empty_d71be67b();
t_500 = k_std_set_insert_a9d5ad60_u(t_498, t_499, v_495);
t_501 = k_std_set_empty_3e935d9a();
r_502 = Tstrata_kernel_dependencies_Footprint { f_0: t_496, f_1: t_497, f_2: t_500, f_3: t_501 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_502;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_503 = __f0.clone();
v_504 = __f1.clone();
t_505 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_505;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_506 = k_std_set_empty_3e935d9a();
t_507 = k_std_set_empty_a40026b3();
t_508 = k_std_set_empty_d71be67b();
t_509 = k_std_set_empty_3e935d9a();
r_517 = Tstrata_kernel_dependencies_Footprint { f_0: t_506, f_1: t_507, f_2: t_508, f_3: t_509 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_510 = __f0;
t_511 = k_std_set_empty_3e935d9a();
t_512 = k_std_set_empty_a40026b3();
t_513 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_514 = k_std_set_empty_d71be67b();
t_515 = k_std_set_insert_a9d5ad60_u(t_513, t_514, v_510);
t_516 = k_std_set_empty_3e935d9a();
r_517 = Tstrata_kernel_dependencies_Footprint { f_0: t_511, f_1: t_512, f_2: t_515, f_3: t_516 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_517;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_518 = __f0.clone();
t_519 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_519;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_520 = k_std_set_empty_3e935d9a();
t_521 = k_std_set_empty_a40026b3();
t_522 = k_std_set_empty_d71be67b();
t_523 = k_std_set_empty_3e935d9a();
r_531 = Tstrata_kernel_dependencies_Footprint { f_0: t_520, f_1: t_521, f_2: t_522, f_3: t_523 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_524 = __f0;
t_525 = k_std_set_empty_3e935d9a();
t_526 = k_std_set_empty_a40026b3();
t_527 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_528 = k_std_set_empty_d71be67b();
t_529 = k_std_set_insert_a9d5ad60_u(t_527, t_528, v_524);
t_530 = k_std_set_empty_3e935d9a();
r_531 = Tstrata_kernel_dependencies_Footprint { f_0: t_525, f_1: t_526, f_2: t_529, f_3: t_530 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_531;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_532 = __f0.clone();
v_533 = __f1.clone();
t_534 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_534;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_535 = k_std_set_empty_3e935d9a();
t_536 = k_std_set_empty_a40026b3();
t_537 = k_std_set_empty_d71be67b();
t_538 = k_std_set_empty_3e935d9a();
r_546 = Tstrata_kernel_dependencies_Footprint { f_0: t_535, f_1: t_536, f_2: t_537, f_3: t_538 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_539 = __f0;
t_540 = k_std_set_empty_3e935d9a();
t_541 = k_std_set_empty_a40026b3();
t_542 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_543 = k_std_set_empty_d71be67b();
t_544 = k_std_set_insert_a9d5ad60_u(t_542, t_543, v_539);
t_545 = k_std_set_empty_3e935d9a();
r_546 = Tstrata_kernel_dependencies_Footprint { f_0: t_540, f_1: t_541, f_2: t_544, f_3: t_545 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_546;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_547 = __f0.clone();
t_548 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_548;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_549 = k_std_set_empty_3e935d9a();
t_550 = k_std_set_empty_a40026b3();
t_551 = k_std_set_empty_d71be67b();
t_552 = k_std_set_empty_3e935d9a();
r_560 = Tstrata_kernel_dependencies_Footprint { f_0: t_549, f_1: t_550, f_2: t_551, f_3: t_552 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_553 = __f0;
t_554 = k_std_set_empty_3e935d9a();
t_555 = k_std_set_empty_a40026b3();
t_556 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_557 = k_std_set_empty_d71be67b();
t_558 = k_std_set_insert_a9d5ad60_u(t_556, t_557, v_553);
t_559 = k_std_set_empty_3e935d9a();
r_560 = Tstrata_kernel_dependencies_Footprint { f_0: t_554, f_1: t_555, f_2: t_558, f_3: t_559 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_560;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_561 = __f0.clone();
v_562 = __f1.clone();
t_563 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_563;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_564 = k_std_set_empty_3e935d9a();
t_565 = k_std_set_empty_a40026b3();
t_566 = k_std_set_empty_d71be67b();
t_567 = k_std_set_empty_3e935d9a();
r_575 = Tstrata_kernel_dependencies_Footprint { f_0: t_564, f_1: t_565, f_2: t_566, f_3: t_567 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_568 = __f0;
t_569 = k_std_set_empty_3e935d9a();
t_570 = k_std_set_empty_a40026b3();
t_571 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_572 = k_std_set_empty_d71be67b();
t_573 = k_std_set_insert_a9d5ad60_u(t_571, t_572, v_568);
t_574 = k_std_set_empty_3e935d9a();
r_575 = Tstrata_kernel_dependencies_Footprint { f_0: t_569, f_1: t_570, f_2: t_573, f_3: t_574 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_575;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_576 = __f0.clone();
t_577 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_577;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_578 = k_std_set_empty_3e935d9a();
t_579 = k_std_set_empty_a40026b3();
t_580 = k_std_set_empty_d71be67b();
t_581 = k_std_set_empty_3e935d9a();
r_589 = Tstrata_kernel_dependencies_Footprint { f_0: t_578, f_1: t_579, f_2: t_580, f_3: t_581 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_582 = __f0;
t_583 = k_std_set_empty_3e935d9a();
t_584 = k_std_set_empty_a40026b3();
t_585 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_586 = k_std_set_empty_d71be67b();
t_587 = k_std_set_insert_a9d5ad60_u(t_585, t_586, v_582);
t_588 = k_std_set_empty_3e935d9a();
r_589 = Tstrata_kernel_dependencies_Footprint { f_0: t_583, f_1: t_584, f_2: t_587, f_3: t_588 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_589;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_590 = __f0.clone();
v_591 = __f1.clone();
t_592 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_593 = k_std_map_get_72d7be2b_u(t_592, a1.f_1, v_590.clone());
{ let __nm_s = t_593;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_607 = k_std_set_empty_3e935d9a();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_594 = __f0;
t_595 = k_std_map_keys_76c50f89(v_594.f_2);
t_596 = k_std_set_empty_3e935d9a();
t_597 = t_596;
t_599 = 0u64;
t_600 = (t_595.len() as u64);
'l_L_601: loop {
__nm_tick("strata.kernel.dependencies.footprint");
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
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_613 = __f0.clone();
t_614 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_614;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_615 = k_std_set_empty_3e935d9a();
t_616 = k_std_set_empty_a40026b3();
t_617 = k_std_set_empty_d71be67b();
t_618 = k_std_set_empty_3e935d9a();
r_626 = Tstrata_kernel_dependencies_Footprint { f_0: t_615, f_1: t_616, f_2: t_617, f_3: t_618 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_619 = __f0;
t_620 = k_std_set_empty_3e935d9a();
t_621 = k_std_set_empty_a40026b3();
t_622 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_623 = k_std_set_empty_d71be67b();
t_624 = k_std_set_insert_a9d5ad60_u(t_622, t_623, v_619);
t_625 = k_std_set_empty_3e935d9a();
r_626 = Tstrata_kernel_dependencies_Footprint { f_0: t_620, f_1: t_621, f_2: t_624, f_3: t_625 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_626;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_627 = __f0.clone();
t_628 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_628;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_629 = k_std_set_empty_3e935d9a();
t_630 = k_std_set_empty_a40026b3();
t_631 = k_std_set_empty_d71be67b();
t_632 = k_std_set_empty_3e935d9a();
r_640 = Tstrata_kernel_dependencies_Footprint { f_0: t_629, f_1: t_630, f_2: t_631, f_3: t_632 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_633 = __f0;
t_634 = k_std_set_empty_3e935d9a();
t_635 = k_std_set_empty_a40026b3();
t_636 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_637 = k_std_set_empty_d71be67b();
t_638 = k_std_set_insert_a9d5ad60_u(t_636, t_637, v_633);
t_639 = k_std_set_empty_3e935d9a();
r_640 = Tstrata_kernel_dependencies_Footprint { f_0: t_634, f_1: t_635, f_2: t_638, f_3: t_639 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_640;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_641 = __f0.clone();
t_642 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_642;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_643 = k_std_set_empty_3e935d9a();
t_644 = k_std_set_empty_a40026b3();
t_645 = k_std_set_empty_d71be67b();
t_646 = k_std_set_empty_3e935d9a();
r_654 = Tstrata_kernel_dependencies_Footprint { f_0: t_643, f_1: t_644, f_2: t_645, f_3: t_646 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_647 = __f0;
t_648 = k_std_set_empty_3e935d9a();
t_649 = k_std_set_empty_a40026b3();
t_650 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_651 = k_std_set_empty_d71be67b();
t_652 = k_std_set_insert_a9d5ad60_u(t_650, t_651, v_647);
t_653 = k_std_set_empty_3e935d9a();
r_654 = Tstrata_kernel_dependencies_Footprint { f_0: t_648, f_1: t_649, f_2: t_652, f_3: t_653 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_654;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_655 = __f0.clone();
t_656 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_656;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_657 = k_std_set_empty_3e935d9a();
t_658 = k_std_set_empty_a40026b3();
t_659 = k_std_set_empty_d71be67b();
t_660 = k_std_set_empty_3e935d9a();
r_668 = Tstrata_kernel_dependencies_Footprint { f_0: t_657, f_1: t_658, f_2: t_659, f_3: t_660 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_661 = __f0;
t_662 = k_std_set_empty_3e935d9a();
t_663 = k_std_set_empty_a40026b3();
t_664 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_665 = k_std_set_empty_d71be67b();
t_666 = k_std_set_insert_a9d5ad60_u(t_664, t_665, v_661);
t_667 = k_std_set_empty_3e935d9a();
r_668 = Tstrata_kernel_dependencies_Footprint { f_0: t_662, f_1: t_663, f_2: t_666, f_3: t_667 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_668;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_669 = __f0.clone();
t_670 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_670;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_671 = k_std_set_empty_3e935d9a();
t_672 = k_std_set_empty_a40026b3();
t_673 = k_std_set_empty_d71be67b();
t_674 = k_std_set_empty_3e935d9a();
r_682 = Tstrata_kernel_dependencies_Footprint { f_0: t_671, f_1: t_672, f_2: t_673, f_3: t_674 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_675 = __f0;
t_676 = k_std_set_empty_3e935d9a();
t_677 = k_std_set_empty_a40026b3();
t_678 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_679 = k_std_set_empty_d71be67b();
t_680 = k_std_set_insert_a9d5ad60_u(t_678, t_679, v_675);
t_681 = k_std_set_empty_3e935d9a();
r_682 = Tstrata_kernel_dependencies_Footprint { f_0: t_676, f_1: t_677, f_2: t_680, f_3: t_681 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_682;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_683 = __f0.clone();
t_684 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_684;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_685 = k_std_set_empty_3e935d9a();
t_686 = k_std_set_empty_a40026b3();
t_687 = k_std_set_empty_d71be67b();
t_688 = k_std_set_empty_3e935d9a();
r_696 = Tstrata_kernel_dependencies_Footprint { f_0: t_685, f_1: t_686, f_2: t_687, f_3: t_688 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_689 = __f0;
t_690 = k_std_set_empty_3e935d9a();
t_691 = k_std_set_empty_a40026b3();
t_692 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_693 = k_std_set_empty_d71be67b();
t_694 = k_std_set_insert_a9d5ad60_u(t_692, t_693, v_689);
t_695 = k_std_set_empty_3e935d9a();
r_696 = Tstrata_kernel_dependencies_Footprint { f_0: t_690, f_1: t_691, f_2: t_694, f_3: t_695 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_696;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_697 = __f0.clone();
t_698 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_698;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_699 = k_std_set_empty_3e935d9a();
t_700 = k_std_set_empty_a40026b3();
t_701 = k_std_set_empty_d71be67b();
t_702 = k_std_set_empty_3e935d9a();
r_710 = Tstrata_kernel_dependencies_Footprint { f_0: t_699, f_1: t_700, f_2: t_701, f_3: t_702 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_703 = __f0;
t_704 = k_std_set_empty_3e935d9a();
t_705 = k_std_set_empty_a40026b3();
t_706 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_707 = k_std_set_empty_d71be67b();
t_708 = k_std_set_insert_a9d5ad60_u(t_706, t_707, v_703);
t_709 = k_std_set_empty_3e935d9a();
r_710 = Tstrata_kernel_dependencies_Footprint { f_0: t_704, f_1: t_705, f_2: t_708, f_3: t_709 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_710;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_711 = __f0.clone();
t_712 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_712;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_713 = k_std_set_empty_3e935d9a();
t_714 = k_std_set_empty_a40026b3();
t_715 = k_std_set_empty_d71be67b();
t_716 = k_std_set_empty_3e935d9a();
r_724 = Tstrata_kernel_dependencies_Footprint { f_0: t_713, f_1: t_714, f_2: t_715, f_3: t_716 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_717 = __f0;
t_718 = k_std_set_empty_3e935d9a();
t_719 = k_std_set_empty_a40026b3();
t_720 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_721 = k_std_set_empty_d71be67b();
t_722 = k_std_set_insert_a9d5ad60_u(t_720, t_721, v_717);
t_723 = k_std_set_empty_3e935d9a();
r_724 = Tstrata_kernel_dependencies_Footprint { f_0: t_718, f_1: t_719, f_2: t_722, f_3: t_723 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_724;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_725 = __f0.clone();
t_726 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_726;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_727 = k_std_set_empty_3e935d9a();
t_728 = k_std_set_empty_a40026b3();
t_729 = k_std_set_empty_d71be67b();
t_730 = k_std_set_empty_3e935d9a();
r_738 = Tstrata_kernel_dependencies_Footprint { f_0: t_727, f_1: t_728, f_2: t_729, f_3: t_730 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_731 = __f0;
t_732 = k_std_set_empty_3e935d9a();
t_733 = k_std_set_empty_a40026b3();
t_734 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_735 = k_std_set_empty_d71be67b();
t_736 = k_std_set_insert_a9d5ad60_u(t_734, t_735, v_731);
t_737 = k_std_set_empty_3e935d9a();
r_738 = Tstrata_kernel_dependencies_Footprint { f_0: t_732, f_1: t_733, f_2: t_736, f_3: t_737 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_738;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_739 = __f0.clone();
v_740 = __f1.clone();
t_741 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_741;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_742 = k_std_set_empty_3e935d9a();
t_743 = k_std_set_empty_a40026b3();
t_744 = k_std_set_empty_d71be67b();
t_745 = k_std_set_empty_3e935d9a();
r_753 = Tstrata_kernel_dependencies_Footprint { f_0: t_742, f_1: t_743, f_2: t_744, f_3: t_745 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_746 = __f0;
t_747 = k_std_set_empty_3e935d9a();
t_748 = k_std_set_empty_a40026b3();
t_749 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_750 = k_std_set_empty_d71be67b();
t_751 = k_std_set_insert_a9d5ad60_u(t_749, t_750, v_746);
t_752 = k_std_set_empty_3e935d9a();
r_753 = Tstrata_kernel_dependencies_Footprint { f_0: t_747, f_1: t_748, f_2: t_751, f_3: t_752 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_753;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_754 = __f0.clone();
t_755 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_755;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_756 = k_std_set_empty_3e935d9a();
t_757 = k_std_set_empty_a40026b3();
t_758 = k_std_set_empty_d71be67b();
t_759 = k_std_set_empty_3e935d9a();
r_767 = Tstrata_kernel_dependencies_Footprint { f_0: t_756, f_1: t_757, f_2: t_758, f_3: t_759 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_760 = __f0;
t_761 = k_std_set_empty_3e935d9a();
t_762 = k_std_set_empty_a40026b3();
t_763 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_764 = k_std_set_empty_d71be67b();
t_765 = k_std_set_insert_a9d5ad60_u(t_763, t_764, v_760);
t_766 = k_std_set_empty_3e935d9a();
r_767 = Tstrata_kernel_dependencies_Footprint { f_0: t_761, f_1: t_762, f_2: t_765, f_3: t_766 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_767;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_768 = __f0.clone();
t_769 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_769;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_770 = k_std_set_empty_3e935d9a();
t_771 = k_std_set_empty_a40026b3();
t_772 = k_std_set_empty_d71be67b();
t_773 = k_std_set_empty_3e935d9a();
r_781 = Tstrata_kernel_dependencies_Footprint { f_0: t_770, f_1: t_771, f_2: t_772, f_3: t_773 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_774 = __f0;
t_775 = k_std_set_empty_3e935d9a();
t_776 = k_std_set_empty_a40026b3();
t_777 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_778 = k_std_set_empty_d71be67b();
t_779 = k_std_set_insert_a9d5ad60_u(t_777, t_778, v_774);
t_780 = k_std_set_empty_3e935d9a();
r_781 = Tstrata_kernel_dependencies_Footprint { f_0: t_775, f_1: t_776, f_2: t_779, f_3: t_780 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_781;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_782 = __f0.clone();
v_783 = __f1.clone();
v_784 = __f2.clone();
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
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_801 = __f0.clone();
v_802 = __f1.clone();
v_803 = __f2.clone();
v_804 = __f3.clone();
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
v_815 = __f0;
t_816 = k_strata_kernel_types_FieldType_ref_target_01044950(v_815.f_2);
{ let __nm_s = t_816;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_824 = k_std_set_empty_3e935d9a();
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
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
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_826 = __f0.clone();
v_827 = __f1.clone();
v_828 = __f2.clone();
v_829 = __f3.clone();
v_830 = __f4.clone();
v_831 = __f5.clone();
t_832 = k_strata_kernel_dependencies_existing_fiel_baf0d425_u(a1, v_826.clone(), v_827.clone());
{ let __nm_s = t_832;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_834 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_833 = __f0;
r_834 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_834) != 0 {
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
t_845 = k_std_set_empty_3e935d9a();
t_846 = k_std_set_empty_a40026b3();
t_847 = k_std_set_empty_d71be67b();
t_848 = k_std_set_empty_3e935d9a();
r_849 = Tstrata_kernel_dependencies_Footprint { f_0: t_845, f_1: t_846, f_2: t_847, f_3: t_848 };
}
r_935 = r_849;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_850 = __f0.clone();
v_851 = __f1.clone();
t_852 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_852;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_853 = k_std_set_empty_3e935d9a();
t_854 = k_std_set_empty_a40026b3();
t_855 = k_std_set_empty_d71be67b();
t_856 = k_std_set_empty_3e935d9a();
r_864 = Tstrata_kernel_dependencies_Footprint { f_0: t_853, f_1: t_854, f_2: t_855, f_3: t_856 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_857 = __f0;
t_858 = k_std_set_empty_3e935d9a();
t_859 = k_std_set_empty_a40026b3();
t_860 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_861 = k_std_set_empty_d71be67b();
t_862 = k_std_set_insert_a9d5ad60_u(t_860, t_861, v_857);
t_863 = k_std_set_empty_3e935d9a();
r_864 = Tstrata_kernel_dependencies_Footprint { f_0: t_858, f_1: t_859, f_2: t_862, f_3: t_863 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_864;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_865 = __f0.clone();
t_866 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_866;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_867 = k_std_set_empty_3e935d9a();
t_868 = k_std_set_empty_a40026b3();
t_869 = k_std_set_empty_d71be67b();
t_870 = k_std_set_empty_3e935d9a();
r_878 = Tstrata_kernel_dependencies_Footprint { f_0: t_867, f_1: t_868, f_2: t_869, f_3: t_870 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_871 = __f0;
t_872 = k_std_set_empty_3e935d9a();
t_873 = k_std_set_empty_a40026b3();
t_874 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_875 = k_std_set_empty_d71be67b();
t_876 = k_std_set_insert_a9d5ad60_u(t_874, t_875, v_871);
t_877 = k_std_set_empty_3e935d9a();
r_878 = Tstrata_kernel_dependencies_Footprint { f_0: t_872, f_1: t_873, f_2: t_876, f_3: t_877 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_878;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_879 = __f0.clone();
t_880 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_880;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_881 = k_std_set_empty_3e935d9a();
t_882 = k_std_set_empty_a40026b3();
t_883 = k_std_set_empty_d71be67b();
t_884 = k_std_set_empty_3e935d9a();
r_892 = Tstrata_kernel_dependencies_Footprint { f_0: t_881, f_1: t_882, f_2: t_883, f_3: t_884 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_885 = __f0;
t_886 = k_std_set_empty_3e935d9a();
t_887 = k_std_set_empty_a40026b3();
t_888 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_889 = k_std_set_empty_d71be67b();
t_890 = k_std_set_insert_a9d5ad60_u(t_888, t_889, v_885);
t_891 = k_std_set_empty_3e935d9a();
r_892 = Tstrata_kernel_dependencies_Footprint { f_0: t_886, f_1: t_887, f_2: t_890, f_3: t_891 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_892;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_893 = __f0.clone();
t_894 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_894;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_895 = k_std_set_empty_3e935d9a();
t_896 = k_std_set_empty_a40026b3();
t_897 = k_std_set_empty_d71be67b();
t_898 = k_std_set_empty_3e935d9a();
r_906 = Tstrata_kernel_dependencies_Footprint { f_0: t_895, f_1: t_896, f_2: t_897, f_3: t_898 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_899 = __f0;
t_900 = k_std_set_empty_3e935d9a();
t_901 = k_std_set_empty_a40026b3();
t_902 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_903 = k_std_set_empty_d71be67b();
t_904 = k_std_set_insert_a9d5ad60_u(t_902, t_903, v_899);
t_905 = k_std_set_empty_3e935d9a();
r_906 = Tstrata_kernel_dependencies_Footprint { f_0: t_900, f_1: t_901, f_2: t_904, f_3: t_905 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_906;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_907 = __f0.clone();
t_908 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_908;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_909 = k_std_set_empty_3e935d9a();
t_910 = k_std_set_empty_a40026b3();
t_911 = k_std_set_empty_d71be67b();
t_912 = k_std_set_empty_3e935d9a();
r_920 = Tstrata_kernel_dependencies_Footprint { f_0: t_909, f_1: t_910, f_2: t_911, f_3: t_912 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_913 = __f0;
t_914 = k_std_set_empty_3e935d9a();
t_915 = k_std_set_empty_a40026b3();
t_916 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_917 = k_std_set_empty_d71be67b();
t_918 = k_std_set_insert_a9d5ad60_u(t_916, t_917, v_913);
t_919 = k_std_set_empty_3e935d9a();
r_920 = Tstrata_kernel_dependencies_Footprint { f_0: t_914, f_1: t_915, f_2: t_918, f_3: t_919 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_920;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_921 = __f0.clone();
t_922 = k_strata_kernel_dependencies_entity_of_3712c0fe(a0);
{ let __nm_s = t_922;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c93d708::C0 => {
t_923 = k_std_set_empty_3e935d9a();
t_924 = k_std_set_empty_a40026b3();
t_925 = k_std_set_empty_d71be67b();
t_926 = k_std_set_empty_3e935d9a();
r_934 = Tstrata_kernel_dependencies_Footprint { f_0: t_923, f_1: t_924, f_2: t_925, f_3: t_926 };
}
__nm_Tstd_Option_2c93d708::C1(__f0) => {
v_927 = __f0;
t_928 = k_std_set_empty_3e935d9a();
t_929 = k_std_set_empty_a40026b3();
t_930 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_931 = k_std_set_empty_d71be67b();
t_932 = k_std_set_insert_a9d5ad60_u(t_930, t_931, v_927);
t_933 = k_std_set_empty_3e935d9a();
r_934 = Tstrata_kernel_dependencies_Footprint { f_0: t_928, f_1: t_929, f_2: t_932, f_3: t_933 };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_934;
}
_ => {
__nm_trap();
}
}
}
return r_935;
}

pub fn k_strata_kernel_dependencies_impact_betwee_82a95028_u(mut a0: Tstrata_kernel_dependencies_Footprint, mut a1: Tstrata_kernel_dependencies_DependencyGraph, mut a2: Tstrata_kernel_dependencies_DependencyGraph) -> Tstd_Set_af8caed9 {
let mut x_0: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut x_1: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_2: Arc<Vec<Tstd_Tuple2_b38f3760>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple3_62490a0d>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple3_62490a0d>> = Arc::new(Vec::new());
let mut t_5: Tstd_Tuple2_b38f3760 = Tstd_Tuple2_b38f3760::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_12: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_13: Tstd_Option_4c40ffcd = Tstd_Option_4c40ffcd::__nm_zero();
let mut v_14: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_15: Tstd_Tuple3_62490a0d = Tstd_Tuple3_62490a0d::__nm_zero();
let mut r_16: Arc<Vec<Tstd_Tuple3_62490a0d>> = Arc::new(Vec::new());
let mut r_17: Arc<Vec<Tstd_Tuple3_62490a0d>> = Arc::new(Vec::new());
let mut x_18: Arc<Vec<Tstd_Tuple3_62490a0d>> = Arc::new(Vec::new());
let mut t_19: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_20: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_21: Tstd_Tuple3_62490a0d = Tstd_Tuple3_62490a0d::__nm_zero();
let mut t_22: u64 = 0u64;
let mut t_23: u64 = 0u64;
let mut t_31: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>);
let mut t_32: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_33: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_34: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_35: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_36: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_37: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_38: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_39: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_40: u8 = 0u8;
let mut t_44: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>);
let mut t_45: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_46: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_47: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_48: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_49: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_50: u8 = 0u8;
let mut t_51: u8 = 0u8;
let mut t_52: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut r_53: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut x_54: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_55: Big = Big::default();
let mut t_56: Big = Big::default();
let mut t_57: Big = Big::default();
let mut t_58: Big = Big::default();
let mut t_59: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_60: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_61: Big = Big::default();
let mut t_62: u64 = 0u64;
let mut t_63: u64 = 0u64;
let mut t_65: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_66: Tstd_Tuple3_62490a0d = Tstd_Tuple3_62490a0d::__nm_zero();
let mut t_67: u64 = 0u64;
let mut t_68: u64 = 0u64;
let mut t_70: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_71: u8 = 0u8;
let mut t_79: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>);
let mut t_80: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_81: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_82: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_83: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_84: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_85: u8 = 0u8;
let mut t_86: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut r_87: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut r_88: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
x_0 = a1.f_0;
x_1 = a2.f_0;
t_2 = k_std_map_entries_1e9d8282(x_0);
t_3 = k_strata_kernel_dependencies_impact_betwee_82a95028_u_k7b91b9df();
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.dependencies.impact_between");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
t_9 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_10 = k_std_set_has_e18df56a_u(t_9, a0.f_2.clone(), t_5.f_0.clone());
t_11 = ((t_10) ^ (1u8));
if (t_11) != 0 {
t_12 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_13 = k_std_map_get_38f59e90_u(t_12, x_1.clone(), t_5.f_0.clone());
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4c40ffcd::C0 => {
r_16 = t_4;
}
__nm_Tstd_Option_4c40ffcd::C1(__f0) => {
v_14 = __f0;
t_15 = Tstd_Tuple3_62490a0d { f_0: t_5.f_0, f_1: t_5.f_1, f_2: v_14 };
r_16 = { let mut __t = t_4; let __v = t_15; __nm_push("strata.kernel.dependencies.impact_between", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_17 = r_16;
} else {
r_17 = t_4;
}
t_4 = r_17;
t_6 = (t_6).wrapping_add(1u64);
}
x_18 = t_4;
t_19 = k_std_set_empty_d71be67b();
t_20 = t_19;
t_22 = 0u64;
t_23 = (x_18.len() as u64);
'l_L_24: loop {
__nm_tick("strata.kernel.dependencies.impact_between");
if ((((t_22) >= (t_23)) as u8)) != 0 {
break 'l_L_24;
} else {
}
t_21 = x_18[__nm_ix(t_22)].clone();
t_31 = { let __c0 = a0.f_0.clone(); (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> u8 { k_strata_kernel_dependencies_impact_betwee_82a95028_u_l_25(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>) };
t_32 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_33 = k_std_Tuple2_cmp_04ec56b6(t_32);
t_34 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_35 = (&*(t_33))(t_34);
t_36 = t_21.f_1.f_1.clone();
t_37 = t_21.f_2.f_1.clone();
t_38 = k_std_set_inter_84826825_u(t_35, t_36, t_37);
t_39 = k_std_set_elements_e635f88a(t_38);
t_40 = k_std_array_any_d95f9cce_u(t_31, t_39);
t_44 = { let __c0 = a0.f_1.clone(); (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> u8 { k_strata_kernel_dependencies_impact_betwee_82a95028_u_l_41(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>) };
t_45 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_46 = t_21.f_1.f_0;
t_47 = t_21.f_2.f_0;
t_48 = k_std_set_inter_dbadedf4_u(t_45, t_46, t_47);
t_49 = k_std_set_elements_f0e6db89(t_48);
t_50 = k_std_array_any_77ece951_u(t_44, t_49);
t_51 = ((t_40) | (t_50));
if (t_51) != 0 {
t_52 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
r_53 = k_std_set_insert_a9d5ad60_u(t_52, t_20, t_21.f_0);
} else {
r_53 = t_20;
}
t_20 = r_53;
t_22 = (t_22).wrapping_add(1u64);
}
x_54 = t_20;
t_55 = Big::S(0i64);
t_56 = __nm_bofu((((x_18.len() as u64)) as u128));
t_57 = Big::S(1i64);
t_58 = __nm_badd(t_56, t_57);
t_59 = k_std_array_range_b5e8a0dd_u(t_55, t_58);
t_60 = x_54;
t_62 = 0u64;
t_63 = (t_59.len() as u64);
'l_L_64: loop {
__nm_tick("strata.kernel.dependencies.impact_between");
if ((((t_62) >= (t_63)) as u8)) != 0 {
break 'l_L_64;
} else {
}
t_61 = t_59[__nm_ix(t_62)].clone();
t_65 = t_60;
t_67 = 0u64;
t_68 = (x_18.len() as u64);
'l_L_69: loop {
__nm_tick("strata.kernel.dependencies.impact_between");
if ((((t_67) >= (t_68)) as u8)) != 0 {
break 'l_L_69;
} else {
}
t_66 = x_18[__nm_ix(t_67)].clone();
t_70 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_71 = k_std_set_has_e18df56a_u(t_70, t_65.clone(), t_66.f_0.clone());
if (t_71) != 0 {
r_88 = t_65;
} else {
t_79 = { let __c0 = t_65.clone(); let __c1 = a0.f_2.clone(); (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> u8 { k_strata_kernel_dependencies_impact_betwee_82a95028_u_l_72(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>) };
t_80 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_81 = t_66.f_1.f_2;
t_82 = t_66.f_2.f_2;
t_83 = k_std_set_inter_0cc153b5_u(t_80, t_81, t_82);
t_84 = k_std_set_elements_1e0e2f82(t_83);
t_85 = k_std_array_any_5533c468_u(t_79, t_84);
if (t_85) != 0 {
t_86 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
r_87 = k_std_set_insert_a9d5ad60_u(t_86, t_65, t_66.f_0);
} else {
r_87 = t_65;
}
r_88 = r_87;
}
t_65 = r_88;
t_67 = (t_67).wrapping_add(1u64);
}
t_60 = t_65;
t_62 = (t_62).wrapping_add(1u64);
}
return t_60;
}

fn k_strata_kernel_dependencies_impact_betwee_82a95028_u_k7b91b9df__nm_init() -> Arc<Vec<Tstd_Tuple3_62490a0d>> {
return Arc::new(Vec::<Tstd_Tuple3_62490a0d>::new());
}

pub fn k_strata_kernel_dependencies_impact_betwee_82a95028_u_k7b91b9df() -> Arc<Vec<Tstd_Tuple3_62490a0d>> { __nm_konst(3196379971479526658u64, "k_strata_kernel_dependencies_impact_betwee_82a95028_u_k7b91b9df", k_strata_kernel_dependencies_impact_betwee_82a95028_u_k7b91b9df__nm_init) }

pub fn k_strata_kernel_dependencies_impact_betwee_82a95028_u_l_25(mut cp_30: Tstd_Set_bdc8c710, mut a0: Tstd_Tuple2_8f02d251) -> u8 {
let mut t_26: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_27: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_28: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_29: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
t_26 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_27 = k_std_Tuple2_cmp_04ec56b6(t_26);
t_28 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_29 = (&*(t_27))(t_28);
return k_std_set_has_fc4c0a4e_u(t_29, cp_30, a0);
}

pub fn k_strata_kernel_dependencies_impact_betwee_82a95028_u_l_41(mut cp_43: Tstd_Set_ea0251ef, mut a0: Tstrata_types_ObjectTypeId) -> u8 {
let mut t_42: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
t_42 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
return k_std_set_has_8a7a6b7d_u(t_42, cp_43, a0);
}

pub fn k_strata_kernel_dependencies_impact_betwee_82a95028_u_l_72(mut cp_74: Tstd_Set_af8caed9, mut cp_77: Tstd_Set_af8caed9, mut a0: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_73: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_75: u8 = 0u8;
let mut t_76: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_78: u8 = 0u8;
t_73 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_75 = k_std_set_has_e18df56a_u(t_73, cp_74, a0.clone());
t_76 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_78 = k_std_set_has_e18df56a_u(t_76, cp_77, a0);
return ((t_75) | (t_78));
}

pub fn k_strata_kernel_dependencies_same_or_wider_7224cb26_u(mut a0: Tstrata_types_FieldType, mut a1: Tstrata_types_FieldType) -> u8 {
let mut t_0: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_1: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_3: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_8: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_9: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_10: u64 = 0u64;
let mut v_11: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_12: u8 = 0u8;
let mut v_13: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_16: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_17: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_18: u64 = 0u64;
let mut v_19: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_20: u8 = 0u8;
let mut v_21: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_22: u64 = 0u64;
let mut v_23: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut t_24: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_26: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_27: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_28: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_29: u64 = 0u64;
let mut v_30: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_31: u8 = 0u8;
let mut r_32: u8 = 0u8;
let mut tcp_a0: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut tcp_a1: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.dependencies.same_or_wider");
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
t_0 = k_strata_kernel_dependencies_same_or_wider_7224cb26_u_k126744ec();
r_32 = k_strata_types_FieldType_eq_ed28b960_u(t_0, a1);
}
__nm_Tstrata_types_FieldType::C1 => {
t_1 = k_strata_kernel_dependencies_same_or_wider_7224cb26_u_k8ee72604();
r_32 = k_strata_types_FieldType_eq_ed28b960_u(t_1, a1);
}
__nm_Tstrata_types_FieldType::C2 => {
t_2 = k_strata_kernel_dependencies_same_or_wider_7224cb26_u_kfa15c366();
r_32 = k_strata_types_FieldType_eq_ed28b960_u(t_2, a1);
}
__nm_Tstrata_types_FieldType::C3 => {
t_3 = k_strata_kernel_dependencies_same_or_wider_7224cb26_u_kd84a9beb();
r_32 = k_strata_types_FieldType_eq_ed28b960_u(t_3, a1);
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_4 = __f0;
v_5 = __f1;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_12 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_12 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_12 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_12 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_6 = __f0;
v_7 = __f1;
r_12 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_4, v_6);
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_8 = __f0;
r_12 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_9 = __f0;
v_10 = __f1;
v_11 = __f2;
r_12 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_12 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_32 = r_12;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_13 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_20 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_20 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_20 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_20 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_14 = __f0;
v_15 = __f1;
r_20 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_16 = __f0;
tcp_a0 = v_13;
tcp_a1 = v_16;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_17 = __f0;
v_18 = __f1;
v_19 = __f2;
r_20 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_20 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_32 = r_20;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_21 = __f0;
v_22 = __f1;
v_23 = __f2;
t_24 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C6(v_21, v_22, v_23)) };
r_32 = k_strata_types_FieldType_eq_ed28b960_u(t_24, a1);
}
__nm_Tstrata_types_FieldType::C7 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_31 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_31 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_31 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_31 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_25 = __f0;
v_26 = __f1;
r_31 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_27 = __f0;
r_31 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_28 = __f0;
v_29 = __f1;
v_30 = __f2;
r_31 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_31 = 1u8;
}
_ => {
__nm_trap();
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

pub fn k_strata_kernel_evolution_PinBook_is_pinne_251ff849_u(mut a0: Tstrata_kernel_evolution_PinBook, mut a1: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
t_0 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
return k_std_map_has_0415908f_u(t_0, a0.f_1, a1);
}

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
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut r_12: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_13: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = k_std_str_trim_f3b21b62(a1.clone());
t_1 = __nm_bofu(((__nm_sblen(&*{t_0})) as u128));
t_2 = Big::S(0i64);
t_3 = __nm_beq(t_1, t_2);
if (t_3) != 0 {
r_13 = k_strata_kernel_holds_approver_problem_c6c0a820_u_k45ea362f();
} else {
t_4 = k_strata_kernel_capabilities_is_product_fo_509ee255(a1.clone());
t_5 = k_strata_kernel_capabilities_is_declared_8719de03_u(a0, a1.clone());
t_6 = ((t_5) ^ (1u8));
t_7 = ((t_4) & (t_6));
if (t_7) != 0 {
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

pub fn k_strata_kernel_holds_change_of_433a459d(mut a0: Tstrata_types_Intent) -> Tstd_Option_78041ebc {
let mut v_0: Arc<String> = Arc::new(String::new());
let mut v_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_2: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_3: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_4: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut v_5: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_6: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_7: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_8: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_9: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_12: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_13: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_14: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_15: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_16: Arc<String> = Arc::new(String::new());
let mut v_17: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_18: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_19: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_20: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_21: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_22: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_23: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_24: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_25: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_26: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_27: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_28: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_29: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_30: Arc<String> = Arc::new(String::new());
let mut v_31: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_32: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_33: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_34: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_36: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_38: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_39: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_40: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_41: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_42: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_43: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_44: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_45: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_46: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_47: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_48: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut v_49: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_50: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_51: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_52: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_53: u64 = 0u64;
let mut t_54: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_55: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_56: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_57: Arc<String> = Arc::new(String::new());
let mut t_58: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_59: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut v_60: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut v_61: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_62: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_63: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_64: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_65: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_66: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_67: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_68: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_69: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_70: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_71: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_72: u64 = 0u64;
let mut v_73: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_74: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_75: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_76: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_77: Tstd_Option_78041ebc = Tstd_Option_78041ebc::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_77 = k_strata_kernel_holds_change_of_433a459d_k144834bc();
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_2 = __f0;
v_3 = __f1;
v_4 = __f2;
r_77 = k_strata_kernel_holds_change_of_433a459d_k144834bc();
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_5 = __f0;
v_6 = __f1;
t_7 = Tstrata_types_HeldChange { v: Arc::new(__nm_Tstrata_types_HeldChange::C1(v_5, v_6)) };
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C1(t_7)) };
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_8 = __f0;
v_9 = __f1;
v_10 = __f2;
v_11 = __f3;
r_77 = k_strata_kernel_holds_change_of_433a459d_k144834bc();
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_12 = __f0;
v_13 = __f1;
t_14 = Tstrata_types_HeldChange { v: Arc::new(__nm_Tstrata_types_HeldChange::C2(v_12, v_13)) };
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C1(t_14)) };
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_15 = __f0;
v_16 = __f1;
r_77 = k_strata_kernel_holds_change_of_433a459d_k144834bc();
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_17 = __f0;
v_18 = __f1;
t_19 = Tstrata_types_HeldChange { v: Arc::new(__nm_Tstrata_types_HeldChange::C3(v_17, v_18)) };
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C1(t_19)) };
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_20 = __f0;
v_21 = __f1;
t_22 = Tstrata_types_HeldChange { v: Arc::new(__nm_Tstrata_types_HeldChange::C4(v_20, v_21)) };
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C1(t_22)) };
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_23 = __f0;
v_24 = __f1;
t_25 = Tstrata_types_HeldChange { v: Arc::new(__nm_Tstrata_types_HeldChange::C5(v_23, v_24)) };
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C1(t_25)) };
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_26 = __f0;
v_27 = __f1;
t_28 = Tstrata_types_HeldChange { v: Arc::new(__nm_Tstrata_types_HeldChange::C6(v_26, v_27)) };
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C1(t_28)) };
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_29 = __f0;
v_30 = __f1;
v_31 = __f2;
t_32 = Tstrata_types_HeldChange { v: Arc::new(__nm_Tstrata_types_HeldChange::C7(v_29, v_30, v_31)) };
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C1(t_32)) };
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_33 = __f0;
r_77 = k_strata_kernel_holds_change_of_433a459d_k144834bc();
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_34 = __f0;
r_77 = k_strata_kernel_holds_change_of_433a459d_k144834bc();
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_35 = __f0;
v_36 = __f1;
r_77 = k_strata_kernel_holds_change_of_433a459d_k144834bc();
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_37 = __f0;
v_38 = __f1;
v_39 = __f2;
v_40 = __f3;
r_77 = k_strata_kernel_holds_change_of_433a459d_k144834bc();
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_41 = __f0;
v_42 = __f1;
v_43 = __f2;
r_77 = k_strata_kernel_holds_change_of_433a459d_k144834bc();
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_44 = __f0;
v_45 = __f1;
v_46 = __f2;
v_47 = __f3;
v_48 = __f4;
r_77 = k_strata_kernel_holds_change_of_433a459d_k144834bc();
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_49 = __f0;
v_50 = __f1;
v_51 = __f2;
v_52 = __f3;
v_53 = __f4;
t_54 = Tstrata_types_HeldChange { v: Arc::new(__nm_Tstrata_types_HeldChange::C8(v_49, v_50, v_51, v_52, v_53)) };
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C1(t_54)) };
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_55 = __f0;
v_56 = __f1;
v_57 = __f2;
t_58 = Tstrata_types_HeldChange { v: Arc::new(__nm_Tstrata_types_HeldChange::C0(v_55, v_56, v_57)) };
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C1(t_58)) };
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_59 = __f0;
r_77 = k_strata_kernel_holds_change_of_433a459d_k144834bc();
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_60 = __f0;
r_77 = k_strata_kernel_holds_change_of_433a459d_k144834bc();
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_61 = __f0;
v_62 = __f1;
r_77 = k_strata_kernel_holds_change_of_433a459d_k144834bc();
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_63 = __f0;
v_64 = __f1;
r_77 = k_strata_kernel_holds_change_of_433a459d_k144834bc();
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_65 = __f0;
v_66 = __f1;
r_77 = k_strata_kernel_holds_change_of_433a459d_k144834bc();
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_67 = __f0;
v_68 = __f1;
v_69 = __f2;
r_77 = k_strata_kernel_holds_change_of_433a459d_k144834bc();
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_70 = __f0;
v_71 = __f1;
v_72 = __f2;
v_73 = __f3;
r_77 = k_strata_kernel_holds_change_of_433a459d_k144834bc();
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_74 = __f0;
v_75 = __f1;
v_76 = __f2;
r_77 = k_strata_kernel_holds_change_of_433a459d_k144834bc();
}
_ => {
__nm_trap();
}
}
}
return r_77;
}

fn k_strata_kernel_holds_change_of_433a459d_k144834bc__nm_init() -> Tstd_Option_78041ebc {
return Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C0) };
}

pub fn k_strata_kernel_holds_change_of_433a459d_k144834bc() -> Tstd_Option_78041ebc { __nm_konst(5502222607396984864u64, "k_strata_kernel_holds_change_of_433a459d_k144834bc", k_strata_kernel_holds_change_of_433a459d_k144834bc__nm_init) }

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
let mut t_0: Big = Big::default();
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
let mut t_26: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
t_26 = k_strata_kernel_holds_file_a8909d19_u_k5e1bf241();
return k_strata_types_HoldState_eq_953db6cf_u(a0.f_10, t_26);
}

pub fn k_strata_kernel_holds_file_a8909d19_u_l_60(mut cp_62: u64, mut cp_69: Tstrata_types_Context, mut a0: Tstd_Tuple2_e6fda874) -> u8 {
let mut t_61: u64 = 0u64;
let mut t_63: u8 = 0u8;
let mut t_64: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut t_65: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut t_66: u8 = 0u8;
let mut t_67: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_68: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_70: i64 = 0i64;
let mut t_71: Big = Big::default();
let mut t_72: Big = Big::default();
let mut t_73: Big = Big::default();
let mut t_74: i64 = 0i64;
let mut t_75: Big = Big::default();
let mut r_76: u8 = 0u8;
let mut t_77: u8 = 0u8;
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
let mut t_0: Tstrata_types_Result_97c8c0c9 = Tstrata_types_Result_97c8c0c9::__nm_zero();
let mut v_1: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_7: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_10: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_11: Arc<String> = Arc::new(String::new());
let mut v_12: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_13: Tstrata_types_Result_e830d00b = Tstrata_types_Result_e830d00b::__nm_zero();
t_0 = k_strata_kernel_holds_witness_52016e7b_u(a0, a1.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_97c8c0c9::C0(__f0) => {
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
let mut v_0: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_1: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_4: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_5: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_6: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_7: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_8: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_9: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_10: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_11: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_12: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_13: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_14: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_15: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_16: Arc<String> = Arc::new(String::new());
let mut v_17: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_18: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_19: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_20: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_21: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_22: u64 = 0u64;
let mut r_23: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_HeldChange::C0(__f0, __f1, __f2) => {
v_0 = __f0;
v_1 = __f1;
v_2 = __f2;
r_23 = k_strata_kernel_holds_intent_name_02dcf8c8_k7e2914c1();
}
__nm_Tstrata_types_HeldChange::C1(__f0, __f1) => {
v_3 = __f0;
v_4 = __f1;
r_23 = k_strata_kernel_holds_intent_name_02dcf8c8_kc402669b();
}
__nm_Tstrata_types_HeldChange::C2(__f0, __f1) => {
v_5 = __f0;
v_6 = __f1;
r_23 = k_strata_kernel_holds_intent_name_02dcf8c8_k8b8f24ab();
}
__nm_Tstrata_types_HeldChange::C3(__f0, __f1) => {
v_7 = __f0;
v_8 = __f1;
r_23 = k_strata_kernel_holds_intent_name_02dcf8c8_k2ac6315d();
}
__nm_Tstrata_types_HeldChange::C4(__f0, __f1) => {
v_9 = __f0;
v_10 = __f1;
r_23 = k_strata_kernel_holds_intent_name_02dcf8c8_k07d06aee();
}
__nm_Tstrata_types_HeldChange::C5(__f0, __f1) => {
v_11 = __f0;
v_12 = __f1;
r_23 = k_strata_kernel_holds_intent_name_02dcf8c8_k533bba85();
}
__nm_Tstrata_types_HeldChange::C6(__f0, __f1) => {
v_13 = __f0;
v_14 = __f1;
r_23 = k_strata_kernel_holds_intent_name_02dcf8c8_kef81eb6d();
}
__nm_Tstrata_types_HeldChange::C7(__f0, __f1, __f2) => {
v_15 = __f0;
v_16 = __f1;
v_17 = __f2;
r_23 = k_strata_kernel_holds_intent_name_02dcf8c8_kbe8a236b();
}
__nm_Tstrata_types_HeldChange::C8(__f0, __f1, __f2, __f3, __f4) => {
v_18 = __f0;
v_19 = __f1;
v_20 = __f2;
v_21 = __f3;
v_22 = __f4;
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

pub fn k_strata_kernel_holds_names_7e981c9f_u(mut a0: Tstrata_types_HoldTarget, mut a1: Tstrata_types_TenantState, mut a2: Tstrata_types_HeldChange) -> u8 {
let mut v_0: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_1: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_2: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_3: Arc<String> = Arc::new(String::new());
let mut v_4: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_5: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_6: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_7: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_8: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_9: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_10: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_11: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_12: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_13: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_14: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_15: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_16: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_17: Arc<String> = Arc::new(String::new());
let mut v_18: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_19: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_20: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_21: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_22: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_23: u64 = 0u64;
let mut r_24: u8 = 0u8;
let mut v_25: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_26: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_27: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_28: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_29: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_30: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_31: Arc<String> = Arc::new(String::new());
let mut v_32: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_33: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_34: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_35: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_36: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_37: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_38: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_39: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_40: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_41: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_42: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_43: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_44: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_45: Arc<String> = Arc::new(String::new());
let mut v_46: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_47: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_48: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_49: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_50: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_51: u64 = 0u64;
let mut r_52: u8 = 0u8;
let mut r_53: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_HoldTarget::C0(__f0) => {
v_0 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_HeldChange::C0(__f0, __f1, __f2) => {
v_1 = __f0;
v_2 = __f1;
v_3 = __f2;
r_24 = k_strata_types_TenantOperationId_eq_14ff8681_u(v_0, v_1);
}
__nm_Tstrata_types_HeldChange::C1(__f0, __f1) => {
v_4 = __f0;
v_5 = __f1;
r_24 = 0u8;
}
__nm_Tstrata_types_HeldChange::C2(__f0, __f1) => {
v_6 = __f0;
v_7 = __f1;
r_24 = 0u8;
}
__nm_Tstrata_types_HeldChange::C3(__f0, __f1) => {
v_8 = __f0;
v_9 = __f1;
r_24 = 0u8;
}
__nm_Tstrata_types_HeldChange::C4(__f0, __f1) => {
v_10 = __f0;
v_11 = __f1;
r_24 = 0u8;
}
__nm_Tstrata_types_HeldChange::C5(__f0, __f1) => {
v_12 = __f0;
v_13 = __f1;
r_24 = 0u8;
}
__nm_Tstrata_types_HeldChange::C6(__f0, __f1) => {
v_14 = __f0;
v_15 = __f1;
r_24 = 0u8;
}
__nm_Tstrata_types_HeldChange::C7(__f0, __f1, __f2) => {
v_16 = __f0;
v_17 = __f1;
v_18 = __f2;
r_24 = 0u8;
}
__nm_Tstrata_types_HeldChange::C8(__f0, __f1, __f2, __f3, __f4) => {
v_19 = __f0;
v_20 = __f1;
v_21 = __f2;
v_22 = __f3;
v_23 = __f4;
r_24 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_53 = r_24;
}
__nm_Tstrata_types_HoldTarget::C1(__f0) => {
v_25 = __f0;
t_26 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_27 = k_strata_kernel_holds_roles_touched_2f2b29be_u(a1, a2);
r_53 = k_std_set_has_4580e789_u(t_26, t_27, v_25);
}
__nm_Tstrata_types_HoldTarget::C2(__f0) => {
v_28 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_HeldChange::C0(__f0, __f1, __f2) => {
v_29 = __f0;
v_30 = __f1;
v_31 = __f2;
r_52 = 0u8;
}
__nm_Tstrata_types_HeldChange::C1(__f0, __f1) => {
v_32 = __f0;
v_33 = __f1;
r_52 = 0u8;
}
__nm_Tstrata_types_HeldChange::C2(__f0, __f1) => {
v_34 = __f0;
v_35 = __f1;
r_52 = 0u8;
}
__nm_Tstrata_types_HeldChange::C3(__f0, __f1) => {
v_36 = __f0;
v_37 = __f1;
r_52 = 0u8;
}
__nm_Tstrata_types_HeldChange::C4(__f0, __f1) => {
v_38 = __f0;
v_39 = __f1;
r_52 = 0u8;
}
__nm_Tstrata_types_HeldChange::C5(__f0, __f1) => {
v_40 = __f0;
v_41 = __f1;
r_52 = 0u8;
}
__nm_Tstrata_types_HeldChange::C6(__f0, __f1) => {
v_42 = __f0;
v_43 = __f1;
r_52 = 0u8;
}
__nm_Tstrata_types_HeldChange::C7(__f0, __f1, __f2) => {
v_44 = __f0;
v_45 = __f1;
v_46 = __f2;
r_52 = 0u8;
}
__nm_Tstrata_types_HeldChange::C8(__f0, __f1, __f2, __f3, __f4) => {
v_47 = __f0;
v_48 = __f1;
v_49 = __f2;
v_50 = __f3;
v_51 = __f4;
r_52 = k_strata_types_SettingId_eq_2c123bba_u(v_28, v_47);
}
_ => {
__nm_trap();
}
}
}
r_53 = r_52;
}
_ => {
__nm_trap();
}
}
}
return r_53;
}

pub fn k_strata_kernel_holds_number_of_8700ed1c(mut a0: Tstrata_types_HeldOperationId) -> u64 {
let mut x_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: u64 = 0u64;
let mut r_9: Arc<String> = Arc::new(String::new());
let mut x_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: u8 = 0u8;
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u64 = 0u64;
let mut r_19: Arc<String> = Arc::new(String::new());
let mut x_20: Arc<String> = Arc::new(String::new());
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: u8 = 0u8;
let mut t_25: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_26: u8 = 0u8;
let mut x_27: u8 = 0u8;
let mut t_28: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: u32 = 0u32;
let mut t_32: u64 = 0u64;
let mut t_33: u64 = 0u64;
let mut t_35: Big = Big::default();
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut x_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: u8 = 0u8;
let mut t_43: Big = Big::default();
let mut r_44: u64 = 0u64;
let mut t_45: Big = Big::default();
let mut r_46: u64 = 0u64;
x_0 = a0.f_0;
t_1 = k_strata_kernel_holds_number_of_8700ed1c_ke01c8c46();
t_2 = k_std_str_starts_with_27c40306_u(x_0.clone(), t_1);
if (t_2) != 0 {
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
t_41 = k_strata_kernel_holds_number_of_8700ed1c_k4233f6ce();
t_42 = __nm_ble(x_40.clone(), t_41);
if (t_42) != 0 {
if (((__nm_blt(x_40.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), x_40.clone())))) != 0 {
__nm_fail("strata.kernel.holds.number_of", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
r_44 = ((__nm_btos(x_40)) as u64);
} else {
t_43 = Big::S(0i64);
if (((__nm_blt(t_43.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_43.clone())))) != 0 {
__nm_fail("strata.kernel.holds.number_of", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
r_44 = ((__nm_btos(t_43)) as u64);
}
r_46 = r_44;
} else {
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

pub fn k_strata_kernel_holds_params_of_785dfc91(mut a0: Tstrata_types_HeldChange) -> Tstd_Map_7ba94ddd {
let mut v_0: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_1: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_4: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_8: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_11: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_14: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_17: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_18: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_19: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_20: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_21: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_22: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_25: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_28: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_31: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_32: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_33: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_34: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_35: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_36: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_39: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_42: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_45: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_46: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_47: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_48: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_49: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_50: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_53: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_56: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_59: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_60: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_61: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_62: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_63: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_64: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_67: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_70: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_73: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_74: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_75: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_76: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_77: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_78: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_81: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_84: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_87: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_88: Arc<String> = Arc::new(String::new());
let mut v_89: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_90: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_91: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_92: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_93: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_96: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_99: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_102: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_103: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_104: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_105: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_106: u64 = 0u64;
let mut t_107: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_108: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_109: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_110: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_111: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_112: Arc<String> = Arc::new(String::new());
let mut t_113: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_114: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_115: Arc<String> = Arc::new(String::new());
let mut r_116: Arc<String> = Arc::new(String::new());
let mut t_117: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_118: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_119: Arc<String> = Arc::new(String::new());
let mut v_120: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut r_121: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_122: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_123: Arc<String> = Arc::new(String::new());
let mut v_124: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_125: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_126: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_HeldChange::C0(__f0, __f1, __f2) => {
v_0 = __f0;
v_1 = __f1;
v_2 = __f2;
r_126 = v_1;
}
__nm_Tstrata_types_HeldChange::C1(__f0, __f1) => {
v_3 = __f0;
v_4 = __f1;
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_8 = k_std_map_empty_a5915e25();
t_9 = k_strata_kernel_holds_params_of_785dfc91_k5c40e55d();
t_10 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_3.f_0)) };
t_11 = k_std_map_insert_6f72ce72_u(t_7, t_8, t_9, t_10);
t_12 = k_strata_kernel_holds_params_of_785dfc91_kf8be24d7();
t_13 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_4.f_0)) };
t_14 = k_std_map_insert_6f72ce72_u(t_6, t_11, t_12, t_13);
t_15 = k_strata_kernel_holds_params_of_785dfc91_k4792ec9f();
t_16 = k_strata_kernel_holds_params_of_785dfc91_k3ebe83a0();
r_126 = k_std_map_insert_6f72ce72_u(t_5, t_14, t_15, t_16);
}
__nm_Tstrata_types_HeldChange::C2(__f0, __f1) => {
v_17 = __f0;
v_18 = __f1;
t_19 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_20 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_21 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_22 = k_std_map_empty_a5915e25();
t_23 = k_strata_kernel_holds_params_of_785dfc91_k5c40e55d();
t_24 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_17.f_0)) };
t_25 = k_std_map_insert_6f72ce72_u(t_21, t_22, t_23, t_24);
t_26 = k_strata_kernel_holds_params_of_785dfc91_kf8be24d7();
t_27 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_18.f_0)) };
t_28 = k_std_map_insert_6f72ce72_u(t_20, t_25, t_26, t_27);
t_29 = k_strata_kernel_holds_params_of_785dfc91_k4792ec9f();
t_30 = k_strata_kernel_holds_params_of_785dfc91_k8b172145();
r_126 = k_std_map_insert_6f72ce72_u(t_19, t_28, t_29, t_30);
}
__nm_Tstrata_types_HeldChange::C3(__f0, __f1) => {
v_31 = __f0;
v_32 = __f1;
t_33 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_34 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_35 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_36 = k_std_map_empty_a5915e25();
t_37 = k_strata_kernel_holds_params_of_785dfc91_k19c0bdeb();
t_38 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_31.f_0)) };
t_39 = k_std_map_insert_6f72ce72_u(t_35, t_36, t_37, t_38);
t_40 = k_strata_kernel_holds_params_of_785dfc91_kf8be24d7();
t_41 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_32.f_0)) };
t_42 = k_std_map_insert_6f72ce72_u(t_34, t_39, t_40, t_41);
t_43 = k_strata_kernel_holds_params_of_785dfc91_k4792ec9f();
t_44 = k_strata_kernel_holds_params_of_785dfc91_k3ebe83a0();
r_126 = k_std_map_insert_6f72ce72_u(t_33, t_42, t_43, t_44);
}
__nm_Tstrata_types_HeldChange::C4(__f0, __f1) => {
v_45 = __f0;
v_46 = __f1;
t_47 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_48 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_49 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_50 = k_std_map_empty_a5915e25();
t_51 = k_strata_kernel_holds_params_of_785dfc91_k19c0bdeb();
t_52 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_45.f_0)) };
t_53 = k_std_map_insert_6f72ce72_u(t_49, t_50, t_51, t_52);
t_54 = k_strata_kernel_holds_params_of_785dfc91_kf8be24d7();
t_55 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_46.f_0)) };
t_56 = k_std_map_insert_6f72ce72_u(t_48, t_53, t_54, t_55);
t_57 = k_strata_kernel_holds_params_of_785dfc91_k4792ec9f();
t_58 = k_strata_kernel_holds_params_of_785dfc91_k8b172145();
r_126 = k_std_map_insert_6f72ce72_u(t_47, t_56, t_57, t_58);
}
__nm_Tstrata_types_HeldChange::C5(__f0, __f1) => {
v_59 = __f0;
v_60 = __f1;
t_61 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_62 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_63 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_64 = k_std_map_empty_a5915e25();
t_65 = k_strata_kernel_holds_params_of_785dfc91_k19c0bdeb();
t_66 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_59.f_0)) };
t_67 = k_std_map_insert_6f72ce72_u(t_63, t_64, t_65, t_66);
t_68 = k_strata_kernel_holds_params_of_785dfc91_k5c40e55d();
t_69 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_60.f_0)) };
t_70 = k_std_map_insert_6f72ce72_u(t_62, t_67, t_68, t_69);
t_71 = k_strata_kernel_holds_params_of_785dfc91_k4792ec9f();
t_72 = k_strata_kernel_holds_params_of_785dfc91_kbd35af82();
r_126 = k_std_map_insert_6f72ce72_u(t_61, t_70, t_71, t_72);
}
__nm_Tstrata_types_HeldChange::C6(__f0, __f1) => {
v_73 = __f0;
v_74 = __f1;
t_75 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_76 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_77 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_78 = k_std_map_empty_a5915e25();
t_79 = k_strata_kernel_holds_params_of_785dfc91_k19c0bdeb();
t_80 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_73.f_0)) };
t_81 = k_std_map_insert_6f72ce72_u(t_77, t_78, t_79, t_80);
t_82 = k_strata_kernel_holds_params_of_785dfc91_k5c40e55d();
t_83 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_74.f_0)) };
t_84 = k_std_map_insert_6f72ce72_u(t_76, t_81, t_82, t_83);
t_85 = k_strata_kernel_holds_params_of_785dfc91_k4792ec9f();
t_86 = k_strata_kernel_holds_params_of_785dfc91_kfd1ba87c();
r_126 = k_std_map_insert_6f72ce72_u(t_75, t_84, t_85, t_86);
}
__nm_Tstrata_types_HeldChange::C7(__f0, __f1, __f2) => {
v_87 = __f0;
v_88 = __f1;
v_89 = __f2;
t_90 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_91 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_92 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_93 = k_std_map_empty_a5915e25();
t_94 = k_strata_kernel_holds_params_of_785dfc91_k7f388218();
t_95 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_87.f_0)) };
t_96 = k_std_map_insert_6f72ce72_u(t_92, t_93, t_94, t_95);
t_97 = k_strata_kernel_holds_params_of_785dfc91_kf20021ce();
t_98 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_88)) };
t_99 = k_std_map_insert_6f72ce72_u(t_91, t_96, t_97, t_98);
t_100 = k_strata_kernel_holds_params_of_785dfc91_k4792ec9f();
t_101 = k_strata_kernel_holds_params_of_785dfc91_k0700a244();
r_126 = k_std_map_insert_6f72ce72_u(t_90, t_99, t_100, t_101);
}
__nm_Tstrata_types_HeldChange::C8(__f0, __f1, __f2, __f3, __f4) => {
v_102 = __f0;
v_103 = __f1;
v_104 = __f2;
v_105 = __f3;
v_106 = __f4;
t_107 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_108 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_109 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_110 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_111 = k_std_map_empty_a5915e25();
t_112 = k_strata_kernel_holds_params_of_785dfc91_kef9cc794();
t_113 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_102.f_0)) };
t_114 = k_std_map_insert_6f72ce72_u(t_110, t_111, t_112, t_113);
t_115 = k_strata_kernel_holds_params_of_785dfc91_k87ef158c();
{ let __nm_s = v_103;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingLevel::C0 => {
r_116 = k_strata_kernel_holds_params_of_785dfc91_k49e1e749();
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_116 = k_strata_kernel_holds_params_of_785dfc91_k0b7c55ac();
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_116 = k_strata_kernel_holds_params_of_785dfc91_k19c0bdeb();
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_116 = k_strata_kernel_holds_params_of_785dfc91_k546e3cd8();
}
_ => {
__nm_trap();
}
}
}
t_117 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(r_116)) };
t_118 = k_std_map_insert_6f72ce72_u(t_109, t_114, t_115, t_117);
t_119 = k_strata_kernel_holds_params_of_785dfc91_k19c0bdeb();
{ let __nm_s = v_104;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_55a4d743::C0 => {
r_121 = k_strata_kernel_holds_params_of_785dfc91_k2c96e914();
}
__nm_Tstd_Option_55a4d743::C1(__f0) => {
v_120 = __f0;
r_121 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_120.f_0)) };
}
_ => {
__nm_trap();
}
}
}
t_122 = k_std_map_insert_6f72ce72_u(t_108, t_118, t_119, r_121);
t_123 = k_strata_kernel_holds_params_of_785dfc91_k31965a80();
{ let __nm_s = v_105;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_125 = k_strata_kernel_holds_params_of_785dfc91_k2c96e914();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_124 = __f0;
r_125 = v_124;
}
_ => {
__nm_trap();
}
}
}
r_126 = k_std_map_insert_6f72ce72_u(t_107, t_122, t_123, r_125);
}
_ => {
__nm_trap();
}
}
}
return r_126;
}

fn k_strata_kernel_holds_params_of_785dfc91_k0700a244__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::from("invite")))) };
}

pub fn k_strata_kernel_holds_params_of_785dfc91_k0700a244() -> Tstrata_types_Value { __nm_konst(14749231787093171635u64, "k_strata_kernel_holds_params_of_785dfc91_k0700a244", k_strata_kernel_holds_params_of_785dfc91_k0700a244__nm_init) }

fn k_strata_kernel_holds_params_of_785dfc91_k0b7c55ac__nm_init() -> Arc<String> {
return Arc::new(String::from("tenant"));
}

pub fn k_strata_kernel_holds_params_of_785dfc91_k0b7c55ac() -> Arc<String> { __nm_konst(15106135930220853415u64, "k_strata_kernel_holds_params_of_785dfc91_k0b7c55ac", k_strata_kernel_holds_params_of_785dfc91_k0b7c55ac__nm_init) }

fn k_strata_kernel_holds_params_of_785dfc91_k19c0bdeb__nm_init() -> Arc<String> {
return Arc::new(String::from("team"));
}

pub fn k_strata_kernel_holds_params_of_785dfc91_k19c0bdeb() -> Arc<String> { __nm_konst(4867236716877288290u64, "k_strata_kernel_holds_params_of_785dfc91_k19c0bdeb", k_strata_kernel_holds_params_of_785dfc91_k19c0bdeb__nm_init) }

fn k_strata_kernel_holds_params_of_785dfc91_k2c96e914__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}

pub fn k_strata_kernel_holds_params_of_785dfc91_k2c96e914() -> Tstrata_types_Value { __nm_konst(3642221396978283382u64, "k_strata_kernel_holds_params_of_785dfc91_k2c96e914", k_strata_kernel_holds_params_of_785dfc91_k2c96e914__nm_init) }

fn k_strata_kernel_holds_params_of_785dfc91_k31965a80__nm_init() -> Arc<String> {
return Arc::new(String::from("value"));
}

pub fn k_strata_kernel_holds_params_of_785dfc91_k31965a80() -> Arc<String> { __nm_konst(15625376868735374347u64, "k_strata_kernel_holds_params_of_785dfc91_k31965a80", k_strata_kernel_holds_params_of_785dfc91_k31965a80__nm_init) }

fn k_strata_kernel_holds_params_of_785dfc91_k3ebe83a0__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::from("assign")))) };
}

pub fn k_strata_kernel_holds_params_of_785dfc91_k3ebe83a0() -> Tstrata_types_Value { __nm_konst(10646766251000093281u64, "k_strata_kernel_holds_params_of_785dfc91_k3ebe83a0", k_strata_kernel_holds_params_of_785dfc91_k3ebe83a0__nm_init) }

fn k_strata_kernel_holds_params_of_785dfc91_k4792ec9f__nm_init() -> Arc<String> {
return Arc::new(String::from("action"));
}

pub fn k_strata_kernel_holds_params_of_785dfc91_k4792ec9f() -> Arc<String> { __nm_konst(11658981120756086017u64, "k_strata_kernel_holds_params_of_785dfc91_k4792ec9f", k_strata_kernel_holds_params_of_785dfc91_k4792ec9f__nm_init) }

fn k_strata_kernel_holds_params_of_785dfc91_k49e1e749__nm_init() -> Arc<String> {
return Arc::new(String::from("platform"));
}

pub fn k_strata_kernel_holds_params_of_785dfc91_k49e1e749() -> Arc<String> { __nm_konst(15649814008807463176u64, "k_strata_kernel_holds_params_of_785dfc91_k49e1e749", k_strata_kernel_holds_params_of_785dfc91_k49e1e749__nm_init) }

fn k_strata_kernel_holds_params_of_785dfc91_k546e3cd8__nm_init() -> Arc<String> {
return Arc::new(String::from("person"));
}

pub fn k_strata_kernel_holds_params_of_785dfc91_k546e3cd8() -> Arc<String> { __nm_konst(1060973647790932938u64, "k_strata_kernel_holds_params_of_785dfc91_k546e3cd8", k_strata_kernel_holds_params_of_785dfc91_k546e3cd8__nm_init) }

fn k_strata_kernel_holds_params_of_785dfc91_k5c40e55d__nm_init() -> Arc<String> {
return Arc::new(String::from("principal"));
}

pub fn k_strata_kernel_holds_params_of_785dfc91_k5c40e55d() -> Arc<String> { __nm_konst(8869113238372448065u64, "k_strata_kernel_holds_params_of_785dfc91_k5c40e55d", k_strata_kernel_holds_params_of_785dfc91_k5c40e55d__nm_init) }

fn k_strata_kernel_holds_params_of_785dfc91_k7f388218__nm_init() -> Arc<String> {
return Arc::new(String::from("invitation"));
}

pub fn k_strata_kernel_holds_params_of_785dfc91_k7f388218() -> Arc<String> { __nm_konst(8184450813611122387u64, "k_strata_kernel_holds_params_of_785dfc91_k7f388218", k_strata_kernel_holds_params_of_785dfc91_k7f388218__nm_init) }

fn k_strata_kernel_holds_params_of_785dfc91_k87ef158c__nm_init() -> Arc<String> {
return Arc::new(String::from("level"));
}

pub fn k_strata_kernel_holds_params_of_785dfc91_k87ef158c() -> Arc<String> { __nm_konst(13983935980280248957u64, "k_strata_kernel_holds_params_of_785dfc91_k87ef158c", k_strata_kernel_holds_params_of_785dfc91_k87ef158c__nm_init) }

fn k_strata_kernel_holds_params_of_785dfc91_k8b172145__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::from("revoke")))) };
}

pub fn k_strata_kernel_holds_params_of_785dfc91_k8b172145() -> Tstrata_types_Value { __nm_konst(7941895715692687994u64, "k_strata_kernel_holds_params_of_785dfc91_k8b172145", k_strata_kernel_holds_params_of_785dfc91_k8b172145__nm_init) }

fn k_strata_kernel_holds_params_of_785dfc91_kbd35af82__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::from("add")))) };
}

pub fn k_strata_kernel_holds_params_of_785dfc91_kbd35af82() -> Tstrata_types_Value { __nm_konst(31649345855069139u64, "k_strata_kernel_holds_params_of_785dfc91_kbd35af82", k_strata_kernel_holds_params_of_785dfc91_kbd35af82__nm_init) }

fn k_strata_kernel_holds_params_of_785dfc91_kef9cc794__nm_init() -> Arc<String> {
return Arc::new(String::from("setting"));
}

pub fn k_strata_kernel_holds_params_of_785dfc91_kef9cc794() -> Arc<String> { __nm_konst(8982550269863154743u64, "k_strata_kernel_holds_params_of_785dfc91_kef9cc794", k_strata_kernel_holds_params_of_785dfc91_kef9cc794__nm_init) }

fn k_strata_kernel_holds_params_of_785dfc91_kf20021ce__nm_init() -> Arc<String> {
return Arc::new(String::from("address"));
}

pub fn k_strata_kernel_holds_params_of_785dfc91_kf20021ce() -> Arc<String> { __nm_konst(4697016845814939046u64, "k_strata_kernel_holds_params_of_785dfc91_kf20021ce", k_strata_kernel_holds_params_of_785dfc91_kf20021ce__nm_init) }

fn k_strata_kernel_holds_params_of_785dfc91_kf8be24d7__nm_init() -> Arc<String> {
return Arc::new(String::from("role"));
}

pub fn k_strata_kernel_holds_params_of_785dfc91_kf8be24d7() -> Arc<String> { __nm_konst(16936071245804845869u64, "k_strata_kernel_holds_params_of_785dfc91_kf8be24d7", k_strata_kernel_holds_params_of_785dfc91_kf8be24d7__nm_init) }

fn k_strata_kernel_holds_params_of_785dfc91_kfd1ba87c__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::from("remove")))) };
}

pub fn k_strata_kernel_holds_params_of_785dfc91_kfd1ba87c() -> Tstrata_types_Value { __nm_konst(848412475378274256u64, "k_strata_kernel_holds_params_of_785dfc91_kfd1ba87c", k_strata_kernel_holds_params_of_785dfc91_kfd1ba87c__nm_init) }

pub fn k_strata_kernel_holds_refuse_fb6a6ea4_u(mut a0: Arc<Vec<Tstrata_types_Check>>, mut a1: Tstrata_types_ErrorKind, mut a2: Arc<String>, mut a3: Arc<String>) -> Tstrata_types_DomainError {
let mut x_0: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_1: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
x_0 = k_strata_kernel_intent_Check_fail_a37ca752_u(a2, a3.clone());
t_1 = k_strata_kernel_intent_DomainError_new_996df661_u(a1, a3);
t_2 = { let mut __t = a0; let __v = x_0; __nm_push("strata.kernel.holds.refuse", &mut __t, __v); __t };
return k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_1, t_2);
}

pub fn k_strata_kernel_holds_roles_touched_2f2b29be_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_HeldChange) -> Tstd_Set_a4e5261e {
let mut v_0: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_1: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_4: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_5: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_6: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_7: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_8: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_9: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_10: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_11: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_12: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_13: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_14: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut v_15: Tstd_Map_190c4ff7 = Tstd_Map_190c4ff7::__nm_zero();
let mut t_16: Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TeamId| -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>);
let mut r_17: Tstd_Option_f234e490 = Tstd_Option_f234e490::__nm_zero();
let mut x_18: Tstd_Option_f234e490 = Tstd_Option_f234e490::__nm_zero();
let mut v_19: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut r_20: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_21: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_23: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_24: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut v_25: Tstd_Map_190c4ff7 = Tstd_Map_190c4ff7::__nm_zero();
let mut t_26: Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TeamId| -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>);
let mut r_27: Tstd_Option_f234e490 = Tstd_Option_f234e490::__nm_zero();
let mut x_28: Tstd_Option_f234e490 = Tstd_Option_f234e490::__nm_zero();
let mut v_29: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut r_30: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_31: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_32: Arc<String> = Arc::new(String::new());
let mut v_33: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_34: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_35: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_36: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_37: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_38: u64 = 0u64;
let mut r_39: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_HeldChange::C0(__f0, __f1, __f2) => {
v_0 = __f0;
v_1 = __f1;
v_2 = __f2;
r_39 = k_std_set_empty_1c7e9b02();
}
__nm_Tstrata_types_HeldChange::C1(__f0, __f1) => {
v_3 = __f0;
v_4 = __f1;
r_39 = k_std_set_singleton_da42c43d(v_4);
}
__nm_Tstrata_types_HeldChange::C2(__f0, __f1) => {
v_5 = __f0;
v_6 = __f1;
r_39 = k_std_set_singleton_da42c43d(v_6);
}
__nm_Tstrata_types_HeldChange::C3(__f0, __f1) => {
v_7 = __f0;
v_8 = __f1;
r_39 = k_std_set_singleton_da42c43d(v_8);
}
__nm_Tstrata_types_HeldChange::C4(__f0, __f1) => {
v_9 = __f0;
v_10 = __f1;
r_39 = k_std_set_singleton_da42c43d(v_10);
}
__nm_Tstrata_types_HeldChange::C5(__f0, __f1) => {
v_11 = __f0;
v_12 = __f1;
x_13 = a0.f_5;
x_14 = x_13.f_4;
{ let __nm_s = x_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c530722e::C0 => {
r_17 = k_strata_kernel_holds_roles_touched_2f2b29be_u_k56b365da();
}
__nm_Tstd_Option_c530722e::C1(__f0) => {
v_15 = __f0;
t_16 = { (Arc::new(move |_a0: Tstrata_types_TeamId| -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering> { k_strata_types_TeamId_cmp_a2d988ce(_a0) }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>) };
r_17 = k_std_map_get_16f7a146_u(t_16, v_15, v_11);
}
_ => {
__nm_trap();
}
}
}
x_18 = r_17;
{ let __nm_s = x_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f234e490::C0 => {
r_20 = k_std_set_empty_1c7e9b02();
}
__nm_Tstd_Option_f234e490::C1(__f0) => {
v_19 = __f0;
r_20 = v_19.f_3;
}
_ => {
__nm_trap();
}
}
}
r_39 = r_20;
}
__nm_Tstrata_types_HeldChange::C6(__f0, __f1) => {
v_21 = __f0;
v_22 = __f1;
x_23 = a0.f_5;
x_24 = x_23.f_4;
{ let __nm_s = x_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c530722e::C0 => {
r_27 = k_strata_kernel_holds_roles_touched_2f2b29be_u_k56b365da();
}
__nm_Tstd_Option_c530722e::C1(__f0) => {
v_25 = __f0;
t_26 = { (Arc::new(move |_a0: Tstrata_types_TeamId| -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering> { k_strata_types_TeamId_cmp_a2d988ce(_a0) }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>) };
r_27 = k_std_map_get_16f7a146_u(t_26, v_25, v_21);
}
_ => {
__nm_trap();
}
}
}
x_28 = r_27;
{ let __nm_s = x_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f234e490::C0 => {
r_30 = k_std_set_empty_1c7e9b02();
}
__nm_Tstd_Option_f234e490::C1(__f0) => {
v_29 = __f0;
r_30 = v_29.f_3;
}
_ => {
__nm_trap();
}
}
}
r_39 = r_30;
}
__nm_Tstrata_types_HeldChange::C7(__f0, __f1, __f2) => {
v_31 = __f0;
v_32 = __f1;
v_33 = __f2;
r_39 = v_33;
}
__nm_Tstrata_types_HeldChange::C8(__f0, __f1, __f2, __f3, __f4) => {
v_34 = __f0;
v_35 = __f1;
v_36 = __f2;
v_37 = __f3;
v_38 = __f4;
r_39 = k_std_set_empty_1c7e9b02();
}
_ => {
__nm_trap();
}
}
}
return r_39;
}

fn k_strata_kernel_holds_roles_touched_2f2b29be_u_k56b365da__nm_init() -> Tstd_Option_f234e490 {
return Tstd_Option_f234e490 { v: Arc::new(__nm_Tstd_Option_f234e490::C0) };
}

pub fn k_strata_kernel_holds_roles_touched_2f2b29be_u_k56b365da() -> Tstd_Option_f234e490 { __nm_konst(18059997754239444434u64, "k_strata_kernel_holds_roles_touched_2f2b29be_u_k56b365da", k_strata_kernel_holds_roles_touched_2f2b29be_u_k56b365da__nm_init) }

pub fn k_strata_kernel_holds_rule_holding_1b376d7c_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_HeldChange) -> Tstd_Option_e1c79640 {
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_1: u8 = 0u8;
let mut t_2: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut v_3: Tstd_Map_b34b1416 = Tstd_Map_b34b1416::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_HoldRule>> = Arc::new(Vec::new());
let mut t_5: Tstd_Option_e1c79640 = Tstd_Option_e1c79640::__nm_zero();
let mut t_6: Tstd_Option_e1c79640 = Tstd_Option_e1c79640::__nm_zero();
let mut t_7: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut t_11: u8 = 0u8;
let mut v_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_13: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_14: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_15: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_16: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_17: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_18: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut t_19: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_20: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_21: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_22: u8 = 0u8;
let mut v_23: i64 = 0i64;
let mut v_24: Arc<String> = Arc::new(String::new());
let mut v_25: i64 = 0i64;
let mut v_26: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_27: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_28: u8 = 0u8;
let mut v_29: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_30: u8 = 0u8;
let mut r_31: u8 = 0u8;
let mut t_32: u8 = 0u8;
let mut r_33: Tstd_Option_e1c79640 = Tstd_Option_e1c79640::__nm_zero();
let mut v_34: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut r_35: Tstd_Option_e1c79640 = Tstd_Option_e1c79640::__nm_zero();
let mut r_36: Tstd_Option_e1c79640 = Tstd_Option_e1c79640::__nm_zero();
let mut r_37: Tstd_Option_e1c79640 = Tstd_Option_e1c79640::__nm_zero();
{ let __nm_s = a1.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_1 = 1u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_1 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_0 = __f0.clone();
r_1 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_1) != 0 {
r_37 = k_strata_kernel_holds_rule_holding_1b376d7c_u_k936ef8f3();
} else {
t_2 = a0.f_5.f_22.clone();
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ad3387a8::C0 => {
r_36 = k_strata_kernel_holds_rule_holding_1b376d7c_u_k936ef8f3();
}
__nm_Tstd_Option_ad3387a8::C1(__f0) => {
v_3 = __f0;
t_4 = k_std_map_values_94d30da9(v_3);
t_5 = k_strata_kernel_holds_rule_holding_1b376d7c_u_k936ef8f3();
t_6 = t_5;
t_8 = 0u64;
t_9 = (t_4.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.holds.rule_holding");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = t_4[__nm_ix(t_8)].clone();
{ let __nm_s = t_6.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e1c79640::C0 => {
t_11 = k_strata_kernel_holds_names_7e981c9f_u(t_7.f_2.clone(), a0.clone(), a2.clone());
{ let __nm_s = t_7.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_31 = 1u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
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
v_21 = __f0;
{ let __nm_s = v_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_28 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_22 = __f0;
r_28 = ((v_22) ^ (1u8));
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_23 = __f0;
r_28 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_24 = __f0;
r_28 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_25 = __f0;
r_28 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_26 = __f0;
r_28 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_27 = __f0;
r_28 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_30 = r_28;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_29 = __f0;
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
v_34 = __f0.clone();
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

fn k_strata_kernel_holds_rule_holding_1b376d7c_u_k59771c25__nm_init() -> Tstd_Option_af2ab5ca {
return Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) };
}

pub fn k_strata_kernel_holds_rule_holding_1b376d7c_u_k59771c25() -> Tstd_Option_af2ab5ca { __nm_konst(11452859867668306859u64, "k_strata_kernel_holds_rule_holding_1b376d7c_u_k59771c25", k_strata_kernel_holds_rule_holding_1b376d7c_u_k59771c25__nm_init) }

fn k_strata_kernel_holds_rule_holding_1b376d7c_u_k936ef8f3__nm_init() -> Tstd_Option_e1c79640 {
return Tstd_Option_e1c79640 { v: Arc::new(__nm_Tstd_Option_e1c79640::C0) };
}

pub fn k_strata_kernel_holds_rule_holding_1b376d7c_u_k936ef8f3() -> Tstd_Option_e1c79640 { __nm_konst(11102754723343814797u64, "k_strata_kernel_holds_rule_holding_1b376d7c_u_k936ef8f3", k_strata_kernel_holds_rule_holding_1b376d7c_u_k936ef8f3__nm_init) }

fn k_strata_kernel_holds_rule_holding_1b376d7c_u_ke89ca2de__nm_init() -> Tstd_Option_f8e46209 {
return Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}

pub fn k_strata_kernel_holds_rule_holding_1b376d7c_u_ke89ca2de() -> Tstd_Option_f8e46209 { __nm_konst(9313228395186315322u64, "k_strata_kernel_holds_rule_holding_1b376d7c_u_ke89ca2de", k_strata_kernel_holds_rule_holding_1b376d7c_u_ke89ca2de__nm_init) }

pub fn k_strata_kernel_holds_schema_transition_47fcf75e_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_TenantSchema, mut a2: Arc<Vec<Tstrata_types_Check>>, mut a3: Tstrata_types_Output) -> Tstrata_types_TransitionResult {
let mut t_0: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut t_1: u64 = 0u64;
let mut t_2: u64 = 0u64;
let mut t_3: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_7: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_8: Arc<Vec<Tstrata_types_DomainEvent>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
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
let mut v_0: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_1: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_4: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_5: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut r_6: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut v_7: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_8: Tstrata_types_TenantOperationSubject = Tstrata_types_TenantOperationSubject::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_10: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_11: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_12: u8 = 0u8;
let mut v_13: i64 = 0i64;
let mut v_14: Arc<String> = Arc::new(String::new());
let mut v_15: i64 = 0i64;
let mut v_16: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_17: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_18: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_19: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_20: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_21: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_22: Tstrata_types_Result_10f6ef81 = Tstrata_types_Result_10f6ef81::__nm_zero();
let mut v_23: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_24: Tstrata_types_Result_10f6ef81 = Tstrata_types_Result_10f6ef81::__nm_zero();
let mut r_25: Tstrata_types_Result_10f6ef81 = Tstrata_types_Result_10f6ef81::__nm_zero();
let mut r_26: Tstrata_types_Result_10f6ef81 = Tstrata_types_Result_10f6ef81::__nm_zero();
let mut r_27: Tstrata_types_Result_10f6ef81 = Tstrata_types_Result_10f6ef81::__nm_zero();
let mut v_28: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_29: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_30: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_31: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<dyn Fn(Tstrata_types_TenantOperationDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantOperationDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationDef) -> Tstrata_types_Json>);
let mut t_34: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_35: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_36: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut r_37: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut t_38: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_39: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<dyn Fn(u64) -> Tstrata_types_Json> = (Arc::new(|_p0: u64| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>);
let mut t_42: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_43: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_44: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_45: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_46: Tstrata_types_Result_97c8c0c9 = Tstrata_types_Result_97c8c0c9::__nm_zero();
let mut v_47: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_48: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_49: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_50: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>);
let mut t_53: Arc<dyn Fn(Tstd_Set_a4e5261e) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstd_Set_a4e5261e| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_a4e5261e) -> Tstrata_types_Json>);
let mut t_54: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_55: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_56: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
let mut t_57: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_58: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_59: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_60: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_61: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_62: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_63: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Tstrata_types_Json>);
let mut t_66: Arc<dyn Fn(Tstd_Set_a4e5261e) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstd_Set_a4e5261e| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstd_Set_a4e5261e) -> Tstrata_types_Json>);
let mut t_67: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_68: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_69: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
let mut t_70: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_71: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_72: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_73: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_74: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_75: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_76: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TeamDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json>);
let mut t_79: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_80: Tstd_Map_190c4ff7 = Tstd_Map_190c4ff7::__nm_zero();
let mut t_81: Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TeamId| -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>);
let mut r_82: Tstd_Option_f234e490 = Tstd_Option_f234e490::__nm_zero();
let mut t_83: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_84: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_85: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_86: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_87: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_88: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_89: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TeamDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json>);
let mut t_92: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_93: Tstd_Map_190c4ff7 = Tstd_Map_190c4ff7::__nm_zero();
let mut t_94: Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TeamId| -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>);
let mut r_95: Tstd_Option_f234e490 = Tstd_Option_f234e490::__nm_zero();
let mut t_96: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_97: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_98: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_99: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_100: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_101: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_102: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TeamDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json>);
let mut t_105: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_106: Tstd_Map_190c4ff7 = Tstd_Map_190c4ff7::__nm_zero();
let mut t_107: Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TeamId| -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>);
let mut r_108: Tstd_Option_f234e490 = Tstd_Option_f234e490::__nm_zero();
let mut t_109: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_110: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_111: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_112: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_113: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_114: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_115: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TeamDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> Tstrata_types_Json>);
let mut t_118: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_119: Tstd_Map_190c4ff7 = Tstd_Map_190c4ff7::__nm_zero();
let mut t_120: Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TeamId| -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>);
let mut r_121: Tstd_Option_f234e490 = Tstd_Option_f234e490::__nm_zero();
let mut t_122: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_123: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_124: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_125: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_126: Arc<String> = Arc::new(String::new());
let mut v_127: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_128: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_129: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_130: Arc<String> = Arc::new(String::new());
let mut t_131: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_132: Tstd_Map_ba2d27d0 = Tstd_Map_ba2d27d0::__nm_zero();
let mut t_133: Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_InvitationId| -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>);
let mut r_134: u8 = 0u8;
let mut t_135: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_136: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_137: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_138: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_139: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_140: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_141: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_142: u64 = 0u64;
let mut r_143: Tstrata_types_Result_97c8c0c9 = Tstrata_types_Result_97c8c0c9::__nm_zero();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_HeldChange::C0(__f0, __f1, __f2) => {
v_0 = __f0;
v_1 = __f1;
v_2 = __f2;
t_3 = a0.f_0.f_5.clone();
{ let __nm_s = t_3.f_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_6 = k_strata_kernel_holds_witness_52016e7b_u_k768dcad7();
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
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
v_7 = __f0;
{ let __nm_s = v_7.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_36a743c9::C0 => {
r_26 = k_strata_kernel_holds_witness_52016e7b_u_k27d39862();
}
__nm_Tstd_Option_36a743c9::C1(__f0) => {
v_8 = __f0;
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_std_map_get_ede6dc89_u(t_9, v_1, v_8.f_1);
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_25 = k_strata_kernel_holds_witness_52016e7b_u_k27d39862();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_11 = __f0;
{ let __nm_s = v_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_24 = k_strata_kernel_holds_witness_52016e7b_u_k27d39862();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_12 = __f0;
r_24 = k_strata_kernel_holds_witness_52016e7b_u_k27d39862();
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_13 = __f0;
r_24 = k_strata_kernel_holds_witness_52016e7b_u_k27d39862();
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_14 = __f0;
r_24 = k_strata_kernel_holds_witness_52016e7b_u_k27d39862();
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_15 = __f0;
r_24 = k_strata_kernel_holds_witness_52016e7b_u_k27d39862();
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_16 = __f0;
t_17 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a0.clone(), v_8.f_0, v_16);
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_18 = __f0;
{ let __nm_s = v_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_20 = k_strata_kernel_holds_witness_52016e7b_u_kad76dd54();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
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
__nm_Tstrata_types_Value::C6(__f0) => {
v_23 = __f0;
r_24 = k_strata_kernel_holds_witness_52016e7b_u_k27d39862();
}
_ => {
__nm_trap();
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
v_45 = __f0;
r_46 = Tstrata_types_Result_97c8c0c9 { v: Arc::new(__nm_Tstrata_types_Result_97c8c0c9::C1(v_45)) };
}
_ => {
__nm_trap();
}
}
}
r_143 = r_46;
}
__nm_Tstrata_types_HeldChange::C1(__f0, __f1) => {
v_47 = __f0;
v_48 = __f1;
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
}
__nm_Tstrata_types_HeldChange::C2(__f0, __f1) => {
v_60 = __f0;
v_61 = __f1;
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
}
__nm_Tstrata_types_HeldChange::C3(__f0, __f1) => {
v_73 = __f0;
v_74 = __f1;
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
}
__nm_Tstrata_types_HeldChange::C4(__f0, __f1) => {
v_86 = __f0;
v_87 = __f1;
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
}
__nm_Tstrata_types_HeldChange::C5(__f0, __f1) => {
v_99 = __f0;
v_100 = __f1;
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
}
__nm_Tstrata_types_HeldChange::C6(__f0, __f1) => {
v_112 = __f0;
v_113 = __f1;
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
}
__nm_Tstrata_types_HeldChange::C7(__f0, __f1, __f2) => {
v_125 = __f0;
v_126 = __f1;
v_127 = __f2;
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
}
__nm_Tstrata_types_HeldChange::C8(__f0, __f1, __f2, __f3, __f4) => {
v_138 = __f0;
v_139 = __f1;
v_140 = __f2;
v_141 = __f3;
v_142 = __f4;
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
let mut t_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_std_map_empty_0cbb3f3c();
t_1 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_0)) };
return Tstrata_types_Result_97c8c0c9 { v: Arc::new(__nm_Tstrata_types_Result_97c8c0c9::C0(t_1)) };
}

pub fn k_strata_kernel_holds_witness_52016e7b_u_k0e80542d() -> Tstrata_types_Result_97c8c0c9 { __nm_konst(5829223060887114932u64, "k_strata_kernel_holds_witness_52016e7b_u_k0e80542d", k_strata_kernel_holds_witness_52016e7b_u_k0e80542d__nm_init) }

fn k_strata_kernel_holds_witness_52016e7b_u_k27d39862__nm_init() -> Tstrata_types_Result_10f6ef81 {
let mut t_0: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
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

fn k_strata_kernel_ledger_limit_ops_1111b436_k5291bc1f__nm_init() -> Arc<Vec<Tstrata_types_DeltaOp>> {
return Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
}

pub fn k_strata_kernel_ledger_limit_ops_1111b436_k5291bc1f() -> Arc<Vec<Tstrata_types_DeltaOp>> { __nm_konst(14109969817136394924u64, "k_strata_kernel_ledger_limit_ops_1111b436_k5291bc1f", k_strata_kernel_ledger_limit_ops_1111b436_k5291bc1f__nm_init) }

pub fn k_strata_kernel_operations_children_211c9cc2(mut a0: Tstrata_types_Expr) -> Arc<Vec<Tstrata_types_Expr>> {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_4: Arc<String> = Arc::new(String::new());
let mut v_5: Arc<String> = Arc::new(String::new());
let mut v_6: Arc<String> = Arc::new(String::new());
let mut v_7: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_8: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_10: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_11: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_12: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_13: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_15: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_17: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_18: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_19: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_21: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_22: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_23: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_24: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_25: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_26: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_27: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_28: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_29: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_32: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_33: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_34: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_35: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_36: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_38: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_40: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_45: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_46: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_47: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_48: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_50: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_51: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_52: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_53: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_54: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_55: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_56: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_57: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_58: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_59: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_60: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_61: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_62: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_63: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_64: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_65: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_66: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_67: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_68: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_69: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_70: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_71: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_72: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut r_73: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0;
r_73 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0;
v_2 = __f1;
r_73 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_3 = __f0;
v_4 = __f1;
v_5 = __f2;
r_73 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_6 = __f0;
r_73 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
}
__nm_Tstrata_types_Expr::C4 => {
r_73 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
}
__nm_Tstrata_types_Expr::C5 => {
r_73 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_7 = __f0;
r_73 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_8 = __f0;
t_9 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
r_73 = { let mut __t = t_9; let __v = v_8; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_10 = __f0;
r_73 = v_10;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_11 = __f0;
r_73 = v_11;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_12 = __f0;
v_13 = __f1;
v_14 = __f2;
t_15 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
t_16 = { let mut __t = t_15; let __v = v_13; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_16; let __v = v_14; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_17 = __f0;
v_18 = __f1;
t_19 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
t_20 = { let mut __t = t_19; let __v = v_17; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_20; let __v = v_18; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_21 = __f0;
t_22 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
r_73 = { let mut __t = t_22; let __v = v_21; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_23 = __f0;
t_24 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
r_73 = { let mut __t = t_24; let __v = v_23; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_25 = __f0;
t_26 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
r_73 = { let mut __t = t_26; let __v = v_25; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_27 = __f0;
v_28 = __f1;
t_29 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
t_30 = { let mut __t = t_29; let __v = v_27; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_30; let __v = v_28; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_31 = __f0;
v_32 = __f1;
t_33 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
t_34 = { let mut __t = t_33; let __v = v_31; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_34; let __v = v_32; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_35 = __f0;
t_36 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
r_73 = { let mut __t = t_36; let __v = v_35; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_37 = __f0;
t_38 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
r_73 = { let mut __t = t_38; let __v = v_37; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_39 = __f0;
t_40 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
r_73 = { let mut __t = t_40; let __v = v_39; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_41 = __f0;
v_42 = __f1;
v_43 = __f2;
v_44 = __f3;
t_45 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
t_46 = { let mut __t = t_45; let __v = v_41; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
t_47 = { let mut __t = t_46; let __v = v_42; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
t_48 = { let mut __t = t_47; let __v = v_43; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_48; let __v = v_44; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_49 = __f0;
v_50 = __f1;
v_51 = __f2;
t_52 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
t_53 = { let mut __t = t_52; let __v = v_49; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
t_54 = { let mut __t = t_53; let __v = v_50; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_54; let __v = v_51; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_55 = __f0;
v_56 = __f1;
v_57 = __f2;
t_58 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
t_59 = { let mut __t = t_58; let __v = v_56; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_59; let __v = v_57; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_60 = __f0;
v_61 = __f1;
t_62 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
t_63 = { let mut __t = t_62; let __v = v_60; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_63; let __v = v_61; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_64 = __f0;
v_65 = __f1;
t_66 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
r_73 = { let mut __t = t_66; let __v = v_65; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_67 = __f0;
v_68 = __f1;
t_69 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
t_70 = { let mut __t = t_69; let __v = v_67; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_70; let __v = v_68; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_71 = __f0;
t_72 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
r_73 = { let mut __t = t_72; let __v = v_71; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
return r_73;
}

fn k_strata_kernel_operations_children_211c9cc2_k443418cd__nm_init() -> Arc<Vec<Tstrata_types_Expr>> {
return Arc::new(Vec::<Tstrata_types_Expr>::new());
}

pub fn k_strata_kernel_operations_children_211c9cc2_k443418cd() -> Arc<Vec<Tstrata_types_Expr>> { __nm_konst(15797282383896170669u64, "k_strata_kernel_operations_children_211c9cc2_k443418cd", k_strata_kernel_operations_children_211c9cc2_k443418cd__nm_init) }

pub fn k_strata_kernel_rules_may_attempt_b0c6b353_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Action, mut a3: Tstrata_types_Resource) -> u8 {
let mut x_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_2: Tstd_Option_bdfa7315 = Tstd_Option_bdfa7315::__nm_zero();
let mut v_3: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_5: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_6: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut r_7: u8 = 0u8;
let mut v_8: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_9: u8 = 0u8;
let mut x_10: u8 = 0u8;
let mut t_11: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_12: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_13: u8 = 0u8;
let mut t_31: Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8> = (Arc::new(|_p0: Tstrata_types_PolicyDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>);
let mut t_32: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_33: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_34: u8 = 0u8;
let mut t_35: u8 = 0u8;
let mut t_36: u8 = 0u8;
let mut t_37: u8 = 0u8;
x_0 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.clone(), a1.clone());
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_1 = __f0.clone();
t_2 = k_strata_kernel_schema_ObjectAction_of_55de556e(a2.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bdfa7315::C0 => {
r_7 = 0u8;
}
__nm_Tstd_Option_bdfa7315::C1(__f0) => {
v_3 = __f0;
t_4 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_rules_effective_permission_f4c239b6_u(a0.clone(), a1.clone());
t_6 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(v_1, v_3)) };
r_7 = k_std_set_has_81408bc7_u(t_4, t_5, t_6);
}
_ => {
__nm_trap();
}
}
}
r_9 = r_7;
}
__nm_Tstrata_types_Resource::C1 => {
r_9 = 0u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_9 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_9 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_8 = __f0.clone();
r_9 = 0u8;
}
_ => {
__nm_trap();
}
}
}
x_10 = r_9;
t_11 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_12 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_13 = k_std_set_has_4580e789_u(t_11, x_0.clone(), t_12);
t_31 = { let __c0 = x_0; let __c1 = a2.clone(); let __c2 = a3.clone(); (Arc::new(move |_a0: Tstrata_types_PolicyDef| -> u8 { k_strata_kernel_rules_may_attempt_b0c6b353_u_l_14(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>) };
t_32 = a0.f_5.f_6.clone();
t_33 = k_std_map_values_8f64977d(t_32);
t_34 = k_std_array_any_44989b9c_u(t_31, t_33);
t_35 = k_strata_kernel_rules_may_attempt_through__d75b4633_u(a0, a1, a2, a3);
t_36 = ((t_34) | (t_35));
t_37 = ((x_10) | (t_36));
return ((t_13) | (t_37));
}

pub fn k_strata_kernel_rules_may_attempt_b0c6b353_u_l_14(mut cp_16: Tstd_Set_a4e5261e, mut cp_19: Tstrata_types_Action, mut cp_21: Tstrata_types_Resource, mut a0: Tstrata_types_PolicyDef) -> u8 {
let mut t_15: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_17: u8 = 0u8;
let mut t_18: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_20: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut v_23: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_24: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_25: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_26: u8 = 0u8;
let mut v_27: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
let mut t_30: u8 = 0u8;
t_15 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_17 = k_std_set_has_4580e789_u(t_15, cp_16, a0.f_1);
t_18 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_20 = k_std_set_has_996aac9e_u(t_18, a0.f_3, cp_19);
t_22 = k_strata_types_Resource_eq_ea274497_u(a0.f_2.clone(), cp_21.clone());
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_23 = __f0;
r_28 = 0u8;
}
__nm_Tstrata_types_Resource::C1 => {
{ let __nm_s = cp_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_24 = __f0;
r_26 = 1u8;
}
__nm_Tstrata_types_Resource::C1 => {
r_26 = 0u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_26 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_26 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_25 = __f0;
r_26 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_28 = r_26;
}
__nm_Tstrata_types_Resource::C2 => {
r_28 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_28 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_27 = __f0;
r_28 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_29 = ((t_22) | (r_28));
t_30 = ((t_20) & (t_29));
return ((t_17) & (t_30));
}

pub fn k_strata_kernel_rules_may_attempt_through__d75b4633_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Action, mut a3: Tstrata_types_Resource) -> u8 {
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_29: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8> = (Arc::new(|_p0: Tstrata_types_ScopedRole| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>);
let mut t_32: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8> = (Arc::new(|_p0: Tstrata_types_ScopedRole| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>);
let mut t_33: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_34: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut v_35: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_36: u8 = 0u8;
let mut r_37: u8 = 0u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_37 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_37 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_0 = __f0;
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_1 = __f0;
t_29 = { let __c0 = a2; let __c1 = a0.f_5.clone(); let __c2 = v_1.clone(); let __c3 = a0.f_5.f_6.clone(); (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_rules_may_attempt_through__d75b4633_u_l_2(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
t_32 = { let __c0 = v_1; (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_rules_may_attempt_through__d75b4633_u_l_30(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
t_33 = k_strata_kernel_scoped_of_8d431571_u(a0.f_5, v_0);
t_34 = k_std_array_filter_718768e5_u(t_32, t_33);
r_36 = k_std_array_any_e06f10a6_u(t_29, t_34);
}
__nm_Tstrata_types_Resource::C1 => {
r_36 = 0u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_36 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_36 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_35 = __f0;
r_36 = 0u8;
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
return r_37;
}

fn k_strata_kernel_rules_may_attempt_through__d75b4633_u_k52ee71f7__nm_init() -> Tstrata_types_Resource {
return Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C1) };
}

pub fn k_strata_kernel_rules_may_attempt_through__d75b4633_u_k52ee71f7() -> Tstrata_types_Resource { __nm_konst(1353972204161672169u64, "k_strata_kernel_rules_may_attempt_through__d75b4633_u_k52ee71f7", k_strata_kernel_rules_may_attempt_through__d75b4633_u_k52ee71f7__nm_init) }

pub fn k_strata_kernel_rules_may_attempt_through__d75b4633_u_l_12(mut cp_13: Tstrata_types_RoleId, mut cp_16: Tstrata_types_Action, mut cp_20: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_PolicyDef) -> u8 {
let mut t_14: u8 = 0u8;
let mut t_15: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_17: u8 = 0u8;
let mut t_18: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_19: u8 = 0u8;
let mut t_21: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
t_14 = k_strata_types_RoleId_eq_72a603d0_u(a0.f_1, cp_13);
t_15 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_17 = k_std_set_has_996aac9e_u(t_15, a0.f_3, cp_16);
t_18 = k_strata_kernel_rules_may_attempt_through__d75b4633_u_k52ee71f7();
t_19 = k_strata_types_Resource_eq_ea274497_u(a0.f_2.clone(), t_18);
t_21 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(cp_20)) };
t_22 = k_strata_types_Resource_eq_ea274497_u(a0.f_2, t_21);
t_23 = ((t_19) | (t_22));
t_24 = ((t_17) & (t_23));
return ((t_14) & (t_24));
}

pub fn k_strata_kernel_rules_may_attempt_through__d75b4633_u_l_2(mut cp_3: Tstrata_types_Action, mut cp_7: Tstrata_types_TenantSchema, mut cp_9: Tstrata_types_ObjectTypeId, mut cp_26: Tstd_Map_c09b7cca, mut a0: Tstrata_types_ScopedRole) -> u8 {
let mut t_4: Tstd_Option_bdfa7315 = Tstd_Option_bdfa7315::__nm_zero();
let mut v_5: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_8: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_10: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut r_11: u8 = 0u8;
let mut t_25: Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8> = (Arc::new(|_p0: Tstrata_types_PolicyDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>);
let mut t_27: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_28: u8 = 0u8;
t_4 = k_strata_kernel_schema_ObjectAction_of_55de556e(cp_3.clone());
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bdfa7315::C0 => {
r_11 = 0u8;
}
__nm_Tstd_Option_bdfa7315::C1(__f0) => {
v_5 = __f0;
t_6 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(cp_7, a0.f_1.clone());
t_10 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(cp_9.clone(), v_5)) };
r_11 = k_std_set_has_81408bc7_u(t_6, t_8, t_10);
}
_ => {
__nm_trap();
}
}
}
t_25 = { let __c0 = a0.f_1; let __c1 = cp_3; let __c2 = cp_9; (Arc::new(move |_a0: Tstrata_types_PolicyDef| -> u8 { k_strata_kernel_rules_may_attempt_through__d75b4633_u_l_12(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>) };
t_27 = k_std_map_values_8f64977d(cp_26);
t_28 = k_std_array_any_44989b9c_u(t_25, t_27);
return ((r_11) | (t_28));
}

pub fn k_strata_kernel_rules_may_attempt_through__d75b4633_u_l_30(mut cp_31: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_ScopedRole) -> u8 {
return k_strata_types_ObjectTypeId_eq_ee014195_u(a0.f_2, cp_31);
}

pub fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512(mut a0: u8) -> Tstrata_types_TenantSchema {
let mut t_0: Big = Big::default();
let mut t_1: u64 = 0u64;
let mut t_2: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_3: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_5: Arc<Vec<Tstd_Tuple2_243d0800>> = Arc::new(Vec::new());
let mut t_6: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_7: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_10: Tstd_Tuple2_243d0800 = Tstd_Tuple2_243d0800::__nm_zero();
let mut t_11: Arc<Vec<Tstd_Tuple2_243d0800>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_13: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_16: Tstd_Tuple2_243d0800 = Tstd_Tuple2_243d0800::__nm_zero();
let mut t_17: Arc<Vec<Tstd_Tuple2_243d0800>> = Arc::new(Vec::new());
let mut t_18: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_19: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_20: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_21: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_22: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_23: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_24: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_25: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_26: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_27: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_28: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_29: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_30: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_31: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_32: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_33: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_34: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_35: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_36: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_37: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_38: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_39: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_40: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
t_0 = Big::S(1i64);
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_0.clone())))) != 0 {
__nm_fail("strata.kernel.schema.TenantSchema.genesis", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_1 = ((__nm_btos(t_0)) as u64);
t_2 = Tstrata_types_SchemaVersion { f_0: t_1 };
t_3 = k_std_map_empty_e2f99e6f();
t_4 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k339922f4();
t_6 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_7 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_8 = k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k0ac6c6e5();
t_9 = Tstrata_types_RoleDef { f_0: t_7, f_1: t_8 };
t_10 = Tstd_Tuple2_243d0800 { f_0: t_6, f_1: t_9 };
t_11 = { let mut __t = t_5; let __v = t_10; __nm_push("strata.kernel.schema.TenantSchema.genesis", &mut __t, __v); __t };
t_12 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_13 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_14 = k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_kbe1181e6();
t_15 = Tstrata_types_RoleDef { f_0: t_13, f_1: t_14 };
t_16 = Tstd_Tuple2_243d0800 { f_0: t_12, f_1: t_15 };
t_17 = { let mut __t = t_11; let __v = t_16; __nm_push("strata.kernel.schema.TenantSchema.genesis", &mut __t, __v); __t };
t_18 = k_std_map_of_entries_180b9938_u(t_4, t_17);
t_19 = k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k2b153cbb();
t_20 = k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k69bcb241();
t_21 = k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_kacf63757();
t_22 = k_std_map_empty_a1d39b7e();
t_23 = k_std_map_empty_ab6a9b92();
t_24 = k_std_map_empty_635fc13a();
t_25 = k_std_map_empty_440c0bca();
t_26 = k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k5b11f91b();
t_27 = k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k22117a78();
t_28 = k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_kd6b36bdc();
t_29 = k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_ke94dd447();
t_30 = k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k5fde6d7f();
t_31 = k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k83477644();
t_32 = k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k85840b15();
t_33 = k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_kf38e9ec4();
t_34 = k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k99810b7a();
t_35 = k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k5de89d39();
t_36 = k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k3d78d62a();
t_37 = k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k9e874763();
t_38 = k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k2c9521a1();
t_39 = k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k8d2cc7c6();
t_40 = k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k52aefdfe();
return Tstrata_types_TenantSchema { f_0: t_2, f_1: t_3, f_2: t_18, f_3: t_19, f_4: t_20, f_5: t_21, f_6: t_22, f_7: t_23, f_8: t_24, f_9: t_25, f_10: t_26, f_11: t_27, f_12: t_28, f_13: t_29, f_14: t_30, f_15: t_31, f_16: t_32, f_17: t_33, f_18: t_34, f_19: t_35, f_20: t_36, f_21: t_37, f_22: t_38, f_23: t_39, f_24: t_40 };
}

fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k0ac6c6e5__nm_init() -> Arc<String> {
return Arc::new(String::from("Everyone"));
}

pub fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k0ac6c6e5() -> Arc<String> { __nm_konst(6849623607473800782u64, "k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k0ac6c6e5", k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k0ac6c6e5__nm_init) }

fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k22117a78__nm_init() -> Tstd_Option_cd1e9084 {
return Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) };
}

pub fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k22117a78() -> Tstd_Option_cd1e9084 { __nm_konst(3412149112717279907u64, "k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k22117a78", k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k22117a78__nm_init) }

fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k2b153cbb__nm_init() -> Tstd_Option_d6ed177d {
return Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) };
}

pub fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k2b153cbb() -> Tstd_Option_d6ed177d { __nm_konst(16663430525799225230u64, "k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k2b153cbb", k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k2b153cbb__nm_init) }

fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k2c9521a1__nm_init() -> Tstd_Option_ad3387a8 {
return Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) };
}

pub fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k2c9521a1() -> Tstd_Option_ad3387a8 { __nm_konst(6928823387464561621u64, "k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k2c9521a1", k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k2c9521a1__nm_init) }

fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k339922f4__nm_init() -> Arc<Vec<Tstd_Tuple2_243d0800>> {
return Arc::new(Vec::<Tstd_Tuple2_243d0800>::new());
}

pub fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k339922f4() -> Arc<Vec<Tstd_Tuple2_243d0800>> { __nm_konst(1215815433871537082u64, "k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k339922f4", k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k339922f4__nm_init) }

fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k3d78d62a__nm_init() -> Tstd_Option_edc7e578 {
return Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) };
}

pub fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k3d78d62a() -> Tstd_Option_edc7e578 { __nm_konst(9852275085298273697u64, "k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k3d78d62a", k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k3d78d62a__nm_init) }

fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k52aefdfe__nm_init() -> Tstd_Option_a89b1db4 {
return Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) };
}

pub fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k52aefdfe() -> Tstd_Option_a89b1db4 { __nm_konst(6713916323416643650u64, "k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k52aefdfe", k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k52aefdfe__nm_init) }

fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k5b11f91b__nm_init() -> Tstd_Option_ebc7eed1 {
return Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) };
}

pub fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k5b11f91b() -> Tstd_Option_ebc7eed1 { __nm_konst(11222740494516130954u64, "k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k5b11f91b", k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k5b11f91b__nm_init) }

fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k5de89d39__nm_init() -> Tstd_Option_7acb0ed7 {
return Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) };
}

pub fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k5de89d39() -> Tstd_Option_7acb0ed7 { __nm_konst(7665354440616950214u64, "k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k5de89d39", k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k5de89d39__nm_init) }

fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k5fde6d7f__nm_init() -> Tstd_Option_036c948e {
return Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) };
}

pub fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k5fde6d7f() -> Tstd_Option_036c948e { __nm_konst(4485337551632665886u64, "k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k5fde6d7f", k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k5fde6d7f__nm_init) }

fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k69bcb241__nm_init() -> Tstd_Option_c530722e {
return Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) };
}

pub fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k69bcb241() -> Tstd_Option_c530722e { __nm_konst(18191986128167745503u64, "k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k69bcb241", k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k69bcb241__nm_init) }

fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k83477644__nm_init() -> Tstd_Option_65b8b3a0 {
return Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) };
}

pub fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k83477644() -> Tstd_Option_65b8b3a0 { __nm_konst(974001963823916060u64, "k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k83477644", k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k83477644__nm_init) }

fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k85840b15__nm_init() -> Tstd_Option_4aadd276 {
return Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) };
}

pub fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k85840b15() -> Tstd_Option_4aadd276 { __nm_konst(3688243102949309578u64, "k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k85840b15", k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k85840b15__nm_init) }

fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k8d2cc7c6__nm_init() -> Tstd_Option_8d0e0e39 {
return Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) };
}

pub fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k8d2cc7c6() -> Tstd_Option_8d0e0e39 { __nm_konst(14768743955139754124u64, "k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k8d2cc7c6", k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k8d2cc7c6__nm_init) }

fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k99810b7a__nm_init() -> Tstd_Option_b7b7d024 {
return Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) };
}

pub fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k99810b7a() -> Tstd_Option_b7b7d024 { __nm_konst(8395609134791009395u64, "k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k99810b7a", k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k99810b7a__nm_init) }

fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k9e874763__nm_init() -> Tstd_Option_5ecd551b {
return Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) };
}

pub fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k9e874763() -> Tstd_Option_5ecd551b { __nm_konst(14105221935150018837u64, "k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k9e874763", k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_k9e874763__nm_init) }

fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_kacf63757__nm_init() -> Tstd_Option_e14a480e {
return Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) };
}

pub fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_kacf63757() -> Tstd_Option_e14a480e { __nm_konst(13904731180044996206u64, "k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_kacf63757", k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_kacf63757__nm_init) }

fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_kbe1181e6__nm_init() -> Arc<String> {
return Arc::new(String::from("Owner"));
}

pub fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_kbe1181e6() -> Arc<String> { __nm_konst(3394635953150688847u64, "k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_kbe1181e6", k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_kbe1181e6__nm_init) }

fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_kd6b36bdc__nm_init() -> Tstd_Option_3723395b {
return Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) };
}

pub fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_kd6b36bdc() -> Tstd_Option_3723395b { __nm_konst(14532701843122640931u64, "k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_kd6b36bdc", k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_kd6b36bdc__nm_init) }

fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_ke94dd447__nm_init() -> Tstd_Option_d569fa66 {
return Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) };
}

pub fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_ke94dd447() -> Tstd_Option_d569fa66 { __nm_konst(13016094174790838068u64, "k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_ke94dd447", k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_ke94dd447__nm_init) }

fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_kf38e9ec4__nm_init() -> Tstd_Option_08182db2 {
return Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) };
}

pub fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_kf38e9ec4() -> Tstd_Option_08182db2 { __nm_konst(3324869584788526782u64, "k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_kf38e9ec4", k_strata_kernel_schema_TenantSchema_genesi_b4ea7512_kf38e9ec4__nm_init) }

pub fn k_strata_kernel_settings_SETTING_WRITE_PLA_9224edbb(mut a0: u8) -> Arc<String> {
return k_strata_kernel_settings_SETTING_WRITE_PLA_9224edbb_kd742b798();
}

fn k_strata_kernel_settings_SETTING_WRITE_PLA_9224edbb_kd742b798__nm_init() -> Arc<String> {
return Arc::new(String::from("setting-write-platform"));
}

pub fn k_strata_kernel_settings_SETTING_WRITE_PLA_9224edbb_kd742b798() -> Arc<String> { __nm_konst(472438359468701314u64, "k_strata_kernel_settings_SETTING_WRITE_PLA_9224edbb_kd742b798", k_strata_kernel_settings_SETTING_WRITE_PLA_9224edbb_kd742b798__nm_init) }

pub fn k_strata_kernel_settings_SETTING_WRITE_TEA_f9fc0caa(mut a0: u8) -> Arc<String> {
return k_strata_kernel_settings_SETTING_WRITE_TEA_f9fc0caa_kf7ebc03f();
}

fn k_strata_kernel_settings_SETTING_WRITE_TEA_f9fc0caa_kf7ebc03f__nm_init() -> Arc<String> {
return Arc::new(String::from("setting-write-team"));
}

pub fn k_strata_kernel_settings_SETTING_WRITE_TEA_f9fc0caa_kf7ebc03f() -> Arc<String> { __nm_konst(16055549365637569207u64, "k_strata_kernel_settings_SETTING_WRITE_TEA_f9fc0caa_kf7ebc03f", k_strata_kernel_settings_SETTING_WRITE_TEA_f9fc0caa_kf7ebc03f__nm_init) }

pub fn k_strata_kernel_settings_SETTING_WRITE_TEN_d4d4d81c(mut a0: u8) -> Arc<String> {
return k_strata_kernel_settings_SETTING_WRITE_TEN_d4d4d81c_k7c035071();
}

fn k_strata_kernel_settings_SETTING_WRITE_TEN_d4d4d81c_k7c035071__nm_init() -> Arc<String> {
return Arc::new(String::from("setting-write-tenant"));
}

pub fn k_strata_kernel_settings_SETTING_WRITE_TEN_d4d4d81c_k7c035071() -> Arc<String> { __nm_konst(7602514128282998661u64, "k_strata_kernel_settings_SETTING_WRITE_TEN_d4d4d81c_k7c035071", k_strata_kernel_settings_SETTING_WRITE_TEN_d4d4d81c_k7c035071__nm_init) }

pub fn k_strata_kernel_transition_Draft_new_92826f61_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Context, mut a2: Tstrata_kernel_rules_Lookup) -> Tstrata_kernel_transition_Draft {
let mut t_0: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_transition_Draft_new_92826f61_u_k768e118d();
t_1 = k_strata_kernel_transition_Draft_new_92826f61_u_k66d2bc3d();
t_2 = k_strata_kernel_transition_Draft_new_92826f61_u_k7a7f0d6b();
t_3 = k_strata_kernel_transition_Draft_new_92826f61_u_k4e5f393c();
return Tstrata_kernel_transition_Draft { f_0: a0.clone(), f_1: a1, f_2: a2, f_3: t_0, f_4: t_1, f_5: t_2, f_6: t_3, f_7: a0.f_3.clone() };
}

fn k_strata_kernel_transition_Draft_new_92826f61_u_k4e5f393c__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_transition_Draft_new_92826f61_u_k4e5f393c() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(6253892518754239697u64, "k_strata_kernel_transition_Draft_new_92826f61_u_k4e5f393c", k_strata_kernel_transition_Draft_new_92826f61_u_k4e5f393c__nm_init) }

fn k_strata_kernel_transition_Draft_new_92826f61_u_k66d2bc3d__nm_init() -> Arc<Vec<Tstrata_types_EventBody>> {
return Arc::new(Vec::<Tstrata_types_EventBody>::new());
}

pub fn k_strata_kernel_transition_Draft_new_92826f61_u_k66d2bc3d() -> Arc<Vec<Tstrata_types_EventBody>> { __nm_konst(10391689387592413442u64, "k_strata_kernel_transition_Draft_new_92826f61_u_k66d2bc3d", k_strata_kernel_transition_Draft_new_92826f61_u_k66d2bc3d__nm_init) }

fn k_strata_kernel_transition_Draft_new_92826f61_u_k768e118d__nm_init() -> Arc<Vec<Tstrata_types_DeltaOp>> {
return Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
}

pub fn k_strata_kernel_transition_Draft_new_92826f61_u_k768e118d() -> Arc<Vec<Tstrata_types_DeltaOp>> { __nm_konst(10283336923558256185u64, "k_strata_kernel_transition_Draft_new_92826f61_u_k768e118d", k_strata_kernel_transition_Draft_new_92826f61_u_k768e118d__nm_init) }

fn k_strata_kernel_transition_Draft_new_92826f61_u_k7a7f0d6b__nm_init() -> Arc<Vec<Tstrata_types_Effect>> {
return Arc::new(Vec::<Tstrata_types_Effect>::new());
}

pub fn k_strata_kernel_transition_Draft_new_92826f61_u_k7a7f0d6b() -> Arc<Vec<Tstrata_types_Effect>> { __nm_konst(13093608002407972256u64, "k_strata_kernel_transition_Draft_new_92826f61_u_k7a7f0d6b", k_strata_kernel_transition_Draft_new_92826f61_u_k7a7f0d6b__nm_init) }

pub fn k_strata_kernel_transition_TEAM_PREFIX_5c459d22(mut a0: u8) -> Arc<String> {
return k_strata_kernel_transition_TEAM_PREFIX_5c459d22_k5411974a();
}

fn k_strata_kernel_transition_TEAM_PREFIX_5c459d22_k5411974a__nm_init() -> Arc<String> {
return Arc::new(String::from("team:"));
}

pub fn k_strata_kernel_transition_TEAM_PREFIX_5c459d22_k5411974a() -> Arc<String> { __nm_konst(5474739828599386169u64, "k_strata_kernel_transition_TEAM_PREFIX_5c459d22_k5411974a", k_strata_kernel_transition_TEAM_PREFIX_5c459d22_k5411974a__nm_init) }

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

pub fn k_strata_kernel_transition_assess_changes__4a28f3b6_u(mut a0: Big, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>, mut a2: Tstd_Tuple3_a2a81e51) -> Arc<Vec<Tstd_Tuple5_c2e1e322>> {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut x_2: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut x_3: Tstrata_kernel_dependencies_ChangeClass = Tstrata_kernel_dependencies_ChangeClass::__nm_zero();
let mut x_4: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut r_5: u8 = 0u8;
let mut x_6: u8 = 0u8;
let mut t_7: Tstrata_kernel_dependencies_DependencyGraph = Tstrata_kernel_dependencies_DependencyGraph::__nm_zero();
let mut t_8: Tstrata_kernel_dependencies_DependencyGraph = Tstrata_kernel_dependencies_DependencyGraph::__nm_zero();
let mut t_9: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut r_10: Tstd_Option_feeb1bd6 = Tstd_Option_feeb1bd6::__nm_zero();
let mut x_11: Tstd_Option_feeb1bd6 = Tstd_Option_feeb1bd6::__nm_zero();
let mut t_12: Tstd_Tuple2_5af82ece = Tstd_Tuple2_5af82ece::__nm_zero();
let mut v_13: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut v_14: Arc<String> = Arc::new(String::new());
let mut r_15: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut r_16: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut x_17: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut x_18: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_19: Arc<String> = Arc::new(String::new());
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: Tstd_Tuple5_c2e1e322 = Tstd_Tuple5_c2e1e322::__nm_zero();
let mut t_23: Arc<Vec<Tstd_Tuple5_c2e1e322>> = Arc::new(Vec::new());
let mut t_24: Tstd_Tuple3_a2a81e51 = Tstd_Tuple3_a2a81e51::__nm_zero();
let mut v_25: Arc<String> = Arc::new(String::new());
let mut r_26: Arc<Vec<Tstd_Tuple5_c2e1e322>> = Arc::new(Vec::new());
let mut r_27: Arc<Vec<Tstd_Tuple5_c2e1e322>> = Arc::new(Vec::new());
let mut tcp_a0: Big = Big::default();
let mut tcp_a1: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut tcp_a2: Tstd_Tuple3_a2a81e51 = Tstd_Tuple3_a2a81e51::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.transition.assess_changes/loop0");
t_0 = __nm_ble(a0.clone(), a2.f_0.clone());
if (t_0) != 0 {
r_27 = a2.f_2;
} else {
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
__nm_Tstrata_kernel_dependencies_ChangeClass::C0 => {
r_5 = 0u8;
}
__nm_Tstrata_kernel_dependencies_ChangeClass::C1 => {
r_5 = 1u8;
}
__nm_Tstrata_kernel_dependencies_ChangeClass::C2 => {
r_5 = 0u8;
}
_ => {
__nm_trap();
}
}
}
x_6 = r_5;
if (x_6) != 0 {
t_7 = k_strata_kernel_dependencies_DependencyGra_2f45dfad(a2.f_1.clone());
t_8 = k_strata_kernel_dependencies_DependencyGra_2f45dfad(a2.f_1.clone());
t_9 = k_strata_kernel_dependencies_impact_betwee_82a95028_u(x_4.clone(), t_7, t_8);
r_10 = Tstd_Option_feeb1bd6 { v: Arc::new(__nm_Tstd_Option_feeb1bd6::C1(t_9)) };
} else {
r_10 = k_strata_kernel_transition_assess_changes__4a28f3b6_u_k781525da();
}
x_11 = r_10;
if (x_6) != 0 {
t_12 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u(x_2.clone(), a2.f_1.clone());
{ let __nm_s = t_12.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af8d8444::C0(__f0) => {
v_13 = __f0;
r_15 = v_13;
}
__nm_Tstrata_types_Result_af8d8444::C1(__f0) => {
v_14 = __f0;
r_15 = k_strata_kernel_transition_assess_changes__4a28f3b6_u_k998a151a();
}
_ => {
__nm_trap();
}
}
}
r_16 = r_15;
} else {
r_16 = k_strata_kernel_transition_assess_changes__4a28f3b6_u_k998a151a();
}
x_17 = r_16;
x_18 = k_strata_kernel_transition_apply_change_fec3a354_u(a2.f_1, x_2);
{ let __nm_s = x_18.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_19 = __f0;
t_20 = Big::S(1i64);
t_21 = __nm_badd(a2.f_0, t_20);
t_22 = Tstd_Tuple5_c2e1e322 { f_0: v_19, f_1: x_3, f_2: x_4, f_3: x_11, f_4: x_17 };
t_23 = { let mut __t = a2.f_2; let __v = t_22; __nm_push("strata.kernel.transition.assess_changes/loop0", &mut __t, __v); __t };
t_24 = Tstd_Tuple3_a2a81e51 { f_0: t_21, f_1: x_18.f_1, f_2: t_23 };
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_24;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_25 = __f0;
r_26 = a2.f_2;
}
_ => {
__nm_trap();
}
}
}
r_27 = r_26;
}
return r_27;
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
let mut x_0: Big = Big::default();
let mut x_1: Tstrata_kernel_dependencies_DependencyGraph = Tstrata_kernel_dependencies_DependencyGraph::__nm_zero();
let mut x_2: Tstrata_kernel_dependencies_DependencyGraph = Tstrata_kernel_dependencies_DependencyGraph::__nm_zero();
let mut t_3: Big = Big::default();
let mut t_4: Arc<Vec<Tstd_Tuple5_c2e1e322>> = Arc::new(Vec::new());
let mut t_5: Tstd_Tuple3_a2a81e51 = Tstd_Tuple3_a2a81e51::__nm_zero();
let mut x_6: Arc<Vec<Tstd_Tuple5_c2e1e322>> = Arc::new(Vec::new());
let mut t_12: Arc<dyn Fn(Tstd_Tuple5_c2e1e322) -> Tstrata_kernel_dependencies_Assessment> = (Arc::new(|_p0: Tstd_Tuple5_c2e1e322| -> Tstrata_kernel_dependencies_Assessment { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple5_c2e1e322) -> Tstrata_kernel_dependencies_Assessment>);
let mut t_13: Arc<Vec<Tstrata_kernel_dependencies_Assessment>> = Arc::new(Vec::new());
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
x_0 = __nm_bofu((((a1.len() as u64)) as u128));
x_1 = k_strata_kernel_dependencies_DependencyGra_2f45dfad(a0.clone());
x_2 = k_strata_kernel_dependencies_DependencyGra_2f45dfad(a2);
t_3 = Big::S(0i64);
t_4 = k_strata_kernel_transition_assess_changes_d7975aed_u_k0279c9cb();
t_5 = Tstd_Tuple3_a2a81e51 { f_0: t_3, f_1: a0, f_2: t_4 };
x_6 = k_strata_kernel_transition_assess_changes__4a28f3b6_u(x_0, a1, t_5);
t_12 = { let __c0 = x_1; let __c1 = x_2; (Arc::new(move |_a0: Tstd_Tuple5_c2e1e322| -> Tstrata_kernel_dependencies_Assessment { k_strata_kernel_transition_assess_changes_d7975aed_u_l_7(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple5_c2e1e322) -> Tstrata_kernel_dependencies_Assessment>) };
t_13 = Arc::new(Vec::<Tstrata_kernel_dependencies_Assessment>::new());
t_14 = 0u64;
t_15 = (x_6.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.transition.assess_changes");
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
{ let __v = (&*(t_12.clone()))(x_6[__nm_ix(t_14)].clone()); __nm_push("strata.kernel.transition.assess_changes", &mut t_13, __v); }
t_14 = (t_14).wrapping_add(1u64);
}
return t_13;
}

fn k_strata_kernel_transition_assess_changes_d7975aed_u_k0279c9cb__nm_init() -> Arc<Vec<Tstd_Tuple5_c2e1e322>> {
return Arc::new(Vec::<Tstd_Tuple5_c2e1e322>::new());
}

pub fn k_strata_kernel_transition_assess_changes_d7975aed_u_k0279c9cb() -> Arc<Vec<Tstd_Tuple5_c2e1e322>> { __nm_konst(12871789368534083485u64, "k_strata_kernel_transition_assess_changes_d7975aed_u_k0279c9cb", k_strata_kernel_transition_assess_changes_d7975aed_u_k0279c9cb__nm_init) }

pub fn k_strata_kernel_transition_assess_changes_d7975aed_u_l_7(mut cp_8: Tstrata_kernel_dependencies_DependencyGraph, mut cp_9: Tstrata_kernel_dependencies_DependencyGraph, mut a0: Tstd_Tuple5_c2e1e322) -> Tstrata_kernel_dependencies_Assessment {
let mut v_10: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut r_11: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
{ let __nm_s = a0.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_feeb1bd6::C0 => {
r_11 = k_strata_kernel_dependencies_impact_betwee_82a95028_u(a0.f_2.clone(), cp_8, cp_9);
}
__nm_Tstd_Option_feeb1bd6::C1(__f0) => {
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
let mut t_0: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_1: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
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
let mut t_625: Arc<String> = Arc::new(String::new());
t_625 = k_strata_kernel_transition_change_schema_546d09e2_u_k1dd8cd8b();
return k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_625, a0);
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_l_641(mut a0: Tstrata_kernel_transition_Violation) -> Tstd_Tuple2_da862ef4 {
return Tstd_Tuple2_da862ef4 { f_0: a0.f_0, f_1: a0.f_1 };
}

pub fn k_strata_kernel_transition_create_tenant_f30c5cb9_u(mut a0: Tstrata_types_Context, mut a1: Arc<String>, mut a2: Tstrata_types_PrincipalId) -> Tstrata_types_Result_738e0f60 {
let mut x_0: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut v_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_2: u8 = 0u8;
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut t_7: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_11: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_13: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_15: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_16: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_17: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_18: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_19: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_20: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_21: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_22: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_23: Arc<Vec<Tstrata_types_DomainEvent>> = Arc::new(Vec::new());
let mut t_24: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_25: Tstrata_types_DomainEvent = Tstrata_types_DomainEvent::__nm_zero();
let mut t_26: Arc<Vec<Tstrata_types_DomainEvent>> = Arc::new(Vec::new());
let mut t_27: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_29: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_30: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut r_31: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_32: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
x_0 = Tstrata_types_StateRevision { f_0: 1u64 };
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_2 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_2 = 1u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_1 = __f0.clone();
r_2 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_2) != 0 {
r_32 = k_strata_kernel_transition_create_tenant_f30c5cb9_u_k37545ade();
} else {
t_3 = k_std_str_trim_f3b21b62(a1.clone());
t_4 = __nm_bofu(((__nm_sblen(&*{t_3})) as u128));
t_5 = Big::S(0i64);
t_6 = __nm_beq(t_4, t_5);
if (t_6) != 0 {
t_7 = k_strata_kernel_transition_create_tenant_f30c5cb9_u_kc83ef9cc();
t_8 = k_strata_kernel_transition_create_tenant_f30c5cb9_u_k8177008f();
t_9 = k_strata_kernel_transition_create_tenant_f30c5cb9_u_k7e93f135();
t_10 = k_strata_kernel_transition_refuse_021db25a_u(t_7, t_8, t_9);
r_31 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_10)) };
} else {
t_11 = k_strata_kernel_transition_create_tenant_f30c5cb9_u_kcadd8e61();
t_12 = k_strata_kernel_transition_create_tenant_f30c5cb9_u_k572612c6();
t_13 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C0(a1.clone())) };
t_14 = { let mut __t = t_12; let __v = t_13; __nm_push("strata.kernel.transition.create_tenant", &mut __t, __v); __t };
t_15 = k_strata_kernel_schema_TenantSchema_genesi_b4ea7512(0u8);
t_16 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(t_15)) };
t_17 = { let mut __t = t_14; let __v = t_16; __nm_push("strata.kernel.transition.create_tenant", &mut __t, __v); __t };
t_18 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_19 = k_std_set_singleton_da42c43d(t_18);
t_20 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C2(a2, t_19)) };
t_21 = { let mut __t = t_17; let __v = t_20; __nm_push("strata.kernel.transition.create_tenant", &mut __t, __v); __t };
t_22 = Tstrata_types_StateDelta { f_0: a0.f_0.clone(), f_1: t_11, f_2: x_0.clone(), f_3: 1u64, f_4: 1u64, f_5: t_21 };
t_23 = k_strata_kernel_transition_create_tenant_f30c5cb9_u_k89c4c476();
t_24 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C0(a1)) };
t_25 = Tstrata_types_DomainEvent { f_0: a0.f_0, f_1: 1u64, f_2: x_0, f_3: a0.f_3, f_4: a0.f_1, f_5: a0.f_4, f_6: t_24 };
t_26 = { let mut __t = t_23; let __v = t_25; __nm_push("strata.kernel.transition.create_tenant", &mut __t, __v); __t };
t_27 = k_strata_kernel_transition_create_tenant_f30c5cb9_u_k439f85fd();
t_28 = k_strata_kernel_transition_create_tenant_f30c5cb9_u_ke946883c();
t_29 = k_strata_kernel_transition_create_tenant_f30c5cb9_u_kec04fb57();
t_30 = Tstrata_types_TransitionResult { f_0: t_22, f_1: t_26, f_2: t_27, f_3: t_28, f_4: t_29 };
r_31 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(t_30)) };
}
r_32 = r_31;
}
return r_32;
}

fn k_strata_kernel_transition_create_tenant_f30c5cb9_u_k37545ade__nm_init() -> Tstrata_types_Result_738e0f60 {
let mut t_0: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_4: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_5: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
t_0 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_1 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_2 = Tstrata_types_Check { f_0: Arc::new(String::from("policy:builtin_system")), f_1: 0u8, f_2: Arc::new(String::from("CreateTenant")) };
t_3 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.transition.create_tenant", &mut __t, __v); __t };
t_4 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_5 = Tstrata_types_DomainError { f_0: t_0, f_1: Arc::new(String::from("only the system creates tenants")), f_2: t_3, f_3: t_4 };
return Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_5)) };
}

pub fn k_strata_kernel_transition_create_tenant_f30c5cb9_u_k37545ade() -> Tstrata_types_Result_738e0f60 { __nm_konst(11377825778512252429u64, "k_strata_kernel_transition_create_tenant_f30c5cb9_u_k37545ade", k_strata_kernel_transition_create_tenant_f30c5cb9_u_k37545ade__nm_init) }

fn k_strata_kernel_transition_create_tenant_f30c5cb9_u_k439f85fd__nm_init() -> Arc<Vec<Tstrata_types_Effect>> {
let mut t_0: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Effect>::new());
t_1 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C0(1u64)) };
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.transition.create_tenant", &mut __t, __v); __t };
}

pub fn k_strata_kernel_transition_create_tenant_f30c5cb9_u_k439f85fd() -> Arc<Vec<Tstrata_types_Effect>> { __nm_konst(11128161962480379743u64, "k_strata_kernel_transition_create_tenant_f30c5cb9_u_k439f85fd", k_strata_kernel_transition_create_tenant_f30c5cb9_u_k439f85fd__nm_init) }

fn k_strata_kernel_transition_create_tenant_f30c5cb9_u_k572612c6__nm_init() -> Arc<Vec<Tstrata_types_DeltaOp>> {
return Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
}

pub fn k_strata_kernel_transition_create_tenant_f30c5cb9_u_k572612c6() -> Arc<Vec<Tstrata_types_DeltaOp>> { __nm_konst(15052076746097832453u64, "k_strata_kernel_transition_create_tenant_f30c5cb9_u_k572612c6", k_strata_kernel_transition_create_tenant_f30c5cb9_u_k572612c6__nm_init) }

fn k_strata_kernel_transition_create_tenant_f30c5cb9_u_k7e93f135__nm_init() -> Arc<String> {
return Arc::new(String::from("a tenant needs a name"));
}

pub fn k_strata_kernel_transition_create_tenant_f30c5cb9_u_k7e93f135() -> Arc<String> { __nm_konst(17729554244835947655u64, "k_strata_kernel_transition_create_tenant_f30c5cb9_u_k7e93f135", k_strata_kernel_transition_create_tenant_f30c5cb9_u_k7e93f135__nm_init) }

fn k_strata_kernel_transition_create_tenant_f30c5cb9_u_k8177008f__nm_init() -> Arc<String> {
return Arc::new(String::from("intent:tenant_has_name"));
}

pub fn k_strata_kernel_transition_create_tenant_f30c5cb9_u_k8177008f() -> Arc<String> { __nm_konst(12071082323589985949u64, "k_strata_kernel_transition_create_tenant_f30c5cb9_u_k8177008f", k_strata_kernel_transition_create_tenant_f30c5cb9_u_k8177008f__nm_init) }

fn k_strata_kernel_transition_create_tenant_f30c5cb9_u_k89c4c476__nm_init() -> Arc<Vec<Tstrata_types_DomainEvent>> {
return Arc::new(Vec::<Tstrata_types_DomainEvent>::new());
}

pub fn k_strata_kernel_transition_create_tenant_f30c5cb9_u_k89c4c476() -> Arc<Vec<Tstrata_types_DomainEvent>> { __nm_konst(43547173503613871u64, "k_strata_kernel_transition_create_tenant_f30c5cb9_u_k89c4c476", k_strata_kernel_transition_create_tenant_f30c5cb9_u_k89c4c476__nm_init) }

fn k_strata_kernel_transition_create_tenant_f30c5cb9_u_kc83ef9cc__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_transition_create_tenant_f30c5cb9_u_kc83ef9cc() -> Tstrata_types_ErrorKind { __nm_konst(5898141253653915446u64, "k_strata_kernel_transition_create_tenant_f30c5cb9_u_kc83ef9cc", k_strata_kernel_transition_create_tenant_f30c5cb9_u_kc83ef9cc__nm_init) }

fn k_strata_kernel_transition_create_tenant_f30c5cb9_u_kcadd8e61__nm_init() -> Tstd_Option_41bef1c5 {
return Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C0) };
}

pub fn k_strata_kernel_transition_create_tenant_f30c5cb9_u_kcadd8e61() -> Tstd_Option_41bef1c5 { __nm_konst(14025040441230861822u64, "k_strata_kernel_transition_create_tenant_f30c5cb9_u_kcadd8e61", k_strata_kernel_transition_create_tenant_f30c5cb9_u_kcadd8e61__nm_init) }

fn k_strata_kernel_transition_create_tenant_f30c5cb9_u_ke946883c__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
let mut t_0: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_1 = Tstrata_types_Check { f_0: Arc::new(String::from("policy:builtin_system")), f_1: 1u8, f_2: Arc::new(String::from("CreateTenant")) };
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.transition.create_tenant", &mut __t, __v); __t };
}

pub fn k_strata_kernel_transition_create_tenant_f30c5cb9_u_ke946883c() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(7280779222524741826u64, "k_strata_kernel_transition_create_tenant_f30c5cb9_u_ke946883c", k_strata_kernel_transition_create_tenant_f30c5cb9_u_ke946883c__nm_init) }

fn k_strata_kernel_transition_create_tenant_f30c5cb9_u_kec04fb57__nm_init() -> Tstrata_types_Output {
return Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C0) };
}

pub fn k_strata_kernel_transition_create_tenant_f30c5cb9_u_kec04fb57() -> Tstrata_types_Output { __nm_konst(9274444859011244425u64, "k_strata_kernel_transition_create_tenant_f30c5cb9_u_kec04fb57", k_strata_kernel_transition_create_tenant_f30c5cb9_u_kec04fb57__nm_init) }

fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0a9b27af__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) };
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0a9b27af() -> Tstrata_types_ErrorKind { __nm_konst(11404724306105978521u64, "k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0a9b27af", k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0a9b27af__nm_init) }

fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0cf8151f__nm_init() -> Tstd_Option_db2de815 {
return Tstd_Option_db2de815 { v: Arc::new(__nm_Tstd_Option_db2de815::C0) };
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0cf8151f() -> Tstd_Option_db2de815 { __nm_konst(16849927624408981935u64, "k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0cf8151f", k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0cf8151f__nm_init) }

fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k246f7791__nm_init() -> Tstd_Option_1e1b3699 {
return Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k246f7791() -> Tstd_Option_1e1b3699 { __nm_konst(4459755178784671393u64, "k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k246f7791", k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k246f7791__nm_init) }

fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k26066b7c__nm_init() -> Arc<String> {
return Arc::new(String::from("no such tenant"));
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k26066b7c() -> Arc<String> { __nm_konst(4709660602609963207u64, "k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k26066b7c", k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k26066b7c__nm_init) }

fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k2e0b8a02__nm_init() -> Tstd_Option_f944c8a9 {
return Tstd_Option_f944c8a9 { v: Arc::new(__nm_Tstd_Option_f944c8a9::C0) };
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k2e0b8a02() -> Tstd_Option_f944c8a9 { __nm_konst(7216591890404514218u64, "k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k2e0b8a02", k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k2e0b8a02__nm_init) }

fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a__nm_init() -> Tstd_Option_5aae9829 {
return Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C0) };
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a() -> Tstd_Option_5aae9829 { __nm_konst(14862559436588553334u64, "k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a", k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a__nm_init) }

fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k591bfde1__nm_init() -> Arc<String> {
return Arc::new(String::from("tenant:does_not_exist"));
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k591bfde1() -> Arc<String> { __nm_konst(1612289884637905047u64, "k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k591bfde1", k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k591bfde1__nm_init) }

fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k697ef80c__nm_init() -> Arc<String> {
return Arc::new(String::from("tenant:snapshot_matches_context"));
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k697ef80c() -> Arc<String> { __nm_konst(4432708870741504314u64, "k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k697ef80c", k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k697ef80c__nm_init) }

fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k6dacb3dd__nm_init() -> Arc<String> {
return Arc::new(String::from(", context names "));
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k6dacb3dd() -> Arc<String> { __nm_konst(12047350643425361134u64, "k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k6dacb3dd", k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k6dacb3dd__nm_init) }

fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k7a3a1348__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k7a3a1348() -> Tstrata_types_ErrorKind { __nm_konst(14690923379655666239u64, "k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k7a3a1348", k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k7a3a1348__nm_init) }

fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k7d67a22f__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C1) };
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k7d67a22f() -> Tstrata_types_ErrorKind { __nm_konst(6878747033183175533u64, "k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k7d67a22f", k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k7d67a22f__nm_init) }

fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k82e6bbfa__nm_init() -> Arc<String> {
return Arc::new(String::from("snapshot is of "));
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k82e6bbfa() -> Arc<String> { __nm_konst(8797131624421600540u64, "k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k82e6bbfa", k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k82e6bbfa__nm_init) }

fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k937f09b2__nm_init() -> Arc<String> {
return Arc::new(String::from("agent:no_admin_power"));
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k937f09b2() -> Arc<String> { __nm_konst(3577097130242906512u64, "k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k937f09b2", k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k937f09b2__nm_init) }

fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_kadfc43c2__nm_init() -> Arc<String> {
return Arc::new(String::from(" cannot own a tenant"));
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_kadfc43c2() -> Arc<String> { __nm_konst(8098370694854783841u64, "k_strata_kernel_transition_decide_unguarde_5a2bc332_u_kadfc43c2", k_strata_kernel_transition_decide_unguarde_5a2bc332_u_kadfc43c2__nm_init) }

fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_kb2b872a9__nm_init() -> Arc<String> {
return Arc::new(String::from("the agent "));
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_kb2b872a9() -> Arc<String> { __nm_konst(9576521080188040812u64, "k_strata_kernel_transition_decide_unguarde_5a2bc332_u_kb2b872a9", k_strata_kernel_transition_decide_unguarde_5a2bc332_u_kb2b872a9__nm_init) }

fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_kb39595ce__nm_init() -> Arc<String> {
return Arc::new(String::from("snapshot holds another tenant"));
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_kb39595ce() -> Arc<String> { __nm_konst(13958260986363942958u64, "k_strata_kernel_transition_decide_unguarde_5a2bc332_u_kb39595ce", k_strata_kernel_transition_decide_unguarde_5a2bc332_u_kb39595ce__nm_init) }

fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_kd354d551__nm_init() -> Arc<String> {
return Arc::new(String::from("tenant:exists"));
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_kd354d551() -> Arc<String> { __nm_konst(15667300327964029123u64, "k_strata_kernel_transition_decide_unguarde_5a2bc332_u_kd354d551", k_strata_kernel_transition_decide_unguarde_5a2bc332_u_kd354d551__nm_init) }

fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_ke03e263b__nm_init() -> Arc<String> {
return Arc::new(String::from("the tenant already exists"));
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_ke03e263b() -> Arc<String> { __nm_konst(8968867228684401469u64, "k_strata_kernel_transition_decide_unguarde_5a2bc332_u_ke03e263b", k_strata_kernel_transition_decide_unguarde_5a2bc332_u_ke03e263b__nm_init) }

fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_ke1d7f392__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C36) };
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_ke1d7f392() -> Tstrata_types_ErrorKind { __nm_konst(13955080579476825140u64, "k_strata_kernel_transition_decide_unguarde_5a2bc332_u_ke1d7f392", k_strata_kernel_transition_decide_unguarde_5a2bc332_u_ke1d7f392__nm_init) }

pub fn k_strata_kernel_transition_needs_dd0853ce_u(mut a0: Tstd_Option_7beab53f, mut a1: Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut v_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut v_2: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_3: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_4: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_5: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut t_6: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_7: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut t_11: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut x_12: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_13: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut x_14: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut x_15: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_16: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_18: u64 = 0u64;
let mut t_19: u64 = 0u64;
let mut t_21: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_22: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_23: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_24: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_25: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_26: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_27: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_29: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_30: u64 = 0u64;
let mut t_31: u64 = 0u64;
let mut t_33: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_34: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_35: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_36: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_37: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_38: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_39: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_40: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_41: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_42: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_43: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_44: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_45: u64 = 0u64;
let mut t_46: u64 = 0u64;
let mut t_48: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_49: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_50: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_51: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_52: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_53: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_54: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_55: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_56: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut x_57: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_58: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_59: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_60: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_61: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut x_62: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut x_63: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_64: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_65: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_66: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_67: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_68: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_69: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_70: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_71: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_72: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_73: Arc<String> = Arc::new(String::new());
let mut v_74: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_75: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_76: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_77: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_78: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_79: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_80: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_81: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_82: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_83: Arc<String> = Arc::new(String::new());
let mut v_84: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_85: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_86: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_87: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_88: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_89: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_90: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_91: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_92: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_93: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_94: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_95: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_96: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut x_97: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_98: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_99: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_100: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_101: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut x_102: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_103: Arc<Vec<Tstrata_kernel_computed_Dependent>> = Arc::new(Vec::new());
let mut t_104: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_105: Tstrata_kernel_computed_Dependent = Tstrata_kernel_computed_Dependent::__nm_zero();
let mut t_106: u64 = 0u64;
let mut t_107: u64 = 0u64;
let mut t_109: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_110: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_111: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_112: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_113: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_114: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_115: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_116: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_117: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut x_118: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_119: Arc<Vec<Tstd_Tuple3_1c1ab26c>> = Arc::new(Vec::new());
let mut t_120: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_121: Tstd_Tuple3_1c1ab26c = Tstd_Tuple3_1c1ab26c::__nm_zero();
let mut t_122: u64 = 0u64;
let mut t_123: u64 = 0u64;
let mut t_125: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_126: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_127: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_128: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_129: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_130: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_131: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_132: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_133: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_134: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut t_135: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_136: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_137: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_138: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_139: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_140: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_141: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_142: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_143: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_144: u64 = 0u64;
let mut v_145: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_146: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_147: Arc<String> = Arc::new(String::new());
let mut t_148: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_149: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut v_150: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut v_151: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_152: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_153: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_154: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_155: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_156: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_157: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_158: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_159: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_160: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_161: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_162: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_163: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_164: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_165: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_166: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_167: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_168: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_169: Big = Big::default();
let mut t_170: u32 = 0u32;
let mut t_171: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_172: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_173: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_174: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_175: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_176: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_177: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_178: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut t_179: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_180: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_181: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_182: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_183: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_184: u64 = 0u64;
let mut v_185: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_186: Tstd_Option_2fb2b9a5 = Tstd_Option_2fb2b9a5::__nm_zero();
let mut v_187: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_188: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_189: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_190: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_191: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut t_192: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_193: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_194: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_195: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_196: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_197: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_198: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_199: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7beab53f::C0 => {
r_199 = k_strata_kernel_transition_needs_dd0853ce_u_k71a28610();
}
__nm_Tstd_Option_7beab53f::C1(__f0) => {
v_0 = __f0;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
r_198 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
t_6 = v_0.clone();
t_8 = 0u64;
t_9 = (v_3.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.transition.needs");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = v_3[__nm_ix(t_8)].clone();
t_11 = k_strata_kernel_transition_apply_change_fec3a354_u(t_6, t_7);
t_6 = t_11.f_1;
t_8 = (t_8).wrapping_add(1u64);
}
x_12 = t_6;
t_13 = k_strata_kernel_transition_touched_objects_1e17e29f_u(v_0.clone(), v_3.clone());
x_14 = k_std_set_elements_f0e6db89(t_13);
x_15 = k_std_set_empty_e303dcfe();
t_16 = x_15;
t_18 = 0u64;
t_19 = (x_14.len() as u64);
'l_L_20: loop {
__nm_tick("strata.kernel.transition.needs");
if ((((t_18) >= (t_19)) as u8)) != 0 {
break 'l_L_20;
} else {
}
t_17 = x_14[__nm_ix(t_18)].clone();
t_21 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_22 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_23 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_24 = k_std_map_get_72d7be2b_u(t_23, v_0.f_1.clone(), t_17.clone());
{ let __nm_s = t_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_37 = k_strata_kernel_transition_needs_dd0853ce_u_k71a28610();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_25 = __f0;
t_26 = k_std_map_values_e3472a93(v_25.f_2);
t_27 = k_strata_kernel_transition_needs_dd0853ce_u_k71a28610();
t_28 = t_27;
t_30 = 0u64;
t_31 = (t_26.len() as u64);
'l_L_32: loop {
__nm_tick("strata.kernel.transition.needs");
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
t_29 = t_26[__nm_ix(t_30)].clone();
t_33 = k_strata_kernel_types_FieldType_ref_target_01044950(t_29.f_2);
{ let __nm_s = t_33;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_36 = t_28;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_34 = __f0;
t_35 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(v_34.f_0)) };
r_36 = { let mut __t = t_28; let __v = t_35; __nm_push("strata.kernel.transition.needs", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_28 = r_36;
t_30 = (t_30).wrapping_add(1u64);
}
r_37 = t_28;
}
_ => {
__nm_trap();
}
}
}
t_38 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_39 = k_std_map_get_72d7be2b_u(t_38, x_12.f_1.clone(), t_17.clone());
{ let __nm_s = t_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_52 = k_strata_kernel_transition_needs_dd0853ce_u_k71a28610();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_40 = __f0;
t_41 = k_std_map_values_e3472a93(v_40.f_2);
t_42 = k_strata_kernel_transition_needs_dd0853ce_u_k71a28610();
t_43 = t_42;
t_45 = 0u64;
t_46 = (t_41.len() as u64);
'l_L_47: loop {
__nm_tick("strata.kernel.transition.needs");
if ((((t_45) >= (t_46)) as u8)) != 0 {
break 'l_L_47;
} else {
}
t_44 = t_41[__nm_ix(t_45)].clone();
t_48 = k_strata_kernel_types_FieldType_ref_target_01044950(t_44.f_2);
{ let __nm_s = t_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_51 = t_43;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_49 = __f0;
t_50 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(v_49.f_0)) };
r_51 = { let mut __t = t_43; let __v = t_50; __nm_push("strata.kernel.transition.needs", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_43 = r_51;
t_45 = (t_45).wrapping_add(1u64);
}
r_52 = t_43;
}
_ => {
__nm_trap();
}
}
}
t_53 = k_std_array_concat_9cd32787_u(r_37, r_52);
t_54 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(t_17)) };
t_55 = { let mut __t = t_53; let __v = t_54; __nm_push("strata.kernel.transition.needs", &mut __t, __v); __t };
t_56 = k_std_set_of_array_e6506419_u(t_22, t_55);
t_16 = k_std_set_union_14dbc0a2_u(t_21, t_16, t_56);
t_18 = (t_18).wrapping_add(1u64);
}
x_57 = t_16;
t_58 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_59 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_60 = k_strata_kernel_ledger_schema_change_needs_d698a0c7(v_3.clone());
t_61 = k_std_set_of_array_e6506419_u(t_59, t_60);
x_62 = k_std_set_union_14dbc0a2_u(t_58, x_57, t_61);
x_63 = k_strata_kernel_summary_schema_change_need_46481072_u(v_0, x_12, x_62);
r_198 = k_strata_kernel_object_meta_removal_needs_b74e1e80_u(v_3, x_63);
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_64 = __f0.clone();
v_65 = __f1.clone();
r_198 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_66 = __f0.clone();
v_67 = __f1.clone();
v_68 = __f2.clone();
v_69 = __f3.clone();
r_198 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_70 = __f0.clone();
v_71 = __f1.clone();
r_198 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_72 = __f0.clone();
v_73 = __f1.clone();
r_198 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_74 = __f0.clone();
v_75 = __f1.clone();
r_198 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_76 = __f0.clone();
v_77 = __f1.clone();
r_198 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_78 = __f0.clone();
v_79 = __f1.clone();
r_198 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_80 = __f0.clone();
v_81 = __f1.clone();
r_198 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_82 = __f0.clone();
v_83 = __f1.clone();
v_84 = __f2.clone();
r_198 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_85 = __f0.clone();
r_198 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_86 = __f0.clone();
r_198 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_87 = __f0.clone();
v_88 = __f1.clone();
t_89 = k_std_set_empty_e303dcfe();
r_198 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(v_0, t_89, v_87, v_88);
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_90 = __f0.clone();
v_91 = __f1.clone();
v_92 = __f2.clone();
v_93 = __f3.clone();
t_94 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_95 = k_std_set_empty_e303dcfe();
t_96 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(v_90.clone(), v_91.clone())) };
x_97 = k_std_set_insert_cc1161f9_u(t_94, t_95, t_96);
t_98 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_99 = k_std_set_empty_e303dcfe();
t_100 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(v_90.clone(), v_91.clone())) };
t_101 = k_std_set_insert_cc1161f9_u(t_98, t_99, t_100);
x_102 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(v_0.clone(), t_101, v_90.clone(), v_92);
t_103 = k_strata_kernel_computed_dependents_75365040_u(v_0, v_90);
t_104 = x_102;
t_106 = 0u64;
t_107 = (t_103.len() as u64);
'l_L_108: loop {
__nm_tick("strata.kernel.transition.needs");
if ((((t_106) >= (t_107)) as u8)) != 0 {
break 'l_L_108;
} else {
}
t_105 = t_103[__nm_ix(t_106)].clone();
t_109 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_110 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(v_91.clone())) };
t_111 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_105.f_0, t_105.f_1, t_110)) };
t_104 = k_std_set_insert_cc1161f9_u(t_109, t_104, t_111);
t_106 = (t_106).wrapping_add(1u64);
}
r_198 = t_104;
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_112 = __f0.clone();
v_113 = __f1.clone();
v_114 = __f2.clone();
t_115 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_116 = k_std_set_empty_e303dcfe();
t_117 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(v_112.clone(), v_113.clone())) };
x_118 = k_std_set_insert_cc1161f9_u(t_115, t_116, t_117);
t_119 = k_strata_kernel_schema_TenantSchema_referr_3cb62d2c_u(v_0, v_112);
t_120 = x_118;
t_122 = 0u64;
t_123 = (t_119.len() as u64);
'l_L_124: loop {
__nm_tick("strata.kernel.transition.needs");
if ((((t_122) >= (t_123)) as u8)) != 0 {
break 'l_L_124;
} else {
}
t_121 = t_119[__nm_ix(t_122)].clone();
t_125 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_126 = t_121.f_0.f_0;
t_127 = t_121.f_1.f_0;
t_128 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(v_113.clone())) };
t_129 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_126, t_127, t_128)) };
t_120 = k_std_set_insert_cc1161f9_u(t_125, t_120, t_129);
t_122 = (t_122).wrapping_add(1u64);
}
r_198 = t_120;
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_130 = __f0.clone();
v_131 = __f1.clone();
v_132 = __f2.clone();
v_133 = __f3.clone();
v_134 = __f4.clone();
t_135 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_136 = k_std_set_empty_e303dcfe();
t_137 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_138 = k_strata_kernel_erasure_needs_89af55e5_u(v_0, a1);
t_139 = k_std_set_of_array_e6506419_u(t_137, t_138);
r_198 = k_std_set_union_14dbc0a2_u(t_135, t_136, t_139);
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_140 = __f0.clone();
v_141 = __f1.clone();
v_142 = __f2.clone();
v_143 = __f3.clone();
v_144 = __f4.clone();
r_198 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_145 = __f0.clone();
v_146 = __f1.clone();
v_147 = __f2.clone();
t_148 = k_std_set_empty_e303dcfe();
r_198 = k_strata_kernel_operations_needs_ab004dea_u(v_0, v_145, v_146, t_148);
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_149 = __f0.clone();
r_198 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_150 = __f0.clone();
r_198 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_151 = __f0.clone();
v_152 = __f1.clone();
t_153 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_154 = k_std_set_empty_e303dcfe();
t_155 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_156 = k_strata_kernel_ledger_expiry_needs_eeb9dc85_u(v_151, v_152);
t_157 = k_std_set_of_array_e6506419_u(t_155, t_156);
r_198 = k_std_set_union_14dbc0a2_u(t_153, t_154, t_157);
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_158 = __f0.clone();
v_159 = __f1.clone();
t_160 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_161 = k_std_set_empty_e303dcfe();
t_162 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_163 = k_strata_kernel_retention_needs_28aea3e9_u(v_0, a1);
t_164 = k_std_set_of_array_e6506419_u(t_162, t_163);
r_198 = k_std_set_union_14dbc0a2_u(t_160, t_161, t_164);
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_165 = __f0.clone();
v_166 = __f1.clone();
t_167 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_168 = k_std_set_empty_e303dcfe();
t_169 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
if (((__nm_blt(t_169.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_169.clone())))) != 0 {
__nm_fail("strata.kernel.transition.needs", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_170 = ((__nm_btos(t_169)) as u32);
t_171 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(v_165, v_166, t_170)) };
r_198 = k_std_set_insert_cc1161f9_u(t_167, t_168, t_171);
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_172 = __f0.clone();
v_173 = __f1.clone();
v_174 = __f2.clone();
t_175 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_176 = k_std_set_empty_e303dcfe();
t_177 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_178 = Tstd_Option_7beab53f { v: Arc::new(__nm_Tstd_Option_7beab53f::C1(v_0)) };
t_179 = k_strata_kernel_holds_intent_of_c57e0e9d(v_172);
t_180 = k_strata_kernel_transition_needs_dd0853ce_u(t_178, t_179);
t_181 = k_std_set_of_array_e6506419_u(t_177, t_180);
r_198 = k_std_set_union_14dbc0a2_u(t_175, t_176, t_181);
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_182 = __f0.clone();
v_183 = __f1.clone();
v_184 = __f2.clone();
v_185 = __f3.clone();
t_186 = k_strata_kernel_holds_needs_of_f44f386c_u(v_0.clone(), v_182);
{ let __nm_s = t_186;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2fb2b9a5::C0 => {
r_194 = k_std_set_empty_e303dcfe();
}
__nm_Tstd_Option_2fb2b9a5::C1(__f0) => {
v_187 = __f0;
t_188 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_189 = k_std_set_empty_e303dcfe();
t_190 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_191 = Tstd_Option_7beab53f { v: Arc::new(__nm_Tstd_Option_7beab53f::C1(v_0)) };
t_192 = k_strata_kernel_transition_needs_dd0853ce_u(t_191, v_187);
t_193 = k_std_set_of_array_e6506419_u(t_190, t_192);
r_194 = k_std_set_union_14dbc0a2_u(t_188, t_189, t_193);
}
_ => {
__nm_trap();
}
}
}
r_198 = r_194;
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_195 = __f0.clone();
v_196 = __f1.clone();
v_197 = __f2.clone();
r_198 = k_std_set_empty_e303dcfe();
}
_ => {
__nm_trap();
}
}
}
r_199 = k_std_set_elements_51b64cf8(r_198);
}
_ => {
__nm_trap();
}
}
}
return r_199;
}

pub fn k_strata_kernel_transition_refuse_021db25a_u(mut a0: Tstrata_types_ErrorKind, mut a1: Arc<String>, mut a2: Arc<String>) -> Tstrata_types_DomainError {
let mut t_0: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_3: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
t_0 = k_strata_kernel_transition_refuse_021db25a_u_k03c39a4b();
t_1 = Tstrata_types_Check { f_0: a1, f_1: 0u8, f_2: a2.clone() };
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.transition.refuse", &mut __t, __v); __t };
t_3 = k_strata_kernel_transition_refuse_021db25a_u_kc68c0d17();
return Tstrata_types_DomainError { f_0: a0, f_1: a2, f_2: t_2, f_3: t_3 };
}

fn k_strata_kernel_transition_refuse_021db25a_u_k03c39a4b__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_transition_refuse_021db25a_u_k03c39a4b() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(17736799820684052244u64, "k_strata_kernel_transition_refuse_021db25a_u_k03c39a4b", k_strata_kernel_transition_refuse_021db25a_u_k03c39a4b__nm_init) }

fn k_strata_kernel_transition_refuse_021db25a_u_kc68c0d17__nm_init() -> Tstd_Option_d7d56b19 {
return Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}

pub fn k_strata_kernel_transition_refuse_021db25a_u_kc68c0d17() -> Tstd_Option_d7d56b19 { __nm_konst(13700869287043609024u64, "k_strata_kernel_transition_refuse_021db25a_u_kc68c0d17", k_strata_kernel_transition_refuse_021db25a_u_kc68c0d17__nm_init) }

pub fn k_strata_kernel_transition_refuse_reserved_96e57e9b_u(mut a0: Tstrata_types_Intent, mut a1: Tstrata_types_Context) -> Tstrata_types_Result_bf6b37d9 {
let mut v_0: Arc<String> = Arc::new(String::new());
let mut v_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_2: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_3: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_4: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut v_5: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_6: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_7: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_8: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_11: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_12: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_13: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_14: Arc<String> = Arc::new(String::new());
let mut v_15: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_16: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_17: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_18: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_19: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_20: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_21: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_23: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_24: Arc<String> = Arc::new(String::new());
let mut v_25: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_26: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_27: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_31: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_32: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_33: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_34: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_35: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_36: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_37: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_38: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_39: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_40: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_41: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut v_42: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_43: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_44: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_45: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_46: u64 = 0u64;
let mut v_47: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_48: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_49: Arc<String> = Arc::new(String::new());
let mut v_50: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut v_51: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut v_52: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_53: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_54: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_55: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_57: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_58: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_59: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_60: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_61: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_62: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_63: u64 = 0u64;
let mut v_64: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_65: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_66: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_67: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_68: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut x_69: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_70: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_71: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut x_72: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_73: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_74: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut r_75: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut v_76: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_77: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut r_78: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_79: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_80: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_81: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_82: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_83: u64 = 0u64;
let mut t_84: u64 = 0u64;
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: u8 = 0u8;
let mut r_88: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_89: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_90: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_91: Tstrata_types_SessionId = Tstrata_types_SessionId::__nm_zero();
let mut r_92: u8 = 0u8;
let mut t_93: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_94: Arc<String> = Arc::new(String::new());
let mut t_95: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_98: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_99: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_100: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_109: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_1)) };
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_2 = __f0;
v_3 = __f1;
v_4 = __f2;
r_68 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d();
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_5 = __f0;
v_6 = __f1;
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_5)) };
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_7 = __f0;
v_8 = __f1;
v_9 = __f2;
v_10 = __f3;
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_7)) };
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_11 = __f0;
v_12 = __f1;
r_68 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d();
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_13 = __f0;
v_14 = __f1;
r_68 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d();
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_15 = __f0;
v_16 = __f1;
r_68 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d();
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_17 = __f0;
v_18 = __f1;
r_68 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d();
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_19 = __f0;
v_20 = __f1;
r_68 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_20)) };
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_21 = __f0;
v_22 = __f1;
r_68 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d();
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_23 = __f0;
v_24 = __f1;
v_25 = __f2;
r_68 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d();
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_26 = __f0;
r_68 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d();
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_27 = __f0;
r_68 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d();
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_28 = __f0;
v_29 = __f1;
r_68 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d();
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_30 = __f0;
v_31 = __f1;
v_32 = __f2;
v_33 = __f3;
r_68 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d();
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_34 = __f0;
v_35 = __f1;
v_36 = __f2;
r_68 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d();
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_37 = __f0;
v_38 = __f1;
v_39 = __f2;
v_40 = __f3;
v_41 = __f4;
r_68 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d();
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_42 = __f0;
v_43 = __f1;
v_44 = __f2;
v_45 = __f3;
v_46 = __f4;
r_68 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d();
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_47 = __f0;
v_48 = __f1;
v_49 = __f2;
r_68 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d();
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_50 = __f0;
r_68 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d();
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_51 = __f0;
r_68 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d();
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_52 = __f0;
v_53 = __f1;
r_68 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d();
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_54 = __f0;
v_55 = __f1;
r_68 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d();
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_56 = __f0;
v_57 = __f1;
r_68 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d();
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_58 = __f0;
v_59 = __f1;
v_60 = __f2;
r_68 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d();
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_61 = __f0;
v_62 = __f1;
v_63 = __f2;
v_64 = __f3;
r_68 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d();
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_65 = __f0;
v_66 = __f1;
v_67 = __f2;
r_68 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d();
}
_ => {
__nm_trap();
}
}
}
x_69 = r_68;
{ let __nm_s = a1.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_71 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d();
}
__nm_Tstrata_types_Principal::C1 => {
r_71 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d();
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_70 = __f0.clone();
r_71 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_70)) };
}
_ => {
__nm_trap();
}
}
}
x_72 = r_71;
{ let __nm_s = x_69.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_75 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k7630b63a();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_73 = __f0.clone();
t_74 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k7630b63a();
r_75 = { let mut __t = t_74; let __v = v_73; __nm_push("strata.kernel.transition.refuse_reserved_principals", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_72;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_78 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k7630b63a();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_76 = __f0;
t_77 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k7630b63a();
r_78 = { let mut __t = t_77; let __v = v_76; __nm_push("strata.kernel.transition.refuse_reserved_principals", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_79 = k_std_array_concat_14a561e9_u(r_75, r_78);
t_80 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d();
t_81 = t_80;
t_83 = 0u64;
t_84 = (t_79.len() as u64);
'l_L_85: loop {
__nm_tick("strata.kernel.transition.refuse_reserved_principals");
if ((((t_83) >= (t_84)) as u8)) != 0 {
break 'l_L_85;
} else {
}
t_82 = t_79[__nm_ix(t_83)].clone();
{ let __nm_s = t_81.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
t_86 = k_strata_kernel_transition_TEAM_PREFIX_5c459d22(0u8);
t_87 = k_std_str_starts_with_27c40306_u(t_82.f_0.clone(), t_86);
if (t_87) != 0 {
r_88 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(t_82)) };
} else {
r_88 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d();
}
r_90 = r_88;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_89 = __f0.clone();
r_90 = t_81;
}
_ => {
__nm_trap();
}
}
}
t_81 = r_90;
t_83 = (t_83).wrapping_add(1u64);
}
{ let __nm_s = t_81;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
{ let __nm_s = a1.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a1cfebd0::C0 => {
r_92 = 0u8;
}
__nm_Tstd_Option_a1cfebd0::C1(__f0) => {
v_91 = __f0;
r_92 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_93 = k_strata_kernel_automation_reserved_proble_c2a92e75_u(x_69, a1.f_1, r_92);
{ let __nm_s = t_93;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_98 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k12c176eb();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_94 = __f0;
t_95 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k775d71e8();
t_96 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k3b511d12();
t_97 = k_strata_kernel_transition_refuse_021db25a_u(t_95, t_96, v_94);
r_98 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_97)) };
}
_ => {
__nm_trap();
}
}
}
r_109 = r_98;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_99 = __f0;
t_100 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k775d71e8();
t_101 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k3b511d12();
t_102 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_kd379dfb3();
t_103 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k1d88581f();
t_104 = k_strata_kernel_transition_TEAM_PREFIX_5c459d22(0u8);
t_105 = __nm_cat(t_103, &*{t_104});
t_106 = __nm_cat(v_99.f_0, &*{t_105});
t_107 = __nm_cat(t_102, &*{t_106});
t_108 = k_strata_kernel_transition_refuse_021db25a_u(t_100, t_101, t_107);
r_109 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_108)) };
}
_ => {
__nm_trap();
}
}
}
return r_109;
}

fn k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d__nm_init() -> Tstd_Option_1e1b3699 {
return Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}

pub fn k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d() -> Tstd_Option_1e1b3699 { __nm_konst(14829639638088447571u64, "k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d", k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k05ef781d__nm_init) }

fn k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k12c176eb__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k12c176eb() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(9559220322044167484u64, "k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k12c176eb", k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k12c176eb__nm_init) }

fn k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k1d88581f__nm_init() -> Arc<String> {
return Arc::new(String::from(" starts with the reserved prefix "));
}

pub fn k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k1d88581f() -> Arc<String> { __nm_konst(7528492098394556875u64, "k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k1d88581f", k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k1d88581f__nm_init) }

fn k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k3b511d12__nm_init() -> Arc<String> {
return Arc::new(String::from("principal:id_is_not_reserved"));
}

pub fn k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k3b511d12() -> Arc<String> { __nm_konst(11284934763431189243u64, "k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k3b511d12", k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k3b511d12__nm_init) }

fn k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k7630b63a__nm_init() -> Arc<Vec<Tstrata_types_PrincipalId>> {
return Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
}

pub fn k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k7630b63a() -> Arc<Vec<Tstrata_types_PrincipalId>> { __nm_konst(10080159567734362312u64, "k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k7630b63a", k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k7630b63a__nm_init) }

fn k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k775d71e8__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k775d71e8() -> Tstrata_types_ErrorKind { __nm_konst(16729861290648660035u64, "k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k775d71e8", k_strata_kernel_transition_refuse_reserved_96e57e9b_u_k775d71e8__nm_init) }

fn k_strata_kernel_transition_refuse_reserved_96e57e9b_u_kd379dfb3__nm_init() -> Arc<String> {
return Arc::new(String::from("the principal id "));
}

pub fn k_strata_kernel_transition_refuse_reserved_96e57e9b_u_kd379dfb3() -> Arc<String> { __nm_konst(160917057919080972u64, "k_strata_kernel_transition_refuse_reserved_96e57e9b_u_kd379dfb3", k_strata_kernel_transition_refuse_reserved_96e57e9b_u_kd379dfb3__nm_init) }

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

