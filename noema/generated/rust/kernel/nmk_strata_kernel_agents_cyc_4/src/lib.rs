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
use nmk_strata_kernel_agents_cyc_3::*;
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
pub struct Tstd_Tuple2_3701589a {
pub f_0: Tstrata_types_Result_bf6b37d9,
pub f_1: Tstrata_kernel_transition_Draft,
}

impl Tstd_Tuple2_3701589a {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_3701589a { f_0: Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) }, f_1: Tstrata_kernel_transition_Draft { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::new(String::new()), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_2: Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } }, f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: 0u64 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_4313eb96 {
pub f_0: Tstrata_types_RoleId,
pub f_1: Tstrata_kernel_rules_RolePower,
}

impl Tstd_Tuple2_4313eb96 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_4313eb96 { f_0: Tstrata_types_RoleId { f_0: Arc::new(String::new()) }, f_1: Tstrata_kernel_rules_RolePower { v: Arc::new(__nm_Tstrata_kernel_rules_RolePower::C0(Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(Arc::new(String::new()))) })) } } }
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
pub enum __nm_Tstrata_kernel_definitions_ReferenceCheck {
C0(Tstd_Option_ac72a09a),
C1,
}
#[derive(Clone)]
pub struct Tstrata_kernel_definitions_ReferenceCheck { pub v: Arc<__nm_Tstrata_kernel_definitions_ReferenceCheck> }

impl Tstrata_kernel_definitions_ReferenceCheck {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_definitions_ReferenceCheck { v: Arc::new(__nm_Tstrata_kernel_definitions_ReferenceCheck::C0(Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_definitions_StepCheck {
pub f_0: Tstrata_types_TenantSchema,
pub f_1: Tstd_Set_a4e5261e,
pub f_2: Tstd_Map_32c06dab,
pub f_3: Arc<String>,
pub f_4: Tstd_Set_284063f7,
}

impl Tstrata_kernel_definitions_StepCheck {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_definitions_StepCheck { f_0: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_1: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_32c06dab { f_0: Arc::new(Vec::new()) }, f_3: Arc::new(String::new()), f_4: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) } } }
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
pub enum __nm_Tstrata_kernel_rules_RolePower {
C0(Tstrata_types_Grant),
C1(Tstrata_types_PolicyId, Tstrata_types_Action, Tstrata_types_Resource, Tstd_Option_28e54c83),
}
#[derive(Clone)]
pub struct Tstrata_kernel_rules_RolePower { pub v: Arc<__nm_Tstrata_kernel_rules_RolePower> }

impl Tstrata_kernel_rules_RolePower {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_rules_RolePower { v: Arc::new(__nm_Tstrata_kernel_rules_RolePower::C0(Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(Arc::new(String::new()))) })) } }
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

pub fn k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstd_Tuple4_4e479f68, mut a4: u8, mut a5: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut x_1: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut v_8: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut x_9: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_11: u8 = 0u8;
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut r_21: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_22: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_23: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut r_24: Arc<Vec<Tstd_Tuple2_ee79482c>> = Arc::new(Vec::new());
let mut x_25: Arc<Vec<Tstd_Tuple2_ee79482c>> = Arc::new(Vec::new());
let mut t_26: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_27: Tstd_Tuple2_ee79482c = Tstd_Tuple2_ee79482c::__nm_zero();
let mut t_28: u64 = 0u64;
let mut t_29: u64 = 0u64;
let mut t_31: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_32: u8 = 0u8;
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut r_40: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_41: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_42: u8 = 0u8;
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut r_48: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_49: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_50: Arc<String> = Arc::new(String::new());
let mut v_51: Arc<String> = Arc::new(String::new());
let mut v_52: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_53: Arc<String> = Arc::new(String::new());
let mut v_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut v_60: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_61: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_62: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_63: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_64: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_65: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_66: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_67: u64 = 0u64;
let mut t_68: u64 = 0u64;
let mut t_70: u8 = 0u8;
let mut r_71: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut v_72: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut r_73: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut x_74: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut v_83: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut v_84: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_85: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_86: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_87: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_88: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_89: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_90: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_91: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_92: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut r_93: u8 = 0u8;
let mut r_94: u8 = 0u8;
let mut r_95: u8 = 0u8;
let mut r_96: u8 = 0u8;
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut r_104: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_105: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_106: u8 = 0u8;
let mut t_107: u8 = 0u8;
let mut v_108: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_109: u8 = 0u8;
let mut t_110: u8 = 0u8;
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Arc<String> = Arc::new(String::new());
let mut r_113: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_114: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_115: u8 = 0u8;
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut r_118: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_119: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_120: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_121: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_122: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
x_1 = k_std_map_get_44a7418e_u(t_0, a0.f_8, a3.f_0.clone());
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
t_2 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kbd9f74e9();
t_3 = __nm_cat(t_2, &*{a1});
t_4 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k09e45374();
t_5 = __nm_cat(t_3, &*{t_4});
t_6 = a3.f_0.f_0;
t_7 = __nm_cat(t_5, &*{t_6});
r_122 = { let mut __t = a5; let __v = t_7; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_8 = __f0;
x_9 = v_8.f_3.clone();
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_set_has_d3ea80de_u(t_10, x_9.clone(), a3.f_2.clone());
if (t_11) != 0 {
r_21 = a5;
} else {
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
{ let __nm_s = a3.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4754939d::C0 => {
r_24 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k9367a3ff();
}
__nm_Tstd_Option_4754939d::C1(__f0) => {
v_23 = __f0;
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
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_50 = __f0;
r_61 = x_49;
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_51 = __f0;
r_61 = x_49;
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_52 = __f0;
r_61 = x_49;
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_53 = __f0;
v_54 = __f1;
t_55 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6f76d1bc();
t_56 = __nm_cat(a1.clone(), &*{t_55});
t_57 = __nm_cat(t_56, &*{t_27.f_0});
t_58 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_k6f6fa6be();
t_59 = __nm_cat(t_57, &*{t_58});
r_61 = { let mut __t = x_49; let __v = t_59; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_60 = __f0;
r_61 = x_49;
}
__nm_Tstrata_types_ArgSource::C5 => {
r_61 = x_49;
}
_ => {
__nm_trap();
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
if ((((t_67) >= (t_68)) as u8)) != 0 {
break 'l_L_69;
} else {
}
t_66 = t_63[__nm_ix(t_67)].clone();
{ let __nm_s = t_65.clone();
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
t_70 = k_strata_types_AggregateId_eq_ff20ac64_u(t_66.f_0.clone(), a3.f_1.clone());
if (t_70) != 0 {
r_71 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C1(t_66)) };
} else {
r_71 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kc7712498();
}
r_73 = r_71;
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_72 = __f0.clone();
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
v_83 = __f0;
{ let __nm_s = v_83.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_96 = 0u8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_84 = __f0;
t_85 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_86 = k_std_map_get_72d7be2b_u(t_85, a0.f_1, v_8.f_1);
{ let __nm_s = t_86;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_95 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_87 = __f0;
t_88 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_89 = k_std_map_get_57f6cd71_u(t_88, v_87.f_2, v_84);
{ let __nm_s = t_89;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_94 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_90 = __f0;
t_91 = k_strata_kernel_types_FieldType_ref_target_01044950(v_90.f_2);
{ let __nm_s = t_91;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_93 = 0u8;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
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
{ let __nm_s = v_83.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AggregateKind::C0 => {
r_106 = 1u8;
}
__nm_Tstrata_types_AggregateKind::C1 => {
r_106 = 0u8;
}
__nm_Tstrata_types_AggregateKind::C2 => {
r_106 = 0u8;
}
__nm_Tstrata_types_AggregateKind::C3 => {
r_106 = 0u8;
}
__nm_Tstrata_types_AggregateKind::C4 => {
r_106 = 0u8;
}
__nm_Tstrata_types_AggregateKind::C5 => {
r_106 = 0u8;
}
_ => {
__nm_trap();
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
v_108 = __f0;
r_109 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_110 = ((t_107) | (r_109));
if (t_110) != 0 {
t_111 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u_kb86ae906();
t_112 = __nm_cat(a1, &*{t_111});
r_113 = { let mut __t = x_105; let __v = t_112; __nm_push("strata.kernel.aggregates.row_lookup_problems", &mut __t, __v); __t };
} else {
r_113 = x_105;
}
r_119 = r_113;
} else {
{ let __nm_s = v_83.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_115 = 1u8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_114 = __f0;
r_115 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_115) != 0 {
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
}
_ => {
__nm_trap();
}
}
}
r_122 = r_121;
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

pub fn k_strata_kernel_computed_fits_83818c92_u(mut a0: Tstrata_types_Shape, mut a1: Tstrata_types_FieldType) -> u8 {
let mut t_0: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_1: u8 = 0u8;
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_4: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_5: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_6: u64 = 0u64;
let mut v_7: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_8: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_9: u8 = 0u8;
t_0 = k_strata_kernel_computed_fits_83818c92_u_k3a7ae7c0();
t_1 = k_strata_types_Shape_eq_003b5d33_u(a0.clone(), t_0);
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_8 = k_strata_kernel_computed_fits_83818c92_u_k96489b07();
}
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
v_2 = __f0;
v_3 = __f1;
r_8 = k_strata_kernel_computed_fits_83818c92_u_kf50227c4();
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_4 = __f0;
r_8 = k_strata_kernel_computed_fits_83818c92_u_keb11008a();
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_5 = __f0;
v_6 = __f1;
v_7 = __f2;
r_8 = k_strata_kernel_computed_fits_83818c92_u_k96489b07();
}
__nm_Tstrata_types_FieldType::C7 => {
r_8 = k_strata_kernel_computed_fits_83818c92_u_k96489b07();
}
_ => {
__nm_trap();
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

pub fn k_strata_kernel_computed_problems_7588fade_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeDef, mut a2: Tstd_Set_a4e5261e, mut a3: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut v_6: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_7: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_8: u8 = 0u8;
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut r_16: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_17: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut r_25: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_26: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut r_34: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_35: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_36: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_37: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut t_38: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut t_39: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_40: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_41: u8 = 0u8;
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut r_53: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut r_63: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_64: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_65: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_66: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_67: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_68: u64 = 0u64;
let mut t_69: u64 = 0u64;
let mut v_71: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_72: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_73: Arc<String> = Arc::new(String::new());
let mut r_74: u8 = 0u8;
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Arc<String> = Arc::new(String::new());
let mut r_82: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_83: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: u8 = 0u8;
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: u8 = 0u8;
let mut t_88: u8 = 0u8;
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut r_99: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_100: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_101: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_102: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_103: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut v_104: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_105: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_106: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_107: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_108: u8 = 0u8;
let mut r_109: u8 = 0u8;
let mut t_110: Arc<String> = Arc::new(String::new());
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Arc<String> = Arc::new(String::new());
let mut t_113: Arc<String> = Arc::new(String::new());
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut r_120: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_121: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_122: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_123: Arc<String> = Arc::new(String::new());
let mut v_124: Arc<String> = Arc::new(String::new());
let mut r_125: u8 = 0u8;
let mut t_126: Arc<String> = Arc::new(String::new());
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<String> = Arc::new(String::new());
let mut t_130: Arc<String> = Arc::new(String::new());
let mut t_131: Arc<String> = Arc::new(String::new());
let mut t_132: Arc<String> = Arc::new(String::new());
let mut r_133: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_134: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_135: Big = Big::default();
let mut t_136: Big = Big::default();
let mut t_137: u8 = 0u8;
let mut t_138: Big = Big::default();
let mut t_139: Big = Big::default();
let mut t_140: Big = Big::default();
let mut t_141: u64 = 0u64;
let mut t_142: Arc<String> = Arc::new(String::new());
let mut t_143: Arc<String> = Arc::new(String::new());
let mut t_144: u8 = 0u8;
let mut t_145: u8 = 0u8;
let mut t_146: Arc<String> = Arc::new(String::new());
let mut t_147: Arc<String> = Arc::new(String::new());
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Arc<String> = Arc::new(String::new());
let mut t_150: Arc<String> = Arc::new(String::new());
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: Arc<String> = Arc::new(String::new());
let mut t_154: Arc<String> = Arc::new(String::new());
let mut t_155: Arc<String> = Arc::new(String::new());
let mut t_156: Arc<String> = Arc::new(String::new());
let mut t_157: Arc<String> = Arc::new(String::new());
let mut t_158: Arc<String> = Arc::new(String::new());
let mut r_159: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_160: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_161: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_162: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_163: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut v_164: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_165: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_166: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_167: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_168: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_169: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut r_170: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut r_171: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_172: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_173: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_174: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_175: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut v_176: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_177: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_178: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_179: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_180: u8 = 0u8;
let mut r_181: u8 = 0u8;
let mut r_182: u8 = 0u8;
let mut t_183: Arc<String> = Arc::new(String::new());
let mut t_184: Arc<String> = Arc::new(String::new());
let mut t_185: Arc<String> = Arc::new(String::new());
let mut t_186: Arc<String> = Arc::new(String::new());
let mut t_187: Arc<String> = Arc::new(String::new());
let mut t_188: Arc<String> = Arc::new(String::new());
let mut t_189: Arc<String> = Arc::new(String::new());
let mut t_190: Arc<String> = Arc::new(String::new());
let mut t_191: Arc<String> = Arc::new(String::new());
let mut t_192: Arc<String> = Arc::new(String::new());
let mut t_193: Arc<String> = Arc::new(String::new());
let mut t_194: Arc<String> = Arc::new(String::new());
let mut t_195: Arc<String> = Arc::new(String::new());
let mut r_196: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_197: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_198: Arc<String> = Arc::new(String::new());
let mut t_199: Arc<String> = Arc::new(String::new());
let mut t_200: Arc<String> = Arc::new(String::new());
let mut t_201: Arc<String> = Arc::new(String::new());
let mut t_202: Arc<String> = Arc::new(String::new());
let mut t_203: Arc<String> = Arc::new(String::new());
let mut t_204: Arc<String> = Arc::new(String::new());
let mut t_205: Arc<String> = Arc::new(String::new());
let mut t_206: Arc<String> = Arc::new(String::new());
let mut t_207: Arc<String> = Arc::new(String::new());
let mut t_208: Arc<String> = Arc::new(String::new());
let mut t_209: Arc<String> = Arc::new(String::new());
let mut t_210: Arc<String> = Arc::new(String::new());
let mut t_211: Arc<String> = Arc::new(String::new());
let mut t_212: Arc<String> = Arc::new(String::new());
let mut t_213: Arc<String> = Arc::new(String::new());
let mut t_214: Arc<String> = Arc::new(String::new());
let mut t_215: Arc<String> = Arc::new(String::new());
let mut v_216: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_217: Arc<String> = Arc::new(String::new());
let mut t_218: Arc<String> = Arc::new(String::new());
let mut t_219: Arc<String> = Arc::new(String::new());
let mut t_220: Arc<String> = Arc::new(String::new());
let mut t_221: Arc<String> = Arc::new(String::new());
let mut t_222: Arc<String> = Arc::new(String::new());
let mut t_223: Arc<String> = Arc::new(String::new());
let mut v_224: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_225: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_226: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_227: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_228: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_229: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_230: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_231: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_232: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_233: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_234: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_235: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_236: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_237: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_238: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_239: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_240: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_241: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_242: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_243: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_244: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_245: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_246: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_247: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_248: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_249: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_250: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_251: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_252: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_253: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_254: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_255: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_256: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_257: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_258: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_259: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_260: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_261: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = k_std_map_values_e3472a93(a1.f_2.clone());
t_1 = a3;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.computed.problems");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
{ let __nm_s = t_2.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_261 = t_1;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_6 = __f0;
{ let __nm_s = t_2.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_8 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_7 = __f0;
r_8 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_8) != 0 {
t_9 = a1.f_0.f_0.clone();
t_10 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_11 = __nm_cat(t_9, &*{t_10});
t_12 = t_2.f_0.f_0.clone();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = k_strata_kernel_computed_problems_7588fade_u_kc79eb027();
t_15 = __nm_cat(t_13, &*{t_14});
r_16 = { let mut __t = t_1; let __v = t_15; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
} else {
r_16 = t_1;
}
x_17 = r_16;
if (t_2.f_4) != 0 {
t_18 = a1.f_0.f_0.clone();
t_19 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = t_2.f_0.f_0.clone();
t_22 = __nm_cat(t_20, &*{t_21});
t_23 = k_strata_kernel_computed_problems_7588fade_u_k2d902aa2();
t_24 = __nm_cat(t_22, &*{t_23});
r_25 = { let mut __t = x_17; let __v = t_24; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
} else {
r_25 = x_17;
}
x_26 = r_25;
if (t_2.f_3) != 0 {
t_27 = a1.f_0.f_0.clone();
t_28 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_29 = __nm_cat(t_27, &*{t_28});
t_30 = t_2.f_0.f_0.clone();
t_31 = __nm_cat(t_29, &*{t_30});
t_32 = k_strata_kernel_computed_problems_7588fade_u_k27d78a9e();
t_33 = __nm_cat(t_31, &*{t_32});
r_34 = { let mut __t = x_26; let __v = t_33; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
} else {
r_34 = x_26;
}
x_35 = r_34;
t_36 = k_std_set_empty_f00da84b();
t_37 = Tstrata_kernel_expr_TypeEnv { f_0: a1.f_2.clone(), f_1: t_36, f_2: a2.clone(), f_3: a0.f_1.clone() };
t_38 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(t_37);
t_39 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_6.clone(), t_38);
{ let __nm_s = t_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_40 = __f0;
t_41 = k_strata_kernel_computed_fits_83818c92_u(v_40.clone(), t_2.f_2);
if (t_41) != 0 {
r_53 = x_35;
} else {
t_42 = a1.f_0.f_0.clone();
t_43 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_44 = __nm_cat(t_42, &*{t_43});
t_45 = t_2.f_0.f_0.clone();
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
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_54 = __f0;
t_55 = a1.f_0.f_0.clone();
t_56 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_57 = __nm_cat(t_55, &*{t_56});
t_58 = t_2.f_0.f_0.clone();
t_59 = __nm_cat(t_57, &*{t_58});
t_60 = k_strata_kernel_computed_problems_7588fade_u_k88b5bdef();
t_61 = __nm_cat(t_59, &*{t_60});
t_62 = __nm_cat(t_61, &*{v_54});
r_63 = { let mut __t = x_35; let __v = t_62; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_64 = r_63;
t_65 = k_strata_kernel_computed_nodes_bcc8bc0d(v_6);
t_66 = x_64;
t_68 = 0u64;
t_69 = (t_65.len() as u64);
'l_L_70: loop {
__nm_tick("strata.kernel.computed.problems");
if ((((t_68) >= (t_69)) as u8)) != 0 {
break 'l_L_70;
} else {
}
t_67 = t_65[__nm_ix(t_68)].clone();
{ let __nm_s = t_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_71 = __f0;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_72 = __f0;
v_73 = __f1;
{ let __nm_s = v_72;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Scope::C0 => {
r_74 = 0u8;
}
__nm_Tstrata_types_Scope::C1 => {
r_74 = 1u8;
}
__nm_Tstrata_types_Scope::C2 => {
r_74 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_74) != 0 {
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
v_102 = __f0;
t_103 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_105 = k_std_map_get_57f6cd71_u(t_103, a1.f_2.clone(), v_102);
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_104 = __f0;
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
v_106 = __f0;
{ let __nm_s = v_106.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_108 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_107 = __f0;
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
t_110 = a1.f_0.f_0.clone();
t_111 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_112 = __nm_cat(t_110, &*{t_111});
t_113 = t_2.f_0.f_0.clone();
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
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_122 = __f0;
v_123 = __f1;
v_124 = __f2;
{ let __nm_s = v_122;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Scope::C0 => {
r_125 = 0u8;
}
__nm_Tstrata_types_Scope::C1 => {
r_125 = 1u8;
}
__nm_Tstrata_types_Scope::C2 => {
r_125 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_125) != 0 {
t_126 = a1.f_0.f_0.clone();
t_127 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_128 = __nm_cat(t_126, &*{t_127});
t_129 = t_2.f_0.f_0.clone();
t_130 = __nm_cat(t_128, &*{t_129});
t_131 = k_strata_kernel_computed_problems_7588fade_u_k8544c806();
t_132 = __nm_cat(t_130, &*{t_131});
r_133 = { let mut __t = t_66; let __v = t_132; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
} else {
r_133 = t_66;
}
x_134 = r_133;
t_135 = Big::S(0i64);
t_136 = __nm_bofu(((__nm_sblen(&*{v_124.clone()})) as u128));
t_137 = __nm_blt(t_135, t_136);
t_138 = Big::S(0i64);
t_139 = Big::S(1i64);
t_140 = __nm_bofu(((__nm_sblen(&*{v_124.clone()})) as u128));
if (((__nm_blt(t_138.clone(), Big::S(0i64))) | (((__nm_blt(t_139.clone(), Big::S(0i64))) | (((__nm_blt(t_140.clone(), t_138.clone())) | (__nm_blt(__nm_bsub(t_140.clone(), t_138.clone()), t_139.clone())))))))) != 0 {
__nm_fail("strata.kernel.computed.problems", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_141 = (((__nm_btos(t_138.clone())) as u64)).wrapping_add(((__nm_btos(t_139.clone())) as u64));
if ((((((__nm_sbound(&*{v_124.clone()}, ((__nm_btos(t_138.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{v_124.clone()}, t_141)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.computed.problems", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_142 = __nm_sslice(&*{v_124.clone()}, ((__nm_btos(t_138)) as u64), ((__nm_btos(t_139)) as u64));
t_143 = k_strata_kernel_computed_problems_7588fade_u_ka84b25a5();
t_144 = __nm_seq(&*{t_142}, &*{t_143});
t_145 = ((t_137) & (t_144));
if (t_145) != 0 {
t_146 = a1.f_0.f_0.clone();
t_147 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_148 = __nm_cat(t_146, &*{t_147});
t_149 = t_2.f_0.f_0.clone();
t_150 = __nm_cat(t_148, &*{t_149});
t_151 = k_strata_kernel_computed_problems_7588fade_u_kf39f9b4f();
t_152 = __nm_cat(t_150, &*{t_151});
t_153 = __nm_cat(t_152, &*{v_123.clone()});
t_154 = k_strata_kernel_computed_problems_7588fade_u_k38b5f797();
t_155 = __nm_cat(t_153, &*{t_154});
t_156 = __nm_cat(t_155, &*{v_124.clone()});
t_157 = k_strata_kernel_computed_problems_7588fade_u_k02deda05();
t_158 = __nm_cat(t_156, &*{t_157});
r_159 = { let mut __t = x_134; let __v = t_158; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
} else {
r_159 = x_134;
}
x_160 = r_159;
t_161 = k_strata_kernel_model_FieldId_new_e8fb91f0(v_123.clone());
{ let __nm_s = t_161;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_162 = __f0;
t_163 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_165 = k_std_map_get_57f6cd71_u(t_163, a1.f_2.clone(), v_162);
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_164 = __f0;
r_165 = k_strata_kernel_computed_problems_7588fade_u_k0e98e470();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_165;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_171 = k_strata_kernel_computed_problems_7588fade_u_kbf20fb80();
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_166 = __f0;
t_167 = k_strata_kernel_types_FieldType_ref_target_01044950(v_166.f_2);
{ let __nm_s = t_167;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_170 = k_strata_kernel_computed_problems_7588fade_u_kbf20fb80();
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_168 = __f0;
t_169 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_170 = k_std_map_get_72d7be2b_u(t_169, a0.f_1.clone(), v_168.f_0);
}
_ => {
__nm_trap();
}
}
}
r_171 = r_170;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_171;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_182 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_172 = __f0;
t_173 = k_strata_kernel_model_FieldId_new_e8fb91f0(v_124.clone());
{ let __nm_s = t_173;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_174 = __f0;
t_175 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_177 = k_std_map_get_57f6cd71_u(t_175, v_172.f_2, v_174);
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_176 = __f0;
r_177 = k_strata_kernel_computed_problems_7588fade_u_k0e98e470();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_177;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_181 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_178 = __f0;
{ let __nm_s = v_178.f_9;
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
r_181 = r_180;
}
_ => {
__nm_trap();
}
}
}
r_182 = r_181;
}
_ => {
__nm_trap();
}
}
}
if (r_182) != 0 {
t_183 = a1.f_0.f_0.clone();
t_184 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_185 = __nm_cat(t_183, &*{t_184});
t_186 = t_2.f_0.f_0.clone();
t_187 = __nm_cat(t_185, &*{t_186});
t_188 = k_strata_kernel_computed_problems_7588fade_u_kf39f9b4f();
t_189 = __nm_cat(t_187, &*{t_188});
t_190 = __nm_cat(t_189, &*{v_123});
t_191 = k_strata_kernel_computed_problems_7588fade_u_k2588add7();
t_192 = __nm_cat(t_190, &*{t_191});
t_193 = __nm_cat(t_192, &*{v_124});
t_194 = k_strata_kernel_computed_problems_7588fade_u_kf9dc0be3();
t_195 = __nm_cat(t_193, &*{t_194});
r_196 = { let mut __t = x_160; let __v = t_195; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
} else {
r_196 = x_160;
}
x_197 = r_196;
r_259 = x_197;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_198 = __f0;
t_199 = a1.f_0.f_0.clone();
t_200 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_201 = __nm_cat(t_199, &*{t_200});
t_202 = t_2.f_0.f_0.clone();
t_203 = __nm_cat(t_201, &*{t_202});
t_204 = k_strata_kernel_computed_problems_7588fade_u_k8d005db2();
t_205 = __nm_cat(t_203, &*{t_204});
t_206 = __nm_cat(t_205, &*{v_198});
t_207 = k_strata_kernel_computed_problems_7588fade_u_k12d28a78();
t_208 = __nm_cat(t_206, &*{t_207});
r_259 = { let mut __t = t_66; let __v = t_208; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C4 => {
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C5 => {
t_209 = a1.f_0.f_0.clone();
t_210 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_211 = __nm_cat(t_209, &*{t_210});
t_212 = t_2.f_0.f_0.clone();
t_213 = __nm_cat(t_211, &*{t_212});
t_214 = k_strata_kernel_computed_problems_7588fade_u_k22fd1013();
t_215 = __nm_cat(t_213, &*{t_214});
r_259 = { let mut __t = t_66; let __v = t_215; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_216 = __f0;
t_217 = a1.f_0.f_0.clone();
t_218 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_219 = __nm_cat(t_217, &*{t_218});
t_220 = t_2.f_0.f_0.clone();
t_221 = __nm_cat(t_219, &*{t_220});
t_222 = k_strata_kernel_computed_problems_7588fade_u_k22fd1013();
t_223 = __nm_cat(t_221, &*{t_222});
r_259 = { let mut __t = t_66; let __v = t_223; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_224 = __f0;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_225 = __f0;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_226 = __f0;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_227 = __f0;
v_228 = __f1;
v_229 = __f2;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_230 = __f0;
v_231 = __f1;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_232 = __f0;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_233 = __f0;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_234 = __f0;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_235 = __f0;
v_236 = __f1;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_237 = __f0;
v_238 = __f1;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_239 = __f0;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_240 = __f0;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_241 = __f0;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_242 = __f0;
v_243 = __f1;
v_244 = __f2;
v_245 = __f3;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_246 = __f0;
v_247 = __f1;
v_248 = __f2;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_249 = __f0;
v_250 = __f1;
v_251 = __f2;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_252 = __f0;
v_253 = __f1;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_254 = __f0;
v_255 = __f1;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_256 = __f0;
v_257 = __f1;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_258 = __f0;
r_259 = t_66;
}
_ => {
__nm_trap();
}
}
}
t_66 = r_259;
t_68 = (t_68).wrapping_add(1u64);
}
x_260 = t_66;
r_261 = x_260;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_261;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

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

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut v_0: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut r_1: Arc<Vec<Tstd_Tuple2_cd9fd621>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut v_3: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut r_4: Arc<Vec<Tstrata_types_TenantOperationDef>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_6: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_11: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut x_15: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut v_16: Arc<String> = Arc::new(String::new());
let mut v_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_18: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_19: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_21: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_22: u64 = 0u64;
let mut t_23: u64 = 0u64;
let mut t_25: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_26: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_27: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_28: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_29: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_30: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_32: u8 = 0u8;
let mut r_33: u8 = 0u8;
let mut r_34: u8 = 0u8;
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
let mut r_46: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_47: Arc<String> = Arc::new(String::new());
let mut v_48: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_50: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_51: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_52: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_53: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_54: u64 = 0u64;
let mut t_55: u64 = 0u64;
let mut t_57: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_58: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_59: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_60: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_61: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_62: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_63: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_64: u8 = 0u8;
let mut r_65: u8 = 0u8;
let mut r_66: u8 = 0u8;
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut r_78: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_79: Arc<String> = Arc::new(String::new());
let mut v_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_81: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_82: Arc<String> = Arc::new(String::new());
let mut v_83: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_84: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_85: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_86: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_87: Arc<String> = Arc::new(String::new());
let mut v_88: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_89: Arc<String> = Arc::new(String::new());
let mut v_90: Arc<String> = Arc::new(String::new());
let mut v_91: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_92: Arc<String> = Arc::new(String::new());
let mut v_93: Arc<String> = Arc::new(String::new());
let mut v_94: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_95: Arc<String> = Arc::new(String::new());
let mut v_96: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_97: Arc<String> = Arc::new(String::new());
let mut v_98: Arc<String> = Arc::new(String::new());
let mut v_99: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_100: Arc<String> = Arc::new(String::new());
let mut v_101: Arc<String> = Arc::new(String::new());
let mut v_102: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_103: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_104: Arc<String> = Arc::new(String::new());
let mut v_105: Arc<String> = Arc::new(String::new());
let mut v_106: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_107: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_108: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_109: Arc<String> = Arc::new(String::new());
let mut v_110: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_111: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_112: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_113: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_114: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_115: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_116: u64 = 0u64;
let mut t_117: u64 = 0u64;
let mut t_119: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_120: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_121: u64 = 0u64;
let mut t_122: u64 = 0u64;
let mut t_124: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_125: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_126: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_127: u64 = 0u64;
let mut t_128: u64 = 0u64;
let mut t_130: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_131: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_132: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_133: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_134: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_135: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_136: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_137: u8 = 0u8;
let mut r_138: u8 = 0u8;
let mut r_139: u8 = 0u8;
let mut t_140: Arc<String> = Arc::new(String::new());
let mut t_141: Arc<String> = Arc::new(String::new());
let mut t_142: Arc<String> = Arc::new(String::new());
let mut t_143: Arc<String> = Arc::new(String::new());
let mut t_144: Arc<String> = Arc::new(String::new());
let mut t_145: Arc<String> = Arc::new(String::new());
let mut t_146: Arc<String> = Arc::new(String::new());
let mut t_147: Arc<String> = Arc::new(String::new());
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Arc<String> = Arc::new(String::new());
let mut t_150: Arc<String> = Arc::new(String::new());
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: Arc<String> = Arc::new(String::new());
let mut t_154: Arc<String> = Arc::new(String::new());
let mut r_155: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_156: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_157: Tstd_Tuple2_cd9fd621 = Tstd_Tuple2_cd9fd621::__nm_zero();
let mut t_158: u64 = 0u64;
let mut t_159: u64 = 0u64;
let mut t_161: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut t_162: Arc<Vec<Tstrata_types_AutomationStepDef>> = Arc::new(Vec::new());
let mut t_163: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_164: Tstrata_types_AutomationStepDef = Tstrata_types_AutomationStepDef::__nm_zero();
let mut t_165: u64 = 0u64;
let mut t_166: u64 = 0u64;
let mut v_168: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_169: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_170: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_171: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_172: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_173: u64 = 0u64;
let mut t_174: u64 = 0u64;
let mut t_176: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_177: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_178: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_179: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_180: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_181: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_182: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_183: u8 = 0u8;
let mut r_184: u8 = 0u8;
let mut r_185: u8 = 0u8;
let mut t_186: Arc<String> = Arc::new(String::new());
let mut t_187: Arc<String> = Arc::new(String::new());
let mut t_188: Arc<String> = Arc::new(String::new());
let mut t_189: Arc<String> = Arc::new(String::new());
let mut t_190: Arc<String> = Arc::new(String::new());
let mut t_191: Arc<String> = Arc::new(String::new());
let mut t_192: Arc<String> = Arc::new(String::new());
let mut t_193: Arc<String> = Arc::new(String::new());
let mut t_194: Arc<String> = Arc::new(String::new());
let mut t_195: Arc<String> = Arc::new(String::new());
let mut t_196: Arc<String> = Arc::new(String::new());
let mut r_197: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_198: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_199: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_200: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_201: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_202: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_203: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_204: u64 = 0u64;
let mut t_205: u64 = 0u64;
let mut t_207: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_208: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_209: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_210: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_211: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_212: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_213: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_214: u8 = 0u8;
let mut r_215: u8 = 0u8;
let mut r_216: u8 = 0u8;
let mut t_217: Arc<String> = Arc::new(String::new());
let mut t_218: Arc<String> = Arc::new(String::new());
let mut t_219: Arc<String> = Arc::new(String::new());
let mut t_220: Arc<String> = Arc::new(String::new());
let mut t_221: Arc<String> = Arc::new(String::new());
let mut t_222: Arc<String> = Arc::new(String::new());
let mut t_223: Arc<String> = Arc::new(String::new());
let mut t_224: Arc<String> = Arc::new(String::new());
let mut t_225: Arc<String> = Arc::new(String::new());
let mut t_226: Arc<String> = Arc::new(String::new());
let mut t_227: Arc<String> = Arc::new(String::new());
let mut r_228: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_229: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_230: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_231: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_232: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_233: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_234: Arc<String> = Arc::new(String::new());
let mut v_235: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_236: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_237: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_238: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_239: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_240: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_241: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_242: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_243: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_244: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_245: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_246: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_247: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_248: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_249: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_250: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_251: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_252: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut v_253: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_254: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_255: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_256: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_257: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_258: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_259: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_260: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_261: u32 = 0u32;
let mut v_262: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_263: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_264: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_265: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_266: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_267: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_268: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut r_269: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd1e9084::C0 => {
r_1 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k0e9d4f40();
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_0 = __f0;
r_1 = k_std_map_entries_1ebcd521(v_0);
}
_ => {
__nm_trap();
}
}
}
t_2 = k_std_map_values_c92b1204(a0.f_7);
{ let __nm_s = a0.f_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_4 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k78e4283a();
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_3 = __f0;
r_4 = k_std_map_values_bea09c15(v_3);
}
_ => {
__nm_trap();
}
}
}
t_5 = a1;
t_7 = 0u64;
t_8 = (r_4.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.computed.writer_problems");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = r_4[__nm_ix(t_7)].clone();
t_10 = t_5;
t_12 = 0u64;
t_13 = (t_6.f_6.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.computed.writer_problems");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_6.f_6[__nm_ix(t_12)].clone();
x_15 = t_11;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_16 = __f0;
v_17 = __f1;
v_18 = __f2;
t_19 = k_std_map_keys_3954ef05(v_18);
t_20 = t_10;
t_22 = 0u64;
t_23 = (t_19.len() as u64);
'l_L_24: loop {
__nm_tick("strata.kernel.computed.writer_problems");
if ((((t_22) >= (t_23)) as u8)) != 0 {
break 'l_L_24;
} else {
}
t_21 = t_19[__nm_ix(t_22)].clone();
t_25 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_26 = k_std_map_get_72d7be2b_u(t_25, a0.f_1.clone(), v_17.clone());
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_34 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_27 = __f0;
t_28 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_29 = k_std_map_get_57f6cd71_u(t_28, v_27.f_2, t_21.clone());
{ let __nm_s = t_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_33 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_30 = __f0;
{ let __nm_s = v_30.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_32 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_31 = __f0;
r_32 = 1u8;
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
r_34 = r_33;
}
_ => {
__nm_trap();
}
}
}
if (r_34) != 0 {
t_35 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k9d73c4d3();
t_36 = t_6.f_0.f_0.clone();
t_37 = __nm_cat(t_35, &*{t_36});
t_38 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k854ab6d9();
t_39 = __nm_cat(t_37, &*{t_38});
t_40 = __nm_cat(t_39, &*{v_17.f_0.clone()});
t_41 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k80093d06();
t_42 = __nm_cat(t_40, &*{t_41});
t_43 = __nm_cat(t_42, &*{t_21.f_0});
t_44 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k90e48849();
t_45 = __nm_cat(t_43, &*{t_44});
r_46 = { let mut __t = t_20; let __v = t_45; __nm_push("strata.kernel.computed.writer_problems", &mut __t, __v); __t };
} else {
r_46 = t_20;
}
t_20 = r_46;
t_22 = (t_22).wrapping_add(1u64);
}
r_113 = t_20;
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_47 = __f0;
v_48 = __f1;
v_49 = __f2;
v_50 = __f3;
t_51 = k_std_map_keys_3954ef05(v_50);
t_52 = t_10;
t_54 = 0u64;
t_55 = (t_51.len() as u64);
'l_L_56: loop {
__nm_tick("strata.kernel.computed.writer_problems");
if ((((t_54) >= (t_55)) as u8)) != 0 {
break 'l_L_56;
} else {
}
t_53 = t_51[__nm_ix(t_54)].clone();
t_57 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_58 = k_std_map_get_72d7be2b_u(t_57, a0.f_1.clone(), v_48.clone());
{ let __nm_s = t_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_66 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_59 = __f0;
t_60 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_61 = k_std_map_get_57f6cd71_u(t_60, v_59.f_2, t_53.clone());
{ let __nm_s = t_61;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_65 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_62 = __f0;
{ let __nm_s = v_62.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_64 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_63 = __f0;
r_64 = 1u8;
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
r_66 = r_65;
}
_ => {
__nm_trap();
}
}
}
if (r_66) != 0 {
t_67 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k9d73c4d3();
t_68 = t_6.f_0.f_0.clone();
t_69 = __nm_cat(t_67, &*{t_68});
t_70 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k854ab6d9();
t_71 = __nm_cat(t_69, &*{t_70});
t_72 = __nm_cat(t_71, &*{v_48.f_0.clone()});
t_73 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k80093d06();
t_74 = __nm_cat(t_72, &*{t_73});
t_75 = __nm_cat(t_74, &*{t_53.f_0});
t_76 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k90e48849();
t_77 = __nm_cat(t_75, &*{t_76});
r_78 = { let mut __t = t_52; let __v = t_77; __nm_push("strata.kernel.computed.writer_problems", &mut __t, __v); __t };
} else {
r_78 = t_52;
}
t_52 = r_78;
t_54 = (t_54).wrapping_add(1u64);
}
r_113 = t_52;
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_79 = __f0;
v_80 = __f1;
v_81 = __f2;
r_113 = t_10;
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_82 = __f0;
v_83 = __f1;
v_84 = __f2;
v_85 = __f3;
v_86 = __f4;
v_87 = __f5;
v_88 = __f6;
r_113 = t_10;
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_89 = __f0;
v_90 = __f1;
v_91 = __f2;
v_92 = __f3;
r_113 = t_10;
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_93 = __f0;
v_94 = __f1;
v_95 = __f2;
v_96 = __f3;
r_113 = t_10;
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_97 = __f0;
v_98 = __f1;
v_99 = __f2;
v_100 = __f3;
r_113 = t_10;
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_101 = __f0;
v_102 = __f1;
v_103 = __f2;
v_104 = __f3;
r_113 = t_10;
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_105 = __f0;
v_106 = __f1;
v_107 = __f2;
v_108 = __f3;
r_113 = t_10;
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_109 = __f0;
v_110 = __f1;
v_111 = __f2;
v_112 = __f3;
r_113 = t_10;
}
_ => {
__nm_trap();
}
}
}
t_10 = r_113;
t_12 = (t_12).wrapping_add(1u64);
}
t_5 = t_10;
t_7 = (t_7).wrapping_add(1u64);
}
t_114 = t_5;
t_116 = 0u64;
t_117 = (t_2.len() as u64);
'l_L_118: loop {
__nm_tick("strata.kernel.computed.writer_problems");
if ((((t_116) >= (t_117)) as u8)) != 0 {
break 'l_L_118;
} else {
}
t_115 = t_2[__nm_ix(t_116)].clone();
t_119 = t_114;
t_121 = 0u64;
t_122 = (t_115.f_4.len() as u64);
'l_L_123: loop {
__nm_tick("strata.kernel.computed.writer_problems");
if ((((t_121) >= (t_122)) as u8)) != 0 {
break 'l_L_123;
} else {
}
t_120 = t_115.f_4[__nm_ix(t_121)].clone();
t_124 = k_std_map_keys_3954ef05(t_120.f_4);
t_125 = t_119;
t_127 = 0u64;
t_128 = (t_124.len() as u64);
'l_L_129: loop {
__nm_tick("strata.kernel.computed.writer_problems");
if ((((t_127) >= (t_128)) as u8)) != 0 {
break 'l_L_129;
} else {
}
t_126 = t_124[__nm_ix(t_127)].clone();
t_130 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_131 = k_std_map_get_72d7be2b_u(t_130, a0.f_1.clone(), t_115.f_1.clone());
{ let __nm_s = t_131;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_139 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_132 = __f0;
t_133 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_134 = k_std_map_get_57f6cd71_u(t_133, v_132.f_2, t_126.clone());
{ let __nm_s = t_134;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_138 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_135 = __f0;
{ let __nm_s = v_135.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_137 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_136 = __f0;
r_137 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_138 = r_137;
}
_ => {
__nm_trap();
}
}
}
r_139 = r_138;
}
_ => {
__nm_trap();
}
}
}
if (r_139) != 0 {
t_140 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k598e2480();
t_141 = t_115.f_0.f_0.clone();
t_142 = __nm_cat(t_140, &*{t_141});
t_143 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k80093d06();
t_144 = __nm_cat(t_142, &*{t_143});
t_145 = __nm_cat(t_144, &*{t_120.f_0.clone()});
t_146 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k04f0a618();
t_147 = __nm_cat(t_145, &*{t_146});
t_148 = t_115.f_1.f_0.clone();
t_149 = __nm_cat(t_147, &*{t_148});
t_150 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k80093d06();
t_151 = __nm_cat(t_149, &*{t_150});
t_152 = __nm_cat(t_151, &*{t_126.f_0});
t_153 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k90e48849();
t_154 = __nm_cat(t_152, &*{t_153});
r_155 = { let mut __t = t_125; let __v = t_154; __nm_push("strata.kernel.computed.writer_problems", &mut __t, __v); __t };
} else {
r_155 = t_125;
}
t_125 = r_155;
t_127 = (t_127).wrapping_add(1u64);
}
t_119 = t_125;
t_121 = (t_121).wrapping_add(1u64);
}
t_114 = t_119;
t_116 = (t_116).wrapping_add(1u64);
}
t_156 = t_114;
t_158 = 0u64;
t_159 = (r_1.len() as u64);
'l_L_160: loop {
__nm_tick("strata.kernel.computed.writer_problems");
if ((((t_158) >= (t_159)) as u8)) != 0 {
break 'l_L_160;
} else {
}
t_157 = r_1[__nm_ix(t_158)].clone();
t_161 = t_157.f_1.f_5;
t_162 = k_std_map_values_f9310c84(t_161);
t_163 = t_156;
t_165 = 0u64;
t_166 = (t_162.len() as u64);
'l_L_167: loop {
__nm_tick("strata.kernel.computed.writer_problems");
if ((((t_165) >= (t_166)) as u8)) != 0 {
break 'l_L_167;
} else {
}
t_164 = t_162[__nm_ix(t_165)].clone();
{ let __nm_s = t_164.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_168 = __f0;
v_169 = __f1;
t_170 = k_std_map_keys_3954ef05(v_169);
t_171 = t_163;
t_173 = 0u64;
t_174 = (t_170.len() as u64);
'l_L_175: loop {
__nm_tick("strata.kernel.computed.writer_problems");
if ((((t_173) >= (t_174)) as u8)) != 0 {
break 'l_L_175;
} else {
}
t_172 = t_170[__nm_ix(t_173)].clone();
t_176 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_177 = k_std_map_get_72d7be2b_u(t_176, a0.f_1.clone(), v_168.clone());
{ let __nm_s = t_177;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_185 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_178 = __f0;
t_179 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_180 = k_std_map_get_57f6cd71_u(t_179, v_178.f_2, t_172.clone());
{ let __nm_s = t_180;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_184 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_181 = __f0;
{ let __nm_s = v_181.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_183 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_182 = __f0;
r_183 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_184 = r_183;
}
_ => {
__nm_trap();
}
}
}
r_185 = r_184;
}
_ => {
__nm_trap();
}
}
}
if (r_185) != 0 {
t_186 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_kfe87175b();
t_187 = t_157.f_0.f_0.clone();
t_188 = __nm_cat(t_186, &*{t_187});
t_189 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k854ab6d9();
t_190 = __nm_cat(t_188, &*{t_189});
t_191 = __nm_cat(t_190, &*{v_168.f_0.clone()});
t_192 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k80093d06();
t_193 = __nm_cat(t_191, &*{t_192});
t_194 = __nm_cat(t_193, &*{t_172.f_0});
t_195 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k90e48849();
t_196 = __nm_cat(t_194, &*{t_195});
r_197 = { let mut __t = t_171; let __v = t_196; __nm_push("strata.kernel.computed.writer_problems", &mut __t, __v); __t };
} else {
r_197 = t_171;
}
t_171 = r_197;
t_173 = (t_173).wrapping_add(1u64);
}
r_269 = t_171;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_198 = __f0;
v_199 = __f1;
v_200 = __f2;
t_201 = k_std_map_keys_3954ef05(v_200);
t_202 = t_163;
t_204 = 0u64;
t_205 = (t_201.len() as u64);
'l_L_206: loop {
__nm_tick("strata.kernel.computed.writer_problems");
if ((((t_204) >= (t_205)) as u8)) != 0 {
break 'l_L_206;
} else {
}
t_203 = t_201[__nm_ix(t_204)].clone();
t_207 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_208 = k_std_map_get_72d7be2b_u(t_207, a0.f_1.clone(), v_198.clone());
{ let __nm_s = t_208;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_216 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_209 = __f0;
t_210 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_211 = k_std_map_get_57f6cd71_u(t_210, v_209.f_2, t_203.clone());
{ let __nm_s = t_211;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_215 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_212 = __f0;
{ let __nm_s = v_212.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_214 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_213 = __f0;
r_214 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_215 = r_214;
}
_ => {
__nm_trap();
}
}
}
r_216 = r_215;
}
_ => {
__nm_trap();
}
}
}
if (r_216) != 0 {
t_217 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_kfe87175b();
t_218 = t_157.f_0.f_0.clone();
t_219 = __nm_cat(t_217, &*{t_218});
t_220 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k854ab6d9();
t_221 = __nm_cat(t_219, &*{t_220});
t_222 = __nm_cat(t_221, &*{v_198.f_0.clone()});
t_223 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k80093d06();
t_224 = __nm_cat(t_222, &*{t_223});
t_225 = __nm_cat(t_224, &*{t_203.f_0});
t_226 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k90e48849();
t_227 = __nm_cat(t_225, &*{t_226});
r_228 = { let mut __t = t_202; let __v = t_227; __nm_push("strata.kernel.computed.writer_problems", &mut __t, __v); __t };
} else {
r_228 = t_202;
}
t_202 = r_228;
t_204 = (t_204).wrapping_add(1u64);
}
r_269 = t_202;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_229 = __f0;
v_230 = __f1;
r_269 = t_163;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_231 = __f0;
v_232 = __f1;
v_233 = __f2;
v_234 = __f3;
r_269 = t_163;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_235 = __f0;
v_236 = __f1;
v_237 = __f2;
v_238 = __f3;
v_239 = __f4;
r_269 = t_163;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_240 = __f0;
v_241 = __f1;
v_242 = __f2;
v_243 = __f3;
r_269 = t_163;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_244 = __f0;
v_245 = __f1;
v_246 = __f2;
v_247 = __f3;
v_248 = __f4;
v_249 = __f5;
v_250 = __f6;
r_269 = t_163;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_251 = __f0;
v_252 = __f1;
r_269 = t_163;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_253 = __f0;
r_269 = t_163;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_254 = __f0;
r_269 = t_163;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_255 = __f0;
v_256 = __f1;
v_257 = __f2;
v_258 = __f3;
v_259 = __f4;
r_269 = t_163;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_260 = __f0;
v_261 = __f1;
v_262 = __f2;
r_269 = t_163;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_263 = __f0;
v_264 = __f1;
v_265 = __f2;
v_266 = __f3;
r_269 = t_163;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_269 = t_163;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_267 = __f0;
v_268 = __f1;
r_269 = t_163;
}
_ => {
__nm_trap();
}
}
}
t_163 = r_269;
t_165 = (t_165).wrapping_add(1u64);
}
t_156 = t_163;
t_158 = (t_158).wrapping_add(1u64);
}
return t_156;
}

fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k04f0a618__nm_init() -> Arc<String> {
return Arc::new(String::from(": sets computed field "));
}

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k04f0a618() -> Arc<String> { __nm_konst(9646809567214456211u64, "k_strata_kernel_computed_writer_problems_d8ad91fd_u_k04f0a618", k_strata_kernel_computed_writer_problems_d8ad91fd_u_k04f0a618__nm_init) }

fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k0e9d4f40__nm_init() -> Arc<Vec<Tstd_Tuple2_cd9fd621>> {
return Arc::new(Vec::<Tstd_Tuple2_cd9fd621>::new());
}

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k0e9d4f40() -> Arc<Vec<Tstd_Tuple2_cd9fd621>> { __nm_konst(17477877268422901127u64, "k_strata_kernel_computed_writer_problems_d8ad91fd_u_k0e9d4f40", k_strata_kernel_computed_writer_problems_d8ad91fd_u_k0e9d4f40__nm_init) }

fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k598e2480__nm_init() -> Arc<String> {
return Arc::new(String::from("workflow "));
}

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k598e2480() -> Arc<String> { __nm_konst(11897408936768284698u64, "k_strata_kernel_computed_writer_problems_d8ad91fd_u_k598e2480", k_strata_kernel_computed_writer_problems_d8ad91fd_u_k598e2480__nm_init) }

fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k78e4283a__nm_init() -> Arc<Vec<Tstrata_types_TenantOperationDef>> {
return Arc::new(Vec::<Tstrata_types_TenantOperationDef>::new());
}

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k78e4283a() -> Arc<Vec<Tstrata_types_TenantOperationDef>> { __nm_konst(10146397051091192728u64, "k_strata_kernel_computed_writer_problems_d8ad91fd_u_k78e4283a", k_strata_kernel_computed_writer_problems_d8ad91fd_u_k78e4283a__nm_init) }

fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k80093d06__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k80093d06() -> Arc<String> { __nm_konst(9702027962762751495u64, "k_strata_kernel_computed_writer_problems_d8ad91fd_u_k80093d06", k_strata_kernel_computed_writer_problems_d8ad91fd_u_k80093d06__nm_init) }

fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k854ab6d9__nm_init() -> Arc<String> {
return Arc::new(String::from(": writes computed field "));
}

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k854ab6d9() -> Arc<String> { __nm_konst(13695288976794001761u64, "k_strata_kernel_computed_writer_problems_d8ad91fd_u_k854ab6d9", k_strata_kernel_computed_writer_problems_d8ad91fd_u_k854ab6d9__nm_init) }

fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k90e48849__nm_init() -> Arc<String> {
return Arc::new(String::from(" (D-8307)"));
}

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k90e48849() -> Arc<String> { __nm_konst(340498043660229986u64, "k_strata_kernel_computed_writer_problems_d8ad91fd_u_k90e48849", k_strata_kernel_computed_writer_problems_d8ad91fd_u_k90e48849__nm_init) }

fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k9d73c4d3__nm_init() -> Arc<String> {
return Arc::new(String::from("operation "));
}

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k9d73c4d3() -> Arc<String> { __nm_konst(1507472167841416294u64, "k_strata_kernel_computed_writer_problems_d8ad91fd_u_k9d73c4d3", k_strata_kernel_computed_writer_problems_d8ad91fd_u_k9d73c4d3__nm_init) }

fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_kfe87175b__nm_init() -> Arc<String> {
return Arc::new(String::from("automation "));
}

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_kfe87175b() -> Arc<String> { __nm_konst(10374558036266438186u64, "k_strata_kernel_computed_writer_problems_d8ad91fd_u_kfe87175b", k_strata_kernel_computed_writer_problems_d8ad91fd_u_kfe87175b__nm_init) }

pub fn k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(mut a0: u8) -> Arc<Vec<Arc<String>>> {
return k_strata_kernel_definitions_COMMON_PARAMS_b057eebf_k78a89a81();
}

fn k_strata_kernel_definitions_COMMON_PARAMS_b057eebf_k78a89a81__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("seq")); __nm_push("strata.kernel.definitions.COMMON_PARAMS", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("at")); __nm_push("strata.kernel.definitions.COMMON_PARAMS", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = Arc::new(String::from("hop")); __nm_push("strata.kernel.definitions.COMMON_PARAMS", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_COMMON_PARAMS_b057eebf_k78a89a81() -> Arc<Vec<Arc<String>>> { __nm_konst(9256392046951843836u64, "k_strata_kernel_definitions_COMMON_PARAMS_b057eebf_k78a89a81", k_strata_kernel_definitions_COMMON_PARAMS_b057eebf_k78a89a81__nm_init) }

pub fn k_strata_kernel_definitions_LEDGER_POST_63c785e9(mut a0: u8) -> Arc<String> {
return k_strata_kernel_definitions_LEDGER_POST_63c785e9_k36a4bafc();
}

fn k_strata_kernel_definitions_LEDGER_POST_63c785e9_k36a4bafc__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger-post"));
}

pub fn k_strata_kernel_definitions_LEDGER_POST_63c785e9_k36a4bafc() -> Arc<String> { __nm_konst(5329639941731607694u64, "k_strata_kernel_definitions_LEDGER_POST_63c785e9_k36a4bafc", k_strata_kernel_definitions_LEDGER_POST_63c785e9_k36a4bafc__nm_init) }

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>, mut a2: Tstrata_types_AutomationStep, mut a3: Tstrata_kernel_expr_TypeEnv, mut a4: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_4: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut x_5: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_8: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_9: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut x_10: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut v_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_13: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut x_17: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut x_19: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_20: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut v_21: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_22: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_23: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_24: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_25: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_26: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_27: Big = Big::default();
let mut v_28: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut v_31: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut r_32: Big = Big::default();
let mut x_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: u8 = 0u8;
let mut t_36: Arc<String> = Arc::new(String::new());
let mut r_37: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_38: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_40: Arc<String> = Arc::new(String::new());
let mut r_41: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_42: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_44: Arc<String> = Arc::new(String::new());
let mut r_45: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_46: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_47: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_48: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut r_49: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_50: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_51: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut v_52: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_53: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_54: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_55: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_56: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_57: u8 = 0u8;
let mut v_58: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut r_59: u8 = 0u8;
let mut t_60: u8 = 0u8;
let mut t_61: Arc<String> = Arc::new(String::new());
let mut r_62: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_63: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_64: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_65: Arc<String> = Arc::new(String::new());
let mut r_66: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_67: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_68: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_69: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut r_70: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_71: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_72: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut x_73: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_74: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_75: Arc<String> = Arc::new(String::new());
let mut r_76: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_77: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_78: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_79: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_80: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_81: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_82: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_83: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_84: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut v_85: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_86: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut t_87: Arc<Vec<Tstd_Tuple2_f8850f8a>> = Arc::new(Vec::new());
let mut t_88: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_89: Tstd_Tuple2_f8850f8a = Tstd_Tuple2_f8850f8a::__nm_zero();
let mut t_90: u64 = 0u64;
let mut t_91: u64 = 0u64;
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut v_95: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut t_96: Big = Big::default();
let mut t_97: u64 = 0u64;
let mut t_98: u8 = 0u8;
let mut t_99: u64 = 0u64;
let mut t_100: u8 = 0u8;
let mut t_101: u8 = 0u8;
let mut t_102: Arc<String> = Arc::new(String::new());
let mut r_103: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_104: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_105: Arc<String> = Arc::new(String::new());
let mut v_106: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_107: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_108: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_109: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_110: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_111: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut v_112: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_113: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_116: Tstd_Tuple2_4f77ba47 = Tstd_Tuple2_4f77ba47::__nm_zero();
let mut v_117: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_118: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_121: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_122: Arc<String> = Arc::new(String::new());
let mut x_123: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_124: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_125: Tstd_Tuple2_bec4c5af = Tstd_Tuple2_bec4c5af::__nm_zero();
let mut t_126: u8 = 0u8;
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<String> = Arc::new(String::new());
let mut r_130: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_131: Tstd_Tuple2_4f77ba47 = Tstd_Tuple2_4f77ba47::__nm_zero();
let mut r_132: Tstd_Tuple2_4f77ba47 = Tstd_Tuple2_4f77ba47::__nm_zero();
let mut t_133: Arc<String> = Arc::new(String::new());
let mut t_134: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut v_135: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_136: u32 = 0u32;
let mut v_137: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_138: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut x_139: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_140: Big = Big::default();
let mut t_141: u32 = 0u32;
let mut t_142: u8 = 0u8;
let mut t_143: u32 = 0u32;
let mut t_144: u8 = 0u8;
let mut t_145: u8 = 0u8;
let mut t_146: Arc<String> = Arc::new(String::new());
let mut r_147: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_148: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_149: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_150: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_151: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_152: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>);
let mut t_153: u8 = 0u8;
let mut t_154: u8 = 0u8;
let mut t_155: Arc<String> = Arc::new(String::new());
let mut t_156: Arc<String> = Arc::new(String::new());
let mut t_157: Arc<String> = Arc::new(String::new());
let mut r_158: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_159: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_160: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut r_161: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_161 = k_strata_kernel_definitions_written_proble_038c54d6_u(a0, a1, v_0, v_1, a3, a4);
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_2 = __f0;
v_3 = __f1;
v_4 = __f2;
x_5 = k_strata_kernel_definitions_written_proble_038c54d6_u(a0, a1.clone(), v_2, v_4, a3.clone(), a4);
t_6 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k8e9461ea();
r_161 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_5, a1, t_6, v_3, a3, 0u8);
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_7 = __f0;
v_8 = __f1;
t_9 = k_std_map_empty_d25071cb();
x_10 = k_strata_kernel_definitions_written_proble_038c54d6_u(a0, a1.clone(), v_7, t_9, a3.clone(), a4);
t_11 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k8e9461ea();
r_161 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_10, a1, t_11, v_8, a3, 0u8);
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_12 = __f0;
v_13 = __f1;
v_14 = __f2;
v_15 = __f3;
t_16 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_ke9668fab();
x_17 = k_strata_kernel_definitions_check_expr_f11bd369_u(a4, a1.clone(), t_16, v_12, a3.clone(), 0u8);
t_18 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k7f425131();
x_19 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_17, a1.clone(), t_18, v_14, a3, 0u8);
t_20 = k_strata_kernel_definitions_ledger_unit_re_0e50094e_u(a0, v_13);
r_161 = k_strata_kernel_definitions_report_85b650e6_u(t_20, a1, x_19);
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_21 = __f0;
v_22 = __f1;
v_23 = __f2;
v_24 = __f3;
v_25 = __f4;
{ let __nm_s = v_22.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_27 = Big::S(0i64);
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_26 = __f0.clone();
r_27 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = v_23.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_29 = Big::S(0i64);
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_28 = __f0.clone();
r_29 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
t_30 = __nm_badd(r_27, r_29);
{ let __nm_s = v_24.clone();
match &*__nm_s.v {
__nm_Tstd_Option_34f1e213::C0 => {
r_32 = Big::S(0i64);
}
__nm_Tstd_Option_34f1e213::C1(__f0) => {
v_31 = __f0.clone();
r_32 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_33 = __nm_badd(t_30, r_32);
t_34 = Big::S(1i64);
t_35 = __nm_beq(x_33, t_34);
if (t_35) != 0 {
r_37 = a4;
} else {
t_36 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_kf0e83b25();
r_37 = { let mut __t = a4; let __v = t_36; __nm_push("strata.kernel.definitions.action_problems", &mut __t, __v); __t };
}
x_38 = r_37;
{ let __nm_s = v_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_41 = x_38;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_39 = __f0;
t_40 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k56931e66();
r_41 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_38, a1.clone(), t_40, v_39, a3.clone(), 0u8);
}
_ => {
__nm_trap();
}
}
}
x_42 = r_41;
{ let __nm_s = v_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_45 = x_42;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_43 = __f0;
t_44 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k04831d8f();
r_45 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_42, a1.clone(), t_44, v_43, a3, 0u8);
}
_ => {
__nm_trap();
}
}
}
x_46 = r_45;
{ let __nm_s = v_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_34f1e213::C0 => {
r_49 = x_46;
}
__nm_Tstd_Option_34f1e213::C1(__f0) => {
v_47 = __f0;
t_48 = k_strata_kernel_definitions_segment_refere_274e1197_u(a0.clone(), v_47);
r_49 = k_strata_kernel_definitions_report_85b650e6_u(t_48, a1.clone(), x_46);
}
_ => {
__nm_trap();
}
}
}
x_50 = r_49;
t_51 = k_strata_kernel_definitions_template_refer_4c76fdfb_u(a0, v_21);
r_161 = k_strata_kernel_definitions_report_85b650e6_u(t_51, a1, x_50);
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_52 = __f0;
v_53 = __f1;
v_54 = __f2;
v_55 = __f3;
{ let __nm_s = v_53.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_57 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_56 = __f0.clone();
r_57 = 1u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = v_54.clone();
match &*__nm_s.v {
__nm_Tstd_Option_34f1e213::C0 => {
r_59 = 0u8;
}
__nm_Tstd_Option_34f1e213::C1(__f0) => {
v_58 = __f0.clone();
r_59 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_60 = (((r_57) == (r_59)) as u8);
if (t_60) != 0 {
t_61 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k03141995();
r_62 = { let mut __t = a4; let __v = t_61; __nm_push("strata.kernel.definitions.action_problems", &mut __t, __v); __t };
} else {
r_62 = a4;
}
x_63 = r_62;
{ let __nm_s = v_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_66 = x_63;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_64 = __f0;
t_65 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k56931e66();
r_66 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_63, a1.clone(), t_65, v_64, a3.clone(), 0u8);
}
_ => {
__nm_trap();
}
}
}
x_67 = r_66;
{ let __nm_s = v_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_34f1e213::C0 => {
r_70 = x_67;
}
__nm_Tstd_Option_34f1e213::C1(__f0) => {
v_68 = __f0;
t_69 = k_strata_kernel_definitions_segment_refere_274e1197_u(a0.clone(), v_68);
r_70 = k_strata_kernel_definitions_report_85b650e6_u(t_69, a1.clone(), x_67);
}
_ => {
__nm_trap();
}
}
}
x_71 = r_70;
t_72 = k_strata_kernel_definitions_template_refer_4c76fdfb_u(a0, v_52);
x_73 = k_strata_kernel_definitions_report_85b650e6_u(t_72, a1.clone(), x_71);
{ let __nm_s = v_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_76 = x_73;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_74 = __f0;
t_75 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k8e9461ea();
r_76 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_73, a1, t_75, v_74, a3, 0u8);
}
_ => {
__nm_trap();
}
}
}
r_161 = r_76;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_77 = __f0;
v_78 = __f1;
v_79 = __f2;
v_80 = __f3;
v_81 = __f4;
v_82 = __f5;
v_83 = __f6;
t_84 = k_strata_kernel_definitions_template_refer_4c76fdfb_u(a0, v_78);
r_161 = k_strata_kernel_definitions_report_85b650e6_u(t_84, a1, a4);
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_85 = __f0;
v_86 = __f1;
t_87 = k_std_map_entries_4149ab7c(v_86);
t_88 = a4;
t_90 = 0u64;
t_91 = (t_87.len() as u64);
'l_L_92: loop {
__nm_tick("strata.kernel.definitions.action_problems");
if ((((t_90) >= (t_91)) as u8)) != 0 {
break 'l_L_92;
} else {
}
t_89 = t_87[__nm_ix(t_90)].clone();
t_93 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k75c188e2();
t_94 = __nm_cat(t_93, &*{t_89.f_0});
t_88 = k_strata_kernel_definitions_check_expr_f11bd369_u(t_88, a1.clone(), t_94, t_89.f_1, a3.clone(), 0u8);
t_90 = (t_90).wrapping_add(1u64);
}
r_161 = t_88;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_95 = __f0;
t_96 = Big::S(0i64);
if (((__nm_blt(t_96.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_96.clone())))) != 0 {
__nm_fail("strata.kernel.definitions.action_problems", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_97 = ((__nm_btos(t_96)) as u64);
t_98 = (((v_95.f_0.clone()) == (t_97)) as u8);
t_99 = k_strata_kernel_limits_MAX_WAIT_MS_426370d3(0u8);
t_100 = (((t_99) < (v_95.f_0)) as u8);
t_101 = ((t_98) | (t_100));
if (t_101) != 0 {
t_102 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k747810ee();
r_103 = { let mut __t = a4; let __v = t_102; __nm_push("strata.kernel.definitions.action_problems", &mut __t, __v); __t };
} else {
r_103 = a4;
}
r_161 = r_103;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_104 = __f0;
t_105 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_ke0b7cc98();
r_161 = k_strata_kernel_definitions_check_expr_f11bd369_u(a4, a1, t_105, v_104, a3, 0u8);
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_106 = __f0;
v_107 = __f1;
v_108 = __f2;
v_109 = __f3;
v_110 = __f4;
{ let __nm_s = v_107;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
{ let __nm_s = v_108;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
t_111 = k_std_map_empty_709d5aea();
r_116 = Tstd_Tuple2_4f77ba47 { f_0: t_111, f_1: a4 };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_112 = __f0;
t_113 = k_std_map_empty_709d5aea();
t_114 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_kfc560dca();
t_115 = { let mut __t = a4; let __v = t_114; __nm_push("strata.kernel.definitions.action_problems", &mut __t, __v); __t };
r_116 = Tstd_Tuple2_4f77ba47 { f_0: t_113, f_1: t_115 };
}
_ => {
__nm_trap();
}
}
}
r_132 = r_116;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_117 = __f0;
{ let __nm_s = v_108;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
t_118 = k_std_map_empty_709d5aea();
t_119 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_kfc560dca();
t_120 = { let mut __t = a4; let __v = t_119; __nm_push("strata.kernel.definitions.action_problems", &mut __t, __v); __t };
r_131 = Tstd_Tuple2_4f77ba47 { f_0: t_118, f_1: t_120 };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_121 = __f0;
t_122 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k8e9461ea();
x_123 = k_strata_kernel_definitions_check_expr_f11bd369_u(a4, a1.clone(), t_122, v_121, a3.clone(), 0u8);
t_124 = k_std_map_empty_709d5aea();
x_125 = k_strata_kernel_definitions_object_fields_e3479ef6_u(a0, v_117.clone(), t_124);
t_126 = ((x_125.f_1) ^ (1u8));
if (t_126) != 0 {
t_127 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_kff4c4022();
t_128 = __nm_cat(a1.clone(), &*{t_127});
t_129 = __nm_cat(t_128, &*{v_117.f_0});
r_130 = { let mut __t = x_123; let __v = t_129; __nm_push("strata.kernel.definitions.action_problems", &mut __t, __v); __t };
} else {
r_130 = x_123;
}
r_131 = Tstd_Tuple2_4f77ba47 { f_0: x_125.f_0, f_1: r_130 };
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
t_133 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k4260cbad();
t_134 = Tstrata_kernel_expr_TypeEnv { f_0: r_132.f_0, f_1: a3.f_1, f_2: a3.f_2, f_3: a3.f_3 };
r_161 = k_strata_kernel_definitions_check_expr_f11bd369_u(r_132.f_1, a1, t_133, v_106, t_134, 1u8);
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_135 = __f0;
v_136 = __f1;
v_137 = __f2;
t_138 = k_strata_kernel_definitions_segment_refere_274e1197_u(a0, v_135);
x_139 = k_strata_kernel_definitions_report_85b650e6_u(t_138, a1, a4);
t_140 = Big::S(0i64);
if (((__nm_blt(t_140.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_140.clone())))) != 0 {
__nm_fail("strata.kernel.definitions.action_problems", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_141 = ((__nm_btos(t_140)) as u32);
t_142 = (((v_136) == (t_141)) as u8);
t_143 = k_strata_kernel_limits_MAX_FAN_OUT_BATCH_5533b45b(0u8);
t_144 = (((v_136) > (t_143)) as u8);
t_145 = ((t_142) | (t_144));
if (t_145) != 0 {
t_146 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_kee49761a();
r_147 = { let mut __t = x_139; let __v = t_146; __nm_push("strata.kernel.definitions.action_problems", &mut __t, __v); __t };
} else {
r_147 = x_139;
}
r_161 = r_147;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_148 = __f0;
v_149 = __f1;
v_150 = __f2;
v_151 = __f3;
t_152 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { k_strata_types_PolicyId_cmp_5090e73e(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>) };
t_153 = k_std_map_has_de378564_u(t_152, a0.f_6, v_148.clone());
t_154 = ((t_153) ^ (1u8));
if (t_154) != 0 {
t_155 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_kc8080c01();
t_156 = __nm_cat(a1, &*{t_155});
t_157 = __nm_cat(t_156, &*{v_148.f_0});
r_158 = { let mut __t = a4; let __v = t_157; __nm_push("strata.kernel.definitions.action_problems", &mut __t, __v); __t };
} else {
r_158 = a4;
}
r_161 = r_158;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_161 = a4;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_159 = __f0;
v_160 = __f1;
r_161 = a4;
}
_ => {
__nm_trap();
}
}
}
return r_161;
}

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k03141995__nm_init() -> Arc<String> {
return Arc::new(String::from("a notice names exactly one of to and segment"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k03141995() -> Arc<String> { __nm_konst(3321288223270578474u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_k03141995", k_strata_kernel_definitions_action_problem_2aef0e8b_u_k03141995__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k04831d8f__nm_init() -> Arc<String> {
return Arc::new(String::from("address"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k04831d8f() -> Arc<String> { __nm_konst(10263759159228356572u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_k04831d8f", k_strata_kernel_definitions_action_problem_2aef0e8b_u_k04831d8f__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k4260cbad__nm_init() -> Arc<String> {
return Arc::new(String::from("condition"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k4260cbad() -> Arc<String> { __nm_konst(16145658527253875540u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_k4260cbad", k_strata_kernel_definitions_action_problem_2aef0e8b_u_k4260cbad__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k56931e66__nm_init() -> Arc<String> {
return Arc::new(String::from("to"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k56931e66() -> Arc<String> { __nm_konst(10748824747940089030u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_k56931e66", k_strata_kernel_definitions_action_problem_2aef0e8b_u_k56931e66__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k747810ee__nm_init() -> Arc<String> {
return Arc::new(String::from("a wait is from 1 ms to 366 days"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k747810ee() -> Arc<String> { __nm_konst(9446349287491991050u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_k747810ee", k_strata_kernel_definitions_action_problem_2aef0e8b_u_k747810ee__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k75c188e2__nm_init() -> Arc<String> {
return Arc::new(String::from("body "));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k75c188e2() -> Arc<String> { __nm_konst(16108962225237628376u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_k75c188e2", k_strata_kernel_definitions_action_problem_2aef0e8b_u_k75c188e2__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k7f425131__nm_init() -> Arc<String> {
return Arc::new(String::from("amount"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k7f425131() -> Arc<String> { __nm_konst(17478948384018913649u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_k7f425131", k_strata_kernel_definitions_action_problem_2aef0e8b_u_k7f425131__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k8e9461ea__nm_init() -> Arc<String> {
return Arc::new(String::from("record"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k8e9461ea() -> Arc<String> { __nm_konst(7667604072093240961u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_k8e9461ea", k_strata_kernel_definitions_action_problem_2aef0e8b_u_k8e9461ea__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_kc8080c01__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown policy "));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_kc8080c01() -> Arc<String> { __nm_konst(300332869380588006u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_kc8080c01", k_strata_kernel_definitions_action_problem_2aef0e8b_u_kc8080c01__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_ke0b7cc98__nm_init() -> Arc<String> {
return Arc::new(String::from("at"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_ke0b7cc98() -> Arc<String> { __nm_konst(11275658164373067501u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_ke0b7cc98", k_strata_kernel_definitions_action_problem_2aef0e8b_u_ke0b7cc98__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_ke9668fab__nm_init() -> Arc<String> {
return Arc::new(String::from("owner"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_ke9668fab() -> Arc<String> { __nm_konst(4509702807240661177u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_ke9668fab", k_strata_kernel_definitions_action_problem_2aef0e8b_u_ke9668fab__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_kee49761a__nm_init() -> Arc<String> {
return Arc::new(String::from("a fan-out batch is from 1 to 100"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_kee49761a() -> Arc<String> { __nm_konst(6154001485496140325u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_kee49761a", k_strata_kernel_definitions_action_problem_2aef0e8b_u_kee49761a__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_kf0e83b25__nm_init() -> Arc<String> {
return Arc::new(String::from("a mail names exactly one of to, address and segment"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_kf0e83b25() -> Arc<String> { __nm_konst(7325015665698917009u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_kf0e83b25", k_strata_kernel_definitions_action_problem_2aef0e8b_u_kf0e83b25__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_kfc560dca__nm_init() -> Arc<String> {
return Arc::new(String::from("a branch names both an object type and a record, or neither"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_kfc560dca() -> Arc<String> { __nm_konst(7321215060250413729u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_kfc560dca", k_strata_kernel_definitions_action_problem_2aef0e8b_u_kfc560dca__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_kff4c4022__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown object type "));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_kff4c4022() -> Arc<String> { __nm_konst(523236661933885619u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_kff4c4022", k_strata_kernel_definitions_action_problem_2aef0e8b_u_kff4c4022__nm_init) }

pub fn k_strata_kernel_definitions_any_event_para_de22ebc2(mut a0: u8) -> Tstd_Set_284063f7 {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_definitions_any_event_para_de22ebc2_kbcde087a();
return k_std_set_of_array_7ceb5b19_u(t_0, t_1);
}

fn k_strata_kernel_definitions_any_event_para_de22ebc2_kbcde087a__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_11: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_21: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("seq")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("at")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = Arc::new(String::from("hop")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = Arc::new(String::from("transition")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_5 = { let mut __t = t_4; let __v = Arc::new(String::from("person")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_6 = { let mut __t = t_5; let __v = Arc::new(String::from("segment")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_7 = { let mut __t = t_6; let __v = Arc::new(String::from("reason")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_8 = { let mut __t = t_7; let __v = Arc::new(String::from("owner")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_9 = { let mut __t = t_8; let __v = Arc::new(String::from("unit")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_10 = { let mut __t = t_9; let __v = Arc::new(String::from("amount")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_11 = { let mut __t = t_10; let __v = Arc::new(String::from("balance")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_12 = { let mut __t = t_11; let __v = Arc::new(String::from("balance_before")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_13 = { let mut __t = t_12; let __v = Arc::new(String::from("entry_sequence")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_14 = { let mut __t = t_13; let __v = Arc::new(String::from("setting")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_15 = { let mut __t = t_14; let __v = Arc::new(String::from("level")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_16 = { let mut __t = t_15; let __v = Arc::new(String::from("subject")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_17 = { let mut __t = t_16; let __v = Arc::new(String::from("schedule")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_18 = { let mut __t = t_17; let __v = Arc::new(String::from("due_at")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_19 = { let mut __t = t_18; let __v = Arc::new(String::from("endpoint")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_20 = { let mut __t = t_19; let __v = Arc::new(String::from("event_id")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_21 = { let mut __t = t_20; let __v = Arc::new(String::from("body")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
return { let mut __t = t_21; let __v = Arc::new(String::from("kind")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_any_event_para_de22ebc2_kbcde087a() -> Arc<Vec<Arc<String>>> { __nm_konst(7918036484628202781u64, "k_strata_kernel_definitions_any_event_para_de22ebc2_kbcde087a", k_strata_kernel_definitions_any_event_para_de22ebc2_kbcde087a__nm_init) }

pub fn k_strata_kernel_definitions_automation_par_baa4ee02(mut a0: Tstrata_types_AutomationDef) -> Tstd_Set_284063f7 {
let mut t_0: Arc<Vec<Tstd_Tuple2_f4f1e80d>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_5: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_14: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_15: Tstd_Tuple2_f4f1e80d = Tstd_Tuple2_f4f1e80d::__nm_zero();
let mut t_16: u64 = 0u64;
let mut t_17: u64 = 0u64;
let mut t_19: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut t_20: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_21: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: u64 = 0u64;
let mut t_24: u64 = 0u64;
let mut t_26: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
t_0 = k_std_map_entries_34121954(a0.f_5);
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_3 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_4 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_definitions_any_event_para_de22ebc2(0u8);
t_6 = k_strata_kernel_definitions_automation_par_baa4ee02_kc1650571();
t_7 = k_std_set_insert_9d1a40e7_u(t_4, t_5, t_6);
t_8 = k_strata_kernel_definitions_automation_par_baa4ee02_k933b2fca();
t_9 = k_std_set_insert_9d1a40e7_u(t_3, t_7, t_8);
t_10 = k_strata_kernel_definitions_automation_par_baa4ee02_k6bae66ab();
t_11 = k_std_set_insert_9d1a40e7_u(t_2, t_9, t_10);
t_12 = k_strata_kernel_definitions_automation_par_baa4ee02_k745c75f0();
t_13 = k_std_set_insert_9d1a40e7_u(t_1, t_11, t_12);
t_14 = t_13;
t_16 = 0u64;
t_17 = (t_0.len() as u64);
'l_L_18: loop {
__nm_tick("strata.kernel.definitions.automation_params");
if ((((t_16) >= (t_17)) as u8)) != 0 {
break 'l_L_18;
} else {
}
t_15 = t_0[__nm_ix(t_16)].clone();
t_19 = t_15.f_1.f_0;
t_20 = k_strata_kernel_definitions_step_outputs_074a3eea(t_19);
t_21 = t_14;
t_23 = 0u64;
t_24 = (t_20.len() as u64);
'l_L_25: loop {
__nm_tick("strata.kernel.definitions.automation_params");
if ((((t_23) >= (t_24)) as u8)) != 0 {
break 'l_L_25;
} else {
}
t_22 = t_20[__nm_ix(t_23)].clone();
t_26 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_27 = t_15.f_0.f_0.clone();
t_28 = k_strata_kernel_definitions_automation_par_baa4ee02_kd6edfeb8();
t_29 = __nm_cat(t_27, &*{t_28});
t_30 = __nm_cat(t_29, &*{t_22});
t_21 = k_std_set_insert_9d1a40e7_u(t_26, t_21, t_30);
t_23 = (t_23).wrapping_add(1u64);
}
t_14 = t_21;
t_16 = (t_16).wrapping_add(1u64);
}
return t_14;
}

fn k_strata_kernel_definitions_automation_par_baa4ee02_k6bae66ab__nm_init() -> Arc<String> {
return Arc::new(String::from("webhook_endpoint"));
}

pub fn k_strata_kernel_definitions_automation_par_baa4ee02_k6bae66ab() -> Arc<String> { __nm_konst(8203280277503223715u64, "k_strata_kernel_definitions_automation_par_baa4ee02_k6bae66ab", k_strata_kernel_definitions_automation_par_baa4ee02_k6bae66ab__nm_init) }

fn k_strata_kernel_definitions_automation_par_baa4ee02_k745c75f0__nm_init() -> Arc<String> {
return Arc::new(String::from("webhook_body"));
}

pub fn k_strata_kernel_definitions_automation_par_baa4ee02_k745c75f0() -> Arc<String> { __nm_konst(3086484374876434835u64, "k_strata_kernel_definitions_automation_par_baa4ee02_k745c75f0", k_strata_kernel_definitions_automation_par_baa4ee02_k745c75f0__nm_init) }

fn k_strata_kernel_definitions_automation_par_baa4ee02_k933b2fca__nm_init() -> Arc<String> {
return Arc::new(String::from("webhook_event"));
}

pub fn k_strata_kernel_definitions_automation_par_baa4ee02_k933b2fca() -> Arc<String> { __nm_konst(12579918884719741134u64, "k_strata_kernel_definitions_automation_par_baa4ee02_k933b2fca", k_strata_kernel_definitions_automation_par_baa4ee02_k933b2fca__nm_init) }

fn k_strata_kernel_definitions_automation_par_baa4ee02_kc1650571__nm_init() -> Arc<String> {
return Arc::new(String::from("member"));
}

pub fn k_strata_kernel_definitions_automation_par_baa4ee02_kc1650571() -> Arc<String> { __nm_konst(2714381895426633607u64, "k_strata_kernel_definitions_automation_par_baa4ee02_kc1650571", k_strata_kernel_definitions_automation_par_baa4ee02_kc1650571__nm_init) }

fn k_strata_kernel_definitions_automation_par_baa4ee02_kd6edfeb8__nm_init() -> Arc<String> {
return Arc::new(String::from("_"));
}

pub fn k_strata_kernel_definitions_automation_par_baa4ee02_kd6edfeb8() -> Arc<String> { __nm_konst(1710657696584777651u64, "k_strata_kernel_definitions_automation_par_baa4ee02_kd6edfeb8", k_strata_kernel_definitions_automation_par_baa4ee02_kd6edfeb8__nm_init) }

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstd_Set_a4e5261e, mut a2: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut v_0: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_AutomationDef>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut x_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_11: u8 = 0u8;
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut r_14: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_15: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Big = Big::default();
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Big = Big::default();
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut r_29: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_30: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_31: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>);
let mut x_32: u8 = 0u8;
let mut t_33: u8 = 0u8;
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut r_38: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_39: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_40: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_41: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_42: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_43: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_44: u64 = 0u64;
let mut t_45: u64 = 0u64;
let mut t_47: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_48: u8 = 0u8;
let mut t_49: u8 = 0u8;
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut r_53: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_54: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_55: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_56: u8 = 0u8;
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut r_59: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_60: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_61: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_62: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_63: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut v_64: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_65: Arc<String> = Arc::new(String::new());
let mut r_66: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_67: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_68: Arc<Vec<Tstd_Tuple2_f4f1e80d>> = Arc::new(Vec::new());
let mut t_69: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_70: Tstd_Tuple2_f4f1e80d = Tstd_Tuple2_f4f1e80d::__nm_zero();
let mut t_71: u64 = 0u64;
let mut t_72: u64 = 0u64;
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut x_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut t_79: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_80: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_81: u64 = 0u64;
let mut t_82: u64 = 0u64;
let mut t_84: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>);
let mut t_85: u8 = 0u8;
let mut t_86: u8 = 0u8;
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut r_90: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_91: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_92: Tstd_Option_8bec8ae4 = Tstd_Option_8bec8ae4::__nm_zero();
let mut v_93: Tstrata_types_StepRetry = Tstrata_types_StepRetry::__nm_zero();
let mut t_94: Big = Big::default();
let mut t_95: u32 = 0u32;
let mut t_96: u8 = 0u8;
let mut t_97: u32 = 0u32;
let mut t_98: u8 = 0u8;
let mut t_99: u8 = 0u8;
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
let mut r_102: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_103: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_104: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut t_105: u64 = 0u64;
let mut r_106: u8 = 0u8;
let mut v_107: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut t_108: u64 = 0u64;
let mut r_109: u8 = 0u8;
let mut t_110: u8 = 0u8;
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Arc<String> = Arc::new(String::new());
let mut r_113: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_114: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_115: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_116: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut r_117: u8 = 0u8;
let mut r_118: u8 = 0u8;
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<String> = Arc::new(String::new());
let mut r_121: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_122: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_123: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_124: Tstd_Option_a74aeb0f = Tstd_Option_a74aeb0f::__nm_zero();
let mut v_125: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut t_126: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_127: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_128: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_129: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_130: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_131: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_132: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_133: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_134: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_135: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_136: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_137: Arc<String> = Arc::new(String::new());
let mut v_138: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_139: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_140: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_141: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_142: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_143: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_144: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_145: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_146: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_147: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_148: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_149: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_150: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_151: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_152: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_153: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_154: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_155: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut v_156: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_157: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_158: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_159: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_160: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_161: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_162: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_163: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_164: u32 = 0u32;
let mut v_165: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_166: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_167: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_168: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_169: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_170: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_171: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut r_172: u8 = 0u8;
let mut t_173: Arc<String> = Arc::new(String::new());
let mut t_174: Arc<String> = Arc::new(String::new());
let mut t_175: Big = Big::default();
let mut t_176: u64 = 0u64;
let mut t_177: u8 = 0u8;
let mut t_178: u64 = 0u64;
let mut t_179: u8 = 0u8;
let mut t_180: u8 = 0u8;
let mut t_181: Arc<String> = Arc::new(String::new());
let mut t_182: Arc<String> = Arc::new(String::new());
let mut r_183: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_184: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_185: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_186: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_187: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut x_188: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_189: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut x_190: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_191: Tstd_Set_1f9950f9 = Tstd_Set_1f9950f9::__nm_zero();
let mut t_192: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut t_193: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_194: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_195: u64 = 0u64;
let mut t_196: u64 = 0u64;
let mut t_198: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>);
let mut t_199: u8 = 0u8;
let mut t_200: u8 = 0u8;
let mut t_201: Arc<String> = Arc::new(String::new());
let mut t_202: Arc<String> = Arc::new(String::new());
let mut t_203: Arc<String> = Arc::new(String::new());
let mut t_204: Arc<String> = Arc::new(String::new());
let mut t_205: Arc<String> = Arc::new(String::new());
let mut r_206: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_207: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_208: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_209: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_11.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_209 = a2;
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_0 = __f0.clone();
t_1 = k_std_map_values_e7ba4442(v_0);
t_2 = a2;
t_4 = 0u64;
t_5 = (t_1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.definitions.automation_problems");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_1[__nm_ix(t_4)].clone();
t_7 = k_strata_kernel_definitions_automation_pro_12d527e1_u_ke4d31c09();
t_8 = t_3.f_0.f_0.clone();
x_9 = __nm_cat(t_7, &*{t_8});
t_10 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_11 = k_std_map_has_7cb01060_u(t_10, a0.f_7.clone(), t_3.f_0.clone());
if (t_11) != 0 {
t_12 = k_strata_kernel_definitions_automation_pro_12d527e1_u_kcf40f01a();
t_13 = __nm_cat(x_9.clone(), &*{t_12});
r_14 = { let mut __t = t_2; let __v = t_13; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_14 = t_2;
}
x_15 = r_14;
t_16 = k_strata_kernel_limits_MAX_AUTOMATION_STEP_6aa34591(0u8);
t_17 = k_std_map_size_a1607198(t_3.f_5.clone());
t_18 = __nm_blt(t_16, t_17);
if (t_18) != 0 {
t_19 = k_strata_kernel_definitions_automation_pro_12d527e1_u_ke6fac0ce();
t_20 = __nm_cat(x_9.clone(), &*{t_19});
t_21 = k_std_map_size_a1607198(t_3.f_5.clone());
t_22 = __nm_bdec(t_21);
t_23 = __nm_cat(t_20, &*{t_22});
t_24 = k_strata_kernel_definitions_automation_pro_12d527e1_u_kd94710b1();
t_25 = __nm_cat(t_23, &*{t_24});
t_26 = k_strata_kernel_limits_MAX_AUTOMATION_STEP_6aa34591(0u8);
t_27 = __nm_bdec(t_26);
t_28 = __nm_cat(t_25, &*{t_27});
r_29 = { let mut __t = x_15; let __v = t_28; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_29 = x_15;
}
x_30 = r_29;
t_31 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
x_32 = k_std_map_has_03842140_u(t_31, t_3.f_5.clone(), t_3.f_4.clone());
t_33 = ((x_32) ^ (1u8));
if (t_33) != 0 {
t_34 = k_strata_kernel_definitions_automation_pro_12d527e1_u_kd7c79da9();
t_35 = __nm_cat(x_9.clone(), &*{t_34});
t_36 = t_3.f_4.f_0.clone();
t_37 = __nm_cat(t_35, &*{t_36});
r_38 = { let mut __t = x_30; let __v = t_37; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_38 = x_30;
}
x_39 = r_38;
t_40 = t_3.f_2.f_0.clone();
t_41 = k_std_set_elements_7ed4fff1(t_40);
t_42 = x_39;
t_44 = 0u64;
t_45 = (t_41.len() as u64);
'l_L_46: loop {
__nm_tick("strata.kernel.definitions.automation_problems");
if ((((t_44) >= (t_45)) as u8)) != 0 {
break 'l_L_46;
} else {
}
t_43 = t_41[__nm_ix(t_44)].clone();
t_47 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_48 = k_std_set_has_4580e789_u(t_47, a1.clone(), t_43.clone());
t_49 = ((t_48) ^ (1u8));
if (t_49) != 0 {
t_50 = k_strata_kernel_definitions_automation_pro_12d527e1_u_k5b4ccea4();
t_51 = __nm_cat(x_9.clone(), &*{t_50});
t_52 = __nm_cat(t_51, &*{t_43.f_0.clone()});
r_53 = { let mut __t = t_42; let __v = t_52; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_53 = t_42;
}
x_54 = r_53;
t_55 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_56 = k_strata_types_RoleId_eq_72a603d0_u(t_43, t_55);
if (t_56) != 0 {
t_57 = k_strata_kernel_definitions_automation_pro_12d527e1_u_k71721238();
t_58 = __nm_cat(x_9.clone(), &*{t_57});
r_59 = { let mut __t = x_54; let __v = t_58; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_59 = x_54;
}
t_42 = r_59;
t_44 = (t_44).wrapping_add(1u64);
}
x_60 = t_42;
t_61 = k_std_map_empty_709d5aea();
t_62 = k_strata_kernel_definitions_automation_par_baa4ee02(t_3.clone());
x_63 = Tstrata_kernel_expr_TypeEnv { f_0: t_61, f_1: t_62, f_2: a1.clone(), f_3: a0.f_1.clone() };
{ let __nm_s = t_3.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_66 = x_60;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_64 = __f0.clone();
t_65 = k_strata_kernel_definitions_automation_pro_12d527e1_u_k0b3848f2();
r_66 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_60, x_9.clone(), t_65, v_64, x_63.clone(), 0u8);
}
_ => {
__nm_trap();
}
}
}
x_67 = r_66;
t_68 = k_std_map_entries_34121954(t_3.f_5.clone());
t_69 = x_67;
t_71 = 0u64;
t_72 = (t_68.len() as u64);
'l_L_73: loop {
__nm_tick("strata.kernel.definitions.automation_problems");
if ((((t_71) >= (t_72)) as u8)) != 0 {
break 'l_L_73;
} else {
}
t_70 = t_68[__nm_ix(t_71)].clone();
t_74 = k_strata_kernel_definitions_automation_pro_12d527e1_u_k969eb00b();
t_75 = __nm_cat(x_9.clone(), &*{t_74});
t_76 = t_70.f_0.f_0;
x_77 = __nm_cat(t_75, &*{t_76});
t_78 = k_strata_kernel_definitions_successors_6c8b892d(t_70.f_1.clone());
t_79 = t_69;
t_81 = 0u64;
t_82 = (t_78.len() as u64);
'l_L_83: loop {
__nm_tick("strata.kernel.definitions.automation_problems");
if ((((t_81) >= (t_82)) as u8)) != 0 {
break 'l_L_83;
} else {
}
t_80 = t_78[__nm_ix(t_81)].clone();
t_84 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
t_85 = k_std_map_has_03842140_u(t_84, t_3.f_5.clone(), t_80.clone());
t_86 = ((t_85) ^ (1u8));
if (t_86) != 0 {
t_87 = k_strata_kernel_definitions_automation_pro_12d527e1_u_k80324e57();
t_88 = __nm_cat(x_77.clone(), &*{t_87});
t_89 = __nm_cat(t_88, &*{t_80.f_0});
r_90 = { let mut __t = t_79; let __v = t_89; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_90 = t_79;
}
t_79 = r_90;
t_81 = (t_81).wrapping_add(1u64);
}
x_91 = t_79;
t_92 = t_70.f_1.f_2.clone();
{ let __nm_s = t_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8bec8ae4::C0 => {
r_122 = x_91;
}
__nm_Tstd_Option_8bec8ae4::C1(__f0) => {
v_93 = __f0;
t_94 = Big::S(0i64);
if (((__nm_blt(t_94.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_94.clone())))) != 0 {
__nm_fail("strata.kernel.definitions.automation_problems", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_95 = ((__nm_btos(t_94)) as u32);
t_96 = (((v_93.f_0.clone()) == (t_95)) as u8);
t_97 = k_strata_kernel_limits_MAX_STEP_ATTEMPTS_43a21dcc(0u8);
t_98 = (((v_93.f_0) > (t_97)) as u8);
t_99 = ((t_96) | (t_98));
if (t_99) != 0 {
t_100 = k_strata_kernel_definitions_automation_pro_12d527e1_u_ke1b3c806();
t_101 = __nm_cat(x_77.clone(), &*{t_100});
r_102 = { let mut __t = x_91; let __v = t_101; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_102 = x_91;
}
x_103 = r_102;
{ let __nm_s = v_93.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_a74aeb0f::C0 => {
r_106 = 0u8;
}
__nm_Tstd_Option_a74aeb0f::C1(__f0) => {
v_104 = __f0.clone();
t_105 = k_strata_kernel_limits_MAX_STEP_DELAY_MS_5296e9fc(0u8);
r_106 = (((t_105) < (v_104.f_0)) as u8);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = v_93.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_a74aeb0f::C0 => {
r_109 = 0u8;
}
__nm_Tstd_Option_a74aeb0f::C1(__f0) => {
v_107 = __f0.clone();
t_108 = k_strata_kernel_limits_MAX_STEP_DELAY_MS_5296e9fc(0u8);
r_109 = (((t_108) < (v_107.f_0)) as u8);
}
_ => {
__nm_trap();
}
}
}
t_110 = ((r_106) | (r_109));
if (t_110) != 0 {
t_111 = k_strata_kernel_definitions_automation_pro_12d527e1_u_k4ff1077f();
t_112 = __nm_cat(x_77.clone(), &*{t_111});
r_113 = { let mut __t = x_103; let __v = t_112; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_113 = x_103;
}
x_114 = r_113;
{ let __nm_s = v_93.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a74aeb0f::C0 => {
r_118 = 0u8;
}
__nm_Tstd_Option_a74aeb0f::C1(__f0) => {
v_115 = __f0;
{ let __nm_s = v_93.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a74aeb0f::C0 => {
r_117 = 0u8;
}
__nm_Tstd_Option_a74aeb0f::C1(__f0) => {
v_116 = __f0;
r_117 = (((v_116.f_0) < (v_115.f_0)) as u8);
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
if (r_118) != 0 {
t_119 = k_strata_kernel_definitions_automation_pro_12d527e1_u_ked1b2a9b();
t_120 = __nm_cat(x_77.clone(), &*{t_119});
r_121 = { let mut __t = x_114; let __v = t_120; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_121 = x_114;
}
r_122 = r_121;
}
_ => {
__nm_trap();
}
}
}
x_123 = r_122;
t_124 = t_70.f_1.f_3.clone();
{ let __nm_s = t_124;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a74aeb0f::C0 => {
r_185 = x_123;
}
__nm_Tstd_Option_a74aeb0f::C1(__f0) => {
v_125 = __f0;
t_126 = t_70.f_1.f_0.clone();
{ let __nm_s = t_126;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_127 = __f0;
v_128 = __f1;
r_172 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_129 = __f0;
v_130 = __f1;
v_131 = __f2;
r_172 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_132 = __f0;
v_133 = __f1;
r_172 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_134 = __f0;
v_135 = __f1;
v_136 = __f2;
v_137 = __f3;
r_172 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_138 = __f0;
v_139 = __f1;
v_140 = __f2;
v_141 = __f3;
v_142 = __f4;
r_172 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_143 = __f0;
v_144 = __f1;
v_145 = __f2;
v_146 = __f3;
r_172 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_147 = __f0;
v_148 = __f1;
v_149 = __f2;
v_150 = __f3;
v_151 = __f4;
v_152 = __f5;
v_153 = __f6;
r_172 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_154 = __f0;
v_155 = __f1;
r_172 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_156 = __f0;
r_172 = 1u8;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_157 = __f0;
r_172 = 1u8;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_158 = __f0;
v_159 = __f1;
v_160 = __f2;
v_161 = __f3;
v_162 = __f4;
r_172 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_163 = __f0;
v_164 = __f1;
v_165 = __f2;
r_172 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_166 = __f0;
v_167 = __f1;
v_168 = __f2;
v_169 = __f3;
r_172 = 1u8;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_172 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_170 = __f0;
v_171 = __f1;
r_172 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_172) != 0 {
t_173 = k_strata_kernel_definitions_automation_pro_12d527e1_u_kca0024dd();
t_174 = __nm_cat(x_77.clone(), &*{t_173});
r_184 = { let mut __t = x_123; let __v = t_174; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
t_175 = Big::S(0i64);
if (((__nm_blt(t_175.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_175.clone())))) != 0 {
__nm_fail("strata.kernel.definitions.automation_problems", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_176 = ((__nm_btos(t_175)) as u64);
t_177 = (((v_125.f_0.clone()) == (t_176)) as u8);
t_178 = k_strata_kernel_limits_MAX_STEP_TIMEOUT_MS_011e3d9e(0u8);
t_179 = (((t_178) < (v_125.f_0)) as u8);
t_180 = ((t_177) | (t_179));
if (t_180) != 0 {
t_181 = k_strata_kernel_definitions_automation_pro_12d527e1_u_kead36a1b();
t_182 = __nm_cat(x_77.clone(), &*{t_181});
r_183 = { let mut __t = x_123; let __v = t_182; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_183 = x_123;
}
r_184 = r_183;
}
r_185 = r_184;
}
_ => {
__nm_trap();
}
}
}
x_186 = r_185;
t_187 = t_70.f_1.f_0.clone();
x_188 = k_strata_kernel_definitions_action_problem_2aef0e8b_u(a0.clone(), x_77.clone(), t_187, x_63.clone(), x_186);
t_189 = t_70.f_1.f_0;
t_69 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u(a0.clone(), t_3.clone(), x_77, t_189, x_63.clone(), x_188);
t_71 = (t_71).wrapping_add(1u64);
}
x_190 = t_69;
if (x_32) != 0 {
x_191 = k_strata_kernel_definitions_reachable_57415fd5(t_3.clone());
t_192 = k_std_map_keys_53488080(t_3.f_5);
t_193 = x_190;
t_195 = 0u64;
t_196 = (t_192.len() as u64);
'l_L_197: loop {
__nm_tick("strata.kernel.definitions.automation_problems");
if ((((t_195) >= (t_196)) as u8)) != 0 {
break 'l_L_197;
} else {
}
t_194 = t_192[__nm_ix(t_195)].clone();
t_198 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
t_199 = k_std_set_has_e2a6fbc2_u(t_198, x_191.clone(), t_194.clone());
t_200 = ((t_199) ^ (1u8));
if (t_200) != 0 {
t_201 = k_strata_kernel_definitions_automation_pro_12d527e1_u_k969eb00b();
t_202 = __nm_cat(x_9.clone(), &*{t_201});
t_203 = __nm_cat(t_202, &*{t_194.f_0});
t_204 = k_strata_kernel_definitions_automation_pro_12d527e1_u_k07e1ae14();
t_205 = __nm_cat(t_203, &*{t_204});
r_206 = { let mut __t = t_193; let __v = t_205; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_206 = t_193;
}
t_193 = r_206;
t_195 = (t_195).wrapping_add(1u64);
}
r_207 = t_193;
} else {
r_207 = x_190;
}
x_208 = r_207;
t_2 = x_208;
t_4 = (t_4).wrapping_add(1u64);
}
r_209 = t_2;
}
_ => {
__nm_trap();
}
}
}
return r_209;
}

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k07e1ae14__nm_init() -> Arc<String> {
return Arc::new(String::from(": cannot be reached from the start step"));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k07e1ae14() -> Arc<String> { __nm_konst(11591846962065459470u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_k07e1ae14", k_strata_kernel_definitions_automation_pro_12d527e1_u_k07e1ae14__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k0b3848f2__nm_init() -> Arc<String> {
return Arc::new(String::from("run key"));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k0b3848f2() -> Arc<String> { __nm_konst(5521112660681576538u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_k0b3848f2", k_strata_kernel_definitions_automation_pro_12d527e1_u_k0b3848f2__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k4ff1077f__nm_init() -> Arc<String> {
return Arc::new(String::from(": a retry delay is longer than one day"));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k4ff1077f() -> Arc<String> { __nm_konst(5211673158644901505u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_k4ff1077f", k_strata_kernel_definitions_automation_pro_12d527e1_u_k4ff1077f__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k5b4ccea4__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown role "));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k5b4ccea4() -> Arc<String> { __nm_konst(13370140834879480038u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_k5b4ccea4", k_strata_kernel_definitions_automation_pro_12d527e1_u_k5b4ccea4__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k71721238__nm_init() -> Arc<String> {
return Arc::new(String::from(": everyone already holds public"));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k71721238() -> Arc<String> { __nm_konst(15161431363034401246u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_k71721238", k_strata_kernel_definitions_automation_pro_12d527e1_u_k71721238__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k80324e57__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown step "));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k80324e57() -> Arc<String> { __nm_konst(15039294551273546053u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_k80324e57", k_strata_kernel_definitions_automation_pro_12d527e1_u_k80324e57__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k969eb00b__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k969eb00b() -> Arc<String> { __nm_konst(13271896590073738032u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_k969eb00b", k_strata_kernel_definitions_automation_pro_12d527e1_u_k969eb00b__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_kca0024dd__nm_init() -> Arc<String> {
return Arc::new(String::from(": a wait or an approval has no attempt timeout"));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_kca0024dd() -> Arc<String> { __nm_konst(14484237505025968936u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_kca0024dd", k_strata_kernel_definitions_automation_pro_12d527e1_u_kca0024dd__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_kcf40f01a__nm_init() -> Arc<String> {
return Arc::new(String::from(": the id is taken by a field workflow"));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_kcf40f01a() -> Arc<String> { __nm_konst(6217261366650920641u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_kcf40f01a", k_strata_kernel_definitions_automation_pro_12d527e1_u_kcf40f01a__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_kd7c79da9__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown start step "));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_kd7c79da9() -> Arc<String> { __nm_konst(8487954326715596500u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_kd7c79da9", k_strata_kernel_definitions_automation_pro_12d527e1_u_kd7c79da9__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_kd94710b1__nm_init() -> Arc<String> {
return Arc::new(String::from(" steps is more than the maximum of "));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_kd94710b1() -> Arc<String> { __nm_konst(18321535920231533074u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_kd94710b1", k_strata_kernel_definitions_automation_pro_12d527e1_u_kd94710b1__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_ke1b3c806__nm_init() -> Arc<String> {
return Arc::new(String::from(": retry attempts outside 1 to 10"));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_ke1b3c806() -> Arc<String> { __nm_konst(1530687906335548016u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_ke1b3c806", k_strata_kernel_definitions_automation_pro_12d527e1_u_ke1b3c806__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_ke4d31c09__nm_init() -> Arc<String> {
return Arc::new(String::from("automation "));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_ke4d31c09() -> Arc<String> { __nm_konst(27220085093131219u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_ke4d31c09", k_strata_kernel_definitions_automation_pro_12d527e1_u_ke4d31c09__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_ke6fac0ce__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_ke6fac0ce() -> Arc<String> { __nm_konst(15931126330901977450u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_ke6fac0ce", k_strata_kernel_definitions_automation_pro_12d527e1_u_ke6fac0ce__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_kead36a1b__nm_init() -> Arc<String> {
return Arc::new(String::from(": a timeout is from 1 ms to 15 minutes"));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_kead36a1b() -> Arc<String> { __nm_konst(17078261339285046932u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_kead36a1b", k_strata_kernel_definitions_automation_pro_12d527e1_u_kead36a1b__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_ked1b2a9b__nm_init() -> Arc<String> {
return Arc::new(String::from(": the first retry delay is longer than the maximum delay"));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_ked1b2a9b() -> Arc<String> { __nm_konst(10231687320940301153u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_ked1b2a9b", k_strata_kernel_definitions_automation_pro_12d527e1_u_ked1b2a9b__nm_init) }

pub fn k_strata_kernel_definitions_check_expr_f11bd369_u(mut a0: Arc<Vec<Arc<String>>>, mut a1: Arc<String>, mut a2: Arc<String>, mut a3: Tstrata_types_Expr, mut a4: Tstrata_kernel_expr_TypeEnv, mut a5: u8) -> Arc<Vec<Arc<String>>> {
let mut t_0: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut x_1: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_2: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut r_12: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut r_22: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut r_32: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut r_42: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut r_52: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_53: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut r_61: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(a4);
x_1 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(a3, t_0);
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_2 = __f0;
{ let __nm_s = v_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Shape::C0 => {
r_53 = a0;
}
__nm_Tstrata_types_Shape::C1 => {
if (a5) != 0 {
t_3 = k_strata_kernel_definitions_check_expr_f11bd369_u_kac804c91();
t_4 = __nm_cat(a1, &*{t_3});
t_5 = __nm_cat(t_4, &*{a2});
t_6 = k_strata_kernel_definitions_check_expr_f11bd369_u_kc03a4dac();
t_7 = __nm_cat(t_5, &*{t_6});
t_8 = k_strata_kernel_debug_types_Shape_d236c0b5(v_2);
t_9 = __nm_cat(t_7, &*{t_8});
t_10 = k_strata_kernel_definitions_check_expr_f11bd369_u_k5aec78d5();
t_11 = __nm_cat(t_9, &*{t_10});
r_12 = { let mut __t = a0; let __v = t_11; __nm_push("strata.kernel.definitions.check_expr", &mut __t, __v); __t };
} else {
r_12 = a0;
}
r_53 = r_12;
}
__nm_Tstrata_types_Shape::C2 => {
if (a5) != 0 {
t_13 = k_strata_kernel_definitions_check_expr_f11bd369_u_kac804c91();
t_14 = __nm_cat(a1, &*{t_13});
t_15 = __nm_cat(t_14, &*{a2});
t_16 = k_strata_kernel_definitions_check_expr_f11bd369_u_kc03a4dac();
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = k_strata_kernel_debug_types_Shape_d236c0b5(v_2);
t_19 = __nm_cat(t_17, &*{t_18});
t_20 = k_strata_kernel_definitions_check_expr_f11bd369_u_k5aec78d5();
t_21 = __nm_cat(t_19, &*{t_20});
r_22 = { let mut __t = a0; let __v = t_21; __nm_push("strata.kernel.definitions.check_expr", &mut __t, __v); __t };
} else {
r_22 = a0;
}
r_53 = r_22;
}
__nm_Tstrata_types_Shape::C3 => {
if (a5) != 0 {
t_23 = k_strata_kernel_definitions_check_expr_f11bd369_u_kac804c91();
t_24 = __nm_cat(a1, &*{t_23});
t_25 = __nm_cat(t_24, &*{a2});
t_26 = k_strata_kernel_definitions_check_expr_f11bd369_u_kc03a4dac();
t_27 = __nm_cat(t_25, &*{t_26});
t_28 = k_strata_kernel_debug_types_Shape_d236c0b5(v_2);
t_29 = __nm_cat(t_27, &*{t_28});
t_30 = k_strata_kernel_definitions_check_expr_f11bd369_u_k5aec78d5();
t_31 = __nm_cat(t_29, &*{t_30});
r_32 = { let mut __t = a0; let __v = t_31; __nm_push("strata.kernel.definitions.check_expr", &mut __t, __v); __t };
} else {
r_32 = a0;
}
r_53 = r_32;
}
__nm_Tstrata_types_Shape::C4 => {
if (a5) != 0 {
t_33 = k_strata_kernel_definitions_check_expr_f11bd369_u_kac804c91();
t_34 = __nm_cat(a1, &*{t_33});
t_35 = __nm_cat(t_34, &*{a2});
t_36 = k_strata_kernel_definitions_check_expr_f11bd369_u_kc03a4dac();
t_37 = __nm_cat(t_35, &*{t_36});
t_38 = k_strata_kernel_debug_types_Shape_d236c0b5(v_2);
t_39 = __nm_cat(t_37, &*{t_38});
t_40 = k_strata_kernel_definitions_check_expr_f11bd369_u_k5aec78d5();
t_41 = __nm_cat(t_39, &*{t_40});
r_42 = { let mut __t = a0; let __v = t_41; __nm_push("strata.kernel.definitions.check_expr", &mut __t, __v); __t };
} else {
r_42 = a0;
}
r_53 = r_42;
}
__nm_Tstrata_types_Shape::C5 => {
if (a5) != 0 {
t_43 = k_strata_kernel_definitions_check_expr_f11bd369_u_kac804c91();
t_44 = __nm_cat(a1, &*{t_43});
t_45 = __nm_cat(t_44, &*{a2});
t_46 = k_strata_kernel_definitions_check_expr_f11bd369_u_kc03a4dac();
t_47 = __nm_cat(t_45, &*{t_46});
t_48 = k_strata_kernel_debug_types_Shape_d236c0b5(v_2);
t_49 = __nm_cat(t_47, &*{t_48});
t_50 = k_strata_kernel_definitions_check_expr_f11bd369_u_k5aec78d5();
t_51 = __nm_cat(t_49, &*{t_50});
r_52 = { let mut __t = a0; let __v = t_51; __nm_push("strata.kernel.definitions.check_expr", &mut __t, __v); __t };
} else {
r_52 = a0;
}
r_53 = r_52;
}
__nm_Tstrata_types_Shape::C6 => {
r_53 = a0;
}
_ => {
__nm_trap();
}
}
}
r_61 = r_53;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_54 = __f0;
t_55 = k_strata_kernel_definitions_check_expr_f11bd369_u_kac804c91();
t_56 = __nm_cat(a1, &*{t_55});
t_57 = __nm_cat(t_56, &*{a2});
t_58 = k_strata_kernel_definitions_check_expr_f11bd369_u_kac804c91();
t_59 = __nm_cat(t_57, &*{t_58});
t_60 = __nm_cat(t_59, &*{v_54});
r_61 = { let mut __t = a0; let __v = t_60; __nm_push("strata.kernel.definitions.check_expr", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
return r_61;
}

fn k_strata_kernel_definitions_check_expr_f11bd369_u_k5aec78d5__nm_init() -> Arc<String> {
return Arc::new(String::from(", not a truth value"));
}

pub fn k_strata_kernel_definitions_check_expr_f11bd369_u_k5aec78d5() -> Arc<String> { __nm_konst(17366099994904520935u64, "k_strata_kernel_definitions_check_expr_f11bd369_u_k5aec78d5", k_strata_kernel_definitions_check_expr_f11bd369_u_k5aec78d5__nm_init) }

fn k_strata_kernel_definitions_check_expr_f11bd369_u_kac804c91__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_definitions_check_expr_f11bd369_u_kac804c91() -> Arc<String> { __nm_konst(18325328449091558480u64, "k_strata_kernel_definitions_check_expr_f11bd369_u_kac804c91", k_strata_kernel_definitions_check_expr_f11bd369_u_kac804c91__nm_init) }

fn k_strata_kernel_definitions_check_expr_f11bd369_u_kc03a4dac__nm_init() -> Arc<String> {
return Arc::new(String::from(" is "));
}

pub fn k_strata_kernel_definitions_check_expr_f11bd369_u_kc03a4dac() -> Arc<String> { __nm_konst(9441466152090977713u64, "k_strata_kernel_definitions_check_expr_f11bd369_u_kc03a4dac", k_strata_kernel_definitions_check_expr_f11bd369_u_kc03a4dac__nm_init) }

pub fn k_strata_kernel_definitions_event_params_5bae2f93(mut a0: Tstrata_types_TriggerEvent) -> Tstd_Set_284063f7 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_6: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_8: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_13: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_16: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_17: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_18: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_21: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_22: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_23: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_25: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_26: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_27: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_28: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_31: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_32: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_33: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_34: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_35: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_36: Tstrata_types_ScheduleId = Tstrata_types_ScheduleId::__nm_zero();
let mut t_37: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_38: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_39: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_40: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_43: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_44: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_45: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_46: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut t_47: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_48: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_49: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_50: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_51: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TriggerEvent::C0(__f0) => {
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_3 = k_strata_kernel_definitions_event_params_5bae2f93_kbaf64d0e();
t_4 = k_std_array_concat_2da9cacc_u(t_2, t_3);
r_51 = k_std_set_of_array_7ceb5b19_u(t_1, t_4);
}
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
v_5 = __f0;
v_6 = __f1;
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_9 = k_strata_kernel_definitions_event_params_5bae2f93_k609ca1c1();
t_10 = k_std_array_concat_2da9cacc_u(t_8, t_9);
r_51 = k_std_set_of_array_7ceb5b19_u(t_7, t_10);
}
__nm_Tstrata_types_TriggerEvent::C2(__f0) => {
v_11 = __f0;
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_14 = k_strata_kernel_definitions_event_params_5bae2f93_kbaf64d0e();
t_15 = k_std_array_concat_2da9cacc_u(t_13, t_14);
r_51 = k_std_set_of_array_7ceb5b19_u(t_12, t_15);
}
__nm_Tstrata_types_TriggerEvent::C3(__f0) => {
v_16 = __f0;
t_17 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_18 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_19 = k_strata_kernel_definitions_event_params_5bae2f93_k3709a5d5();
t_20 = k_std_array_concat_2da9cacc_u(t_18, t_19);
r_51 = k_std_set_of_array_7ceb5b19_u(t_17, t_20);
}
__nm_Tstrata_types_TriggerEvent::C4(__f0) => {
v_21 = __f0;
t_22 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_23 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_24 = k_strata_kernel_definitions_event_params_5bae2f93_k3709a5d5();
t_25 = k_std_array_concat_2da9cacc_u(t_23, t_24);
r_51 = k_std_set_of_array_7ceb5b19_u(t_22, t_25);
}
__nm_Tstrata_types_TriggerEvent::C5(__f0) => {
v_26 = __f0;
t_27 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_28 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_29 = k_strata_kernel_definitions_event_params_5bae2f93_k722deaaf();
t_30 = k_std_array_concat_2da9cacc_u(t_28, t_29);
r_51 = k_std_set_of_array_7ceb5b19_u(t_27, t_30);
}
__nm_Tstrata_types_TriggerEvent::C6(__f0) => {
v_31 = __f0;
t_32 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_33 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_34 = k_strata_kernel_definitions_event_params_5bae2f93_k64e78d46();
t_35 = k_std_array_concat_2da9cacc_u(t_33, t_34);
r_51 = k_std_set_of_array_7ceb5b19_u(t_32, t_35);
}
__nm_Tstrata_types_TriggerEvent::C7(__f0) => {
v_36 = __f0;
t_37 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_38 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_39 = k_strata_kernel_definitions_event_params_5bae2f93_k6765fa77();
t_40 = k_std_array_concat_2da9cacc_u(t_38, t_39);
r_51 = k_std_set_of_array_7ceb5b19_u(t_37, t_40);
}
__nm_Tstrata_types_TriggerEvent::C8(__f0) => {
v_41 = __f0;
t_42 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_43 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_44 = k_strata_kernel_definitions_event_params_5bae2f93_k27b9be5c();
t_45 = k_std_array_concat_2da9cacc_u(t_43, t_44);
r_51 = k_std_set_of_array_7ceb5b19_u(t_42, t_45);
}
__nm_Tstrata_types_TriggerEvent::C9(__f0) => {
v_46 = __f0;
t_47 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_48 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_49 = k_strata_kernel_definitions_event_params_5bae2f93_kee29c55b();
t_50 = k_std_array_concat_2da9cacc_u(t_48, t_49);
r_51 = k_std_set_of_array_7ceb5b19_u(t_47, t_50);
}
_ => {
__nm_trap();
}
}
}
return r_51;
}

fn k_strata_kernel_definitions_event_params_5bae2f93_k27b9be5c__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("endpoint")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("event_id")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = Arc::new(String::from("body")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_event_params_5bae2f93_k27b9be5c() -> Arc<Vec<Arc<String>>> { __nm_konst(3111823293230065295u64, "k_strata_kernel_definitions_event_params_5bae2f93_k27b9be5c", k_strata_kernel_definitions_event_params_5bae2f93_k27b9be5c__nm_init) }

fn k_strata_kernel_definitions_event_params_5bae2f93_k3709a5d5__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("person")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("segment")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = Arc::new(String::from("reason")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_event_params_5bae2f93_k3709a5d5() -> Arc<Vec<Arc<String>>> { __nm_konst(4466104605429622978u64, "k_strata_kernel_definitions_event_params_5bae2f93_k3709a5d5", k_strata_kernel_definitions_event_params_5bae2f93_k3709a5d5__nm_init) }

fn k_strata_kernel_definitions_event_params_5bae2f93_k609ca1c1__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("transition")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_event_params_5bae2f93_k609ca1c1() -> Arc<Vec<Arc<String>>> { __nm_konst(2977206287377952170u64, "k_strata_kernel_definitions_event_params_5bae2f93_k609ca1c1", k_strata_kernel_definitions_event_params_5bae2f93_k609ca1c1__nm_init) }

fn k_strata_kernel_definitions_event_params_5bae2f93_k64e78d46__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("setting")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("level")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = Arc::new(String::from("subject")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_event_params_5bae2f93_k64e78d46() -> Arc<Vec<Arc<String>>> { __nm_konst(7243319603721636926u64, "k_strata_kernel_definitions_event_params_5bae2f93_k64e78d46", k_strata_kernel_definitions_event_params_5bae2f93_k64e78d46__nm_init) }

fn k_strata_kernel_definitions_event_params_5bae2f93_k6765fa77__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("schedule")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("due_at")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_event_params_5bae2f93_k6765fa77() -> Arc<Vec<Arc<String>>> { __nm_konst(9432814171250083386u64, "k_strata_kernel_definitions_event_params_5bae2f93_k6765fa77", k_strata_kernel_definitions_event_params_5bae2f93_k6765fa77__nm_init) }

fn k_strata_kernel_definitions_event_params_5bae2f93_k722deaaf__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("owner")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("unit")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = Arc::new(String::from("amount")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = Arc::new(String::from("balance")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_5 = { let mut __t = t_4; let __v = Arc::new(String::from("balance_before")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_6 = { let mut __t = t_5; let __v = Arc::new(String::from("entry_sequence")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
return { let mut __t = t_6; let __v = Arc::new(String::from("reason")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_event_params_5bae2f93_k722deaaf() -> Arc<Vec<Arc<String>>> { __nm_konst(14352703543492719326u64, "k_strata_kernel_definitions_event_params_5bae2f93_k722deaaf", k_strata_kernel_definitions_event_params_5bae2f93_k722deaaf__nm_init) }

fn k_strata_kernel_definitions_event_params_5bae2f93_kbaf64d0e__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_definitions_event_params_5bae2f93_kbaf64d0e() -> Arc<Vec<Arc<String>>> { __nm_konst(15398226146435058289u64, "k_strata_kernel_definitions_event_params_5bae2f93_kbaf64d0e", k_strata_kernel_definitions_event_params_5bae2f93_kbaf64d0e__nm_init) }

fn k_strata_kernel_definitions_event_params_5bae2f93_kee29c55b__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("kind")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_event_params_5bae2f93_kee29c55b() -> Arc<Vec<Arc<String>>> { __nm_konst(2362251082595022076u64, "k_strata_kernel_definitions_event_params_5bae2f93_kee29c55b", k_strata_kernel_definitions_event_params_5bae2f93_kee29c55b__nm_init) }

pub fn k_strata_kernel_definitions_event_referenc_a2a1bcfd_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_TriggerEvent, mut a2: Arc<String>, mut a3: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_5: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut v_6: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_7: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut v_8: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_9: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut v_10: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_11: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut r_16: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_17: Tstrata_types_ScheduleId = Tstrata_types_ScheduleId::__nm_zero();
let mut t_18: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut v_19: Arc<String> = Arc::new(String::new());
let mut v_20: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut r_21: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TriggerEvent::C0(__f0) => {
v_0 = __f0;
r_21 = a3;
}
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
v_1 = __f0;
v_2 = __f1;
r_21 = a3;
}
__nm_Tstrata_types_TriggerEvent::C2(__f0) => {
v_3 = __f0;
r_21 = a3;
}
__nm_Tstrata_types_TriggerEvent::C3(__f0) => {
v_4 = __f0;
t_5 = k_strata_kernel_definitions_segment_refere_274e1197_u(a0, v_4);
r_21 = k_strata_kernel_definitions_report_85b650e6_u(t_5, a2, a3);
}
__nm_Tstrata_types_TriggerEvent::C4(__f0) => {
v_6 = __f0;
t_7 = k_strata_kernel_definitions_segment_refere_274e1197_u(a0, v_6);
r_21 = k_strata_kernel_definitions_report_85b650e6_u(t_7, a2, a3);
}
__nm_Tstrata_types_TriggerEvent::C5(__f0) => {
v_8 = __f0;
t_9 = k_strata_kernel_definitions_ledger_unit_re_0e50094e_u(a0, v_8);
r_21 = k_strata_kernel_definitions_report_85b650e6_u(t_9, a2, a3);
}
__nm_Tstrata_types_TriggerEvent::C6(__f0) => {
v_10 = __f0;
t_11 = k_strata_kernel_definitions_setting_refere_52ff3485_u(a0, v_10);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_16 = a3;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_12 = __f0;
t_13 = k_strata_kernel_definitions_event_referenc_a2a1bcfd_u_k97788f8a();
t_14 = __nm_cat(a2, &*{t_13});
t_15 = __nm_cat(t_14, &*{v_12});
r_16 = { let mut __t = a3; let __v = t_15; __nm_push("strata.kernel.definitions.event_reference_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_16;
}
__nm_Tstrata_types_TriggerEvent::C7(__f0) => {
v_17 = __f0;
t_18 = k_strata_kernel_definitions_schedule_refer_46dec1a6_u(a0, v_17);
r_21 = k_strata_kernel_definitions_report_85b650e6_u(t_18, a2, a3);
}
__nm_Tstrata_types_TriggerEvent::C8(__f0) => {
v_19 = __f0;
r_21 = a3;
}
__nm_Tstrata_types_TriggerEvent::C9(__f0) => {
v_20 = __f0;
r_21 = a3;
}
_ => {
__nm_trap();
}
}
}
return r_21;
}

fn k_strata_kernel_definitions_event_referenc_a2a1bcfd_u_k97788f8a__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_definitions_event_referenc_a2a1bcfd_u_k97788f8a() -> Arc<String> { __nm_konst(1351129102250362872u64, "k_strata_kernel_definitions_event_referenc_a2a1bcfd_u_k97788f8a", k_strata_kernel_definitions_event_referenc_a2a1bcfd_u_k97788f8a__nm_init) }

pub fn k_strata_kernel_definitions_expr_nodes_9ca76adc(mut a0: Tstrata_types_Expr) -> Big {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_4: Arc<String> = Arc::new(String::new());
let mut v_5: Arc<String> = Arc::new(String::new());
let mut v_6: Arc<String> = Arc::new(String::new());
let mut v_7: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_8: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut v_11: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_16: u64 = 0u64;
let mut t_17: u64 = 0u64;
let mut t_19: Big = Big::default();
let mut v_20: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_25: u64 = 0u64;
let mut t_26: u64 = 0u64;
let mut t_28: Big = Big::default();
let mut v_29: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_30: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut v_36: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut v_45: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_49: Big = Big::default();
let mut t_50: Big = Big::default();
let mut v_51: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_52: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_53: Big = Big::default();
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut t_56: Big = Big::default();
let mut v_57: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_58: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_59: Big = Big::default();
let mut t_60: Big = Big::default();
let mut t_61: Big = Big::default();
let mut t_62: Big = Big::default();
let mut v_63: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_64: Big = Big::default();
let mut t_65: Big = Big::default();
let mut v_66: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_67: Big = Big::default();
let mut t_68: Big = Big::default();
let mut v_69: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_70: Big = Big::default();
let mut t_71: Big = Big::default();
let mut v_72: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_73: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_74: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_75: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_76: Big = Big::default();
let mut t_77: Big = Big::default();
let mut t_78: Big = Big::default();
let mut t_79: Big = Big::default();
let mut t_80: Big = Big::default();
let mut t_81: Big = Big::default();
let mut t_82: Big = Big::default();
let mut t_83: Big = Big::default();
let mut v_84: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_85: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_86: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_87: Big = Big::default();
let mut t_88: Big = Big::default();
let mut t_89: Big = Big::default();
let mut t_90: Big = Big::default();
let mut t_91: Big = Big::default();
let mut t_92: Big = Big::default();
let mut v_93: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_94: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_95: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_96: Big = Big::default();
let mut t_97: Big = Big::default();
let mut t_98: Big = Big::default();
let mut t_99: Big = Big::default();
let mut v_100: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_101: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_102: Big = Big::default();
let mut t_103: Big = Big::default();
let mut t_104: Big = Big::default();
let mut t_105: Big = Big::default();
let mut v_106: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_107: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_108: Big = Big::default();
let mut t_109: Big = Big::default();
let mut v_110: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_111: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_112: Big = Big::default();
let mut t_113: Big = Big::default();
let mut t_114: Big = Big::default();
let mut t_115: Big = Big::default();
let mut v_116: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_117: Big = Big::default();
let mut t_118: Big = Big::default();
let mut r_119: Big = Big::default();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0;
r_119 = Big::S(1i64);
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0;
v_2 = __f1;
r_119 = Big::S(1i64);
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_3 = __f0;
v_4 = __f1;
v_5 = __f2;
r_119 = Big::S(1i64);
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_6 = __f0;
r_119 = Big::S(1i64);
}
__nm_Tstrata_types_Expr::C4 => {
r_119 = Big::S(1i64);
}
__nm_Tstrata_types_Expr::C5 => {
r_119 = Big::S(1i64);
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_7 = __f0;
r_119 = Big::S(1i64);
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_8 = __f0;
t_9 = Big::S(1i64);
t_10 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_8);
r_119 = __nm_badd(t_9, t_10);
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_11 = __f0;
t_12 = Big::S(1i64);
t_13 = Big::S(0i64);
t_14 = t_13;
t_16 = 0u64;
t_17 = (v_11.len() as u64);
'l_L_18: loop {
__nm_tick("strata.kernel.definitions.expr_nodes");
if ((((t_16) >= (t_17)) as u8)) != 0 {
break 'l_L_18;
} else {
}
t_15 = v_11[__nm_ix(t_16)].clone();
t_19 = k_strata_kernel_definitions_expr_nodes_9ca76adc(t_15);
t_14 = __nm_badd(t_14, t_19);
t_16 = (t_16).wrapping_add(1u64);
}
r_119 = __nm_badd(t_12, t_14);
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_20 = __f0;
t_21 = Big::S(1i64);
t_22 = Big::S(0i64);
t_23 = t_22;
t_25 = 0u64;
t_26 = (v_20.len() as u64);
'l_L_27: loop {
__nm_tick("strata.kernel.definitions.expr_nodes");
if ((((t_25) >= (t_26)) as u8)) != 0 {
break 'l_L_27;
} else {
}
t_24 = v_20[__nm_ix(t_25)].clone();
t_28 = k_strata_kernel_definitions_expr_nodes_9ca76adc(t_24);
t_23 = __nm_badd(t_23, t_28);
t_25 = (t_25).wrapping_add(1u64);
}
r_119 = __nm_badd(t_21, t_23);
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_29 = __f0;
v_30 = __f1;
v_31 = __f2;
t_32 = Big::S(1i64);
t_33 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_30);
t_34 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_31);
t_35 = __nm_badd(t_33, t_34);
r_119 = __nm_badd(t_32, t_35);
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_36 = __f0;
v_37 = __f1;
t_38 = Big::S(1i64);
t_39 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_36);
t_40 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_37);
t_41 = __nm_badd(t_39, t_40);
r_119 = __nm_badd(t_38, t_41);
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_42 = __f0;
t_43 = Big::S(1i64);
t_44 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_42);
r_119 = __nm_badd(t_43, t_44);
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_45 = __f0;
t_46 = Big::S(1i64);
t_47 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_45);
r_119 = __nm_badd(t_46, t_47);
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_48 = __f0;
t_49 = Big::S(1i64);
t_50 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_48);
r_119 = __nm_badd(t_49, t_50);
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_51 = __f0;
v_52 = __f1;
t_53 = Big::S(1i64);
t_54 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_51);
t_55 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_52);
t_56 = __nm_badd(t_54, t_55);
r_119 = __nm_badd(t_53, t_56);
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_57 = __f0;
v_58 = __f1;
t_59 = Big::S(1i64);
t_60 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_57);
t_61 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_58);
t_62 = __nm_badd(t_60, t_61);
r_119 = __nm_badd(t_59, t_62);
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_63 = __f0;
t_64 = Big::S(1i64);
t_65 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_63);
r_119 = __nm_badd(t_64, t_65);
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_66 = __f0;
t_67 = Big::S(1i64);
t_68 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_66);
r_119 = __nm_badd(t_67, t_68);
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_69 = __f0;
t_70 = Big::S(1i64);
t_71 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_69);
r_119 = __nm_badd(t_70, t_71);
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_72 = __f0;
v_73 = __f1;
v_74 = __f2;
v_75 = __f3;
t_76 = Big::S(1i64);
t_77 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_72);
t_78 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_73);
t_79 = __nm_badd(t_77, t_78);
t_80 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_74);
t_81 = __nm_badd(t_79, t_80);
t_82 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_75);
t_83 = __nm_badd(t_81, t_82);
r_119 = __nm_badd(t_76, t_83);
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_84 = __f0;
v_85 = __f1;
v_86 = __f2;
t_87 = Big::S(1i64);
t_88 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_84);
t_89 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_85);
t_90 = __nm_badd(t_88, t_89);
t_91 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_86);
t_92 = __nm_badd(t_90, t_91);
r_119 = __nm_badd(t_87, t_92);
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_93 = __f0;
v_94 = __f1;
v_95 = __f2;
t_96 = Big::S(1i64);
t_97 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_94);
t_98 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_95);
t_99 = __nm_badd(t_97, t_98);
r_119 = __nm_badd(t_96, t_99);
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_100 = __f0;
v_101 = __f1;
t_102 = Big::S(1i64);
t_103 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_100);
t_104 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_101);
t_105 = __nm_badd(t_103, t_104);
r_119 = __nm_badd(t_102, t_105);
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_106 = __f0;
v_107 = __f1;
t_108 = Big::S(1i64);
t_109 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_107);
r_119 = __nm_badd(t_108, t_109);
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_110 = __f0;
v_111 = __f1;
t_112 = Big::S(1i64);
t_113 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_110);
t_114 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_111);
t_115 = __nm_badd(t_113, t_114);
r_119 = __nm_badd(t_112, t_115);
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_116 = __f0;
t_117 = Big::S(1i64);
t_118 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_116);
r_119 = __nm_badd(t_117, t_118);
}
_ => {
__nm_trap();
}
}
}
return r_119;
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_AutomationDef, mut a2: Arc<String>, mut a3: Tstrata_types_AutomationStep, mut a4: Tstrata_kernel_expr_TypeEnv, mut a5: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_4: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_6: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_7: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_8: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_9: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_10: Arc<String> = Arc::new(String::new());
let mut v_11: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_12: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_13: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_14: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_15: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_16: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_17: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_18: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_19: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_20: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_21: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_22: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_23: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_24: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_25: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_26: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_27: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_28: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut v_29: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_30: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_32: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_33: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_34: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_35: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_36: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_37: u32 = 0u32;
let mut v_38: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_39: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_40: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_41: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_42: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_43: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_44: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut v_45: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_46: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut r_47: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut x_48: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut v_52: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_53: u8 = 0u8;
let mut t_54: u8 = 0u8;
let mut t_55: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_56: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_57: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_58: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_59: Big = Big::default();
let mut t_60: Big = Big::default();
let mut t_61: u8 = 0u8;
let mut t_62: u8 = 0u8;
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut r_70: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_71: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_72: Arc<Vec<Tstd_Tuple2_f8850f8a>> = Arc::new(Vec::new());
let mut t_73: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_74: Tstd_Tuple2_f8850f8a = Tstd_Tuple2_f8850f8a::__nm_zero();
let mut t_75: u64 = 0u64;
let mut t_76: u64 = 0u64;
let mut t_78: Tstd_Option_1c5f5630 = Tstd_Option_1c5f5630::__nm_zero();
let mut t_79: Tstd_Option_1c5f5630 = Tstd_Option_1c5f5630::__nm_zero();
let mut t_80: Tstrata_types_TenantOperationInput = Tstrata_types_TenantOperationInput::__nm_zero();
let mut t_81: u64 = 0u64;
let mut t_82: u64 = 0u64;
let mut t_84: u8 = 0u8;
let mut r_85: Tstd_Option_1c5f5630 = Tstd_Option_1c5f5630::__nm_zero();
let mut v_86: Tstrata_types_TenantOperationInput = Tstrata_types_TenantOperationInput::__nm_zero();
let mut r_87: Tstd_Option_1c5f5630 = Tstd_Option_1c5f5630::__nm_zero();
let mut x_88: Tstd_Option_1c5f5630 = Tstd_Option_1c5f5630::__nm_zero();
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut v_95: Tstrata_types_TenantOperationInput = Tstrata_types_TenantOperationInput::__nm_zero();
let mut t_96: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut x_97: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_98: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_99: u8 = 0u8;
let mut t_100: u8 = 0u8;
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Arc<String> = Arc::new(String::new());
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Arc<String> = Arc::new(String::new());
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Arc<String> = Arc::new(String::new());
let mut t_113: Arc<String> = Arc::new(String::new());
let mut t_114: Arc<String> = Arc::new(String::new());
let mut r_115: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<String> = Arc::new(String::new());
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Arc<String> = Arc::new(String::new());
let mut r_123: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_124: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_125: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_126: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_127: Tstrata_types_TenantOperationInput = Tstrata_types_TenantOperationInput::__nm_zero();
let mut t_128: u64 = 0u64;
let mut t_129: u64 = 0u64;
let mut t_131: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_132: u8 = 0u8;
let mut t_133: u8 = 0u8;
let mut t_134: u8 = 0u8;
let mut t_135: Arc<String> = Arc::new(String::new());
let mut t_136: Arc<String> = Arc::new(String::new());
let mut t_137: Arc<String> = Arc::new(String::new());
let mut t_138: Arc<String> = Arc::new(String::new());
let mut t_139: Arc<String> = Arc::new(String::new());
let mut t_140: Arc<String> = Arc::new(String::new());
let mut r_141: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_142: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_143: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_144: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_144 = a5;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_2 = __f0;
v_3 = __f1;
v_4 = __f2;
r_144 = a5;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_5 = __f0;
v_6 = __f1;
r_144 = a5;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_7 = __f0;
v_8 = __f1;
v_9 = __f2;
v_10 = __f3;
r_144 = a5;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_11 = __f0;
v_12 = __f1;
v_13 = __f2;
v_14 = __f3;
v_15 = __f4;
r_144 = a5;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_16 = __f0;
v_17 = __f1;
v_18 = __f2;
v_19 = __f3;
r_144 = a5;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_20 = __f0;
v_21 = __f1;
v_22 = __f2;
v_23 = __f3;
v_24 = __f4;
v_25 = __f5;
v_26 = __f6;
r_144 = a5;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_27 = __f0;
v_28 = __f1;
r_144 = a5;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_29 = __f0;
r_144 = a5;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_30 = __f0;
r_144 = a5;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_31 = __f0;
v_32 = __f1;
v_33 = __f2;
v_34 = __f3;
v_35 = __f4;
r_144 = a5;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_36 = __f0;
v_37 = __f1;
v_38 = __f2;
r_144 = a5;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_39 = __f0;
v_40 = __f1;
v_41 = __f2;
v_42 = __f3;
r_144 = a5;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_144 = a5;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_43 = __f0;
v_44 = __f1;
{ let __nm_s = a0.f_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_47 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke4ca54f8();
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_45 = __f0;
t_46 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
r_47 = k_std_map_get_086d788b_u(t_46, v_45, v_43.clone());
}
_ => {
__nm_trap();
}
}
}
x_48 = r_47;
{ let __nm_s = x_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_113152d7::C0 => {
t_49 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke9f179b3();
t_50 = __nm_cat(a2, &*{t_49});
t_51 = __nm_cat(t_50, &*{v_43.f_0});
r_143 = { let mut __t = a5; let __v = t_51; __nm_push("strata.kernel.definitions.invoke_operation_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
v_52 = __f0;
t_53 = v_52.f_3.f_0.clone();
t_54 = ((t_53) ^ (1u8));
t_55 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_56 = v_52.f_3.f_1;
t_57 = a1.f_2.f_0;
t_58 = k_std_set_inter_a80d9909_u(t_55, t_56, t_57);
t_59 = k_std_set_size_906a4d9b(t_58);
t_60 = Big::S(0i64);
t_61 = __nm_beq(t_59, t_60);
t_62 = ((t_54) & (t_61));
if (t_62) != 0 {
t_63 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k9a597ac0();
t_64 = __nm_cat(a2.clone(), &*{t_63});
t_65 = a1.f_0.f_0;
t_66 = __nm_cat(t_64, &*{t_65});
t_67 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k04148a6a();
t_68 = __nm_cat(t_66, &*{t_67});
t_69 = __nm_cat(t_68, &*{v_43.f_0.clone()});
r_70 = { let mut __t = a5; let __v = t_69; __nm_push("strata.kernel.definitions.invoke_operation_problems", &mut __t, __v); __t };
} else {
r_70 = a5;
}
x_71 = r_70;
t_72 = k_std_map_entries_4149ab7c(v_44.clone());
t_73 = x_71;
t_75 = 0u64;
t_76 = (t_72.len() as u64);
'l_L_77: loop {
__nm_tick("strata.kernel.definitions.invoke_operation_problems");
if ((((t_75) >= (t_76)) as u8)) != 0 {
break 'l_L_77;
} else {
}
t_74 = t_72[__nm_ix(t_75)].clone();
t_78 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k8c2e8cdf();
t_79 = t_78;
t_81 = 0u64;
t_82 = (v_52.f_2.len() as u64);
'l_L_83: loop {
__nm_tick("strata.kernel.definitions.invoke_operation_problems");
if ((((t_81) >= (t_82)) as u8)) != 0 {
break 'l_L_83;
} else {
}
t_80 = v_52.f_2[__nm_ix(t_81)].clone();
{ let __nm_s = t_79.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1c5f5630::C0 => {
t_84 = __nm_seq(&*{t_80.f_0.clone()}, &*{t_74.f_0.clone()});
if (t_84) != 0 {
r_85 = Tstd_Option_1c5f5630 { v: Arc::new(__nm_Tstd_Option_1c5f5630::C1(t_80)) };
} else {
r_85 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k8c2e8cdf();
}
r_87 = r_85;
}
__nm_Tstd_Option_1c5f5630::C1(__f0) => {
v_86 = __f0.clone();
r_87 = t_79;
}
_ => {
__nm_trap();
}
}
}
t_79 = r_87;
t_81 = (t_81).wrapping_add(1u64);
}
x_88 = t_79;
{ let __nm_s = x_88;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1c5f5630::C0 => {
t_89 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k5a9031a5();
t_90 = __nm_cat(a2.clone(), &*{t_89});
t_91 = __nm_cat(t_90, &*{v_43.f_0.clone()});
t_92 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke7742c1f();
t_93 = __nm_cat(t_91, &*{t_92});
t_94 = __nm_cat(t_93, &*{t_74.f_0});
r_124 = { let mut __t = t_73; let __v = t_94; __nm_push("strata.kernel.definitions.invoke_operation_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_1c5f5630::C1(__f0) => {
v_95 = __f0;
t_96 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(a4.clone());
x_97 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(t_74.f_1, t_96);
{ let __nm_s = x_97;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_98 = __f0;
t_99 = k_strata_kernel_definitions_shape_fits_821e5d4e_u(v_98.clone(), v_95.f_1.clone());
t_100 = ((t_99) ^ (1u8));
if (t_100) != 0 {
t_101 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_kd246e123();
t_102 = __nm_cat(a2.clone(), &*{t_101});
t_103 = __nm_cat(t_102, &*{t_74.f_0});
t_104 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k34aafcca();
t_105 = __nm_cat(t_103, &*{t_104});
t_106 = k_strata_kernel_debug_types_Shape_d236c0b5(v_98);
t_107 = __nm_cat(t_105, &*{t_106});
t_108 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k78fdcc86();
t_109 = __nm_cat(t_107, &*{t_108});
t_110 = __nm_cat(t_109, &*{v_43.f_0.clone()});
t_111 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k422e3b55();
t_112 = __nm_cat(t_110, &*{t_111});
t_113 = k_strata_kernel_types_FieldType_name_f8696b0f(v_95.f_1);
t_114 = __nm_cat(t_112, &*{t_113});
r_115 = { let mut __t = t_73; let __v = t_114; __nm_push("strata.kernel.definitions.invoke_operation_problems", &mut __t, __v); __t };
} else {
r_115 = t_73;
}
r_123 = r_115;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_116 = __f0;
t_117 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_kd246e123();
t_118 = __nm_cat(a2.clone(), &*{t_117});
t_119 = __nm_cat(t_118, &*{t_74.f_0});
t_120 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k4868a442();
t_121 = __nm_cat(t_119, &*{t_120});
t_122 = __nm_cat(t_121, &*{v_116});
r_123 = { let mut __t = t_73; let __v = t_122; __nm_push("strata.kernel.definitions.invoke_operation_problems", &mut __t, __v); __t };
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
t_73 = r_124;
t_75 = (t_75).wrapping_add(1u64);
}
x_125 = t_73;
t_126 = x_125;
t_128 = 0u64;
t_129 = (v_52.f_2.len() as u64);
'l_L_130: loop {
__nm_tick("strata.kernel.definitions.invoke_operation_problems");
if ((((t_128) >= (t_129)) as u8)) != 0 {
break 'l_L_130;
} else {
}
t_127 = v_52.f_2[__nm_ix(t_128)].clone();
t_131 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_132 = k_std_map_has_5e05b866_u(t_131, v_44.clone(), t_127.f_0.clone());
t_133 = ((t_132) ^ (1u8));
t_134 = ((t_127.f_2) & (t_133));
if (t_134) != 0 {
t_135 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k5a9031a5();
t_136 = __nm_cat(a2.clone(), &*{t_135});
t_137 = __nm_cat(t_136, &*{v_43.f_0.clone()});
t_138 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k7f77a3dd();
t_139 = __nm_cat(t_137, &*{t_138});
t_140 = __nm_cat(t_139, &*{t_127.f_0});
r_141 = { let mut __t = t_126; let __v = t_140; __nm_push("strata.kernel.definitions.invoke_operation_problems", &mut __t, __v); __t };
} else {
r_141 = t_126;
}
t_126 = r_141;
t_128 = (t_128).wrapping_add(1u64);
}
x_142 = t_126;
r_143 = x_142;
}
_ => {
__nm_trap();
}
}
}
r_144 = r_143;
}
_ => {
__nm_trap();
}
}
}
return r_144;
}

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k04148a6a__nm_init() -> Arc<String> {
return Arc::new(String::from(" may invoke operation "));
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k04148a6a() -> Arc<String> { __nm_konst(15797378985232590924u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k04148a6a", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k04148a6a__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k34aafcca__nm_init() -> Arc<String> {
return Arc::new(String::from(" is "));
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k34aafcca() -> Arc<String> { __nm_konst(11923896161752529053u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k34aafcca", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k34aafcca__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k422e3b55__nm_init() -> Arc<String> {
return Arc::new(String::from(" expects "));
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k422e3b55() -> Arc<String> { __nm_konst(10683350115146116439u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k422e3b55", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k422e3b55__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k4868a442__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k4868a442() -> Arc<String> { __nm_konst(12537499811439353434u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k4868a442", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k4868a442__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k5a9031a5__nm_init() -> Arc<String> {
return Arc::new(String::from(": operation "));
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k5a9031a5() -> Arc<String> { __nm_konst(11339258203453329771u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k5a9031a5", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k5a9031a5__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k78fdcc86__nm_init() -> Arc<String> {
return Arc::new(String::from(", but operation "));
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k78fdcc86() -> Arc<String> { __nm_konst(109655458104483313u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k78fdcc86", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k78fdcc86__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k7f77a3dd__nm_init() -> Arc<String> {
return Arc::new(String::from(" needs the input "));
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k7f77a3dd() -> Arc<String> { __nm_konst(11443795683372891721u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k7f77a3dd", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k7f77a3dd__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k8c2e8cdf__nm_init() -> Tstd_Option_1c5f5630 {
return Tstd_Option_1c5f5630 { v: Arc::new(__nm_Tstd_Option_1c5f5630::C0) };
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k8c2e8cdf() -> Tstd_Option_1c5f5630 { __nm_konst(4955314840644685005u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k8c2e8cdf", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k8c2e8cdf__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k9a597ac0__nm_init() -> Arc<String> {
return Arc::new(String::from(": no run-as role of automation "));
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k9a597ac0() -> Arc<String> { __nm_konst(9083852445042357230u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k9a597ac0", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k9a597ac0__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_kd246e123__nm_init() -> Arc<String> {
return Arc::new(String::from(": input "));
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_kd246e123() -> Arc<String> { __nm_konst(7972299625918436870u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_kd246e123", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_kd246e123__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke4ca54f8__nm_init() -> Tstd_Option_113152d7 {
return Tstd_Option_113152d7 { v: Arc::new(__nm_Tstd_Option_113152d7::C0) };
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke4ca54f8() -> Tstd_Option_113152d7 { __nm_konst(16993539449119990541u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke4ca54f8", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke4ca54f8__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke7742c1f__nm_init() -> Arc<String> {
return Arc::new(String::from(" has no input "));
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke7742c1f() -> Arc<String> { __nm_konst(6950203507900597249u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke7742c1f", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke7742c1f__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke9f179b3__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown operation "));
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke9f179b3() -> Arc<String> { __nm_konst(7400823455789121175u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke9f179b3", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke9f179b3__nm_init) }

pub fn k_strata_kernel_definitions_is_param_name_3394175b(mut a0: Arc<String>) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: u32 = 0u32;
let mut t_5: u8 = 0u8;
let mut t_13: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_14: u8 = 0u8;
let mut r_15: u8 = 0u8;
t_0 = k_std_str_char_len_96e96389(a0.clone());
t_1 = Big::S(1i64);
t_2 = __nm_blt(t_0, t_1);
if (t_2) != 0 {
r_15 = 0u8;
} else {
t_3 = Big::S(0i64);
t_4 = k_std_str_char_at_1cb2f1fd_u(a0.clone(), t_3);
t_5 = k_std_char_is_ascii_lower_bf9a6c9e(t_4);
if (t_5) != 0 {
t_13 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_definitions_is_param_name_3394175b_l_6(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_14 = k_std_str_all_chars_2cab6ee1_u(a0, t_13);
} else {
r_14 = 0u8;
}
r_15 = r_14;
}
return r_15;
}

pub fn k_strata_kernel_definitions_is_param_name_3394175b_l_6(mut a0: u32) -> u8 {
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
t_7 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_7) != 0 {
r_12 = 1u8;
} else {
t_8 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_8) != 0 {
r_11 = 1u8;
} else {
t_9 = k_std_char_code_b1b749bb(a0);
t_10 = Big::S(95i64);
r_11 = __nm_beq(t_9, t_10);
}
r_12 = r_11;
}
return r_12;
}

pub fn k_strata_kernel_definitions_ledger_unit_re_0e50094e_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_LedgerUnit) -> Tstrata_kernel_definitions_ReferenceCheck {
let mut v_0: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut r_2: u8 = 0u8;
let mut x_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut r_9: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = a0.f_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_2 = 0u8;
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
r_2 = k_std_map_has_cccebae6_u(t_1, v_0.f_0, a1.clone());
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = ((x_3) ^ (1u8));
if (t_4) != 0 {
t_5 = k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_k137a39a2();
t_6 = __nm_cat(t_5, &*{a1.f_0});
t_7 = k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_kfffd46e4();
t_8 = __nm_cat(t_6, &*{t_7});
r_9 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_8)) };
} else {
r_9 = k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_k6c885e9f();
}
return Tstrata_kernel_definitions_ReferenceCheck { v: Arc::new(__nm_Tstrata_kernel_definitions_ReferenceCheck::C0(r_9)) };
}

fn k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_k137a39a2__nm_init() -> Arc<String> {
return Arc::new(String::from("names ledger unit "));
}

pub fn k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_k137a39a2() -> Arc<String> { __nm_konst(1061860333686641826u64, "k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_k137a39a2", k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_k137a39a2__nm_init) }

fn k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_k6c885e9f__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_k6c885e9f() -> Tstd_Option_ac72a09a { __nm_konst(1199864788183555038u64, "k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_k6c885e9f", k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_k6c885e9f__nm_init) }

fn k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_kfffd46e4__nm_init() -> Arc<String> {
return Arc::new(String::from(", which the tenant does not declare"));
}

pub fn k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_kfffd46e4() -> Arc<String> { __nm_konst(10457348182637473608u64, "k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_kfffd46e4", k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_kfffd46e4__nm_init) }

pub fn k_strata_kernel_definitions_object_fields_e3479ef6_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstd_Map_32c06dab) -> Tstd_Tuple2_bec4c5af {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_2: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut r_3: Tstd_Tuple2_bec4c5af = Tstd_Tuple2_bec4c5af::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_72d7be2b_u(t_0, a0.f_1, a1);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_3 = Tstd_Tuple2_bec4c5af { f_0: a2, f_1: 0u8 };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_2 = __f0;
r_3 = Tstd_Tuple2_bec4c5af { f_0: v_2.f_2, f_1: 1u8 };
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_definitions_operation_powe_04f6f68e(mut a0: Tstrata_types_TenantOperationDef) -> Tstd_Tuple2_6f51de83 {
let mut t_0: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_6f51de83 = Tstd_Tuple2_6f51de83::__nm_zero();
let mut t_2: Tstd_Tuple2_6f51de83 = Tstd_Tuple2_6f51de83::__nm_zero();
let mut t_3: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut v_7: Arc<String> = Arc::new(String::new());
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_10: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_11: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_12: Tstd_Tuple2_33a57399 = Tstd_Tuple2_33a57399::__nm_zero();
let mut v_13: Arc<String> = Arc::new(String::new());
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_16: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_17: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_18: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_19: Tstd_Tuple2_33a57399 = Tstd_Tuple2_33a57399::__nm_zero();
let mut v_20: Arc<String> = Arc::new(String::new());
let mut v_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_22: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_23: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_24: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_25: Tstd_Tuple2_33a57399 = Tstd_Tuple2_33a57399::__nm_zero();
let mut v_26: Arc<String> = Arc::new(String::new());
let mut v_27: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_28: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_29: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_30: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_31: Arc<String> = Arc::new(String::new());
let mut v_32: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_33: Arc<String> = Arc::new(String::new());
let mut v_34: Arc<String> = Arc::new(String::new());
let mut v_35: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_36: Arc<String> = Arc::new(String::new());
let mut v_37: Arc<String> = Arc::new(String::new());
let mut v_38: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_39: Arc<String> = Arc::new(String::new());
let mut v_40: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_41: Arc<String> = Arc::new(String::new());
let mut v_42: Arc<String> = Arc::new(String::new());
let mut v_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_44: Arc<String> = Arc::new(String::new());
let mut v_45: Arc<String> = Arc::new(String::new());
let mut v_46: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_47: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_48: Arc<String> = Arc::new(String::new());
let mut v_49: Arc<String> = Arc::new(String::new());
let mut v_50: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_51: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_52: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_53: Arc<String> = Arc::new(String::new());
let mut v_54: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_55: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_56: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_57: Tstd_Option_28706086 = Tstd_Option_28706086::__nm_zero();
let mut x_58: Tstd_Option_28706086 = Tstd_Option_28706086::__nm_zero();
let mut v_59: Arc<String> = Arc::new(String::new());
let mut v_60: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_61: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_62: Arc<String> = Arc::new(String::new());
let mut v_63: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_64: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_65: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_66: Arc<String> = Arc::new(String::new());
let mut v_67: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_68: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_69: Arc<String> = Arc::new(String::new());
let mut v_70: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_71: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_72: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_73: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_74: Arc<String> = Arc::new(String::new());
let mut v_75: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_76: Arc<String> = Arc::new(String::new());
let mut v_77: Arc<String> = Arc::new(String::new());
let mut v_78: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_79: Arc<String> = Arc::new(String::new());
let mut v_80: Arc<String> = Arc::new(String::new());
let mut v_81: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_82: Arc<String> = Arc::new(String::new());
let mut v_83: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_84: Arc<String> = Arc::new(String::new());
let mut v_85: Arc<String> = Arc::new(String::new());
let mut v_86: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_87: Arc<String> = Arc::new(String::new());
let mut v_88: Arc<String> = Arc::new(String::new());
let mut v_89: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_90: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_91: Arc<String> = Arc::new(String::new());
let mut v_92: Arc<String> = Arc::new(String::new());
let mut v_93: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_94: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_95: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_96: Arc<String> = Arc::new(String::new());
let mut v_97: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_98: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_99: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_100: u8 = 0u8;
let mut x_101: u8 = 0u8;
let mut v_102: Tstd_Tuple2_33a57399 = Tstd_Tuple2_33a57399::__nm_zero();
let mut t_107: Arc<dyn Fn(Tstd_Tuple2_33a57399) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_33a57399| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_33a57399) -> u8>);
let mut t_108: u8 = 0u8;
let mut r_109: Arc<Vec<Tstd_Tuple2_33a57399>> = Arc::new(Vec::new());
let mut r_110: Arc<Vec<Tstd_Tuple2_33a57399>> = Arc::new(Vec::new());
let mut x_111: Arc<Vec<Tstd_Tuple2_33a57399>> = Arc::new(Vec::new());
let mut t_112: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_113: Arc<String> = Arc::new(String::new());
let mut r_114: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_115: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
t_0 = k_strata_kernel_definitions_all_steps_a0492d2e(a0.f_6);
t_1 = k_strata_kernel_definitions_operation_powe_04f6f68e_ke7e1d1f6();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.definitions.operation_powers");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
v_9 = __f2.clone();
t_10 = k_strata_kernel_definitions_operation_powe_04f6f68e_kf64a7da3();
t_11 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(v_8)) };
t_12 = Tstd_Tuple2_33a57399 { f_0: t_10, f_1: t_11 };
r_57 = Tstd_Option_28706086 { v: Arc::new(__nm_Tstd_Option_28706086::C1(t_12)) };
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
v_15 = __f2.clone();
v_16 = __f3.clone();
t_17 = k_strata_kernel_definitions_operation_powe_04f6f68e_k91957dee();
t_18 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(v_14)) };
t_19 = Tstd_Tuple2_33a57399 { f_0: t_17, f_1: t_18 };
r_57 = Tstd_Option_28706086 { v: Arc::new(__nm_Tstd_Option_28706086::C1(t_19)) };
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_20 = __f0.clone();
v_21 = __f1.clone();
v_22 = __f2.clone();
t_23 = k_strata_kernel_definitions_operation_powe_04f6f68e_ke10219b3();
t_24 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(v_21)) };
t_25 = Tstd_Tuple2_33a57399 { f_0: t_23, f_1: t_24 };
r_57 = Tstd_Option_28706086 { v: Arc::new(__nm_Tstd_Option_28706086::C1(t_25)) };
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_26 = __f0.clone();
v_27 = __f1.clone();
v_28 = __f2.clone();
v_29 = __f3.clone();
v_30 = __f4.clone();
v_31 = __f5.clone();
v_32 = __f6.clone();
r_57 = k_strata_kernel_definitions_operation_powe_04f6f68e_k04190b76();
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
v_35 = __f2.clone();
v_36 = __f3.clone();
r_57 = k_strata_kernel_definitions_operation_powe_04f6f68e_k04190b76();
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_37 = __f0.clone();
v_38 = __f1.clone();
v_39 = __f2.clone();
v_40 = __f3.clone();
r_57 = k_strata_kernel_definitions_operation_powe_04f6f68e_k04190b76();
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_41 = __f0.clone();
v_42 = __f1.clone();
v_43 = __f2.clone();
v_44 = __f3.clone();
r_57 = k_strata_kernel_definitions_operation_powe_04f6f68e_k04190b76();
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
v_47 = __f2.clone();
v_48 = __f3.clone();
r_57 = k_strata_kernel_definitions_operation_powe_04f6f68e_k04190b76();
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_49 = __f0.clone();
v_50 = __f1.clone();
v_51 = __f2.clone();
v_52 = __f3.clone();
r_57 = k_strata_kernel_definitions_operation_powe_04f6f68e_k04190b76();
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_53 = __f0.clone();
v_54 = __f1.clone();
v_55 = __f2.clone();
v_56 = __f3.clone();
r_57 = k_strata_kernel_definitions_operation_powe_04f6f68e_k04190b76();
}
_ => {
__nm_trap();
}
}
}
x_58 = r_57;
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_59 = __f0;
v_60 = __f1;
v_61 = __f2;
r_100 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_62 = __f0;
v_63 = __f1;
v_64 = __f2;
v_65 = __f3;
r_100 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_66 = __f0;
v_67 = __f1;
v_68 = __f2;
r_100 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_69 = __f0;
v_70 = __f1;
v_71 = __f2;
v_72 = __f3;
v_73 = __f4;
v_74 = __f5;
v_75 = __f6;
r_100 = 1u8;
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_76 = __f0;
v_77 = __f1;
v_78 = __f2;
v_79 = __f3;
r_100 = 1u8;
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_80 = __f0;
v_81 = __f1;
v_82 = __f2;
v_83 = __f3;
r_100 = 1u8;
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_84 = __f0;
v_85 = __f1;
v_86 = __f2;
v_87 = __f3;
r_100 = 1u8;
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_88 = __f0;
v_89 = __f1;
v_90 = __f2;
v_91 = __f3;
r_100 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_92 = __f0;
v_93 = __f1;
v_94 = __f2;
v_95 = __f3;
r_100 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_96 = __f0;
v_97 = __f1;
v_98 = __f2;
v_99 = __f3;
r_100 = 0u8;
}
_ => {
__nm_trap();
}
}
}
x_101 = r_100;
{ let __nm_s = x_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28706086::C0 => {
r_110 = t_2.f_0;
}
__nm_Tstd_Option_28706086::C1(__f0) => {
v_102 = __f0;
t_107 = { let __c0 = v_102.clone(); (Arc::new(move |_a0: Tstd_Tuple2_33a57399| -> u8 { k_strata_kernel_definitions_operation_powe_04f6f68e_l_103(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_33a57399) -> u8>) };
t_108 = k_std_array_any_91142356_u(t_107, t_2.f_0.clone());
if (t_108) != 0 {
r_109 = t_2.f_0;
} else {
r_109 = { let mut __t = t_2.f_0; let __v = v_102; __nm_push("strata.kernel.definitions.operation_powers", &mut __t, __v); __t };
}
r_110 = r_109;
}
_ => {
__nm_trap();
}
}
}
x_111 = r_110;
if (x_101) != 0 {
t_112 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_113 = k_strata_kernel_definitions_LEDGER_POST_63c785e9(0u8);
r_114 = k_std_set_insert_9d1a40e7_u(t_112, t_2.f_1, t_113);
} else {
r_114 = t_2.f_1;
}
x_115 = r_114;
t_2 = Tstd_Tuple2_6f51de83 { f_0: x_111, f_1: x_115 };
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

fn k_strata_kernel_definitions_operation_powe_04f6f68e_k04190b76__nm_init() -> Tstd_Option_28706086 {
return Tstd_Option_28706086 { v: Arc::new(__nm_Tstd_Option_28706086::C0) };
}

pub fn k_strata_kernel_definitions_operation_powe_04f6f68e_k04190b76() -> Tstd_Option_28706086 { __nm_konst(889901449550667066u64, "k_strata_kernel_definitions_operation_powe_04f6f68e_k04190b76", k_strata_kernel_definitions_operation_powe_04f6f68e_k04190b76__nm_init) }

fn k_strata_kernel_definitions_operation_powe_04f6f68e_k91957dee__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C2) };
}

pub fn k_strata_kernel_definitions_operation_powe_04f6f68e_k91957dee() -> Tstrata_types_Action { __nm_konst(4585583795523140213u64, "k_strata_kernel_definitions_operation_powe_04f6f68e_k91957dee", k_strata_kernel_definitions_operation_powe_04f6f68e_k91957dee__nm_init) }

fn k_strata_kernel_definitions_operation_powe_04f6f68e_ke10219b3__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C3) };
}

pub fn k_strata_kernel_definitions_operation_powe_04f6f68e_ke10219b3() -> Tstrata_types_Action { __nm_konst(4604268476683345642u64, "k_strata_kernel_definitions_operation_powe_04f6f68e_ke10219b3", k_strata_kernel_definitions_operation_powe_04f6f68e_ke10219b3__nm_init) }

fn k_strata_kernel_definitions_operation_powe_04f6f68e_ke7e1d1f6__nm_init() -> Tstd_Tuple2_6f51de83 {
let mut t_0: Arc<Vec<Tstd_Tuple2_33a57399>> = Arc::new(Vec::new());
let mut t_1: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
t_0 = Arc::new(Vec::<Tstd_Tuple2_33a57399>::new());
t_1 = k_std_set_empty_f00da84b();
return Tstd_Tuple2_6f51de83 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_definitions_operation_powe_04f6f68e_ke7e1d1f6() -> Tstd_Tuple2_6f51de83 { __nm_konst(3441829778685813478u64, "k_strata_kernel_definitions_operation_powe_04f6f68e_ke7e1d1f6", k_strata_kernel_definitions_operation_powe_04f6f68e_ke7e1d1f6__nm_init) }

fn k_strata_kernel_definitions_operation_powe_04f6f68e_kf64a7da3__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C1) };
}

pub fn k_strata_kernel_definitions_operation_powe_04f6f68e_kf64a7da3() -> Tstrata_types_Action { __nm_konst(1185786886876609344u64, "k_strata_kernel_definitions_operation_powe_04f6f68e_kf64a7da3", k_strata_kernel_definitions_operation_powe_04f6f68e_kf64a7da3__nm_init) }

pub fn k_strata_kernel_definitions_operation_powe_04f6f68e_l_103(mut cp_106: Tstd_Tuple2_33a57399, mut a0: Tstd_Tuple2_33a57399) -> u8 {
let mut t_104: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> u8>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> u8>>);
let mut t_105: Arc<dyn Fn(Tstrata_types_Resource) -> Arc<dyn Fn(Tstrata_types_Resource) -> u8>> = (Arc::new(|_p0: Tstrata_types_Resource| -> Arc<dyn Fn(Tstrata_types_Resource) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Resource) -> Arc<dyn Fn(Tstrata_types_Resource) -> u8>>);
t_104 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> u8> { k_strata_types_Action_eq_8bce0108(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> u8>>) };
t_105 = { (Arc::new(move |_a0: Tstrata_types_Resource| -> Arc<dyn Fn(Tstrata_types_Resource) -> u8> { k_strata_types_Resource_eq_ea274497(_a0) }) as Arc<dyn Fn(Tstrata_types_Resource) -> Arc<dyn Fn(Tstrata_types_Resource) -> u8>>) };
return k_std_Tuple2_eq_7298701e_u(t_104, t_105, a0, cp_106);
}

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k04fa2831__nm_init() -> Arc<String> {
return Arc::new(String::from(" of "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k04fa2831() -> Arc<String> { __nm_konst(5915381571360711935u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k04fa2831", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k04fa2831__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k0bfd7326__nm_init() -> Arc<Vec<Tstrata_types_TenantOperationDef>> {
return Arc::new(Vec::<Tstrata_types_TenantOperationDef>::new());
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k0bfd7326() -> Arc<Vec<Tstrata_types_TenantOperationDef>> { __nm_konst(9025380344401379856u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k0bfd7326", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k0bfd7326__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k12c4b1bc__nm_init() -> Arc<String> {
return Arc::new(String::from("condition "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k12c4b1bc() -> Arc<String> { __nm_konst(7607580132909347157u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k12c4b1bc", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k12c4b1bc__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k1972efaa__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is no post-ledger-transaction step of the operation"));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k1972efaa() -> Arc<String> { __nm_konst(16407654519802915093u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k1972efaa", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k1972efaa__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k2711f1d8__nm_init() -> Arc<String> {
return Arc::new(String::from(": names no invoker"));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k2711f1d8() -> Arc<String> { __nm_konst(6224781042511405048u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k2711f1d8", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k2711f1d8__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k28497bdf__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown role "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k28497bdf() -> Arc<String> { __nm_konst(12838654333037708112u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k28497bdf", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k28497bdf__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k28ede48a__nm_init() -> Arc<String> {
return Arc::new(String::from(": reverses "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k28ede48a() -> Arc<String> { __nm_konst(16108365096464005602u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k28ede48a", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k28ede48a__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k351cd20a__nm_init() -> Arc<String> {
return Arc::new(String::from(" has "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k351cd20a() -> Arc<String> { __nm_konst(2389770957968330135u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k351cd20a", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k351cd20a__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k36b0888e__nm_init() -> Arc<String> {
return Arc::new(String::from(" names no error code"));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k36b0888e() -> Arc<String> { __nm_konst(10590038044902001965u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k36b0888e", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k36b0888e__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k3b4533e0__nm_init() -> Arc<String> {
return Arc::new(String::from(": input "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k3b4533e0() -> Arc<String> { __nm_konst(13347287853941835080u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k3b4533e0", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k3b4533e0__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k3ea811df__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown subject object type "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k3ea811df() -> Arc<String> { __nm_konst(15587751877423475614u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k3ea811df", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k3ea811df__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k405bb5d3__nm_init() -> Arc<String> {
return Arc::new(String::from(": condition "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k405bb5d3() -> Arc<String> { __nm_konst(9275046611032541334u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k405bb5d3", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k405bb5d3__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4511b4c9__nm_init() -> Arc<String> {
return Arc::new(String::from(" is declared twice"));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4511b4c9() -> Arc<String> { __nm_konst(3247589750317187208u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4511b4c9", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4511b4c9__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k487c22ad__nm_init() -> Arc<String> {
return Arc::new(String::from("operation "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k487c22ad() -> Arc<String> { __nm_konst(5886505905249414316u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k487c22ad", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k487c22ad__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4a3bf9d1__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4a3bf9d1() -> Arc<String> { __nm_konst(3833593636773770522u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4a3bf9d1", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4a3bf9d1__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4e6f2d55__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not text"));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4e6f2d55() -> Arc<String> { __nm_konst(3325155613053885481u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4e6f2d55", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4e6f2d55__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k590b264a__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k590b264a() -> Arc<String> { __nm_konst(11871431637798755087u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k590b264a", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k590b264a__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k668fa4d6__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is no posting step of the operation"));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k668fa4d6() -> Arc<String> { __nm_konst(5998789712097856118u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k668fa4d6", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k668fa4d6__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k67c9a6ea__nm_init() -> Arc<String> {
return Arc::new(String::from(" refers to unknown object type "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k67c9a6ea() -> Arc<String> { __nm_konst(3696333719300092043u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k67c9a6ea", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k67c9a6ea__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k70c26378__nm_init() -> Tstrata_types_FieldType {
return Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) };
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k70c26378() -> Tstrata_types_FieldType { __nm_konst(1554760229663663497u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k70c26378", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k70c26378__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k71e5771f__nm_init() -> Arc<String> {
return Arc::new(String::from(": subject input "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k71e5771f() -> Arc<String> { __nm_konst(10952420000210934806u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k71e5771f", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k71e5771f__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k91fc8847__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a reference to "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k91fc8847() -> Arc<String> { __nm_konst(3964839490405086254u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k91fc8847", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k91fc8847__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_ka72e3328__nm_init() -> Arc<String> {
return Arc::new(String::from(" steps is more than the maximum of "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_ka72e3328() -> Arc<String> { __nm_konst(17731557657823898800u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_ka72e3328", k_strata_kernel_definitions_operation_prob_0777cbb4_u_ka72e3328__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_kb05eb4c0__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a name"));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_kb05eb4c0() -> Arc<String> { __nm_konst(7707690949511370022u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_kb05eb4c0", k_strata_kernel_definitions_operation_prob_0777cbb4_u_kb05eb4c0__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_kb715ebf9__nm_init() -> Arc<String> {
return Arc::new(String::from(": self-action field "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_kb715ebf9() -> Arc<String> { __nm_konst(7520370434821467893u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_kb715ebf9", k_strata_kernel_definitions_operation_prob_0777cbb4_u_kb715ebf9__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_kbbd6ef48__nm_init() -> Arc<String> {
return Arc::new(String::from(" nodes, more than the maximum of "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_kbbd6ef48() -> Arc<String> { __nm_konst(1296143545298966965u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_kbbd6ef48", k_strata_kernel_definitions_operation_prob_0777cbb4_u_kbbd6ef48__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_ke076ccf8__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_ke076ccf8() -> Arc<String> { __nm_konst(14331390266628137804u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_ke076ccf8", k_strata_kernel_definitions_operation_prob_0777cbb4_u_ke076ccf8__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_ke302945a__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a field of "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_ke302945a() -> Arc<String> { __nm_konst(3660564936701641356u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_ke302945a", k_strata_kernel_definitions_operation_prob_0777cbb4_u_ke302945a__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_kf4a36f3d__nm_init() -> Arc<String> {
return Arc::new(String::from(" posting steps is more than the maximum of "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_kf4a36f3d() -> Arc<String> { __nm_konst(9794300830598419223u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_kf4a36f3d", k_strata_kernel_definitions_operation_prob_0777cbb4_u_kf4a36f3d__nm_init) }

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_163(mut cp_189: Arc<String>, mut a0: Tstrata_types_TenantOperationStep) -> u8 {
let mut v_164: Arc<String> = Arc::new(String::new());
let mut v_165: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_166: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_167: Arc<String> = Arc::new(String::new());
let mut v_168: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_169: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_170: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_171: Arc<String> = Arc::new(String::new());
let mut v_172: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_173: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_174: Arc<String> = Arc::new(String::new());
let mut v_175: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_176: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_177: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_178: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_179: Arc<String> = Arc::new(String::new());
let mut v_180: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_181: Arc<String> = Arc::new(String::new());
let mut v_182: Arc<String> = Arc::new(String::new());
let mut v_183: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_184: Arc<String> = Arc::new(String::new());
let mut v_185: Arc<String> = Arc::new(String::new());
let mut v_186: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_187: Arc<String> = Arc::new(String::new());
let mut v_188: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_190: Arc<String> = Arc::new(String::new());
let mut v_191: Arc<String> = Arc::new(String::new());
let mut v_192: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_193: Arc<String> = Arc::new(String::new());
let mut v_194: Arc<String> = Arc::new(String::new());
let mut v_195: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_196: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_197: Arc<String> = Arc::new(String::new());
let mut v_198: Arc<String> = Arc::new(String::new());
let mut v_199: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_200: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_201: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_202: Arc<String> = Arc::new(String::new());
let mut v_203: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_204: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_205: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_206: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_164 = __f0;
v_165 = __f1;
v_166 = __f2;
r_206 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_167 = __f0;
v_168 = __f1;
v_169 = __f2;
v_170 = __f3;
r_206 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_171 = __f0;
v_172 = __f1;
v_173 = __f2;
r_206 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_174 = __f0;
v_175 = __f1;
v_176 = __f2;
v_177 = __f3;
v_178 = __f4;
v_179 = __f5;
v_180 = __f6;
r_206 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_181 = __f0;
v_182 = __f1;
v_183 = __f2;
v_184 = __f3;
r_206 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_185 = __f0;
v_186 = __f1;
v_187 = __f2;
v_188 = __f3;
r_206 = __nm_seq(&*{v_185}, &*{cp_189});
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_190 = __f0;
v_191 = __f1;
v_192 = __f2;
v_193 = __f3;
r_206 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_194 = __f0;
v_195 = __f1;
v_196 = __f2;
v_197 = __f3;
r_206 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_198 = __f0;
v_199 = __f1;
v_200 = __f2;
v_201 = __f3;
r_206 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_202 = __f0;
v_203 = __f1;
v_204 = __f2;
v_205 = __f3;
r_206 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_206;
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_27(mut a0: Tstrata_types_TenantOperationStep) -> u8 {
let mut v_28: Arc<String> = Arc::new(String::new());
let mut v_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_30: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_31: Arc<String> = Arc::new(String::new());
let mut v_32: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_33: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_34: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_35: Arc<String> = Arc::new(String::new());
let mut v_36: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_38: Arc<String> = Arc::new(String::new());
let mut v_39: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_40: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_41: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_43: Arc<String> = Arc::new(String::new());
let mut v_44: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_45: Arc<String> = Arc::new(String::new());
let mut v_46: Arc<String> = Arc::new(String::new());
let mut v_47: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_48: Arc<String> = Arc::new(String::new());
let mut v_49: Arc<String> = Arc::new(String::new());
let mut v_50: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_51: Arc<String> = Arc::new(String::new());
let mut v_52: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_53: Arc<String> = Arc::new(String::new());
let mut v_54: Arc<String> = Arc::new(String::new());
let mut v_55: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_56: Arc<String> = Arc::new(String::new());
let mut v_57: Arc<String> = Arc::new(String::new());
let mut v_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_59: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_60: Arc<String> = Arc::new(String::new());
let mut v_61: Arc<String> = Arc::new(String::new());
let mut v_62: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_63: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_64: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_65: Arc<String> = Arc::new(String::new());
let mut v_66: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_67: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_68: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_69: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_28 = __f0;
v_29 = __f1;
v_30 = __f2;
r_69 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_31 = __f0;
v_32 = __f1;
v_33 = __f2;
v_34 = __f3;
r_69 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_35 = __f0;
v_36 = __f1;
v_37 = __f2;
r_69 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_38 = __f0;
v_39 = __f1;
v_40 = __f2;
v_41 = __f3;
v_42 = __f4;
v_43 = __f5;
v_44 = __f6;
r_69 = 1u8;
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_45 = __f0;
v_46 = __f1;
v_47 = __f2;
v_48 = __f3;
r_69 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_49 = __f0;
v_50 = __f1;
v_51 = __f2;
v_52 = __f3;
r_69 = 1u8;
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_53 = __f0;
v_54 = __f1;
v_55 = __f2;
v_56 = __f3;
r_69 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_57 = __f0;
v_58 = __f1;
v_59 = __f2;
v_60 = __f3;
r_69 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_61 = __f0;
v_62 = __f1;
v_63 = __f2;
v_64 = __f3;
r_69 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_65 = __f0;
v_66 = __f1;
v_67 = __f2;
v_68 = __f3;
r_69 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_69;
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_302(mut a0: Tstrata_types_TenantOperationInput) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_322(mut a0: Arc<String>) -> u8 {
return k_strata_kernel_definitions_is_param_name_3394175b(a0);
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_337(mut cp_338: Arc<String>, mut cp_342: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_TenantOperationInput) -> u8 {
let mut t_339: u8 = 0u8;
let mut v_340: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_341: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_343: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_344: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_345: u64 = 0u64;
let mut v_346: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_347: u8 = 0u8;
t_339 = __nm_seq(&*{a0.f_0}, &*{cp_338});
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_347 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_347 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_347 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_347 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_340 = __f0;
v_341 = __f1;
r_347 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_340, cp_342);
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_343 = __f0;
r_347 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_344 = __f0;
v_345 = __f1;
v_346 = __f2;
r_347 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_347 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return ((t_339) & (r_347));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_426(mut a0: Tstrata_types_TenantOperationCondition) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_99(mut cp_117: Arc<String>, mut a0: Tstrata_types_TenantOperationStep) -> u8 {
let mut v_100: Arc<String> = Arc::new(String::new());
let mut v_101: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_102: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_103: Arc<String> = Arc::new(String::new());
let mut v_104: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_105: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_106: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_107: Arc<String> = Arc::new(String::new());
let mut v_108: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_109: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_110: Arc<String> = Arc::new(String::new());
let mut v_111: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_112: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_113: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_114: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_115: Arc<String> = Arc::new(String::new());
let mut v_116: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_118: Arc<String> = Arc::new(String::new());
let mut v_119: Arc<String> = Arc::new(String::new());
let mut v_120: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_121: Arc<String> = Arc::new(String::new());
let mut v_122: Arc<String> = Arc::new(String::new());
let mut v_123: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_124: Arc<String> = Arc::new(String::new());
let mut v_125: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_126: Arc<String> = Arc::new(String::new());
let mut v_127: Arc<String> = Arc::new(String::new());
let mut v_128: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_129: Arc<String> = Arc::new(String::new());
let mut v_130: Arc<String> = Arc::new(String::new());
let mut v_131: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_132: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_133: Arc<String> = Arc::new(String::new());
let mut v_134: Arc<String> = Arc::new(String::new());
let mut v_135: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_136: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_137: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_138: Arc<String> = Arc::new(String::new());
let mut v_139: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_140: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_141: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_142: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_100 = __f0;
v_101 = __f1;
v_102 = __f2;
r_142 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_103 = __f0;
v_104 = __f1;
v_105 = __f2;
v_106 = __f3;
r_142 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_107 = __f0;
v_108 = __f1;
v_109 = __f2;
r_142 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_110 = __f0;
v_111 = __f1;
v_112 = __f2;
v_113 = __f3;
v_114 = __f4;
v_115 = __f5;
v_116 = __f6;
r_142 = __nm_seq(&*{v_110}, &*{cp_117});
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_118 = __f0;
v_119 = __f1;
v_120 = __f2;
v_121 = __f3;
r_142 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_122 = __f0;
v_123 = __f1;
v_124 = __f2;
v_125 = __f3;
r_142 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_126 = __f0;
v_127 = __f1;
v_128 = __f2;
v_129 = __f3;
r_142 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_130 = __f0;
v_131 = __f1;
v_132 = __f2;
v_133 = __f3;
r_142 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_134 = __f0;
v_135 = __f1;
v_136 = __f2;
v_137 = __f3;
r_142 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_138 = __f0;
v_139 = __f1;
v_140 = __f2;
v_141 = __f3;
r_142 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_142;
}

pub fn k_strata_kernel_definitions_reachable_57415fd5(mut a0: Tstrata_types_AutomationDef) -> Tstd_Set_1f9950f9 {
let mut t_0: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>);
let mut t_1: u8 = 0u8;
let mut t_2: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>);
let mut t_3: Tstd_Set_1f9950f9 = Tstd_Set_1f9950f9::__nm_zero();
let mut r_4: Tstd_Set_1f9950f9 = Tstd_Set_1f9950f9::__nm_zero();
let mut x_5: Tstd_Set_1f9950f9 = Tstd_Set_1f9950f9::__nm_zero();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_11: Tstd_Set_1f9950f9 = Tstd_Set_1f9950f9::__nm_zero();
let mut t_12: Tstd_Set_1f9950f9 = Tstd_Set_1f9950f9::__nm_zero();
let mut t_13: Big = Big::default();
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
let mut t_17: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut t_18: Tstd_Set_1f9950f9 = Tstd_Set_1f9950f9::__nm_zero();
let mut t_19: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_20: u64 = 0u64;
let mut t_21: u64 = 0u64;
let mut t_23: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>);
let mut t_24: Tstd_Option_f1785a97 = Tstd_Option_f1785a97::__nm_zero();
let mut v_25: Tstrata_types_AutomationStepDef = Tstrata_types_AutomationStepDef::__nm_zero();
let mut t_26: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut t_27: Tstd_Set_1f9950f9 = Tstd_Set_1f9950f9::__nm_zero();
let mut t_28: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_29: u64 = 0u64;
let mut t_30: u64 = 0u64;
let mut t_32: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>);
let mut t_33: u8 = 0u8;
let mut t_34: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>);
let mut r_35: Tstd_Set_1f9950f9 = Tstd_Set_1f9950f9::__nm_zero();
let mut r_36: Tstd_Set_1f9950f9 = Tstd_Set_1f9950f9::__nm_zero();
let mut x_37: Tstd_Set_1f9950f9 = Tstd_Set_1f9950f9::__nm_zero();
let mut t_38: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>);
t_0 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
t_1 = k_std_map_has_03842140_u(t_0, a0.f_5.clone(), a0.f_4.clone());
if (t_1) != 0 {
t_2 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
t_3 = k_std_set_empty_fc792955();
r_4 = k_std_set_insert_e9a3b042_u(t_2, t_3, a0.f_4);
} else {
r_4 = k_std_set_empty_fc792955();
}
x_5 = r_4;
t_6 = Big::S(0i64);
t_7 = k_std_map_size_a1607198(a0.f_5.clone());
t_8 = Big::S(1i64);
t_9 = __nm_badd(t_7, t_8);
t_10 = k_std_array_range_b5e8a0dd_u(t_6, t_9);
t_11 = k_std_set_empty_fc792955();
t_12 = t_11;
t_14 = 0u64;
t_15 = (t_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.definitions.reachable");
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = t_10[__nm_ix(t_14)].clone();
t_17 = k_std_set_elements_5042d8cf(t_12.clone());
t_18 = x_5.clone();
t_20 = 0u64;
t_21 = (t_17.len() as u64);
'l_L_22: loop {
__nm_tick("strata.kernel.definitions.reachable");
if ((((t_20) >= (t_21)) as u8)) != 0 {
break 'l_L_22;
} else {
}
t_19 = t_17[__nm_ix(t_20)].clone();
t_23 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
t_24 = k_std_map_get_23246807_u(t_23, a0.f_5.clone(), t_19);
{ let __nm_s = t_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f1785a97::C0 => {
r_36 = t_18;
}
__nm_Tstd_Option_f1785a97::C1(__f0) => {
v_25 = __f0;
t_26 = k_strata_kernel_definitions_successors_6c8b892d(v_25);
t_27 = t_18;
t_29 = 0u64;
t_30 = (t_26.len() as u64);
'l_L_31: loop {
__nm_tick("strata.kernel.definitions.reachable");
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = t_26[__nm_ix(t_29)].clone();
t_32 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
t_33 = k_std_map_has_03842140_u(t_32, a0.f_5.clone(), t_28.clone());
if (t_33) != 0 {
t_34 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
r_35 = k_std_set_insert_e9a3b042_u(t_34, t_27, t_28);
} else {
r_35 = t_27;
}
t_27 = r_35;
t_29 = (t_29).wrapping_add(1u64);
}
r_36 = t_27;
}
_ => {
__nm_trap();
}
}
}
t_18 = r_36;
t_20 = (t_20).wrapping_add(1u64);
}
x_37 = t_18;
t_38 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
t_12 = k_std_set_union_e15d46f0_u(t_38, t_12, x_37);
t_14 = (t_14).wrapping_add(1u64);
}
return t_12;
}

pub fn k_strata_kernel_definitions_report_85b650e6_u(mut a0: Tstrata_kernel_definitions_ReferenceCheck, mut a1: Arc<String>, mut a2: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut v_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_6: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_definitions_ReferenceCheck::C0(__f0) => {
v_0 = __f0;
{ let __nm_s = v_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_5 = a2;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_1 = __f0;
t_2 = k_strata_kernel_definitions_report_85b650e6_u_ke3fb3ad0();
t_3 = __nm_cat(a1, &*{t_2});
t_4 = __nm_cat(t_3, &*{v_1});
r_5 = { let mut __t = a2; let __v = t_4; __nm_push("strata.kernel.definitions.report", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_6 = r_5;
}
__nm_Tstrata_kernel_definitions_ReferenceCheck::C1 => {
r_6 = a2;
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

fn k_strata_kernel_definitions_report_85b650e6_u_ke3fb3ad0__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_definitions_report_85b650e6_u_ke3fb3ad0() -> Arc<String> { __nm_konst(11371427359922502659u64, "k_strata_kernel_definitions_report_85b650e6_u_ke3fb3ad0", k_strata_kernel_definitions_report_85b650e6_u_ke3fb3ad0__nm_init) }

pub fn k_strata_kernel_definitions_schedule_refer_46dec1a6_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ScheduleId) -> Tstrata_kernel_definitions_ReferenceCheck {
return k_strata_kernel_definitions_schedule_refer_46dec1a6_u_k31bcbef9();
}

fn k_strata_kernel_definitions_schedule_refer_46dec1a6_u_k31bcbef9__nm_init() -> Tstrata_kernel_definitions_ReferenceCheck {
return Tstrata_kernel_definitions_ReferenceCheck { v: Arc::new(__nm_Tstrata_kernel_definitions_ReferenceCheck::C1) };
}

pub fn k_strata_kernel_definitions_schedule_refer_46dec1a6_u_k31bcbef9() -> Tstrata_kernel_definitions_ReferenceCheck { __nm_konst(2773955724745355383u64, "k_strata_kernel_definitions_schedule_refer_46dec1a6_u_k31bcbef9", k_strata_kernel_definitions_schedule_refer_46dec1a6_u_k31bcbef9__nm_init) }

pub fn k_strata_kernel_definitions_segment_refere_274e1197_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SegmentId) -> Tstrata_kernel_definitions_ReferenceCheck {
return k_strata_kernel_definitions_segment_refere_274e1197_u_kec123bc2();
}

fn k_strata_kernel_definitions_segment_refere_274e1197_u_kec123bc2__nm_init() -> Tstrata_kernel_definitions_ReferenceCheck {
return Tstrata_kernel_definitions_ReferenceCheck { v: Arc::new(__nm_Tstrata_kernel_definitions_ReferenceCheck::C1) };
}

pub fn k_strata_kernel_definitions_segment_refere_274e1197_u_kec123bc2() -> Tstrata_kernel_definitions_ReferenceCheck { __nm_konst(16493517209121257318u64, "k_strata_kernel_definitions_segment_refere_274e1197_u_kec123bc2", k_strata_kernel_definitions_segment_refere_274e1197_u_kec123bc2__nm_init) }

pub fn k_strata_kernel_definitions_setting_refere_52ff3485_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SettingId) -> Tstd_Option_ac72a09a {
let mut x_0: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut x_1: Arc<String> = Arc::new(String::new());
let mut v_2: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut r_3: u8 = 0u8;
let mut t_6: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_7: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_8: u8 = 0u8;
let mut x_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut r_13: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
x_0 = k_strata_kernel_settings_definition_4873b07d_u(a0, a1.clone());
x_1 = a1.f_0;
{ let __nm_s = x_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_81423e43::C0 => {
r_3 = 0u8;
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
v_2 = __f0;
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
t_6 = { let __c0 = x_1.clone(); (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_definitions_setting_refere_52ff3485_u_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_7 = k_strata_kernel_settings_PLATFORM_SETTINGS_4a77ca1f(0u8);
r_8 = k_std_array_any_2cbde623_u(t_6, t_7);
}
x_9 = r_8;
t_10 = ((x_9) ^ (1u8));
if (t_10) != 0 {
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

pub fn k_strata_kernel_definitions_shape_fits_821e5d4e_u(mut a0: Tstrata_types_Shape, mut a1: Tstrata_types_FieldType) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_4: u64 = 0u64;
let mut v_5: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_6: u8 = 0u8;
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_8: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_9: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_10: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_11: u64 = 0u64;
let mut v_12: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_13: u8 = 0u8;
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_16: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_17: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_18: u64 = 0u64;
let mut v_19: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_20: u8 = 0u8;
let mut v_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_22: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_23: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_24: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_25: u64 = 0u64;
let mut v_26: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_27: u8 = 0u8;
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_30: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_31: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_32: u64 = 0u64;
let mut v_33: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_34: u8 = 0u8;
let mut v_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_36: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_37: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_38: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_39: u64 = 0u64;
let mut v_40: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_41: u8 = 0u8;
let mut r_42: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Shape::C0 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_6 = 1u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_2 = __f0;
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_3 = __f0;
v_4 = __f1;
v_5 = __f2;
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_6 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_42 = r_6;
}
__nm_Tstrata_types_Shape::C1 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_13 = 1u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_13 = 1u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_7 = __f0;
v_8 = __f1;
r_13 = 1u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_9 = __f0;
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_10 = __f0;
v_11 = __f1;
v_12 = __f2;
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
r_42 = r_13;
}
__nm_Tstrata_types_Shape::C2 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_20 = 1u8;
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
r_20 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_17 = __f0;
v_18 = __f1;
v_19 = __f2;
r_20 = 1u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_20 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_42 = r_20;
}
__nm_Tstrata_types_Shape::C3 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_27 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_27 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_27 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_27 = 1u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_21 = __f0;
v_22 = __f1;
r_27 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_23 = __f0;
r_27 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_24 = __f0;
v_25 = __f1;
v_26 = __f2;
r_27 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_27 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_42 = r_27;
}
__nm_Tstrata_types_Shape::C4 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_34 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_34 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_34 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_34 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_28 = __f0;
v_29 = __f1;
r_34 = 1u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_30 = __f0;
r_34 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_31 = __f0;
v_32 = __f1;
v_33 = __f2;
r_34 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_34 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_42 = r_34;
}
__nm_Tstrata_types_Shape::C5 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_41 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_41 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_41 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_41 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_35 = __f0;
v_36 = __f1;
r_41 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_37 = __f0;
r_41 = 1u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_38 = __f0;
v_39 = __f1;
v_40 = __f2;
r_41 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_41 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_42 = r_41;
}
__nm_Tstrata_types_Shape::C6 => {
r_42 = 1u8;
}
_ => {
__nm_trap();
}
}
}
return r_42;
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea(mut a0: Tstrata_types_AutomationStep) -> Arc<Vec<Arc<String>>> {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_4: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_6: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_7: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_8: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_9: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_10: Arc<String> = Arc::new(String::new());
let mut v_11: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_12: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_13: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_14: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_15: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_16: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_17: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_18: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_19: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_20: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_21: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_22: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_23: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_24: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_25: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_26: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_27: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_28: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut v_29: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_30: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_32: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_33: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_34: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_35: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_36: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_37: u32 = 0u32;
let mut v_38: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_39: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_40: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_41: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_42: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_43: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_44: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut r_45: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_k50fda5f5();
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_2 = __f0;
v_3 = __f1;
v_4 = __f2;
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_kc739a5c2();
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_5 = __f0;
v_6 = __f1;
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_kc00cefd7();
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_7 = __f0;
v_8 = __f1;
v_9 = __f2;
v_10 = __f3;
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_kd4dce70d();
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_11 = __f0;
v_12 = __f1;
v_13 = __f2;
v_14 = __f3;
v_15 = __f4;
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_kc25674d9();
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_16 = __f0;
v_17 = __f1;
v_18 = __f2;
v_19 = __f3;
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_k9f2620e1();
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_20 = __f0;
v_21 = __f1;
v_22 = __f2;
v_23 = __f3;
v_24 = __f4;
v_25 = __f5;
v_26 = __f6;
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_k2a91b011();
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_27 = __f0;
v_28 = __f1;
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_kab5d1a3f();
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_29 = __f0;
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_kc00cefd7();
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_30 = __f0;
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_kc00cefd7();
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_31 = __f0;
v_32 = __f1;
v_33 = __f2;
v_34 = __f3;
v_35 = __f4;
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_kaa865d40();
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_36 = __f0;
v_37 = __f1;
v_38 = __f2;
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_k83d0c7d1();
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_39 = __f0;
v_40 = __f1;
v_41 = __f2;
v_42 = __f3;
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_kc38f723e();
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_kc00cefd7();
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_43 = __f0;
v_44 = __f1;
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_k79895f47();
}
_ => {
__nm_trap();
}
}
}
return r_45;
}

fn k_strata_kernel_definitions_step_outputs_074a3eea_k2a91b011__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("messages")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_k2a91b011() -> Arc<Vec<Arc<String>>> { __nm_konst(6522194745922580820u64, "k_strata_kernel_definitions_step_outputs_074a3eea_k2a91b011", k_strata_kernel_definitions_step_outputs_074a3eea_k2a91b011__nm_init) }

fn k_strata_kernel_definitions_step_outputs_074a3eea_k50fda5f5__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("record")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("version")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_k50fda5f5() -> Arc<Vec<Arc<String>>> { __nm_konst(16344642432594559791u64, "k_strata_kernel_definitions_step_outputs_074a3eea_k50fda5f5", k_strata_kernel_definitions_step_outputs_074a3eea_k50fda5f5__nm_init) }

fn k_strata_kernel_definitions_step_outputs_074a3eea_k79895f47__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("created")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("changed")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = Arc::new(String::from("deleted")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_k79895f47() -> Arc<Vec<Arc<String>>> { __nm_konst(15873262421272340556u64, "k_strata_kernel_definitions_step_outputs_074a3eea_k79895f47", k_strata_kernel_definitions_step_outputs_074a3eea_k79895f47__nm_init) }

fn k_strata_kernel_definitions_step_outputs_074a3eea_k83d0c7d1__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("members")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("batches")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_k83d0c7d1() -> Arc<Vec<Arc<String>>> { __nm_konst(12895384521725938335u64, "k_strata_kernel_definitions_step_outputs_074a3eea_k83d0c7d1", k_strata_kernel_definitions_step_outputs_074a3eea_k83d0c7d1__nm_init) }

fn k_strata_kernel_definitions_step_outputs_074a3eea_k9f2620e1__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("item")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_k9f2620e1() -> Arc<Vec<Arc<String>>> { __nm_konst(10111240062403117877u64, "k_strata_kernel_definitions_step_outputs_074a3eea_k9f2620e1", k_strata_kernel_definitions_step_outputs_074a3eea_k9f2620e1__nm_init) }

fn k_strata_kernel_definitions_step_outputs_074a3eea_kaa865d40__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("taken")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_kaa865d40() -> Arc<Vec<Arc<String>>> { __nm_konst(17655590703610492075u64, "k_strata_kernel_definitions_step_outputs_074a3eea_kaa865d40", k_strata_kernel_definitions_step_outputs_074a3eea_kaa865d40__nm_init) }

fn k_strata_kernel_definitions_step_outputs_074a3eea_kab5d1a3f__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("delivery")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("status")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_kab5d1a3f() -> Arc<Vec<Arc<String>>> { __nm_konst(5547108695968106357u64, "k_strata_kernel_definitions_step_outputs_074a3eea_kab5d1a3f", k_strata_kernel_definitions_step_outputs_074a3eea_kab5d1a3f__nm_init) }

fn k_strata_kernel_definitions_step_outputs_074a3eea_kc00cefd7__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_kc00cefd7() -> Arc<Vec<Arc<String>>> { __nm_konst(7304549282510830754u64, "k_strata_kernel_definitions_step_outputs_074a3eea_kc00cefd7", k_strata_kernel_definitions_step_outputs_074a3eea_kc00cefd7__nm_init) }

fn k_strata_kernel_definitions_step_outputs_074a3eea_kc25674d9__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("message")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_kc25674d9() -> Arc<Vec<Arc<String>>> { __nm_konst(7340072779417162310u64, "k_strata_kernel_definitions_step_outputs_074a3eea_kc25674d9", k_strata_kernel_definitions_step_outputs_074a3eea_kc25674d9__nm_init) }

fn k_strata_kernel_definitions_step_outputs_074a3eea_kc38f723e__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("approved")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("by")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_kc38f723e() -> Arc<Vec<Arc<String>>> { __nm_konst(12166030955393884118u64, "k_strata_kernel_definitions_step_outputs_074a3eea_kc38f723e", k_strata_kernel_definitions_step_outputs_074a3eea_kc38f723e__nm_init) }

fn k_strata_kernel_definitions_step_outputs_074a3eea_kc739a5c2__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("version")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_kc739a5c2() -> Arc<Vec<Arc<String>>> { __nm_konst(11521065738097465807u64, "k_strata_kernel_definitions_step_outputs_074a3eea_kc739a5c2", k_strata_kernel_definitions_step_outputs_074a3eea_kc739a5c2__nm_init) }

fn k_strata_kernel_definitions_step_outputs_074a3eea_kd4dce70d__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("entry_sequence")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("balance")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_kd4dce70d() -> Arc<Vec<Arc<String>>> { __nm_konst(8062049867708565522u64, "k_strata_kernel_definitions_step_outputs_074a3eea_kd4dce70d", k_strata_kernel_definitions_step_outputs_074a3eea_kd4dce70d__nm_init) }

pub fn k_strata_kernel_definitions_successors_6c8b892d(mut a0: Tstrata_types_AutomationStepDef) -> Arc<Vec<Tstrata_types_StepName>> {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_4: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_6: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_7: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_8: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_9: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_10: Arc<String> = Arc::new(String::new());
let mut v_11: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_12: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_13: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_14: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_15: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_16: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_17: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_18: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_19: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_20: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_21: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_22: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_23: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_24: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_25: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_26: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_27: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_28: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut v_29: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_30: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_32: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_33: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_34: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_35: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_36: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut t_37: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut v_38: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_39: u32 = 0u32;
let mut v_40: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_41: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut v_42: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_43: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_44: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_45: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_46: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut t_47: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut v_48: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_49: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut r_50: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut x_51: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut v_52: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut r_53: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut x_54: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut v_55: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut r_56: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_50 = k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82();
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_2 = __f0;
v_3 = __f1;
v_4 = __f2;
r_50 = k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82();
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_5 = __f0;
v_6 = __f1;
r_50 = k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82();
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_7 = __f0;
v_8 = __f1;
v_9 = __f2;
v_10 = __f3;
r_50 = k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82();
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_11 = __f0;
v_12 = __f1;
v_13 = __f2;
v_14 = __f3;
v_15 = __f4;
r_50 = k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82();
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_16 = __f0;
v_17 = __f1;
v_18 = __f2;
v_19 = __f3;
r_50 = k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82();
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_20 = __f0;
v_21 = __f1;
v_22 = __f2;
v_23 = __f3;
v_24 = __f4;
v_25 = __f5;
v_26 = __f6;
r_50 = k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82();
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_27 = __f0;
v_28 = __f1;
r_50 = k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82();
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_29 = __f0;
r_50 = k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82();
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_30 = __f0;
r_50 = k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82();
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_31 = __f0;
v_32 = __f1;
v_33 = __f2;
v_34 = __f3;
v_35 = __f4;
t_36 = k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82();
t_37 = { let mut __t = t_36; let __v = v_34; __nm_push("strata.kernel.definitions.successors", &mut __t, __v); __t };
r_50 = { let mut __t = t_37; let __v = v_35; __nm_push("strata.kernel.definitions.successors", &mut __t, __v); __t };
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_38 = __f0;
v_39 = __f1;
v_40 = __f2;
t_41 = k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82();
r_50 = { let mut __t = t_41; let __v = v_40; __nm_push("strata.kernel.definitions.successors", &mut __t, __v); __t };
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_42 = __f0;
v_43 = __f1;
v_44 = __f2;
v_45 = __f3;
t_46 = k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82();
t_47 = { let mut __t = t_46; let __v = v_44; __nm_push("strata.kernel.definitions.successors", &mut __t, __v); __t };
r_50 = { let mut __t = t_47; let __v = v_45; __nm_push("strata.kernel.definitions.successors", &mut __t, __v); __t };
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_50 = k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82();
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_48 = __f0;
v_49 = __f1;
r_50 = k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82();
}
_ => {
__nm_trap();
}
}
}
x_51 = r_50;
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_aee9d329::C0 => {
r_53 = x_51;
}
__nm_Tstd_Option_aee9d329::C1(__f0) => {
v_52 = __f0;
r_53 = { let mut __t = x_51; let __v = v_52; __nm_push("strata.kernel.definitions.successors", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_54 = r_53;
{ let __nm_s = a0.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_aee9d329::C0 => {
r_56 = x_54;
}
__nm_Tstd_Option_aee9d329::C1(__f0) => {
v_55 = __f0;
r_56 = { let mut __t = x_54; let __v = v_55; __nm_push("strata.kernel.definitions.successors", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
return r_56;
}

fn k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82__nm_init() -> Arc<Vec<Tstrata_types_StepName>> {
return Arc::new(Vec::<Tstrata_types_StepName>::new());
}

pub fn k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82() -> Arc<Vec<Tstrata_types_StepName>> { __nm_konst(12991985041400338106u64, "k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82", k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82__nm_init) }

pub fn k_strata_kernel_definitions_template_refer_4c76fdfb_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_TemplateId) -> Tstrata_kernel_definitions_ReferenceCheck {
let mut v_0: Tstd_Map_89c59361 = Tstd_Map_89c59361::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut r_2: u8 = 0u8;
let mut v_3: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut r_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
let mut x_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut r_13: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = a0.f_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4aadd276::C0 => {
r_2 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_2 = k_std_map_has_5bd37e71_u(t_1, v_0, a1.clone());
}
_ => {
__nm_trap();
}
}
}
if (r_2) != 0 {
r_6 = 1u8;
} else {
{ let __nm_s = a0.f_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_08182db2::C0 => {
r_5 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
v_3 = __f0;
t_4 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_5 = k_std_map_has_ed48918e_u(t_4, v_3, a1.clone());
}
_ => {
__nm_trap();
}
}
}
r_6 = r_5;
}
x_7 = r_6;
t_8 = ((x_7) ^ (1u8));
if (t_8) != 0 {
t_9 = k_strata_kernel_definitions_template_refer_4c76fdfb_u_keec721f3();
t_10 = __nm_cat(t_9, &*{a1.f_0});
t_11 = k_strata_kernel_definitions_template_refer_4c76fdfb_u_k74eb95a7();
t_12 = __nm_cat(t_10, &*{t_11});
r_13 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_12)) };
} else {
r_13 = k_strata_kernel_definitions_template_refer_4c76fdfb_u_kb15d27e6();
}
return Tstrata_kernel_definitions_ReferenceCheck { v: Arc::new(__nm_Tstrata_kernel_definitions_ReferenceCheck::C0(r_13)) };
}

fn k_strata_kernel_definitions_template_refer_4c76fdfb_u_k74eb95a7__nm_init() -> Arc<String> {
return Arc::new(String::from(", which the tenant does not define"));
}

pub fn k_strata_kernel_definitions_template_refer_4c76fdfb_u_k74eb95a7() -> Arc<String> { __nm_konst(2745215008158244665u64, "k_strata_kernel_definitions_template_refer_4c76fdfb_u_k74eb95a7", k_strata_kernel_definitions_template_refer_4c76fdfb_u_k74eb95a7__nm_init) }

fn k_strata_kernel_definitions_template_refer_4c76fdfb_u_kb15d27e6__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_definitions_template_refer_4c76fdfb_u_kb15d27e6() -> Tstd_Option_ac72a09a { __nm_konst(17272093826472298802u64, "k_strata_kernel_definitions_template_refer_4c76fdfb_u_kb15d27e6", k_strata_kernel_definitions_template_refer_4c76fdfb_u_kb15d27e6__nm_init) }

fn k_strata_kernel_definitions_template_refer_4c76fdfb_u_keec721f3__nm_init() -> Arc<String> {
return Arc::new(String::from("names template "));
}

pub fn k_strata_kernel_definitions_template_refer_4c76fdfb_u_keec721f3() -> Arc<String> { __nm_konst(9058098656237079203u64, "k_strata_kernel_definitions_template_refer_4c76fdfb_u_keec721f3", k_strata_kernel_definitions_template_refer_4c76fdfb_u_keec721f3__nm_init) }

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstd_Set_a4e5261e, mut a2: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut v_0: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut r_1: Arc<Vec<Tstrata_types_TriggerDef>> = Arc::new(Vec::new());
let mut x_2: Arc<Vec<Tstrata_types_TriggerDef>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Big = Big::default();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Big = Big::default();
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut r_15: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_16: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_18: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_19: u64 = 0u64;
let mut t_20: u64 = 0u64;
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut x_24: Arc<String> = Arc::new(String::new());
let mut v_25: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_26: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut r_27: u8 = 0u8;
let mut x_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut r_34: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_35: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_36: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_38: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_39: Tstd_Tuple2_bec4c5af = Tstd_Tuple2_bec4c5af::__nm_zero();
let mut t_40: u8 = 0u8;
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut r_44: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_45: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_46: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_47: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_48: Tstd_Tuple2_bec4c5af = Tstd_Tuple2_bec4c5af::__nm_zero();
let mut t_49: u8 = 0u8;
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut r_53: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_54: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_55: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<dyn Fn(Tstrata_types_WorkflowDef) -> u8> = (Arc::new(|_p0: Tstrata_types_WorkflowDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowDef) -> u8>);
let mut t_65: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut x_66: u8 = 0u8;
let mut t_67: u8 = 0u8;
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut r_74: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_75: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_76: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_78: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_79: Tstd_Tuple2_bec4c5af = Tstd_Tuple2_bec4c5af::__nm_zero();
let mut t_80: u8 = 0u8;
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut r_84: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_85: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_86: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut v_87: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_88: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut v_89: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_90: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut v_91: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_92: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut v_93: Tstrata_types_ScheduleId = Tstrata_types_ScheduleId::__nm_zero();
let mut t_94: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut v_95: Arc<String> = Arc::new(String::new());
let mut t_96: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut v_97: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut t_98: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut r_99: Tstd_Tuple2_4f77ba47 = Tstd_Tuple2_4f77ba47::__nm_zero();
let mut x_100: Tstd_Tuple2_4f77ba47 = Tstd_Tuple2_4f77ba47::__nm_zero();
let mut v_101: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_104: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut r_105: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_10.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_1 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k433e78a7();
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
v_0 = __f0.clone();
r_1 = k_std_map_values_bef05adb(v_0);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
t_3 = k_strata_kernel_limits_MAX_TRIGGERS_2a438558(0u8);
t_4 = __nm_bofu((((x_2.len() as u64)) as u128));
t_5 = __nm_blt(t_3, t_4);
if (t_5) != 0 {
t_6 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k1cf9657a();
t_7 = __nm_bofu((((x_2.len() as u64)) as u128));
t_8 = __nm_bdec(t_7);
t_9 = __nm_cat(t_6, &*{t_8});
t_10 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k799819b1();
t_11 = __nm_cat(t_9, &*{t_10});
t_12 = k_strata_kernel_limits_MAX_TRIGGERS_2a438558(0u8);
t_13 = __nm_bdec(t_12);
t_14 = __nm_cat(t_11, &*{t_13});
r_15 = { let mut __t = a2; let __v = t_14; __nm_push("strata.kernel.definitions.trigger_problems", &mut __t, __v); __t };
} else {
r_15 = a2;
}
x_16 = r_15;
t_17 = x_16;
t_19 = 0u64;
t_20 = (x_2.len() as u64);
'l_L_21: loop {
__nm_tick("strata.kernel.definitions.trigger_problems");
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
t_18 = x_2[__nm_ix(t_19)].clone();
t_22 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u_kfe927621();
t_23 = t_18.f_0.f_0;
x_24 = __nm_cat(t_22, &*{t_23});
{ let __nm_s = a0.f_11.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_27 = 0u8;
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_25 = __f0.clone();
t_26 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
r_27 = k_std_map_has_c4ce051a_u(t_26, v_25, t_18.f_3.clone());
}
_ => {
__nm_trap();
}
}
}
x_28 = r_27;
t_29 = ((x_28) ^ (1u8));
if (t_29) != 0 {
t_30 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k2fc47815();
t_31 = __nm_cat(x_24.clone(), &*{t_30});
t_32 = t_18.f_3.f_0;
t_33 = __nm_cat(t_31, &*{t_32});
r_34 = { let mut __t = t_17; let __v = t_33; __nm_push("strata.kernel.definitions.trigger_problems", &mut __t, __v); __t };
} else {
r_34 = t_17;
}
x_35 = r_34;
x_36 = k_strata_kernel_definitions_event_referenc_a2a1bcfd_u(a0.clone(), t_18.f_1.clone(), x_24.clone(), x_35);
{ let __nm_s = t_18.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_TriggerEvent::C0(__f0) => {
v_37 = __f0.clone();
t_38 = k_std_map_empty_709d5aea();
x_39 = k_strata_kernel_definitions_object_fields_e3479ef6_u(a0.clone(), v_37.clone(), t_38);
t_40 = ((x_39.f_1) ^ (1u8));
if (t_40) != 0 {
t_41 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k683c48f4();
t_42 = __nm_cat(x_24.clone(), &*{t_41});
t_43 = __nm_cat(t_42, &*{v_37.f_0});
r_44 = { let mut __t = x_36; let __v = t_43; __nm_push("strata.kernel.definitions.trigger_problems", &mut __t, __v); __t };
} else {
r_44 = x_36;
}
r_99 = Tstd_Tuple2_4f77ba47 { f_0: x_39.f_0, f_1: r_44 };
}
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
t_47 = k_std_map_empty_709d5aea();
x_48 = k_strata_kernel_definitions_object_fields_e3479ef6_u(a0.clone(), v_45.clone(), t_47);
t_49 = ((x_48.f_1.clone()) ^ (1u8));
if (t_49) != 0 {
t_50 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k683c48f4();
t_51 = __nm_cat(x_24.clone(), &*{t_50});
t_52 = __nm_cat(t_51, &*{v_45.f_0.clone()});
r_53 = { let mut __t = x_36; let __v = t_52; __nm_push("strata.kernel.definitions.trigger_problems", &mut __t, __v); __t };
} else {
r_53 = x_36;
}
x_54 = r_53;
if (x_48.f_1) != 0 {
{ let __nm_s = v_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_75 = x_54;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_55 = __f0;
t_64 = { let __c0 = v_45.clone(); let __c1 = v_55.clone(); (Arc::new(move |_a0: Tstrata_types_WorkflowDef| -> u8 { k_strata_kernel_definitions_trigger_proble_a04cafc6_u_l_56(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowDef) -> u8>) };
t_65 = k_std_map_values_c92b1204(a0.f_7.clone());
x_66 = k_std_array_any_9f370724_u(t_64, t_65);
t_67 = ((x_66) ^ (1u8));
if (t_67) != 0 {
t_68 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u_ka218cac2();
t_69 = __nm_cat(x_24.clone(), &*{t_68});
t_70 = __nm_cat(t_69, &*{v_45.f_0});
t_71 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k9888720a();
t_72 = __nm_cat(t_70, &*{t_71});
t_73 = __nm_cat(t_72, &*{v_55});
r_74 = { let mut __t = x_54; let __v = t_73; __nm_push("strata.kernel.definitions.trigger_problems", &mut __t, __v); __t };
} else {
r_74 = x_54;
}
r_75 = r_74;
}
_ => {
__nm_trap();
}
}
}
r_76 = r_75;
} else {
r_76 = x_54;
}
r_99 = Tstd_Tuple2_4f77ba47 { f_0: x_48.f_0, f_1: r_76 };
}
__nm_Tstrata_types_TriggerEvent::C2(__f0) => {
v_77 = __f0.clone();
t_78 = k_std_map_empty_709d5aea();
x_79 = k_strata_kernel_definitions_object_fields_e3479ef6_u(a0.clone(), v_77.clone(), t_78);
t_80 = ((x_79.f_1) ^ (1u8));
if (t_80) != 0 {
t_81 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k683c48f4();
t_82 = __nm_cat(x_24.clone(), &*{t_81});
t_83 = __nm_cat(t_82, &*{v_77.f_0});
r_84 = { let mut __t = x_36; let __v = t_83; __nm_push("strata.kernel.definitions.trigger_problems", &mut __t, __v); __t };
} else {
r_84 = x_36;
}
r_99 = Tstd_Tuple2_4f77ba47 { f_0: x_79.f_0, f_1: r_84 };
}
__nm_Tstrata_types_TriggerEvent::C3(__f0) => {
v_85 = __f0.clone();
t_86 = k_std_map_empty_709d5aea();
r_99 = Tstd_Tuple2_4f77ba47 { f_0: t_86, f_1: x_36 };
}
__nm_Tstrata_types_TriggerEvent::C4(__f0) => {
v_87 = __f0.clone();
t_88 = k_std_map_empty_709d5aea();
r_99 = Tstd_Tuple2_4f77ba47 { f_0: t_88, f_1: x_36 };
}
__nm_Tstrata_types_TriggerEvent::C5(__f0) => {
v_89 = __f0.clone();
t_90 = k_std_map_empty_709d5aea();
r_99 = Tstd_Tuple2_4f77ba47 { f_0: t_90, f_1: x_36 };
}
__nm_Tstrata_types_TriggerEvent::C6(__f0) => {
v_91 = __f0.clone();
t_92 = k_std_map_empty_709d5aea();
r_99 = Tstd_Tuple2_4f77ba47 { f_0: t_92, f_1: x_36 };
}
__nm_Tstrata_types_TriggerEvent::C7(__f0) => {
v_93 = __f0.clone();
t_94 = k_std_map_empty_709d5aea();
r_99 = Tstd_Tuple2_4f77ba47 { f_0: t_94, f_1: x_36 };
}
__nm_Tstrata_types_TriggerEvent::C8(__f0) => {
v_95 = __f0.clone();
t_96 = k_std_map_empty_709d5aea();
r_99 = Tstd_Tuple2_4f77ba47 { f_0: t_96, f_1: x_36 };
}
__nm_Tstrata_types_TriggerEvent::C9(__f0) => {
v_97 = __f0.clone();
t_98 = k_std_map_empty_709d5aea();
r_99 = Tstd_Tuple2_4f77ba47 { f_0: t_98, f_1: x_36 };
}
_ => {
__nm_trap();
}
}
}
x_100 = r_99;
{ let __nm_s = t_18.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_105 = x_100.f_1;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_101 = __f0;
t_102 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u_ke9d8732a();
t_103 = k_strata_kernel_definitions_event_params_5bae2f93(t_18.f_1);
t_104 = Tstrata_kernel_expr_TypeEnv { f_0: x_100.f_0, f_1: t_103, f_2: a1.clone(), f_3: a0.f_1.clone() };
r_105 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_100.f_1, x_24, t_102, v_101, t_104, 1u8);
}
_ => {
__nm_trap();
}
}
}
t_17 = r_105;
t_19 = (t_19).wrapping_add(1u64);
}
return t_17;
}

fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k1cf9657a__nm_init() -> Arc<String> {
return Arc::new(String::from("limit: "));
}

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k1cf9657a() -> Arc<String> { __nm_konst(6148273751558617208u64, "k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k1cf9657a", k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k1cf9657a__nm_init) }

fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k2fc47815__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown automation "));
}

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k2fc47815() -> Arc<String> { __nm_konst(6261680943466747733u64, "k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k2fc47815", k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k2fc47815__nm_init) }

fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k433e78a7__nm_init() -> Arc<Vec<Tstrata_types_TriggerDef>> {
return Arc::new(Vec::<Tstrata_types_TriggerDef>::new());
}

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k433e78a7() -> Arc<Vec<Tstrata_types_TriggerDef>> { __nm_konst(8948570338557384578u64, "k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k433e78a7", k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k433e78a7__nm_init) }

fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k683c48f4__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown object type "));
}

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k683c48f4() -> Arc<String> { __nm_konst(7690330087751584671u64, "k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k683c48f4", k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k683c48f4__nm_init) }

fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k799819b1__nm_init() -> Arc<String> {
return Arc::new(String::from(" triggers is more than the maximum of "));
}

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k799819b1() -> Arc<String> { __nm_konst(5756455355135306059u64, "k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k799819b1", k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k799819b1__nm_init) }

fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k9888720a__nm_init() -> Arc<String> {
return Arc::new(String::from(" has a transition "));
}

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k9888720a() -> Arc<String> { __nm_konst(12918431517910661825u64, "k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k9888720a", k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k9888720a__nm_init) }

fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_ka218cac2__nm_init() -> Arc<String> {
return Arc::new(String::from(": no workflow of "));
}

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_ka218cac2() -> Arc<String> { __nm_konst(1449623982611749368u64, "k_strata_kernel_definitions_trigger_proble_a04cafc6_u_ka218cac2", k_strata_kernel_definitions_trigger_proble_a04cafc6_u_ka218cac2__nm_init) }

fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_ke9d8732a__nm_init() -> Arc<String> {
return Arc::new(String::from("condition"));
}

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_ke9d8732a() -> Arc<String> { __nm_konst(3524217257283224607u64, "k_strata_kernel_definitions_trigger_proble_a04cafc6_u_ke9d8732a", k_strata_kernel_definitions_trigger_proble_a04cafc6_u_ke9d8732a__nm_init) }

fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_kfe927621__nm_init() -> Arc<String> {
return Arc::new(String::from("trigger "));
}

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_kfe927621() -> Arc<String> { __nm_konst(4244592937762164920u64, "k_strata_kernel_definitions_trigger_proble_a04cafc6_u_kfe927621", k_strata_kernel_definitions_trigger_proble_a04cafc6_u_kfe927621__nm_init) }

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_l_56(mut cp_57: Tstrata_types_ObjectTypeId, mut cp_61: Arc<String>, mut a0: Tstrata_types_WorkflowDef) -> u8 {
let mut t_58: u8 = 0u8;
let mut t_62: Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8> = (Arc::new(|_p0: Tstrata_types_WorkflowTransition| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8>);
let mut t_63: u8 = 0u8;
t_58 = k_strata_types_ObjectTypeId_eq_ee014195_u(a0.f_1, cp_57);
t_62 = { let __c0 = cp_61; (Arc::new(move |_a0: Tstrata_types_WorkflowTransition| -> u8 { k_strata_kernel_definitions_trigger_proble_a04cafc6_u_l_59(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8>) };
t_63 = k_std_array_any_72c0b847_u(t_62, a0.f_4);
return ((t_58) & (t_63));
}

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_l_59(mut cp_60: Arc<String>, mut a0: Tstrata_types_WorkflowTransition) -> u8 {
return __nm_seq(&*{a0.f_0}, &*{cp_60});
}

pub fn k_strata_kernel_definitions_unique_problem_c2f2131d_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Tstrata_types_UniqueDef>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut x_10: Arc<String> = Arc::new(String::new());
let mut x_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut r_24: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_25: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_26: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_27: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_28: u64 = 0u64;
let mut t_29: u64 = 0u64;
let mut t_31: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_32: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut v_36: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_38: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_39: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_40: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_41: u64 = 0u64;
let mut v_42: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_43: u8 = 0u8;
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut r_49: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_50: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_51: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_52: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_53: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_54: Big = Big::default();
let mut t_55: u8 = 0u8;
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut r_58: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_59: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: u8 = 0u8;
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut r_65: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_definitions_uniques_78652d1e(a0.clone());
t_1 = a1;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.definitions.unique_problems");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
t_6 = a0.f_0.f_0.clone();
t_7 = k_strata_kernel_definitions_unique_problem_c2f2131d_u_k0579eaec();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = t_2.f_0.f_0;
x_10 = __nm_cat(t_8, &*{t_9});
x_11 = __nm_bofu((((t_2.f_1.len() as u64)) as u128));
t_12 = k_strata_kernel_limits_MIN_UNIQUE_FIELDS_6545d3e7(0u8);
t_13 = __nm_ble(t_12, x_11.clone());
t_14 = k_strata_kernel_limits_MAX_UNIQUE_FIELDS_52abc6d1(0u8);
t_15 = __nm_ble(x_11.clone(), t_14);
t_16 = ((t_13) & (t_15));
t_17 = ((t_16) ^ (1u8));
if (t_17) != 0 {
t_18 = k_strata_kernel_definitions_unique_problem_c2f2131d_u_kefe51f9d();
t_19 = __nm_cat(x_10.clone(), &*{t_18});
t_20 = __nm_bdec(x_11.clone());
t_21 = __nm_cat(t_19, &*{t_20});
t_22 = k_strata_kernel_definitions_unique_problem_c2f2131d_u_kb3b74fa4();
t_23 = __nm_cat(t_21, &*{t_22});
r_24 = { let mut __t = t_1; let __v = t_23; __nm_push("strata.kernel.definitions.unique_problems", &mut __t, __v); __t };
} else {
r_24 = t_1;
}
x_25 = r_24;
t_26 = x_25;
t_28 = 0u64;
t_29 = (t_2.f_1.len() as u64);
'l_L_30: loop {
__nm_tick("strata.kernel.definitions.unique_problems");
if ((((t_28) >= (t_29)) as u8)) != 0 {
break 'l_L_30;
} else {
}
t_27 = t_2.f_1[__nm_ix(t_28)].clone();
t_31 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_32 = k_std_map_get_57f6cd71_u(t_31, a0.f_2.clone(), t_27.clone());
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_33 = k_strata_kernel_definitions_unique_problem_c2f2131d_u_k065e0aa7();
t_34 = __nm_cat(x_10.clone(), &*{t_33});
t_35 = __nm_cat(t_34, &*{t_27.f_0});
r_50 = { let mut __t = t_26; let __v = t_35; __nm_push("strata.kernel.definitions.unique_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_36 = __f0;
{ let __nm_s = v_36.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_43 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_43 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_43 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_43 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_37 = __f0;
v_38 = __f1;
r_43 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_39 = __f0;
r_43 = 1u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_40 = __f0;
v_41 = __f1;
v_42 = __f2;
r_43 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_43 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_43) != 0 {
t_44 = k_strata_kernel_definitions_unique_problem_c2f2131d_u_k2222b963();
t_45 = __nm_cat(x_10.clone(), &*{t_44});
t_46 = __nm_cat(t_45, &*{t_27.f_0});
t_47 = k_strata_kernel_definitions_unique_problem_c2f2131d_u_k9a340d30();
t_48 = __nm_cat(t_46, &*{t_47});
r_49 = { let mut __t = t_26; let __v = t_48; __nm_push("strata.kernel.definitions.unique_problems", &mut __t, __v); __t };
} else {
r_49 = t_26;
}
r_50 = r_49;
}
_ => {
__nm_trap();
}
}
}
t_26 = r_50;
t_28 = (t_28).wrapping_add(1u64);
}
x_51 = t_26;
t_52 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_53 = k_std_set_of_array_9490bc44_u(t_52, t_2.f_1);
t_54 = k_std_set_size_ba4be943(t_53);
t_55 = __nm_blt(t_54, x_11);
if (t_55) != 0 {
t_56 = k_strata_kernel_definitions_unique_problem_c2f2131d_u_ka0cb5722();
t_57 = __nm_cat(x_10.clone(), &*{t_56});
r_58 = { let mut __t = x_51; let __v = t_57; __nm_push("strata.kernel.definitions.unique_problems", &mut __t, __v); __t };
} else {
r_58 = x_51;
}
x_59 = r_58;
t_60 = k_std_str_trim_f3b21b62(t_2.f_2);
t_61 = k_strata_kernel_definitions_unique_problem_c2f2131d_u_k41e0b59d();
t_62 = __nm_seq(&*{t_60}, &*{t_61});
if (t_62) != 0 {
t_63 = k_strata_kernel_definitions_unique_problem_c2f2131d_u_k630228ea();
t_64 = __nm_cat(x_10, &*{t_63});
r_65 = { let mut __t = x_59; let __v = t_64; __nm_push("strata.kernel.definitions.unique_problems", &mut __t, __v); __t };
} else {
r_65 = x_59;
}
t_1 = r_65;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k0579eaec__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k0579eaec() -> Arc<String> { __nm_konst(7895034072091270357u64, "k_strata_kernel_definitions_unique_problem_c2f2131d_u_k0579eaec", k_strata_kernel_definitions_unique_problem_c2f2131d_u_k0579eaec__nm_init) }

fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k065e0aa7__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown field "));
}

pub fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k065e0aa7() -> Arc<String> { __nm_konst(16164536779168119982u64, "k_strata_kernel_definitions_unique_problem_c2f2131d_u_k065e0aa7", k_strata_kernel_definitions_unique_problem_c2f2131d_u_k065e0aa7__nm_init) }

fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k2222b963__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k2222b963() -> Arc<String> { __nm_konst(16056818328040479008u64, "k_strata_kernel_definitions_unique_problem_c2f2131d_u_k2222b963", k_strata_kernel_definitions_unique_problem_c2f2131d_u_k2222b963__nm_init) }

fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k41e0b59d__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k41e0b59d() -> Arc<String> { __nm_konst(16894410778801896374u64, "k_strata_kernel_definitions_unique_problem_c2f2131d_u_k41e0b59d", k_strata_kernel_definitions_unique_problem_c2f2131d_u_k41e0b59d__nm_init) }

fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k630228ea__nm_init() -> Arc<String> {
return Arc::new(String::from(": a unique constraint needs a message"));
}

pub fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k630228ea() -> Arc<String> { __nm_konst(5115434507424549208u64, "k_strata_kernel_definitions_unique_problem_c2f2131d_u_k630228ea", k_strata_kernel_definitions_unique_problem_c2f2131d_u_k630228ea__nm_init) }

fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k9a340d30__nm_init() -> Arc<String> {
return Arc::new(String::from(" is a list field"));
}

pub fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k9a340d30() -> Arc<String> { __nm_konst(10548600532509674734u64, "k_strata_kernel_definitions_unique_problem_c2f2131d_u_k9a340d30", k_strata_kernel_definitions_unique_problem_c2f2131d_u_k9a340d30__nm_init) }

fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_ka0cb5722__nm_init() -> Arc<String> {
return Arc::new(String::from(": names a field twice"));
}

pub fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_ka0cb5722() -> Arc<String> { __nm_konst(2322414244284064152u64, "k_strata_kernel_definitions_unique_problem_c2f2131d_u_ka0cb5722", k_strata_kernel_definitions_unique_problem_c2f2131d_u_ka0cb5722__nm_init) }

fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_kb3b74fa4__nm_init() -> Arc<String> {
return Arc::new(String::from(" fields, not two to four"));
}

pub fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_kb3b74fa4() -> Arc<String> { __nm_konst(16179000659951808013u64, "k_strata_kernel_definitions_unique_problem_c2f2131d_u_kb3b74fa4", k_strata_kernel_definitions_unique_problem_c2f2131d_u_kb3b74fa4__nm_init) }

fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_kefe51f9d__nm_init() -> Arc<String> {
return Arc::new(String::from(": a unique constraint names "));
}

pub fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_kefe51f9d() -> Arc<String> { __nm_konst(11699613501235737463u64, "k_strata_kernel_definitions_unique_problem_c2f2131d_u_kefe51f9d", k_strata_kernel_definitions_unique_problem_c2f2131d_u_kefe51f9d__nm_init) }

pub fn k_strata_kernel_definitions_written_proble_038c54d6_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstd_Map_43abfc77, mut a4: Tstrata_kernel_expr_TypeEnv, mut a5: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut v_5: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_6: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_8: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_13: u8 = 0u8;
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut r_18: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut r_20: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_72d7be2b_u(t_0, a0.f_1, a2.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_2 = k_strata_kernel_definitions_written_proble_038c54d6_u_k3934271d();
t_3 = __nm_cat(t_2, &*{a2.f_0});
t_4 = __nm_cat(a1, &*{t_3});
r_20 = { let mut __t = a5; let __v = t_4; __nm_push("strata.kernel.definitions.written_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_5 = __f0;
t_6 = k_std_map_entries_72a575c4(a3);
t_7 = a5;
t_9 = 0u64;
t_10 = (t_6.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.definitions.written_problems");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_6[__nm_ix(t_9)].clone();
t_12 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_13 = k_std_map_has_e02d1ba1_u(t_12, v_5.f_2.clone(), t_8.f_0.clone());
if (t_13) != 0 {
r_18 = t_7;
} else {
t_14 = k_strata_kernel_definitions_written_proble_038c54d6_u_k7dba5c3c();
t_15 = t_8.f_0.f_0.clone();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = __nm_cat(a1.clone(), &*{t_16});
r_18 = { let mut __t = t_7; let __v = t_17; __nm_push("strata.kernel.definitions.written_problems", &mut __t, __v); __t };
}
t_19 = t_8.f_0.f_0;
t_7 = k_strata_kernel_definitions_check_expr_f11bd369_u(r_18, a1.clone(), t_19, t_8.f_1, a4.clone(), 0u8);
t_9 = (t_9).wrapping_add(1u64);
}
r_20 = t_7;
}
_ => {
__nm_trap();
}
}
}
return r_20;
}

fn k_strata_kernel_definitions_written_proble_038c54d6_u_k3934271d__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown object type "));
}

pub fn k_strata_kernel_definitions_written_proble_038c54d6_u_k3934271d() -> Arc<String> { __nm_konst(14333459519102597443u64, "k_strata_kernel_definitions_written_proble_038c54d6_u_k3934271d", k_strata_kernel_definitions_written_proble_038c54d6_u_k3934271d__nm_init) }

fn k_strata_kernel_definitions_written_proble_038c54d6_u_k7dba5c3c__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown field "));
}

pub fn k_strata_kernel_definitions_written_proble_038c54d6_u_k7dba5c3c() -> Arc<String> { __nm_konst(15254308552913768641u64, "k_strata_kernel_definitions_written_proble_038c54d6_u_k7dba5c3c", k_strata_kernel_definitions_written_proble_038c54d6_u_k7dba5c3c__nm_init) }

pub fn k_strata_kernel_dependencies_ChangeClass_e_2838fd95_u(mut a0: Tstrata_kernel_dependencies_ChangeClass, mut a1: Tstrata_kernel_dependencies_ChangeClass) -> u8 {
let mut r_0: Big = Big::default();
let mut x_1: Big = Big::default();
let mut r_2: Big = Big::default();
let mut x_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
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
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_ChangeClass::C0 => {
r_5 = 1u8;
}
__nm_Tstrata_kernel_dependencies_ChangeClass::C1 => {
r_5 = 1u8;
}
__nm_Tstrata_kernel_dependencies_ChangeClass::C2 => {
r_5 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_6 = r_5;
} else {
r_6 = 0u8;
}
return r_6;
}

pub fn k_strata_kernel_dependencies_impact_d8f7b008_u(mut a0: Tstrata_types_SchemaChange, mut a1: Tstrata_types_TenantSchema) -> Tstd_Set_af8caed9 {
let mut x_0: Tstrata_kernel_dependencies_DependencyGraph = Tstrata_kernel_dependencies_DependencyGraph::__nm_zero();
let mut t_1: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
x_0 = k_strata_kernel_dependencies_DependencyGra_2f45dfad(a1.clone());
t_1 = k_strata_kernel_dependencies_footprint_f71459f1_u(a0, a1);
return k_strata_kernel_dependencies_impact_betwee_82a95028_u(t_1, x_0.clone(), x_0.clone());
}

pub fn k_strata_kernel_duties_SEPARATIONS_DEFINE_9cff49a5(mut a0: u8) -> Arc<String> {
return k_strata_kernel_duties_SEPARATIONS_DEFINE_9cff49a5_k7f142ca2();
}

fn k_strata_kernel_duties_SEPARATIONS_DEFINE_9cff49a5_k7f142ca2__nm_init() -> Arc<String> {
return Arc::new(String::from("separations-define"));
}

pub fn k_strata_kernel_duties_SEPARATIONS_DEFINE_9cff49a5_k7f142ca2() -> Arc<String> { __nm_konst(1673739023410360976u64, "k_strata_kernel_duties_SEPARATIONS_DEFINE_9cff49a5_k7f142ca2", k_strata_kernel_duties_SEPARATIONS_DEFINE_9cff49a5_k7f142ca2__nm_init) }

pub fn k_strata_kernel_duties_is_separation_chang_11fa8cec(mut a0: Tstrata_types_SchemaChange) -> u8 {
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
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_75 = __f0;
v_76 = __f1;
v_77 = __f2;
v_78 = __f3;
r_92 = 0u8;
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
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_91 = __f0;
r_92 = 1u8;
}
_ => {
__nm_trap();
}
}
}
return r_92;
}

pub fn k_strata_kernel_evolution_PinBook_is_pinne_251ff849_u(mut a0: Tstrata_kernel_evolution_PinBook, mut a1: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
t_0 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
return k_std_map_has_0415908f_u(t_0, a0.f_1, a1);
}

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
let mut t_4: Tstrata_types_Result_7a93bc8b = Tstrata_types_Result_7a93bc8b::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_7: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut v_10: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_11: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_12: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_13: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_14: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut v_20: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_21: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut v_25: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: u8 = 0u8;
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut r_33: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_34: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_35: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_36: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_37: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_38: Arc<String> = Arc::new(String::new());
let mut r_39: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_40: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_41: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_42: Arc<String> = Arc::new(String::new());
let mut r_43: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
t_4 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(cp_3.clone());
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
v_5 = __f0;
t_6 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_7 = k_std_map_get_72d7be2b_u(t_6, cp_2.f_3, v_5.clone());
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_8 = k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k5c0af857();
t_9 = __nm_cat(t_8, &*{cp_3});
r_40 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_9)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_10 = __f0;
t_11 = k_strata_kernel_model_FieldId_new_e8fb91f0(a0.clone());
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_12 = __f0;
t_13 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_14 = k_std_map_get_57f6cd71_u(t_13, v_10.f_2, v_12);
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_15 = k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_ke71ea542();
t_16 = __nm_cat(t_15, &*{a0});
t_17 = k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_kb8b2e429();
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = __nm_cat(t_18, &*{cp_3});
r_36 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_19)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_20 = __f0;
t_21 = k_strata_kernel_types_FieldType_ref_target_01044950(v_20.f_2);
{ let __nm_s = t_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
t_22 = k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k43a26a39();
t_23 = __nm_cat(a0, &*{t_22});
t_24 = __nm_cat(t_23, &*{cp_3});
r_35 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_24)) };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_25 = __f0;
if (v_25.f_2) != 0 {
t_26 = k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k43a26a39();
t_27 = __nm_cat(a0, &*{t_26});
t_28 = __nm_cat(t_27, &*{cp_3});
r_34 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_28)) };
} else {
t_29 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_25.f_0, v_5);
if (t_29) != 0 {
r_33 = k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k4c5e2285();
} else {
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
let mut t_0: Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5281cd8e>> = (Arc::new(|_p0: Tstd_Option_ac72a09a| -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5281cd8e> { __nm_trap() }) as Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5281cd8e>>);
let mut t_1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Result_6525f067 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067>);
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067>>);
let mut t_3: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_4: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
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
let mut t_4: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_5: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_7: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut v_10: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_11: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut r_12: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_13: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_14: Arc<String> = Arc::new(String::new());
let mut r_15: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_16: Arc<String> = Arc::new(String::new());
let mut t_17: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_18: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_19: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_20: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_21: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_22: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut v_25: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_26: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut r_27: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_28: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_29: Arc<String> = Arc::new(String::new());
let mut r_30: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_31: Arc<String> = Arc::new(String::new());
let mut r_32: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut r_33: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
{ let __nm_s = cp_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_4 = k_strata_kernel_model_FieldId_new_e8fb91f0(a0.clone());
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_5 = __f0;
t_6 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_7 = k_std_map_get_57f6cd71_u(t_6, cp_2.f_0, v_5);
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_8 = k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_k80199d0a();
t_9 = __nm_cat(t_8, &*{a0});
r_12 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_9)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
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
v_16 = __f0;
t_17 = k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u(cp_2, v_16);
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_18 = __f0;
t_19 = k_strata_kernel_model_FieldId_new_e8fb91f0(a0.clone());
{ let __nm_s = t_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_20 = __f0;
t_21 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_22 = k_std_map_get_57f6cd71_u(t_21, v_18.f_2, v_20);
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_23 = k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_k80199d0a();
t_24 = __nm_cat(t_23, &*{a0});
r_27 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_24)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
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
let mut t_2: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut v_4: Arc<String> = Arc::new(String::new());
let mut r_5: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
t_2 = k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u(cp_1, a0);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_3 = __f0;
r_5 = k_strata_kernel_expr_TypeEnv_follow_98027282_k420db05e();
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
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
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
return k_std_set_has_d3ea80de_u(t_2, cp_1.f_1, a0);
}

pub fn k_strata_kernel_expr_TypeEnv_has_role_2dc6deae(mut a0: Tstrata_kernel_expr_TypeEnv) -> Arc<dyn Fn(Arc<String>) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_expr_TypeEnv_has_role_2dc6deae_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
}

pub fn k_strata_kernel_expr_TypeEnv_has_role_2dc6deae_l_0(mut cp_1: Tstrata_kernel_expr_TypeEnv, mut a0: Arc<String>) -> u8 {
let mut t_4: Arc<dyn Fn(Tstrata_types_RoleId) -> u8> = (Arc::new(|_p0: Tstrata_types_RoleId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>);
let mut t_5: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
t_4 = { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_RoleId| -> u8 { k_strata_kernel_expr_TypeEnv_has_role_2dc6deae_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>) };
t_5 = k_std_set_elements_7ed4fff1(cp_1.f_2);
return k_std_array_any_223d1bcd_u(t_4, t_5);
}

pub fn k_strata_kernel_expr_TypeEnv_has_role_2dc6deae_l_2(mut cp_3: Arc<String>, mut a0: Tstrata_types_RoleId) -> u8 {
return __nm_seq(&*{a0.f_0}, &*{cp_3});
}

pub fn k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u(mut a0: Tstrata_kernel_expr_TypeEnv, mut a1: Arc<String>) -> Tstrata_types_Result_e536e12a {
let mut t_0: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_1: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut v_6: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut x_7: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut x_8: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut v_11: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_15: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut v_19: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut r_20: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut r_21: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut r_22: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut r_23: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_24: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_25: Arc<String> = Arc::new(String::new());
let mut r_26: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
t_0 = k_strata_kernel_model_FieldId_new_e8fb91f0(a1.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_1 = __f0;
t_2 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_3 = k_std_map_get_57f6cd71_u(t_2, a0.f_0, v_1);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_4 = k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_kc3fe891e();
t_5 = __nm_cat(t_4, &*{a1});
r_23 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_5)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_6 = __f0;
x_7 = v_6.f_2;
x_8 = k_strata_kernel_types_FieldType_ref_target_01044950(x_7);
{ let __nm_s = x_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
t_9 = k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_k9c5fb38e();
t_10 = __nm_cat(a1, &*{t_9});
r_22 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_10)) };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_11 = __f0;
if (v_11.f_2) != 0 {
t_12 = k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_k9c5fb38e();
t_13 = __nm_cat(a1, &*{t_12});
r_21 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_13)) };
} else {
t_14 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_15 = k_std_map_get_72d7be2b_u(t_14, a0.f_3, v_11.f_0.clone());
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_16 = k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_k2f123c71();
t_17 = v_11.f_0.f_0;
t_18 = __nm_cat(t_16, &*{t_17});
r_20 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_18)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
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
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_4: u64 = 0u64;
let mut v_5: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_6: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_6 = k_strata_kernel_expr_shape_of_type_4894fda3_kccb4b47a();
}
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
v_0 = __f0;
v_1 = __f1;
r_6 = k_strata_kernel_expr_shape_of_type_4894fda3_k50666b8a();
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_2 = __f0;
r_6 = k_strata_kernel_expr_shape_of_type_4894fda3_kc29c95af();
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_3 = __f0;
v_4 = __f1;
v_5 = __f2;
r_6 = k_strata_kernel_expr_shape_of_type_4894fda3_kccb4b47a();
}
__nm_Tstrata_types_FieldType::C7 => {
r_6 = k_strata_kernel_expr_shape_of_type_4894fda3_kccb4b47a();
}
_ => {
__nm_trap();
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

pub fn k_strata_kernel_holds_is_hold_change_cdab3f1e(mut a0: Tstrata_types_SchemaChange) -> u8 {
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
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_75 = __f0;
v_76 = __f1;
v_77 = __f2;
v_78 = __f3;
r_92 = 0u8;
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
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_89 = __f0;
r_92 = 1u8;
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

pub fn k_strata_kernel_ledger_account_limit_3c970318_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_LedgerOwner, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<String>) -> Tstd_Option_93418ad5 {
let mut v_0: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut v_1: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_2: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut t_3: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut t_4: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: u8 = 0u8;
let mut r_9: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut v_10: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut r_11: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut r_12: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut r_13: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
{ let __nm_s = a0.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7f437f1b::C0 => {
r_13 = k_strata_kernel_ledger_account_limit_3c970318_u_k72744094();
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
v_0 = __f0;
{ let __nm_s = v_0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_12 = k_strata_kernel_ledger_account_limit_3c970318_u_k72744094();
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_1 = __f0;
t_2 = k_strata_kernel_ledger_account_limit_3c970318_u_k72744094();
t_3 = t_2;
t_5 = 0u64;
t_6 = (v_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.ledger.account_limit");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = v_1[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
t_8 = k_strata_kernel_ledger_is_account_limit_446384ee_u(t_4.clone(), a1.clone(), a2.clone(), a3.clone());
if (t_8) != 0 {
r_9 = Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C1(t_4)) };
} else {
r_9 = k_strata_kernel_ledger_account_limit_3c970318_u_k72744094();
}
r_11 = r_9;
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
v_10 = __f0.clone();
r_11 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_11;
t_5 = (t_5).wrapping_add(1u64);
}
r_12 = t_3;
}
_ => {
__nm_trap();
}
}
}
r_13 = r_12;
}
_ => {
__nm_trap();
}
}
}
return r_13;
}

fn k_strata_kernel_ledger_account_limit_3c970318_u_k72744094__nm_init() -> Tstd_Option_93418ad5 {
return Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C0) };
}

pub fn k_strata_kernel_ledger_account_limit_3c970318_u_k72744094() -> Tstd_Option_93418ad5 { __nm_konst(6160972666052703664u64, "k_strata_kernel_ledger_account_limit_3c970318_u_k72744094", k_strata_kernel_ledger_account_limit_3c970318_u_k72744094__nm_init) }

pub fn k_strata_kernel_ledger_accounts_of_61d914fc(mut a0: Tstrata_types_TenantState) -> Arc<Vec<Tstrata_types_LedgerAccount>> {
let mut v_0: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut r_1: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7f437f1b::C0 => {
r_1 = k_strata_kernel_ledger_accounts_of_61d914fc_kd0989eba();
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
v_0 = __f0;
r_1 = k_std_map_values_0d00efc3(v_0.f_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_ledger_accounts_of_61d914fc_kd0989eba__nm_init() -> Arc<Vec<Tstrata_types_LedgerAccount>> {
return Arc::new(Vec::<Tstrata_types_LedgerAccount>::new());
}

pub fn k_strata_kernel_ledger_accounts_of_61d914fc_kd0989eba() -> Arc<Vec<Tstrata_types_LedgerAccount>> { __nm_konst(16930573674382926654u64, "k_strata_kernel_ledger_accounts_of_61d914fc_kd0989eba", k_strata_kernel_ledger_accounts_of_61d914fc_kd0989eba__nm_init) }

pub fn k_strata_kernel_ledger_check_limits_91c5303a_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>, mut a2: Arc<Vec<Tstrata_types_Check>>) -> Tstd_Tuple2_4e3a805f {
let mut t_0: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_1: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut t_2: Tstrata_types_Result_0f72eef0 = Tstrata_types_Result_0f72eef0::__nm_zero();
let mut t_3: Tstrata_types_Result_0f72eef0 = Tstrata_types_Result_0f72eef0::__nm_zero();
let mut t_4: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut v_8: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Arc<String> = Arc::new(String::new());
let mut t_11: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_14: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_17: Arc<String> = Arc::new(String::new());
let mut v_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_19: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_20: u8 = 0u8;
let mut t_21: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_22: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_23: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_24: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_26: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_27: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_30: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_31: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_32: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_33: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_34: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_35: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_36: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_37: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_38: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_39: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_40: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_41: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_42: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_43: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_44: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_45: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_46: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_47: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_48: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_49: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_50: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_51: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_52: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_53: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_54: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_55: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_56: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_57: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_58: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_59: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_60: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_61: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_62: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_63: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_64: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_65: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_66: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_67: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_68: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_69: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_70: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_71: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_72: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_73: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_74: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_75: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_76: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_77: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_78: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_79: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_80: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_81: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_82: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_83: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_84: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_85: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_86: u8 = 0u8;
let mut t_90: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_91: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut v_92: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut v_93: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_94: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_95: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut x_96: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut x_97: Arc<String> = Arc::new(String::new());
let mut t_102: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut x_103: u8 = 0u8;
let mut t_104: u8 = 0u8;
let mut t_105: Big = Big::default();
let mut t_106: Big = Big::default();
let mut t_107: u8 = 0u8;
let mut x_108: u8 = 0u8;
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Big = Big::default();
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Arc<String> = Arc::new(String::new());
let mut t_113: Arc<String> = Arc::new(String::new());
let mut x_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_117: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_118: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_119: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_120: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_121: Tstd_Tuple2_9d685bf5 = Tstd_Tuple2_9d685bf5::__nm_zero();
let mut t_127: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_128: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut x_129: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_130: Arc<String> = Arc::new(String::new());
let mut t_131: Big = Big::default();
let mut t_132: Arc<String> = Arc::new(String::new());
let mut t_133: Arc<String> = Arc::new(String::new());
let mut t_134: Arc<String> = Arc::new(String::new());
let mut t_135: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_136: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_137: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_138: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut r_139: Tstrata_types_Result_0f72eef0 = Tstrata_types_Result_0f72eef0::__nm_zero();
let mut t_140: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_141: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_142: Tstd_Tuple2_9d685bf5 = Tstd_Tuple2_9d685bf5::__nm_zero();
let mut r_143: Tstrata_types_Result_0f72eef0 = Tstrata_types_Result_0f72eef0::__nm_zero();
let mut v_144: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut x_145: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut x_146: Arc<String> = Arc::new(String::new());
let mut t_151: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut x_152: u8 = 0u8;
let mut t_153: u8 = 0u8;
let mut t_154: Big = Big::default();
let mut t_155: Big = Big::default();
let mut t_156: u8 = 0u8;
let mut x_157: u8 = 0u8;
let mut t_158: Arc<String> = Arc::new(String::new());
let mut t_159: Big = Big::default();
let mut t_160: Arc<String> = Arc::new(String::new());
let mut t_161: Arc<String> = Arc::new(String::new());
let mut t_162: Arc<String> = Arc::new(String::new());
let mut x_163: Arc<String> = Arc::new(String::new());
let mut t_164: Arc<String> = Arc::new(String::new());
let mut t_165: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_166: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_167: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_168: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_169: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_170: Tstd_Tuple2_9d685bf5 = Tstd_Tuple2_9d685bf5::__nm_zero();
let mut t_176: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_177: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut x_178: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_179: Arc<String> = Arc::new(String::new());
let mut t_180: Big = Big::default();
let mut t_181: Arc<String> = Arc::new(String::new());
let mut t_182: Arc<String> = Arc::new(String::new());
let mut t_183: Arc<String> = Arc::new(String::new());
let mut t_184: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_185: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_186: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_187: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut r_188: Tstrata_types_Result_0f72eef0 = Tstrata_types_Result_0f72eef0::__nm_zero();
let mut r_189: Tstrata_types_Result_0f72eef0 = Tstrata_types_Result_0f72eef0::__nm_zero();
let mut r_190: Tstrata_types_Result_0f72eef0 = Tstrata_types_Result_0f72eef0::__nm_zero();
let mut v_191: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_192: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_193: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_194: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_195: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_196: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_197: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_198: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_199: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_200: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut x_201: Arc<String> = Arc::new(String::new());
let mut t_202: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_203: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_204: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_205: u8 = 0u8;
let mut t_206: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut t_207: Tstd_Tuple2_9d685bf5 = Tstd_Tuple2_9d685bf5::__nm_zero();
let mut v_208: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_209: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut r_210: Tstrata_types_Result_0f72eef0 = Tstrata_types_Result_0f72eef0::__nm_zero();
let mut t_211: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_212: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_213: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_214: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_215: Tstd_Tuple2_9d685bf5 = Tstd_Tuple2_9d685bf5::__nm_zero();
let mut r_216: Tstrata_types_Result_0f72eef0 = Tstrata_types_Result_0f72eef0::__nm_zero();
let mut v_217: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut x_218: Big = Big::default();
let mut t_224: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut x_225: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_226: Big = Big::default();
let mut t_227: u8 = 0u8;
let mut t_228: Tstd_Tuple2_9d685bf5 = Tstd_Tuple2_9d685bf5::__nm_zero();
let mut t_229: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_230: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut r_231: Tstrata_types_Result_0f72eef0 = Tstrata_types_Result_0f72eef0::__nm_zero();
let mut r_232: Tstrata_types_Result_0f72eef0 = Tstrata_types_Result_0f72eef0::__nm_zero();
let mut r_233: Tstrata_types_Result_0f72eef0 = Tstrata_types_Result_0f72eef0::__nm_zero();
let mut r_234: Tstrata_types_Result_0f72eef0 = Tstrata_types_Result_0f72eef0::__nm_zero();
let mut v_235: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_236: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_237: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_238: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_239: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_240: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_241: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_242: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_243: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_244: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_245: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_246: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_247: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_248: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_249: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_250: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_251: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_252: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_253: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_254: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_255: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_256: u8 = 0u8;
let mut t_257: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_258: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_259: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_260: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_261: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_262: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_263: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_264: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_265: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_266: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_267: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_268: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_269: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_270: Arc<String> = Arc::new(String::new());
let mut t_271: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_272: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_273: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_274: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_275: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_276: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_277: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_278: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_279: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_280: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_281: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_282: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_283: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_284: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_285: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_286: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_287: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_288: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_289: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_290: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_291: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_292: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_293: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_294: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_295: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_296: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_297: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_298: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_299: Arc<String> = Arc::new(String::new());
let mut v_300: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_301: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_302: Arc<String> = Arc::new(String::new());
let mut t_303: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_304: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_305: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_306: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_307: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_308: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_309: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut v_310: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_311: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut r_312: Tstrata_types_Result_0f72eef0 = Tstrata_types_Result_0f72eef0::__nm_zero();
let mut v_313: Tstd_Tuple2_9d685bf5 = Tstd_Tuple2_9d685bf5::__nm_zero();
let mut r_314: Tstrata_types_Result_0f72eef0 = Tstrata_types_Result_0f72eef0::__nm_zero();
let mut x_315: Tstrata_types_Result_0f72eef0 = Tstrata_types_Result_0f72eef0::__nm_zero();
let mut v_316: Tstd_Tuple2_b7ab344a = Tstd_Tuple2_b7ab344a::__nm_zero();
let mut t_317: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_318: Tstd_Tuple2_9d685bf5 = Tstd_Tuple2_9d685bf5::__nm_zero();
let mut t_319: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_320: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
t_0 = k_strata_kernel_ledger_check_limits_91c5303a_u_k61f0d134();
t_1 = Tstd_Tuple2_b7ab344a { f_0: t_0, f_1: a2 };
t_2 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_1)) };
t_3 = t_2;
t_5 = 0u64;
t_6 = (a1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.ledger.check_limits");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = a1[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_0f72eef0::C0(__f0) => {
v_8 = __f0.clone();
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_9 = __f0;
v_10 = __f1;
t_11 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_11)) };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_12 = __f0;
v_13 = __f1;
t_14 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_14)) };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_15 = __f0;
v_16 = __f1;
v_17 = __f2;
v_18 = __f3;
v_19 = __f4;
v_20 = __f5;
t_21 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_21)) };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_22 = __f0;
v_23 = __f1;
t_24 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_24)) };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_25 = __f0;
v_26 = __f1;
t_27 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_27)) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_28 = __f0;
v_29 = __f1;
t_30 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_30)) };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_31 = __f0;
t_32 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_32)) };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_33 = __f0;
v_34 = __f1;
t_35 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_35)) };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_36 = __f0;
t_37 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_37)) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_38 = __f0;
t_39 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_39)) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_40 = __f0;
t_41 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_41)) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_42 = __f0;
t_43 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_43)) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_44 = __f0;
t_45 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_45)) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_46 = __f0;
t_47 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_47)) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_48 = __f0;
t_49 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_49)) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_50 = __f0;
t_51 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_51)) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_52 = __f0;
t_53 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_53)) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_54 = __f0;
t_55 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_55)) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_56 = __f0;
t_57 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_57)) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_58 = __f0;
t_59 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_59)) };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_60 = __f0;
t_61 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_61)) };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_62 = __f0;
t_63 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_63)) };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_64 = __f0;
v_65 = __f1;
t_66 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_66)) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_67 = __f0;
v_68 = __f1;
t_69 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_69)) };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_70 = __f0;
t_71 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_71)) };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_72 = __f0;
t_73 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_73)) };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_74 = __f0;
t_75 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_75)) };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_76 = __f0;
t_77 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_77)) };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_78 = __f0;
t_79 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_79)) };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_80 = __f0;
t_81 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_81)) };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_82 = __f0;
{ let __nm_s = v_82.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
t_83 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_190 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_83)) };
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_84 = __f0.clone();
{ let __nm_s = v_8.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e6c55bcd::C0 => {
t_85 = k_strata_kernel_ledger_check_limits_91c5303a_u_kdda214bd();
t_86 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a0.f_1.clone(), t_85);
if (t_86) != 0 {
t_90 = { (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_check_limits_91c5303a_u_l_87(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_91 = a0.f_0.f_9.clone();
{ let __nm_s = t_91;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7f437f1b::C0 => {
r_95 = k_strata_kernel_ledger_check_limits_91c5303a_u_k3a8216d3();
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
v_92 = __f0;
{ let __nm_s = v_92.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_94 = k_strata_kernel_ledger_check_limits_91c5303a_u_k3a8216d3();
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_93 = __f0;
r_94 = v_93;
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
x_96 = k_std_array_filter_8eab7c17_u(t_90, r_95);
x_97 = k_strata_kernel_ledger_scope_text_dc8db58d(v_82.f_6.clone());
t_102 = { let __c0 = v_82.f_0.clone(); let __c1 = v_82.f_1.clone(); let __c2 = x_97.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_check_limits_91c5303a_u_l_98(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
x_103 = k_std_array_any_b535d3c4_u(t_102, x_96.clone());
t_104 = ((x_103) ^ (1u8));
t_105 = k_strata_kernel_limits_MAX_LEDGER_ACCOUNT__7bea6e88(0u8);
t_106 = __nm_bofu((((x_96.len() as u64)) as u128));
t_107 = __nm_ble(t_105, t_106);
x_108 = ((t_104) & (t_107));
if (x_108) != 0 {
t_109 = k_strata_kernel_ledger_check_limits_91c5303a_u_k5d8d313e();
t_110 = k_strata_kernel_limits_MAX_LEDGER_ACCOUNT__7bea6e88(0u8);
t_111 = __nm_bdec(t_110);
t_112 = __nm_cat(t_109, &*{t_111});
t_113 = k_strata_kernel_ledger_check_limits_91c5303a_u_k679ad8ae();
x_114 = __nm_cat(t_112, &*{t_113});
t_115 = k_strata_kernel_ledger_check_limits_91c5303a_u_k7bc55d23();
t_116 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_115, x_114.clone());
x_117 = { let mut __t = v_8.f_1; let __v = t_116; __nm_push("strata.kernel.ledger.check_limits", &mut __t, __v); __t };
t_118 = k_strata_kernel_ledger_check_limits_91c5303a_u_kb27d5059();
t_119 = k_strata_kernel_ledger_check_limits_91c5303a_u_kfb39a7b3();
t_120 = Tstrata_types_DomainError { f_0: t_118, f_1: x_114, f_2: x_117.clone(), f_3: t_119 };
t_121 = Tstd_Tuple2_9d685bf5 { f_0: t_120, f_1: x_117 };
r_139 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C1(t_121)) };
} else {
t_127 = { let __c0 = v_82.f_0.clone(); let __c1 = v_82.f_1.clone(); let __c2 = x_97; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_check_limits_91c5303a_u_l_122(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_128 = k_std_array_filter_8eab7c17_u(t_127, x_96);
x_129 = { let mut __t = t_128; let __v = v_82; __nm_push("strata.kernel.ledger.check_limits", &mut __t, __v); __t };
t_130 = k_strata_kernel_ledger_check_limits_91c5303a_u_k14882785();
t_131 = __nm_bofu((((x_129.len() as u64)) as u128));
t_132 = __nm_bdec(t_131);
t_133 = k_strata_kernel_ledger_check_limits_91c5303a_u_k980a14ef();
t_134 = __nm_cat(t_132, &*{t_133});
t_135 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_130, t_134);
x_136 = { let mut __t = v_8.f_1; let __v = t_135; __nm_push("strata.kernel.ledger.check_limits", &mut __t, __v); __t };
t_137 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C1(x_129)) };
t_138 = Tstd_Tuple2_b7ab344a { f_0: t_137, f_1: x_136 };
r_139 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_138)) };
}
r_143 = r_139;
} else {
t_140 = k_strata_kernel_ledger_check_limits_91c5303a_u_kdda214bd();
t_141 = k_strata_kernel_rules_insufficient_f1fa08ec(t_140);
t_142 = Tstd_Tuple2_9d685bf5 { f_0: t_141, f_1: v_8.f_1 };
r_143 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C1(t_142)) };
}
r_189 = r_143;
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_144 = __f0;
x_145 = v_144;
x_146 = k_strata_kernel_ledger_scope_text_dc8db58d(v_82.f_6.clone());
t_151 = { let __c0 = v_82.f_0.clone(); let __c1 = v_82.f_1.clone(); let __c2 = x_146.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_check_limits_91c5303a_u_l_147(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
x_152 = k_std_array_any_b535d3c4_u(t_151, x_145.clone());
t_153 = ((x_152) ^ (1u8));
t_154 = k_strata_kernel_limits_MAX_LEDGER_ACCOUNT__7bea6e88(0u8);
t_155 = __nm_bofu((((x_145.len() as u64)) as u128));
t_156 = __nm_ble(t_154, t_155);
x_157 = ((t_153) & (t_156));
if (x_157) != 0 {
t_158 = k_strata_kernel_ledger_check_limits_91c5303a_u_k5d8d313e();
t_159 = k_strata_kernel_limits_MAX_LEDGER_ACCOUNT__7bea6e88(0u8);
t_160 = __nm_bdec(t_159);
t_161 = __nm_cat(t_158, &*{t_160});
t_162 = k_strata_kernel_ledger_check_limits_91c5303a_u_k679ad8ae();
x_163 = __nm_cat(t_161, &*{t_162});
t_164 = k_strata_kernel_ledger_check_limits_91c5303a_u_k7bc55d23();
t_165 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_164, x_163.clone());
x_166 = { let mut __t = v_8.f_1; let __v = t_165; __nm_push("strata.kernel.ledger.check_limits", &mut __t, __v); __t };
t_167 = k_strata_kernel_ledger_check_limits_91c5303a_u_kb27d5059();
t_168 = k_strata_kernel_ledger_check_limits_91c5303a_u_kfb39a7b3();
t_169 = Tstrata_types_DomainError { f_0: t_167, f_1: x_163, f_2: x_166.clone(), f_3: t_168 };
t_170 = Tstd_Tuple2_9d685bf5 { f_0: t_169, f_1: x_166 };
r_188 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C1(t_170)) };
} else {
t_176 = { let __c0 = v_82.f_0.clone(); let __c1 = v_82.f_1.clone(); let __c2 = x_146; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_check_limits_91c5303a_u_l_171(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_177 = k_std_array_filter_8eab7c17_u(t_176, x_145);
x_178 = { let mut __t = t_177; let __v = v_82; __nm_push("strata.kernel.ledger.check_limits", &mut __t, __v); __t };
t_179 = k_strata_kernel_ledger_check_limits_91c5303a_u_k14882785();
t_180 = __nm_bofu((((x_178.len() as u64)) as u128));
t_181 = __nm_bdec(t_180);
t_182 = k_strata_kernel_ledger_check_limits_91c5303a_u_k980a14ef();
t_183 = __nm_cat(t_181, &*{t_182});
t_184 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_179, t_183);
x_185 = { let mut __t = v_8.f_1; let __v = t_184; __nm_push("strata.kernel.ledger.check_limits", &mut __t, __v); __t };
t_186 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C1(x_178)) };
t_187 = Tstd_Tuple2_b7ab344a { f_0: t_186, f_1: x_185 };
r_188 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_187)) };
}
r_189 = r_188;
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
r_312 = r_190;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_191 = __f0;
{ let __nm_s = v_191;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerDefinitionRef::C0(__f0) => {
v_192 = __f0;
t_193 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_234 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_193)) };
}
__nm_Tstrata_types_LedgerDefinitionRef::C1(__f0) => {
v_194 = __f0;
t_195 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_234 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_195)) };
}
__nm_Tstrata_types_LedgerDefinitionRef::C2(__f0, __f1, __f2) => {
v_196 = __f0;
v_197 = __f1;
v_198 = __f2;
{ let __nm_s = v_197;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
t_199 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_233 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_199)) };
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_200 = __f0;
x_201 = k_strata_kernel_ledger_scope_text_dc8db58d(v_198);
{ let __nm_s = v_8.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
t_202 = k_strata_kernel_ledger_scope_value_6b18bec3(x_201.clone());
t_203 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C6(v_200.clone(), v_196.clone(), t_202)) };
t_204 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_203)) };
t_205 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a0.f_1.clone(), t_204);
if (t_205) != 0 {
t_206 = k_strata_kernel_ledger_account_limit_3c970318_u(a0.f_0.clone(), v_200, v_196.clone(), x_201);
{ let __nm_s = t_206;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_93418ad5::C0 => {
t_207 = k_strata_kernel_ledger_no_such_limit_124cbcd3_u(v_196, v_8.f_1);
r_210 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C1(t_207)) };
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
v_208 = __f0;
t_209 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_210 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_209)) };
}
_ => {
__nm_trap();
}
}
}
r_216 = r_210;
} else {
t_211 = k_strata_kernel_ledger_scope_value_6b18bec3(x_201);
t_212 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C6(v_200, v_196, t_211)) };
t_213 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_212)) };
t_214 = k_strata_kernel_rules_insufficient_f1fa08ec(t_213);
t_215 = Tstd_Tuple2_9d685bf5 { f_0: t_214, f_1: v_8.f_1 };
r_216 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C1(t_215)) };
}
r_232 = r_216;
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_217 = __f0.clone();
x_218 = __nm_bofu((((v_217.len() as u64)) as u128));
t_224 = { let __c0 = v_200; let __c1 = v_196.clone(); let __c2 = x_201; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_check_limits_91c5303a_u_l_219(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
x_225 = k_std_array_filter_8eab7c17_u(t_224, v_217);
t_226 = __nm_bofu((((x_225.len() as u64)) as u128));
t_227 = __nm_beq(t_226, x_218);
if (t_227) != 0 {
t_228 = k_strata_kernel_ledger_no_such_limit_124cbcd3_u(v_196, v_8.f_1);
r_231 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C1(t_228)) };
} else {
t_229 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C1(x_225)) };
t_230 = Tstd_Tuple2_b7ab344a { f_0: t_229, f_1: v_8.f_1 };
r_231 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_230)) };
}
r_232 = r_231;
}
_ => {
__nm_trap();
}
}
}
r_233 = r_232;
}
_ => {
__nm_trap();
}
}
}
r_234 = r_233;
}
_ => {
__nm_trap();
}
}
}
r_312 = r_234;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_235 = __f0;
v_236 = __f1;
t_237 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_237)) };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_238 = __f0;
t_239 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_239)) };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_240 = __f0;
v_241 = __f1;
t_242 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_242)) };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_243 = __f0;
t_244 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_244)) };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_245 = __f0;
v_246 = __f1;
t_247 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_247)) };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_248 = __f0;
t_249 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_249)) };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_250 = __f0;
v_251 = __f1;
t_252 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_252)) };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_253 = __f0;
t_254 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_254)) };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_255 = __f0;
v_256 = __f1;
t_257 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_257)) };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_258 = __f0;
t_259 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_259)) };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_260 = __f0;
t_261 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_261)) };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_262 = __f0;
t_263 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_263)) };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_264 = __f0;
t_265 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_265)) };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_266 = __f0;
t_267 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_267)) };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_268 = __f0;
t_269 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_269)) };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_270 = __f0;
t_271 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_271)) };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_272 = __f0;
t_273 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_273)) };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_274 = __f0;
t_275 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_275)) };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_276 = __f0;
v_277 = __f1;
t_278 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_278)) };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_279 = __f0;
t_280 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_280)) };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_281 = __f0;
t_282 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_282)) };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_283 = __f0;
v_284 = __f1;
v_285 = __f2;
t_286 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_286)) };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_287 = __f0;
v_288 = __f1;
v_289 = __f2;
v_290 = __f3;
t_291 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_291)) };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_292 = __f0;
v_293 = __f1;
v_294 = __f2;
v_295 = __f3;
v_296 = __f4;
v_297 = __f5;
t_298 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_298)) };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_299 = __f0;
v_300 = __f1;
t_301 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_301)) };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_302 = __f0;
t_303 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_303)) };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_304 = __f0;
t_305 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_305)) };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_306 = __f0;
t_307 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_307)) };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_308 = __f0;
t_309 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_309)) };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_310 = __f0;
t_311 = Tstd_Tuple2_b7ab344a { f_0: v_8.f_0, f_1: v_8.f_1 };
r_312 = Tstrata_types_Result_0f72eef0 { v: Arc::new(__nm_Tstrata_types_Result_0f72eef0::C0(t_311)) };
}
_ => {
__nm_trap();
}
}
}
r_314 = r_312;
}
__nm_Tstrata_types_Result_0f72eef0::C1(__f0) => {
v_313 = __f0.clone();
r_314 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_314;
t_5 = (t_5).wrapping_add(1u64);
}
x_315 = t_3;
{ let __nm_s = x_315;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0f72eef0::C0(__f0) => {
v_316 = __f0;
t_317 = k_strata_kernel_ledger_check_limits_91c5303a_u_k234d8675();
r_320 = Tstd_Tuple2_4e3a805f { f_0: t_317, f_1: v_316.f_1 };
}
__nm_Tstrata_types_Result_0f72eef0::C1(__f0) => {
v_318 = __f0;
t_319 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_318.f_0)) };
r_320 = Tstd_Tuple2_4e3a805f { f_0: t_319, f_1: v_318.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_320;
}

fn k_strata_kernel_ledger_check_limits_91c5303a_u_k14882785__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:account-limits"));
}

pub fn k_strata_kernel_ledger_check_limits_91c5303a_u_k14882785() -> Arc<String> { __nm_konst(12540258479085049680u64, "k_strata_kernel_ledger_check_limits_91c5303a_u_k14882785", k_strata_kernel_ledger_check_limits_91c5303a_u_k14882785__nm_init) }

fn k_strata_kernel_ledger_check_limits_91c5303a_u_k234d8675__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_ledger_check_limits_91c5303a_u_k234d8675() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(675163567814904980u64, "k_strata_kernel_ledger_check_limits_91c5303a_u_k234d8675", k_strata_kernel_ledger_check_limits_91c5303a_u_k234d8675__nm_init) }

fn k_strata_kernel_ledger_check_limits_91c5303a_u_k3a8216d3__nm_init() -> Arc<Vec<Tstrata_types_LedgerLimit>> {
return Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}

pub fn k_strata_kernel_ledger_check_limits_91c5303a_u_k3a8216d3() -> Arc<Vec<Tstrata_types_LedgerLimit>> { __nm_konst(4859857346005542457u64, "k_strata_kernel_ledger_check_limits_91c5303a_u_k3a8216d3", k_strata_kernel_ledger_check_limits_91c5303a_u_k3a8216d3__nm_init) }

fn k_strata_kernel_ledger_check_limits_91c5303a_u_k5d8d313e__nm_init() -> Arc<String> {
return Arc::new(String::from("too-many: a tenant holds at most "));
}

pub fn k_strata_kernel_ledger_check_limits_91c5303a_u_k5d8d313e() -> Arc<String> { __nm_konst(4395026020036284499u64, "k_strata_kernel_ledger_check_limits_91c5303a_u_k5d8d313e", k_strata_kernel_ledger_check_limits_91c5303a_u_k5d8d313e__nm_init) }

fn k_strata_kernel_ledger_check_limits_91c5303a_u_k61f0d134__nm_init() -> Tstd_Option_e6c55bcd {
return Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C0) };
}

pub fn k_strata_kernel_ledger_check_limits_91c5303a_u_k61f0d134() -> Tstd_Option_e6c55bcd { __nm_konst(6772760444740240416u64, "k_strata_kernel_ledger_check_limits_91c5303a_u_k61f0d134", k_strata_kernel_ledger_check_limits_91c5303a_u_k61f0d134__nm_init) }

fn k_strata_kernel_ledger_check_limits_91c5303a_u_k679ad8ae__nm_init() -> Arc<String> {
return Arc::new(String::from(" account limits"));
}

pub fn k_strata_kernel_ledger_check_limits_91c5303a_u_k679ad8ae() -> Arc<String> { __nm_konst(13580493251000726079u64, "k_strata_kernel_ledger_check_limits_91c5303a_u_k679ad8ae", k_strata_kernel_ledger_check_limits_91c5303a_u_k679ad8ae__nm_init) }

fn k_strata_kernel_ledger_check_limits_91c5303a_u_k7bc55d23__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:too-many-limits"));
}

pub fn k_strata_kernel_ledger_check_limits_91c5303a_u_k7bc55d23() -> Arc<String> { __nm_konst(3808405655973517277u64, "k_strata_kernel_ledger_check_limits_91c5303a_u_k7bc55d23", k_strata_kernel_ledger_check_limits_91c5303a_u_k7bc55d23__nm_init) }

fn k_strata_kernel_ledger_check_limits_91c5303a_u_k980a14ef__nm_init() -> Arc<String> {
return Arc::new(String::from(" account limit(s) after the change"));
}

pub fn k_strata_kernel_ledger_check_limits_91c5303a_u_k980a14ef() -> Arc<String> { __nm_konst(7585447256775780313u64, "k_strata_kernel_ledger_check_limits_91c5303a_u_k980a14ef", k_strata_kernel_ledger_check_limits_91c5303a_u_k980a14ef__nm_init) }

fn k_strata_kernel_ledger_check_limits_91c5303a_u_kb27d5059__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_ledger_check_limits_91c5303a_u_kb27d5059() -> Tstrata_types_ErrorKind { __nm_konst(11374311797702505935u64, "k_strata_kernel_ledger_check_limits_91c5303a_u_kb27d5059", k_strata_kernel_ledger_check_limits_91c5303a_u_kb27d5059__nm_init) }

fn k_strata_kernel_ledger_check_limits_91c5303a_u_kdda214bd__nm_init() -> Tstrata_types_StateNeed {
let mut t_0: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
t_0 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C7) };
return Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_0)) };
}

pub fn k_strata_kernel_ledger_check_limits_91c5303a_u_kdda214bd() -> Tstrata_types_StateNeed { __nm_konst(15417313261796908809u64, "k_strata_kernel_ledger_check_limits_91c5303a_u_kdda214bd", k_strata_kernel_ledger_check_limits_91c5303a_u_kdda214bd__nm_init) }

fn k_strata_kernel_ledger_check_limits_91c5303a_u_kfb39a7b3__nm_init() -> Tstd_Option_d7d56b19 {
return Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}

pub fn k_strata_kernel_ledger_check_limits_91c5303a_u_kfb39a7b3() -> Tstd_Option_d7d56b19 { __nm_konst(7814181523729265439u64, "k_strata_kernel_ledger_check_limits_91c5303a_u_kfb39a7b3", k_strata_kernel_ledger_check_limits_91c5303a_u_kfb39a7b3__nm_init) }

pub fn k_strata_kernel_ledger_check_limits_91c5303a_u_l_122(mut cp_123: Tstrata_types_LedgerUnit, mut cp_124: Tstd_Option_fa0a2375, mut cp_125: Arc<String>, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_126: u8 = 0u8;
t_126 = k_strata_kernel_ledger_same_limit_6a2fc594_u(a0, cp_123, cp_124, cp_125);
return ((t_126) ^ (1u8));
}

pub fn k_strata_kernel_ledger_check_limits_91c5303a_u_l_147(mut cp_148: Tstrata_types_LedgerUnit, mut cp_149: Tstd_Option_fa0a2375, mut cp_150: Arc<String>, mut a0: Tstrata_types_LedgerLimit) -> u8 {
return k_strata_kernel_ledger_same_limit_6a2fc594_u(a0, cp_148, cp_149, cp_150);
}

pub fn k_strata_kernel_ledger_check_limits_91c5303a_u_l_171(mut cp_172: Tstrata_types_LedgerUnit, mut cp_173: Tstd_Option_fa0a2375, mut cp_174: Arc<String>, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_175: u8 = 0u8;
t_175 = k_strata_kernel_ledger_same_limit_6a2fc594_u(a0, cp_172, cp_173, cp_174);
return ((t_175) ^ (1u8));
}

pub fn k_strata_kernel_ledger_check_limits_91c5303a_u_l_219(mut cp_220: Tstrata_types_LedgerOwner, mut cp_221: Tstrata_types_LedgerUnit, mut cp_222: Arc<String>, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_223: u8 = 0u8;
t_223 = k_strata_kernel_ledger_is_account_limit_446384ee_u(a0, cp_220, cp_221, cp_222);
return ((t_223) ^ (1u8));
}

pub fn k_strata_kernel_ledger_check_limits_91c5303a_u_l_87(mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut v_88: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut r_89: u8 = 0u8;
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_89 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_88 = __f0;
r_89 = 1u8;
}
_ => {
__nm_trap();
}
}
}
return r_89;
}

pub fn k_strata_kernel_ledger_check_limits_91c5303a_u_l_98(mut cp_99: Tstrata_types_LedgerUnit, mut cp_100: Tstd_Option_fa0a2375, mut cp_101: Arc<String>, mut a0: Tstrata_types_LedgerLimit) -> u8 {
return k_strata_kernel_ledger_same_limit_6a2fc594_u(a0, cp_99, cp_100, cp_101);
}

pub fn k_strata_kernel_ledger_check_removals_83422f78_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>, mut a2: Arc<Vec<Tstrata_types_Check>>) -> Tstd_Tuple2_4e3a805f {
let mut x_0: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut v_1: u8 = 0u8;
let mut t_2: Tstrata_types_Result_ed3f608f = Tstrata_types_Result_ed3f608f::__nm_zero();
let mut t_3: Tstrata_types_Result_ed3f608f = Tstrata_types_Result_ed3f608f::__nm_zero();
let mut t_4: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut v_8: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Arc<String> = Arc::new(String::new());
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_15: Arc<String> = Arc::new(String::new());
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_18: u8 = 0u8;
let mut v_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_20: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_22: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_23: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_24: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_25: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_26: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_27: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_28: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_29: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_30: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_31: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_32: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_33: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_34: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_35: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_36: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_37: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_38: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_39: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_40: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_41: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_42: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_43: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_44: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_45: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_46: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_47: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_48: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_49: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_50: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_51: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_52: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_53: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_54: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_57: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>);
let mut t_58: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut x_59: u8 = 0u8;
let mut t_60: Arc<String> = Arc::new(String::new());
let mut x_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut x_63: Arc<String> = Arc::new(String::new());
let mut t_64: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_65: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_66: u8 = 0u8;
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_69: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_70: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_71: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_72: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_73: Tstd_Tuple2_9d685bf5 = Tstd_Tuple2_9d685bf5::__nm_zero();
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_78: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_79: Tstrata_types_Result_ed3f608f = Tstrata_types_Result_ed3f608f::__nm_zero();
let mut t_80: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_81: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_82: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_83: Tstd_Tuple2_9d685bf5 = Tstd_Tuple2_9d685bf5::__nm_zero();
let mut r_84: Tstrata_types_Result_ed3f608f = Tstrata_types_Result_ed3f608f::__nm_zero();
let mut v_85: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_93: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>);
let mut t_94: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut x_95: u8 = 0u8;
let mut t_96: Arc<String> = Arc::new(String::new());
let mut x_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut x_99: Arc<String> = Arc::new(String::new());
let mut t_100: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_101: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_102: u8 = 0u8;
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_105: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_106: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_107: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_108: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_109: Tstd_Tuple2_9d685bf5 = Tstd_Tuple2_9d685bf5::__nm_zero();
let mut t_110: Arc<String> = Arc::new(String::new());
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Arc<String> = Arc::new(String::new());
let mut t_113: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_114: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_115: Tstrata_types_Result_ed3f608f = Tstrata_types_Result_ed3f608f::__nm_zero();
let mut t_116: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_117: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_118: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_119: Tstd_Tuple2_9d685bf5 = Tstd_Tuple2_9d685bf5::__nm_zero();
let mut r_120: Tstrata_types_Result_ed3f608f = Tstrata_types_Result_ed3f608f::__nm_zero();
let mut v_121: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_122: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_123: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut r_124: Tstrata_types_Result_ed3f608f = Tstrata_types_Result_ed3f608f::__nm_zero();
let mut v_125: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_126: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_127: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_128: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_129: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_130: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_131: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_132: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_133: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_134: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_135: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_136: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_137: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_138: u8 = 0u8;
let mut v_139: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_140: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_141: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_142: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_143: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_144: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_145: Arc<String> = Arc::new(String::new());
let mut v_146: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_147: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_148: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_149: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_150: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_151: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_152: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_153: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_154: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_155: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_156: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_157: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_158: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_159: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_160: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_161: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_162: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_163: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_164: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_165: Arc<String> = Arc::new(String::new());
let mut v_166: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_167: Arc<String> = Arc::new(String::new());
let mut v_168: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_169: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_170: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_171: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_172: Tstrata_types_Result_ed3f608f = Tstrata_types_Result_ed3f608f::__nm_zero();
let mut v_173: Tstd_Tuple2_9d685bf5 = Tstd_Tuple2_9d685bf5::__nm_zero();
let mut r_174: Tstrata_types_Result_ed3f608f = Tstrata_types_Result_ed3f608f::__nm_zero();
let mut x_175: Tstrata_types_Result_ed3f608f = Tstrata_types_Result_ed3f608f::__nm_zero();
let mut v_176: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_177: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_178: Tstd_Tuple2_9d685bf5 = Tstd_Tuple2_9d685bf5::__nm_zero();
let mut t_179: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_180: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut v_181: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_182: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_183: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
x_0 = k_strata_kernel_ledger_check_limits_91c5303a_u(a0.clone(), a1.clone(), a2);
{ let __nm_s = x_0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_1 = __f0;
t_2 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(x_0.f_1)) };
t_3 = t_2;
t_5 = 0u64;
t_6 = (a1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.ledger.check_removals");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = a1[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_ed3f608f::C0(__f0) => {
v_8 = __f0.clone();
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_9 = __f0;
v_10 = __f1;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_11 = __f0;
v_12 = __f1;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_13 = __f0;
v_14 = __f1;
v_15 = __f2;
v_16 = __f3;
v_17 = __f4;
v_18 = __f5;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_19 = __f0;
v_20 = __f1;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_21 = __f0;
v_22 = __f1;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_23 = __f0;
v_24 = __f1;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_25 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_26 = __f0;
v_27 = __f1;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_28 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_29 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_30 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_31 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_32 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_33 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_34 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_35 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_36 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_37 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_38 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_39 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_40 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_41 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_42 = __f0;
v_43 = __f1;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_44 = __f0;
v_45 = __f1;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_46 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_47 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_48 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_49 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_50 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_51 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_52 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_53 = __f0;
{ let __nm_s = v_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerDefinitionRef::C0(__f0) => {
v_54 = __f0;
t_57 = { let __c0 = v_54.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> u8 { k_strata_kernel_ledger_check_removals_83422f78_u_l_55(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>) };
t_58 = k_strata_kernel_ledger_accounts_of_61d914fc(a0.f_0.clone());
x_59 = k_std_array_any_c42d920b_u(t_57, t_58);
t_60 = k_strata_kernel_ledger_check_removals_83422f78_u_k85e6467b();
x_61 = __nm_cat(t_60, &*{v_54.f_0.clone()});
t_62 = k_strata_kernel_ledger_check_removals_83422f78_u_k36b78fb5();
x_63 = __nm_cat(x_61.clone(), &*{t_62});
t_64 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C4(v_54.clone())) };
t_65 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_64)) };
t_66 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a0.f_1.clone(), t_65);
if (t_66) != 0 {
if (x_59) != 0 {
t_67 = k_strata_kernel_ledger_check_removals_83422f78_u_k122661f1();
t_68 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_67, x_63.clone());
x_69 = { let mut __t = v_8; let __v = t_68; __nm_push("strata.kernel.ledger.check_removals", &mut __t, __v); __t };
t_70 = k_strata_kernel_ledger_check_removals_83422f78_u_k805faec7();
t_71 = k_strata_kernel_ledger_check_removals_83422f78_u_ka8e3bc48();
t_72 = Tstrata_types_DomainError { f_0: t_70, f_1: x_63, f_2: x_69.clone(), f_3: t_71 };
t_73 = Tstd_Tuple2_9d685bf5 { f_0: t_72, f_1: x_69 };
r_79 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C1(t_73)) };
} else {
t_74 = k_strata_kernel_ledger_check_removals_83422f78_u_k122661f1();
t_75 = k_strata_kernel_ledger_check_removals_83422f78_u_ke3a61e2d();
t_76 = __nm_cat(t_75, &*{x_61});
t_77 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_74, t_76);
t_78 = { let mut __t = v_8; let __v = t_77; __nm_push("strata.kernel.ledger.check_removals", &mut __t, __v); __t };
r_79 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(t_78)) };
}
r_84 = r_79;
} else {
t_80 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C4(v_54)) };
t_81 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_80)) };
t_82 = k_strata_kernel_rules_insufficient_f1fa08ec(t_81);
t_83 = Tstd_Tuple2_9d685bf5 { f_0: t_82, f_1: v_8 };
r_84 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C1(t_83)) };
}
r_124 = r_84;
}
__nm_Tstrata_types_LedgerDefinitionRef::C1(__f0) => {
v_85 = __f0;
t_93 = { let __c0 = v_85.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> u8 { k_strata_kernel_ledger_check_removals_83422f78_u_l_86(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>) };
t_94 = k_strata_kernel_ledger_accounts_of_61d914fc(a0.f_0.clone());
x_95 = k_std_array_any_c42d920b_u(t_93, t_94);
t_96 = k_strata_kernel_ledger_check_removals_83422f78_u_k7b483ee5();
x_97 = __nm_cat(t_96, &*{v_85.f_0.clone()});
t_98 = k_strata_kernel_ledger_check_removals_83422f78_u_k36b78fb5();
x_99 = __nm_cat(x_97.clone(), &*{t_98});
t_100 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C5(v_85.clone())) };
t_101 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_100)) };
t_102 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a0.f_1.clone(), t_101);
if (t_102) != 0 {
if (x_95) != 0 {
t_103 = k_strata_kernel_ledger_check_removals_83422f78_u_k122661f1();
t_104 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_103, x_99.clone());
x_105 = { let mut __t = v_8; let __v = t_104; __nm_push("strata.kernel.ledger.check_removals", &mut __t, __v); __t };
t_106 = k_strata_kernel_ledger_check_removals_83422f78_u_k805faec7();
t_107 = k_strata_kernel_ledger_check_removals_83422f78_u_ka8e3bc48();
t_108 = Tstrata_types_DomainError { f_0: t_106, f_1: x_99, f_2: x_105.clone(), f_3: t_107 };
t_109 = Tstd_Tuple2_9d685bf5 { f_0: t_108, f_1: x_105 };
r_115 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C1(t_109)) };
} else {
t_110 = k_strata_kernel_ledger_check_removals_83422f78_u_k122661f1();
t_111 = k_strata_kernel_ledger_check_removals_83422f78_u_ke3a61e2d();
t_112 = __nm_cat(t_111, &*{x_97});
t_113 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_110, t_112);
t_114 = { let mut __t = v_8; let __v = t_113; __nm_push("strata.kernel.ledger.check_removals", &mut __t, __v); __t };
r_115 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(t_114)) };
}
r_120 = r_115;
} else {
t_116 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C5(v_85)) };
t_117 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_116)) };
t_118 = k_strata_kernel_rules_insufficient_f1fa08ec(t_117);
t_119 = Tstd_Tuple2_9d685bf5 { f_0: t_118, f_1: v_8 };
r_120 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C1(t_119)) };
}
r_124 = r_120;
}
__nm_Tstrata_types_LedgerDefinitionRef::C2(__f0, __f1, __f2) => {
v_121 = __f0;
v_122 = __f1;
v_123 = __f2;
r_124 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
_ => {
__nm_trap();
}
}
}
r_172 = r_124;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_125 = __f0;
v_126 = __f1;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_127 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_128 = __f0;
v_129 = __f1;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_130 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_131 = __f0;
v_132 = __f1;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_133 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_134 = __f0;
v_135 = __f1;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_136 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_137 = __f0;
v_138 = __f1;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_139 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_140 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_141 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_142 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_143 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_144 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_145 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_146 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_147 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_148 = __f0;
v_149 = __f1;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_150 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_151 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_152 = __f0;
v_153 = __f1;
v_154 = __f2;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_155 = __f0;
v_156 = __f1;
v_157 = __f2;
v_158 = __f3;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_159 = __f0;
v_160 = __f1;
v_161 = __f2;
v_162 = __f3;
v_163 = __f4;
v_164 = __f5;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_165 = __f0;
v_166 = __f1;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_167 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_168 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_169 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_170 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_171 = __f0;
r_172 = Tstrata_types_Result_ed3f608f { v: Arc::new(__nm_Tstrata_types_Result_ed3f608f::C0(v_8)) };
}
_ => {
__nm_trap();
}
}
}
r_174 = r_172;
}
__nm_Tstrata_types_Result_ed3f608f::C1(__f0) => {
v_173 = __f0.clone();
r_174 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_174;
t_5 = (t_5).wrapping_add(1u64);
}
x_175 = t_3;
{ let __nm_s = x_175;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ed3f608f::C0(__f0) => {
v_176 = __f0;
t_177 = k_strata_kernel_ledger_check_removals_83422f78_u_kd4c47ad3();
r_180 = Tstd_Tuple2_4e3a805f { f_0: t_177, f_1: v_176 };
}
__nm_Tstrata_types_Result_ed3f608f::C1(__f0) => {
v_178 = __f0;
t_179 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_178.f_0)) };
r_180 = Tstd_Tuple2_4e3a805f { f_0: t_179, f_1: v_178.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_183 = r_180;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_181 = __f0;
t_182 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_181)) };
r_183 = Tstd_Tuple2_4e3a805f { f_0: t_182, f_1: x_0.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_183;
}

fn k_strata_kernel_ledger_check_removals_83422f78_u_k122661f1__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:in-use"));
}

pub fn k_strata_kernel_ledger_check_removals_83422f78_u_k122661f1() -> Arc<String> { __nm_konst(11621514255798462387u64, "k_strata_kernel_ledger_check_removals_83422f78_u_k122661f1", k_strata_kernel_ledger_check_removals_83422f78_u_k122661f1__nm_init) }

fn k_strata_kernel_ledger_check_removals_83422f78_u_k36b78fb5__nm_init() -> Arc<String> {
return Arc::new(String::from(" is named by an account and is not removed"));
}

pub fn k_strata_kernel_ledger_check_removals_83422f78_u_k36b78fb5() -> Arc<String> { __nm_konst(2154237980228488406u64, "k_strata_kernel_ledger_check_removals_83422f78_u_k36b78fb5", k_strata_kernel_ledger_check_removals_83422f78_u_k36b78fb5__nm_init) }

fn k_strata_kernel_ledger_check_removals_83422f78_u_k7b483ee5__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger pool "));
}

pub fn k_strata_kernel_ledger_check_removals_83422f78_u_k7b483ee5() -> Arc<String> { __nm_konst(2351791802825272082u64, "k_strata_kernel_ledger_check_removals_83422f78_u_k7b483ee5", k_strata_kernel_ledger_check_removals_83422f78_u_k7b483ee5__nm_init) }

fn k_strata_kernel_ledger_check_removals_83422f78_u_k805faec7__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C14) };
}

pub fn k_strata_kernel_ledger_check_removals_83422f78_u_k805faec7() -> Tstrata_types_ErrorKind { __nm_konst(13332401101415716684u64, "k_strata_kernel_ledger_check_removals_83422f78_u_k805faec7", k_strata_kernel_ledger_check_removals_83422f78_u_k805faec7__nm_init) }

fn k_strata_kernel_ledger_check_removals_83422f78_u_k85e6467b__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger unit "));
}

pub fn k_strata_kernel_ledger_check_removals_83422f78_u_k85e6467b() -> Arc<String> { __nm_konst(6048695180585177692u64, "k_strata_kernel_ledger_check_removals_83422f78_u_k85e6467b", k_strata_kernel_ledger_check_removals_83422f78_u_k85e6467b__nm_init) }

fn k_strata_kernel_ledger_check_removals_83422f78_u_ka8e3bc48__nm_init() -> Tstd_Option_d7d56b19 {
return Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}

pub fn k_strata_kernel_ledger_check_removals_83422f78_u_ka8e3bc48() -> Tstd_Option_d7d56b19 { __nm_konst(11278374756205020182u64, "k_strata_kernel_ledger_check_removals_83422f78_u_ka8e3bc48", k_strata_kernel_ledger_check_removals_83422f78_u_ka8e3bc48__nm_init) }

fn k_strata_kernel_ledger_check_removals_83422f78_u_kd4c47ad3__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_ledger_check_removals_83422f78_u_kd4c47ad3() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(17308825676536545054u64, "k_strata_kernel_ledger_check_removals_83422f78_u_kd4c47ad3", k_strata_kernel_ledger_check_removals_83422f78_u_kd4c47ad3__nm_init) }

fn k_strata_kernel_ledger_check_removals_83422f78_u_ke3a61e2d__nm_init() -> Arc<String> {
return Arc::new(String::from("no account names "));
}

pub fn k_strata_kernel_ledger_check_removals_83422f78_u_ke3a61e2d() -> Arc<String> { __nm_konst(11997576871242906414u64, "k_strata_kernel_ledger_check_removals_83422f78_u_ke3a61e2d", k_strata_kernel_ledger_check_removals_83422f78_u_ke3a61e2d__nm_init) }

pub fn k_strata_kernel_ledger_check_removals_83422f78_u_l_55(mut cp_56: Tstrata_types_LedgerUnit, mut a0: Tstrata_types_LedgerAccount) -> u8 {
return k_strata_types_LedgerUnit_eq_f08e7539_u(a0.f_2, cp_56);
}

pub fn k_strata_kernel_ledger_check_removals_83422f78_u_l_86(mut cp_90: Tstrata_types_LedgerPoolName, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut v_87: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_88: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_89: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_91: u8 = 0u8;
let mut r_92: u8 = 0u8;
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_92 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_87 = __f0;
{ let __nm_s = v_87;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_88 = __f0;
r_91 = 0u8;
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_89 = __f0;
r_91 = k_strata_types_LedgerPoolName_eq_c1f66e0f_u(v_89, cp_90);
}
_ => {
__nm_trap();
}
}
}
r_92 = r_91;
}
_ => {
__nm_trap();
}
}
}
return r_92;
}

pub fn k_strata_kernel_ledger_is_account_limit_446384ee_u(mut a0: Tstrata_types_LedgerLimit, mut a1: Tstrata_types_LedgerOwner, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<String>) -> u8 {
let mut t_0: u8 = 0u8;
let mut v_1: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut r_2: u8 = 0u8;
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
t_0 = k_strata_types_LedgerUnit_eq_f08e7539_u(a0.f_0, a2);
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_2 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_1 = __f0;
r_2 = k_strata_types_LedgerOwner_eq_b29c5b6e_u(v_1, a1);
}
_ => {
__nm_trap();
}
}
}
t_3 = k_strata_kernel_ledger_scope_text_dc8db58d(a0.f_6);
t_4 = __nm_seq(&*{t_3}, &*{a3});
t_5 = ((r_2) & (t_4));
return ((t_0) & (t_5));
}

pub fn k_strata_kernel_ledger_is_ledger_change_bd215d0d(mut a0: Tstrata_types_SchemaChange) -> u8 {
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
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_42 = __f0;
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_43 = __f0;
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_44 = __f0;
r_92 = 1u8;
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
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_75 = __f0;
v_76 = __f1;
v_77 = __f2;
v_78 = __f3;
r_92 = 0u8;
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

pub fn k_strata_kernel_ledger_limit_ops_1111b436(mut a0: Arc<Vec<Tstrata_types_SchemaChange>>) -> Arc<Vec<Tstrata_types_DeltaOp>> {
let mut t_0: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Arc<String> = Arc::new(String::new());
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_12: Arc<String> = Arc::new(String::new());
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_15: u8 = 0u8;
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_19: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_20: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_21: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_22: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_23: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_24: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_25: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_26: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_27: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_28: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_29: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_30: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_31: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_32: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_33: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_34: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_35: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_36: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_37: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_38: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_39: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_40: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_41: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_42: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_43: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_44: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_45: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_46: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_47: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_48: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_49: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_50: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_51: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut t_52: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut r_53: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut v_54: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_55: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_56: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut v_57: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_58: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_59: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut v_60: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_63: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut t_64: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut r_65: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut r_66: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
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
let mut r_114: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_ledger_limit_ops_1111b436_k5291bc1f();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.ledger.limit_ops");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_6 = __f0;
v_7 = __f1;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_8 = __f0;
v_9 = __f1;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_10 = __f0;
v_11 = __f1;
v_12 = __f2;
v_13 = __f3;
v_14 = __f4;
v_15 = __f5;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_16 = __f0;
v_17 = __f1;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_18 = __f0;
v_19 = __f1;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_20 = __f0;
v_21 = __f1;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_22 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_23 = __f0;
v_24 = __f1;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_25 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_26 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_27 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_28 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_29 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_30 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_31 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_32 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_33 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_34 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_35 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_36 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_37 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_38 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_39 = __f0;
v_40 = __f1;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_41 = __f0;
v_42 = __f1;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_43 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_44 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_45 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_46 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_47 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_48 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_49 = __f0;
{ let __nm_s = v_49.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_53 = t_1;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_50 = __f0.clone();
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
v_54 = __f0;
{ let __nm_s = v_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerDefinitionRef::C0(__f0) => {
v_55 = __f0;
r_66 = t_1;
}
__nm_Tstrata_types_LedgerDefinitionRef::C1(__f0) => {
v_56 = __f0;
r_66 = t_1;
}
__nm_Tstrata_types_LedgerDefinitionRef::C2(__f0, __f1, __f2) => {
v_57 = __f0;
v_58 = __f1;
v_59 = __f2;
{ let __nm_s = v_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_65 = t_1;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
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
__nm_trap();
}
}
}
r_114 = r_66;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_67 = __f0;
v_68 = __f1;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_69 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_70 = __f0;
v_71 = __f1;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_72 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_73 = __f0;
v_74 = __f1;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_75 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_76 = __f0;
v_77 = __f1;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_78 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_79 = __f0;
v_80 = __f1;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_81 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_82 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_83 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_84 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_85 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_86 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_87 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_88 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_89 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_90 = __f0;
v_91 = __f1;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_92 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_93 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_94 = __f0;
v_95 = __f1;
v_96 = __f2;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_97 = __f0;
v_98 = __f1;
v_99 = __f2;
v_100 = __f3;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_101 = __f0;
v_102 = __f1;
v_103 = __f2;
v_104 = __f3;
v_105 = __f4;
v_106 = __f5;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_107 = __f0;
v_108 = __f1;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_109 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_110 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_111 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_112 = __f0;
r_114 = t_1;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_113 = __f0;
r_114 = t_1;
}
_ => {
__nm_trap();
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

pub fn k_strata_kernel_ledger_no_such_limit_124cbcd3_u(mut a0: Tstrata_types_LedgerUnit, mut a1: Arc<Vec<Tstrata_types_Check>>) -> Tstd_Tuple2_9d685bf5 {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut x_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_4: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_6: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_7: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
t_0 = k_strata_kernel_ledger_no_such_limit_124cbcd3_u_kc86074b1();
x_1 = __nm_cat(t_0, &*{a0.f_0});
t_2 = k_strata_kernel_ledger_no_such_limit_124cbcd3_u_kd5b864f3();
t_3 = Tstrata_types_Check { f_0: t_2, f_1: 0u8, f_2: x_1.clone() };
x_4 = { let mut __t = a1; let __v = t_3; __nm_push("strata.kernel.ledger.no_such_limit", &mut __t, __v); __t };
t_5 = k_strata_kernel_ledger_no_such_limit_124cbcd3_u_k36c425ce();
t_6 = k_strata_kernel_ledger_no_such_limit_124cbcd3_u_k48f747c3();
t_7 = Tstrata_types_DomainError { f_0: t_5, f_1: x_1, f_2: x_4.clone(), f_3: t_6 };
return Tstd_Tuple2_9d685bf5 { f_0: t_7, f_1: x_4 };
}

fn k_strata_kernel_ledger_no_such_limit_124cbcd3_u_k36c425ce__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C18) };
}

pub fn k_strata_kernel_ledger_no_such_limit_124cbcd3_u_k36c425ce() -> Tstrata_types_ErrorKind { __nm_konst(7861745311511354079u64, "k_strata_kernel_ledger_no_such_limit_124cbcd3_u_k36c425ce", k_strata_kernel_ledger_no_such_limit_124cbcd3_u_k36c425ce__nm_init) }

fn k_strata_kernel_ledger_no_such_limit_124cbcd3_u_k48f747c3__nm_init() -> Tstd_Option_d7d56b19 {
return Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}

pub fn k_strata_kernel_ledger_no_such_limit_124cbcd3_u_k48f747c3() -> Tstd_Option_d7d56b19 { __nm_konst(9790807064022928519u64, "k_strata_kernel_ledger_no_such_limit_124cbcd3_u_k48f747c3", k_strata_kernel_ledger_no_such_limit_124cbcd3_u_k48f747c3__nm_init) }

fn k_strata_kernel_ledger_no_such_limit_124cbcd3_u_kc86074b1__nm_init() -> Arc<String> {
return Arc::new(String::from("no such limit of ledger unit "));
}

pub fn k_strata_kernel_ledger_no_such_limit_124cbcd3_u_kc86074b1() -> Arc<String> { __nm_konst(6175605701659050313u64, "k_strata_kernel_ledger_no_such_limit_124cbcd3_u_kc86074b1", k_strata_kernel_ledger_no_such_limit_124cbcd3_u_kc86074b1__nm_init) }

fn k_strata_kernel_ledger_no_such_limit_124cbcd3_u_kd5b864f3__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger:limit-exists"));
}

pub fn k_strata_kernel_ledger_no_such_limit_124cbcd3_u_kd5b864f3() -> Arc<String> { __nm_konst(3995497036492062835u64, "k_strata_kernel_ledger_no_such_limit_124cbcd3_u_kd5b864f3", k_strata_kernel_ledger_no_such_limit_124cbcd3_u_kd5b864f3__nm_init) }

pub fn k_strata_kernel_ledger_policy_fields_b1f74f63(mut a0: u8) -> Tstd_Map_32c06dab {
let mut t_0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_1: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_ledger_policy_fields_b1f74f63_ke0ea281b();
return k_std_map_of_entries_6cbb4cd3_u(t_0, t_1);
}

fn k_strata_kernel_ledger_policy_fields_b1f74f63_ke0ea281b__nm_init() -> Arc<Vec<Tstd_Tuple2_0a298ea2>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_2: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_3: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_4: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_5: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_6: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_7: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_8: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_9: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_10: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_11: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_13: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_14: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_15: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_16: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_17: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_18: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_19: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_20: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_21: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_22: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_23: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_24: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_25: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_26: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_27: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_28: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_29: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_30: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_31: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_32: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_33: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_34: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_35: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_36: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_37: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_38: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_39: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_40: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_41: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_42: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_43: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_44: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_45: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_46: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_47: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_48: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_49: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_50: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_51: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_52: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_53: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_54: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_55: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_56: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_57: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_58: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_59: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_60: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_61: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_62: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_63: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_64: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_65: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_66: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_67: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_68: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_69: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_70: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_71: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_72: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_73: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_74: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_75: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_76: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_77: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_78: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_79: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_80: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_81: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_82: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_83: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_84: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_85: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_86: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_87: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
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

pub fn k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_PolicyDef, mut a2: Arc<String>, mut a3: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_9: u8 = 0u8;
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut r_16: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_17: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_18: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_19: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_20: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut r_21: u8 = 0u8;
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut r_25: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_26: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_27: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a1.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_0 = __f0;
r_27 = a3;
}
__nm_Tstrata_types_Resource::C1 => {
r_27 = a3;
}
__nm_Tstrata_types_Resource::C2 => {
r_27 = a3;
}
__nm_Tstrata_types_Resource::C3 => {
r_27 = a3;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_1 = __f0;
t_2 = k_std_set_elements_39aac489(a1.f_3);
t_3 = a3;
t_5 = 0u64;
t_6 = (t_2.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.ledger_policy.policy_problems");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_2[__nm_ix(t_5)].clone();
t_8 = k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_k922f71b0();
t_9 = k_strata_types_Action_eq_8bce0108_u(t_4.clone(), t_8);
if (t_9) != 0 {
r_16 = t_3;
} else {
t_10 = k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_kaad9007d();
t_11 = k_strata_kernel_debug_types_Action_c1269c7d(t_4);
t_12 = k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_k857903a0();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = __nm_cat(t_10, &*{t_13});
t_15 = __nm_cat(a2.clone(), &*{t_14});
r_16 = { let mut __t = t_3; let __v = t_15; __nm_push("strata.kernel.ledger_policy.policy_problems", &mut __t, __v); __t };
}
t_3 = r_16;
t_5 = (t_5).wrapping_add(1u64);
}
x_17 = t_3;
{ let __nm_s = v_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e37c2cf::C0 => {
r_26 = x_17;
}
__nm_Tstd_Option_1e37c2cf::C1(__f0) => {
v_18 = __f0;
{ let __nm_s = a0.f_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_21 = 0u8;
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_19 = __f0;
t_20 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
r_21 = k_std_map_has_cccebae6_u(t_20, v_19.f_0, v_18.clone());
}
_ => {
__nm_trap();
}
}
}
if (r_21) != 0 {
r_25 = x_17;
} else {
t_22 = k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_kd93ff5ca();
t_23 = __nm_cat(t_22, &*{v_18.f_0});
t_24 = __nm_cat(a2, &*{t_23});
r_25 = { let mut __t = x_17; let __v = t_24; __nm_push("strata.kernel.ledger_policy.policy_problems", &mut __t, __v); __t };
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
return r_27;
}

fn k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_k857903a0__nm_init() -> Arc<String> {
return Arc::new(String::from(" does not fit the ledger, which policies only let be read"));
}

pub fn k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_k857903a0() -> Arc<String> { __nm_konst(10547254863310625618u64, "k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_k857903a0", k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_k857903a0__nm_init) }

fn k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_k922f71b0__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
}

pub fn k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_k922f71b0() -> Tstrata_types_Action { __nm_konst(342233912115909685u64, "k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_k922f71b0", k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_k922f71b0__nm_init) }

fn k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_kaad9007d__nm_init() -> Arc<String> {
return Arc::new(String::from(": action "));
}

pub fn k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_kaad9007d() -> Arc<String> { __nm_konst(8296131814199508021u64, "k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_kaad9007d", k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_kaad9007d__nm_init) }

fn k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_kd93ff5ca__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown ledger unit "));
}

pub fn k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_kd93ff5ca() -> Arc<String> { __nm_konst(2938632790035368494u64, "k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_kd93ff5ca", k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u_kd93ff5ca__nm_init) }

pub fn k_strata_kernel_rules_describe_grant_4372d5a7(mut a0: Tstrata_types_Grant) -> Arc<String> {
let mut v_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut r_7: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Grant::C0(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_rules_describe_grant_4372d5a7_kf701fc18();
r_7 = __nm_cat(t_1, &*{v_0});
}
__nm_Tstrata_types_Grant::C1(__f0, __f1) => {
v_2 = __f0;
v_3 = __f1;
t_4 = k_strata_kernel_rules_describe_grant_4372d5a7_k8858dac9();
{ let __nm_s = v_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ObjectAction::C0 => {
r_5 = k_strata_kernel_rules_describe_grant_4372d5a7_k1b91d20b();
}
__nm_Tstrata_types_ObjectAction::C1 => {
r_5 = k_strata_kernel_rules_describe_grant_4372d5a7_k655a9a54();
}
__nm_Tstrata_types_ObjectAction::C2 => {
r_5 = k_strata_kernel_rules_describe_grant_4372d5a7_k2d579e9c();
}
__nm_Tstrata_types_ObjectAction::C3 => {
r_5 = k_strata_kernel_rules_describe_grant_4372d5a7_ke196f224();
}
_ => {
__nm_trap();
}
}
}
t_6 = __nm_cat(t_4, &*{r_5});
r_7 = __nm_cat(v_2.f_0, &*{t_6});
}
_ => {
__nm_trap();
}
}
}
return r_7;
}

fn k_strata_kernel_rules_describe_grant_4372d5a7_k1b91d20b__nm_init() -> Arc<String> {
return Arc::new(String::from("read"));
}

pub fn k_strata_kernel_rules_describe_grant_4372d5a7_k1b91d20b() -> Arc<String> { __nm_konst(17901385993617526004u64, "k_strata_kernel_rules_describe_grant_4372d5a7_k1b91d20b", k_strata_kernel_rules_describe_grant_4372d5a7_k1b91d20b__nm_init) }

fn k_strata_kernel_rules_describe_grant_4372d5a7_k2d579e9c__nm_init() -> Arc<String> {
return Arc::new(String::from("update"));
}

pub fn k_strata_kernel_rules_describe_grant_4372d5a7_k2d579e9c() -> Arc<String> { __nm_konst(16407522587138316974u64, "k_strata_kernel_rules_describe_grant_4372d5a7_k2d579e9c", k_strata_kernel_rules_describe_grant_4372d5a7_k2d579e9c__nm_init) }

fn k_strata_kernel_rules_describe_grant_4372d5a7_k655a9a54__nm_init() -> Arc<String> {
return Arc::new(String::from("create"));
}

pub fn k_strata_kernel_rules_describe_grant_4372d5a7_k655a9a54() -> Arc<String> { __nm_konst(11536028947369808750u64, "k_strata_kernel_rules_describe_grant_4372d5a7_k655a9a54", k_strata_kernel_rules_describe_grant_4372d5a7_k655a9a54__nm_init) }

fn k_strata_kernel_rules_describe_grant_4372d5a7_k8858dac9__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_kernel_rules_describe_grant_4372d5a7_k8858dac9() -> Arc<String> { __nm_konst(7847990796892569004u64, "k_strata_kernel_rules_describe_grant_4372d5a7_k8858dac9", k_strata_kernel_rules_describe_grant_4372d5a7_k8858dac9__nm_init) }

fn k_strata_kernel_rules_describe_grant_4372d5a7_ke196f224__nm_init() -> Arc<String> {
return Arc::new(String::from("delete"));
}

pub fn k_strata_kernel_rules_describe_grant_4372d5a7_ke196f224() -> Arc<String> { __nm_konst(12299857058361205067u64, "k_strata_kernel_rules_describe_grant_4372d5a7_ke196f224", k_strata_kernel_rules_describe_grant_4372d5a7_ke196f224__nm_init) }

fn k_strata_kernel_rules_describe_grant_4372d5a7_kf701fc18__nm_init() -> Arc<String> {
return Arc::new(String::from("capability "));
}

pub fn k_strata_kernel_rules_describe_grant_4372d5a7_kf701fc18() -> Arc<String> { __nm_konst(11055927456216742729u64, "k_strata_kernel_rules_describe_grant_4372d5a7_kf701fc18", k_strata_kernel_rules_describe_grant_4372d5a7_kf701fc18__nm_init) }

pub fn k_strata_kernel_rules_describe_role_power_cffebf7f(mut a0: Tstrata_kernel_rules_RolePower) -> Arc<String> {
let mut v_0: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut v_1: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_2: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut v_3: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut v_4: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut x_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut r_15: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_rules_RolePower::C0(__f0) => {
v_0 = __f0;
r_15 = k_strata_kernel_rules_describe_grant_4372d5a7(v_0);
}
__nm_Tstrata_kernel_rules_RolePower::C1(__f0, __f1, __f2, __f3) => {
v_1 = __f0;
v_2 = __f1;
v_3 = __f2;
v_4 = __f3;
x_5 = v_1.f_0;
t_6 = k_strata_kernel_rules_describe_role_power_cffebf7f_k3a60c17a();
t_7 = k_strata_kernel_rules_describe_role_power_cffebf7f_kb47279be();
t_8 = k_strata_kernel_debug_types_Action_c1269c7d(v_2);
t_9 = k_strata_kernel_rules_describe_role_power_cffebf7f_k7ab307f3();
t_10 = k_strata_kernel_debug_types_Resource_2b5dfc2e(v_3);
t_11 = __nm_cat(t_9, &*{t_10});
t_12 = __nm_cat(t_8, &*{t_11});
t_13 = __nm_cat(t_7, &*{t_12});
t_14 = __nm_cat(x_5, &*{t_13});
r_15 = __nm_cat(t_6, &*{t_14});
}
_ => {
__nm_trap();
}
}
}
return r_15;
}

fn k_strata_kernel_rules_describe_role_power_cffebf7f_k3a60c17a__nm_init() -> Arc<String> {
return Arc::new(String::from("policy "));
}

pub fn k_strata_kernel_rules_describe_role_power_cffebf7f_k3a60c17a() -> Arc<String> { __nm_konst(12847299680630950121u64, "k_strata_kernel_rules_describe_role_power_cffebf7f_k3a60c17a", k_strata_kernel_rules_describe_role_power_cffebf7f_k3a60c17a__nm_init) }

fn k_strata_kernel_rules_describe_role_power_cffebf7f_k7ab307f3__nm_init() -> Arc<String> {
return Arc::new(String::from(" on "));
}

pub fn k_strata_kernel_rules_describe_role_power_cffebf7f_k7ab307f3() -> Arc<String> { __nm_konst(14520066041001294810u64, "k_strata_kernel_rules_describe_role_power_cffebf7f_k7ab307f3", k_strata_kernel_rules_describe_role_power_cffebf7f_k7ab307f3__nm_init) }

fn k_strata_kernel_rules_describe_role_power_cffebf7f_kb47279be__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_rules_describe_role_power_cffebf7f_kb47279be() -> Arc<String> { __nm_konst(15125405964266701259u64, "k_strata_kernel_rules_describe_role_power_cffebf7f_kb47279be", k_strata_kernel_rules_describe_role_power_cffebf7f_kb47279be__nm_init) }

pub fn k_strata_kernel_rules_holds_policy_power_6059967a_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Action, mut a3: Tstrata_types_Resource, mut a4: Tstd_Option_28e54c83) -> u8 {
let mut x_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_3: u8 = 0u8;
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_5: Tstd_Option_bdfa7315 = Tstd_Option_bdfa7315::__nm_zero();
let mut v_6: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut t_7: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_8: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_9: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut r_10: u8 = 0u8;
let mut v_11: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_12: u8 = 0u8;
let mut t_28: Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8> = (Arc::new(|_p0: Tstrata_types_PolicyDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>);
let mut t_29: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_30: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut r_31: u8 = 0u8;
let mut r_32: u8 = 0u8;
x_0 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.clone(), a1.clone());
t_1 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_3 = k_std_set_has_4580e789_u(t_1, x_0.clone(), t_2);
if (t_3) != 0 {
r_32 = 1u8;
} else {
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_4 = __f0.clone();
t_5 = k_strata_kernel_schema_ObjectAction_of_55de556e(a2.clone());
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bdfa7315::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_bdfa7315::C1(__f0) => {
v_6 = __f0;
t_7 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_rules_effective_permission_f4c239b6_u(a0.clone(), a1);
t_9 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(v_4, v_6)) };
r_10 = k_std_set_has_81408bc7_u(t_7, t_8, t_9);
}
_ => {
__nm_trap();
}
}
}
r_12 = r_10;
}
__nm_Tstrata_types_Resource::C1 => {
r_12 = 0u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_12 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_12 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_11 = __f0.clone();
r_12 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_12) != 0 {
r_31 = 1u8;
} else {
t_28 = { let __c0 = x_0; let __c1 = a2; let __c2 = a3; let __c3 = a4; (Arc::new(move |_a0: Tstrata_types_PolicyDef| -> u8 { k_strata_kernel_rules_holds_policy_power_6059967a_u_l_13(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>) };
t_29 = a0.f_5.f_6;
t_30 = k_std_map_values_8f64977d(t_29);
r_31 = k_std_array_any_44989b9c_u(t_28, t_30);
}
r_32 = r_31;
}
return r_32;
}

pub fn k_strata_kernel_rules_holds_policy_power_6059967a_u_l_13(mut cp_15: Tstd_Set_a4e5261e, mut cp_18: Tstrata_types_Action, mut cp_20: Tstrata_types_Resource, mut cp_24: Tstd_Option_28e54c83, mut a0: Tstrata_types_PolicyDef) -> u8 {
let mut t_14: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_16: u8 = 0u8;
let mut t_17: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_19: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut v_22: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_23: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>);
let mut r_25: u8 = 0u8;
let mut t_26: u8 = 0u8;
let mut t_27: u8 = 0u8;
t_14 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_16 = k_std_set_has_4580e789_u(t_14, cp_15, a0.f_1);
t_17 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_19 = k_std_set_has_996aac9e_u(t_17, a0.f_3, cp_18);
t_21 = k_strata_kernel_rules_resource_covers_f6c63b48_u(a0.f_2, cp_20);
{ let __nm_s = a0.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_25 = 1u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_22 = __f0.clone();
t_23 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
r_25 = k_std_Option_eq_bcc6a724_u(t_23, a0.f_4, cp_24);
}
_ => {
__nm_trap();
}
}
}
t_26 = ((t_21) & (r_25));
t_27 = ((t_19) & (t_26));
return ((t_16) & (t_27));
}

pub fn k_strata_kernel_rules_holds_power_ba340abd_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Action, mut a3: Tstrata_types_Resource) -> u8 {
let mut t_0: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
t_0 = k_strata_kernel_rules_holds_power_ba340abd_u_kc535434f();
return k_strata_kernel_rules_holds_policy_power_6059967a_u(a0, a1, a2, a3, t_0);
}

fn k_strata_kernel_rules_holds_power_ba340abd_u_kc535434f__nm_init() -> Tstd_Option_28e54c83 {
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
}

pub fn k_strata_kernel_rules_holds_power_ba340abd_u_kc535434f() -> Tstd_Option_28e54c83 { __nm_konst(710360217371062135u64, "k_strata_kernel_rules_holds_power_ba340abd_u_kc535434f", k_strata_kernel_rules_holds_power_ba340abd_u_kc535434f__nm_init) }

pub fn k_strata_kernel_rules_holds_role_power_b4350241_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_kernel_rules_RolePower) -> u8 {
let mut v_0: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut t_2: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_3: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut t_6: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_7: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut r_8: u8 = 0u8;
let mut v_9: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_10: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut v_11: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut v_12: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut r_13: u8 = 0u8;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_rules_RolePower::C0(__f0) => {
v_0 = __f0;
{ let __nm_s = v_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Grant::C0(__f0) => {
v_1 = __f0;
t_2 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(v_1)) };
t_3 = k_std_set_singleton_448112f6(t_2);
r_8 = k_strata_kernel_rules_holds_any_eacfda35_u(a0, a1, t_3);
}
__nm_Tstrata_types_Grant::C1(__f0, __f1) => {
v_4 = __f0;
v_5 = __f1;
t_6 = k_strata_kernel_schema_ObjectAction_action_977fa07f(v_5);
t_7 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(v_4)) };
r_8 = k_strata_kernel_rules_holds_power_ba340abd_u(a0, a1, t_6, t_7);
}
_ => {
__nm_trap();
}
}
}
r_13 = r_8;
}
__nm_Tstrata_kernel_rules_RolePower::C1(__f0, __f1, __f2, __f3) => {
v_9 = __f0;
v_10 = __f1;
v_11 = __f2;
v_12 = __f3;
r_13 = k_strata_kernel_rules_holds_policy_power_6059967a_u(a0, a1, v_10, v_11, v_12);
}
_ => {
__nm_trap();
}
}
}
return r_13;
}

pub fn k_strata_kernel_rules_may_confer_3bddaea8_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_RoleId) -> Tstrata_types_Check {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut x_1: Arc<String> = Arc::new(String::new());
let mut t_2: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_3: u8 = 0u8;
let mut t_4: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_5: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_6: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut r_10: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_11: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_12: Tstd_Tuple2_a25700ba = Tstd_Tuple2_a25700ba::__nm_zero();
let mut x_13: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_26: u8 = 0u8;
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: u8 = 0u8;
let mut t_30: u8 = 0u8;
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_37: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<String>>);
let mut t_38: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_39: u64 = 0u64;
let mut t_40: u64 = 0u64;
let mut x_42: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Big = Big::default();
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Big = Big::default();
let mut t_48: Big = Big::default();
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Tstd_Tuple2_18786e56 = Tstd_Tuple2_18786e56::__nm_zero();
let mut t_53: Tstd_Tuple2_18786e56 = Tstd_Tuple2_18786e56::__nm_zero();
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: u64 = 0u64;
let mut t_56: u64 = 0u64;
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut r_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut r_68: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut r_69: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut r_70: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
t_0 = k_strata_kernel_rules_may_confer_3bddaea8_u_k136d5e79();
x_1 = __nm_cat(t_0, &*{a2.f_0.clone()});
t_2 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_3 = k_strata_types_RoleId_eq_72a603d0_u(a2.clone(), t_2);
if (t_3) != 0 {
t_4 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_rules_roles_of_b70b3808_u(a0, a1);
t_6 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_7 = k_std_set_has_4580e789_u(t_4, t_5, t_6);
if (t_7) != 0 {
t_8 = k_strata_kernel_rules_may_confer_3bddaea8_u_kecbf9eb2();
r_10 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(x_1, t_8);
} else {
t_9 = k_strata_kernel_rules_may_confer_3bddaea8_u_kcfdaa2b8();
r_10 = k_strata_kernel_intent_Check_fail_a37ca752_u(x_1, t_9);
}
r_70 = r_10;
} else {
x_11 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(a0.f_5.clone(), a2.clone());
t_12 = k_strata_kernel_rules_missing_policy_power_4c70fa41_u(a0.clone(), a1.clone(), a2.clone());
x_13 = k_strata_kernel_rules_missing_grants_892c1137_u(a0, a1, x_11.clone());
t_14 = k_std_set_size_39a57594(x_11.clone());
t_15 = Big::S(0i64);
t_16 = __nm_beq(t_14, t_15);
t_17 = Big::S(0i64);
t_18 = __nm_beq(t_12.f_0.clone(), t_17);
t_19 = ((t_16) & (t_18));
if (t_19) != 0 {
t_20 = k_strata_kernel_rules_may_confer_3bddaea8_u_ked888b3b();
t_21 = k_strata_kernel_rules_may_confer_3bddaea8_u_k4c620f1a();
t_22 = __nm_cat(a2.f_0, &*{t_21});
t_23 = __nm_cat(t_20, &*{t_22});
r_69 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(x_1, t_23);
} else {
t_24 = k_std_set_size_39a57594(x_13.clone());
t_25 = Big::S(0i64);
t_26 = __nm_beq(t_24, t_25);
t_27 = __nm_bofu((((t_12.f_1.len() as u64)) as u128));
t_28 = Big::S(0i64);
t_29 = __nm_beq(t_27, t_28);
t_30 = ((t_26) & (t_29));
if (t_30) != 0 {
t_31 = k_strata_kernel_rules_may_confer_3bddaea8_u_k08b75151();
t_32 = k_strata_kernel_rules_may_confer_3bddaea8_u_k5a56a71b();
t_33 = __nm_cat(a2.f_0, &*{t_32});
t_34 = __nm_cat(t_31, &*{t_33});
r_68 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(x_1, t_34);
} else {
t_35 = k_std_set_elements_900ebbb8(x_13);
t_37 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<String> { k_strata_kernel_rules_may_confer_3bddaea8_u_l_36(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<String>>) };
t_38 = Arc::new(Vec::<Arc<String>>::new());
t_39 = 0u64;
t_40 = (t_35.len() as u64);
'l_L_41: loop {
__nm_tick("strata.kernel.rules.may_confer");
if ((((t_39) >= (t_40)) as u8)) != 0 {
break 'l_L_41;
} else {
}
{ let __v = (&*(t_37.clone()))(t_35[__nm_ix(t_39)].clone()); __nm_push("strata.kernel.rules.may_confer", &mut t_38, __v); }
t_39 = (t_39).wrapping_add(1u64);
}
x_42 = k_std_array_concat_2da9cacc_u(t_38, t_12.f_1);
t_43 = k_strata_kernel_rules_may_confer_3bddaea8_u_k6db2e23d();
t_44 = __nm_bofu((((x_42.len() as u64)) as u128));
t_45 = __nm_bdec(t_44);
t_46 = k_strata_kernel_rules_may_confer_3bddaea8_u_k430495c4();
t_47 = k_std_set_size_39a57594(x_11);
t_48 = __nm_badd(t_47, t_12.f_0);
t_49 = __nm_bdec(t_48);
t_50 = k_strata_kernel_rules_may_confer_3bddaea8_u_kf6f69fd1();
t_51 = k_strata_kernel_rules_may_confer_3bddaea8_u_k229a79c5();
t_52 = k_strata_kernel_rules_may_confer_3bddaea8_u_ka4c3f12a();
t_53 = t_52;
t_55 = 0u64;
t_56 = (x_42.len() as u64);
'l_L_57: loop {
__nm_tick("strata.kernel.rules.may_confer");
if ((((t_55) >= (t_56)) as u8)) != 0 {
break 'l_L_57;
} else {
}
t_54 = x_42[__nm_ix(t_55)].clone();
if (t_53.f_0) != 0 {
r_60 = t_54;
} else {
t_58 = k_strata_kernel_rules_may_confer_3bddaea8_u_k0d12880c();
t_59 = __nm_cat(t_58, &*{t_54});
r_60 = __nm_cat(t_53.f_1, &*{t_59});
}
t_53 = Tstd_Tuple2_18786e56 { f_0: 0u8, f_1: r_60 };
t_55 = (t_55).wrapping_add(1u64);
}
t_61 = __nm_cat(t_51, &*{t_53.f_1});
t_62 = __nm_cat(a2.f_0, &*{t_61});
t_63 = __nm_cat(t_50, &*{t_62});
t_64 = __nm_cat(t_49, &*{t_63});
t_65 = __nm_cat(t_46, &*{t_64});
t_66 = __nm_cat(t_45, &*{t_65});
t_67 = __nm_cat(t_43, &*{t_66});
r_68 = k_strata_kernel_intent_Check_fail_a37ca752_u(x_1, t_67);
}
r_69 = r_68;
}
r_70 = r_69;
}
return r_70;
}

fn k_strata_kernel_rules_may_confer_3bddaea8_u_k08b75151__nm_init() -> Arc<String> {
return Arc::new(String::from("holds every permission that role "));
}

pub fn k_strata_kernel_rules_may_confer_3bddaea8_u_k08b75151() -> Arc<String> { __nm_konst(5455098443695920283u64, "k_strata_kernel_rules_may_confer_3bddaea8_u_k08b75151", k_strata_kernel_rules_may_confer_3bddaea8_u_k08b75151__nm_init) }

fn k_strata_kernel_rules_may_confer_3bddaea8_u_k0d12880c__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_rules_may_confer_3bddaea8_u_k0d12880c() -> Arc<String> { __nm_konst(7941552612680771050u64, "k_strata_kernel_rules_may_confer_3bddaea8_u_k0d12880c", k_strata_kernel_rules_may_confer_3bddaea8_u_k0d12880c__nm_init) }

fn k_strata_kernel_rules_may_confer_3bddaea8_u_k136d5e79__nm_init() -> Arc<String> {
return Arc::new(String::from("permission:confer:"));
}

pub fn k_strata_kernel_rules_may_confer_3bddaea8_u_k136d5e79() -> Arc<String> { __nm_konst(9377960791236951283u64, "k_strata_kernel_rules_may_confer_3bddaea8_u_k136d5e79", k_strata_kernel_rules_may_confer_3bddaea8_u_k136d5e79__nm_init) }

fn k_strata_kernel_rules_may_confer_3bddaea8_u_k229a79c5__nm_init() -> Arc<String> {
return Arc::new(String::from(" grants: "));
}

pub fn k_strata_kernel_rules_may_confer_3bddaea8_u_k229a79c5() -> Arc<String> { __nm_konst(5268602410942085411u64, "k_strata_kernel_rules_may_confer_3bddaea8_u_k229a79c5", k_strata_kernel_rules_may_confer_3bddaea8_u_k229a79c5__nm_init) }

fn k_strata_kernel_rules_may_confer_3bddaea8_u_k430495c4__nm_init() -> Arc<String> {
return Arc::new(String::from(" of the "));
}

pub fn k_strata_kernel_rules_may_confer_3bddaea8_u_k430495c4() -> Arc<String> { __nm_konst(1941913891266640856u64, "k_strata_kernel_rules_may_confer_3bddaea8_u_k430495c4", k_strata_kernel_rules_may_confer_3bddaea8_u_k430495c4__nm_init) }

fn k_strata_kernel_rules_may_confer_3bddaea8_u_k4c620f1a__nm_init() -> Arc<String> {
return Arc::new(String::from(" grants no permission"));
}

pub fn k_strata_kernel_rules_may_confer_3bddaea8_u_k4c620f1a() -> Arc<String> { __nm_konst(2516435975454076100u64, "k_strata_kernel_rules_may_confer_3bddaea8_u_k4c620f1a", k_strata_kernel_rules_may_confer_3bddaea8_u_k4c620f1a__nm_init) }

fn k_strata_kernel_rules_may_confer_3bddaea8_u_k5a56a71b__nm_init() -> Arc<String> {
return Arc::new(String::from(" grants"));
}

pub fn k_strata_kernel_rules_may_confer_3bddaea8_u_k5a56a71b() -> Arc<String> { __nm_konst(3149808966632804693u64, "k_strata_kernel_rules_may_confer_3bddaea8_u_k5a56a71b", k_strata_kernel_rules_may_confer_3bddaea8_u_k5a56a71b__nm_init) }

fn k_strata_kernel_rules_may_confer_3bddaea8_u_k6db2e23d__nm_init() -> Arc<String> {
return Arc::new(String::from("lacks "));
}

pub fn k_strata_kernel_rules_may_confer_3bddaea8_u_k6db2e23d() -> Arc<String> { __nm_konst(12022586736225450197u64, "k_strata_kernel_rules_may_confer_3bddaea8_u_k6db2e23d", k_strata_kernel_rules_may_confer_3bddaea8_u_k6db2e23d__nm_init) }

fn k_strata_kernel_rules_may_confer_3bddaea8_u_ka4c3f12a__nm_init() -> Tstd_Tuple2_18786e56 {
return Tstd_Tuple2_18786e56 { f_0: 1u8, f_1: Arc::new(String::new()) };
}

pub fn k_strata_kernel_rules_may_confer_3bddaea8_u_ka4c3f12a() -> Tstd_Tuple2_18786e56 { __nm_konst(3054506367246319003u64, "k_strata_kernel_rules_may_confer_3bddaea8_u_ka4c3f12a", k_strata_kernel_rules_may_confer_3bddaea8_u_ka4c3f12a__nm_init) }

fn k_strata_kernel_rules_may_confer_3bddaea8_u_kcfdaa2b8__nm_init() -> Arc<String> {
return Arc::new(String::from("only an owner confers the owner role"));
}

pub fn k_strata_kernel_rules_may_confer_3bddaea8_u_kcfdaa2b8() -> Arc<String> { __nm_konst(5329082890477886317u64, "k_strata_kernel_rules_may_confer_3bddaea8_u_kcfdaa2b8", k_strata_kernel_rules_may_confer_3bddaea8_u_kcfdaa2b8__nm_init) }

fn k_strata_kernel_rules_may_confer_3bddaea8_u_kecbf9eb2__nm_init() -> Arc<String> {
return Arc::new(String::from("an owner confers owner"));
}

pub fn k_strata_kernel_rules_may_confer_3bddaea8_u_kecbf9eb2() -> Arc<String> { __nm_konst(7436566295165309797u64, "k_strata_kernel_rules_may_confer_3bddaea8_u_kecbf9eb2", k_strata_kernel_rules_may_confer_3bddaea8_u_kecbf9eb2__nm_init) }

fn k_strata_kernel_rules_may_confer_3bddaea8_u_ked888b3b__nm_init() -> Arc<String> {
return Arc::new(String::from("role "));
}

pub fn k_strata_kernel_rules_may_confer_3bddaea8_u_ked888b3b() -> Arc<String> { __nm_konst(10126233619106390050u64, "k_strata_kernel_rules_may_confer_3bddaea8_u_ked888b3b", k_strata_kernel_rules_may_confer_3bddaea8_u_ked888b3b__nm_init) }

fn k_strata_kernel_rules_may_confer_3bddaea8_u_kf6f69fd1__nm_init() -> Arc<String> {
return Arc::new(String::from(" permissions that role "));
}

pub fn k_strata_kernel_rules_may_confer_3bddaea8_u_kf6f69fd1() -> Arc<String> { __nm_konst(12216265412311712389u64, "k_strata_kernel_rules_may_confer_3bddaea8_u_kf6f69fd1", k_strata_kernel_rules_may_confer_3bddaea8_u_kf6f69fd1__nm_init) }

pub fn k_strata_kernel_rules_may_confer_3bddaea8_u_l_36(mut a0: Tstrata_types_Grant) -> Arc<String> {
return k_strata_kernel_rules_describe_grant_4372d5a7(a0);
}

pub fn k_strata_kernel_rules_missing_grants_892c1137_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstd_Set_1aa56dfa) -> Tstd_Set_1aa56dfa {
let mut x_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_3: u8 = 0u8;
let mut t_4: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_5: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut r_6: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
x_0 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.clone(), a1.clone());
t_1 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_3 = k_std_set_has_4580e789_u(t_1, x_0, t_2);
if (t_3) != 0 {
r_6 = k_std_set_empty_8023d987();
} else {
t_4 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_rules_effective_permission_f4c239b6_u(a0, a1);
r_6 = k_std_set_diff_3a92a483_u(t_4, a2, t_5);
}
return r_6;
}

pub fn k_strata_kernel_rules_missing_policy_power_4c70fa41_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_RoleId) -> Tstd_Tuple2_a25700ba {
let mut t_0: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut x_1: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_4: Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8> = (Arc::new(|_p0: Tstrata_types_PolicyDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>);
let mut x_5: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_6: Tstd_Tuple2_a25700ba = Tstd_Tuple2_a25700ba::__nm_zero();
let mut t_7: Tstd_Tuple2_a25700ba = Tstd_Tuple2_a25700ba::__nm_zero();
let mut t_8: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut x_12: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_13: Tstd_Tuple2_a25700ba = Tstd_Tuple2_a25700ba::__nm_zero();
let mut t_14: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut t_18: Big = Big::default();
let mut x_19: Big = Big::default();
let mut t_20: u8 = 0u8;
let mut t_21: Arc<String> = Arc::new(String::new());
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
let mut t_32: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_33: Tstd_Tuple2_a25700ba = Tstd_Tuple2_a25700ba::__nm_zero();
t_0 = a0.f_5.f_6.clone();
x_1 = k_std_map_values_8f64977d(t_0);
t_4 = { let __c0 = a2; (Arc::new(move |_a0: Tstrata_types_PolicyDef| -> u8 { k_strata_kernel_rules_missing_policy_power_4c70fa41_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>) };
x_5 = k_std_array_filter_9aff1004_u(t_4, x_1);
t_6 = k_strata_kernel_rules_missing_policy_power_4c70fa41_u_k561067ac();
t_7 = t_6;
t_9 = 0u64;
t_10 = (x_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.rules.missing_policy_powers");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = x_5[__nm_ix(t_9)].clone();
x_12 = k_std_set_elements_39aac489(t_8.f_3);
t_13 = t_7;
t_15 = 0u64;
t_16 = (x_12.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.rules.missing_policy_powers");
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = x_12[__nm_ix(t_15)].clone();
t_18 = Big::S(1i64);
x_19 = __nm_badd(t_13.f_0, t_18);
t_20 = k_strata_kernel_rules_holds_policy_power_6059967a_u(a0.clone(), a1.clone(), t_14.clone(), t_8.f_2.clone(), t_8.f_4.clone());
if (t_20) != 0 {
r_33 = Tstd_Tuple2_a25700ba { f_0: x_19, f_1: t_13.f_1 };
} else {
t_21 = k_strata_kernel_rules_missing_policy_power_4c70fa41_u_ka992ce5f();
t_22 = t_8.f_0.f_0.clone();
t_23 = k_strata_kernel_rules_missing_policy_power_4c70fa41_u_k110ebb24();
t_24 = k_strata_kernel_debug_types_Action_c1269c7d(t_14);
t_25 = k_strata_kernel_rules_missing_policy_power_4c70fa41_u_ke40a9fcc();
t_26 = k_strata_kernel_debug_types_Resource_2b5dfc2e(t_8.f_2.clone());
t_27 = __nm_cat(t_25, &*{t_26});
t_28 = __nm_cat(t_24, &*{t_27});
t_29 = __nm_cat(t_23, &*{t_28});
t_30 = __nm_cat(t_22, &*{t_29});
t_31 = __nm_cat(t_21, &*{t_30});
t_32 = { let mut __t = t_13.f_1; let __v = t_31; __nm_push("strata.kernel.rules.missing_policy_powers", &mut __t, __v); __t };
r_33 = Tstd_Tuple2_a25700ba { f_0: x_19, f_1: t_32 };
}
t_13 = r_33;
t_15 = (t_15).wrapping_add(1u64);
}
t_7 = t_13;
t_9 = (t_9).wrapping_add(1u64);
}
return t_7;
}

fn k_strata_kernel_rules_missing_policy_power_4c70fa41_u_k110ebb24__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_rules_missing_policy_power_4c70fa41_u_k110ebb24() -> Arc<String> { __nm_konst(14794297596722010003u64, "k_strata_kernel_rules_missing_policy_power_4c70fa41_u_k110ebb24", k_strata_kernel_rules_missing_policy_power_4c70fa41_u_k110ebb24__nm_init) }

fn k_strata_kernel_rules_missing_policy_power_4c70fa41_u_k561067ac__nm_init() -> Tstd_Tuple2_a25700ba {
let mut t_0: Big = Big::default();
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = Arc::new(Vec::<Arc<String>>::new());
return Tstd_Tuple2_a25700ba { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_rules_missing_policy_power_4c70fa41_u_k561067ac() -> Tstd_Tuple2_a25700ba { __nm_konst(15819646123592420898u64, "k_strata_kernel_rules_missing_policy_power_4c70fa41_u_k561067ac", k_strata_kernel_rules_missing_policy_power_4c70fa41_u_k561067ac__nm_init) }

fn k_strata_kernel_rules_missing_policy_power_4c70fa41_u_ka992ce5f__nm_init() -> Arc<String> {
return Arc::new(String::from("policy "));
}

pub fn k_strata_kernel_rules_missing_policy_power_4c70fa41_u_ka992ce5f() -> Arc<String> { __nm_konst(18361813589287354192u64, "k_strata_kernel_rules_missing_policy_power_4c70fa41_u_ka992ce5f", k_strata_kernel_rules_missing_policy_power_4c70fa41_u_ka992ce5f__nm_init) }

fn k_strata_kernel_rules_missing_policy_power_4c70fa41_u_ke40a9fcc__nm_init() -> Arc<String> {
return Arc::new(String::from(" on "));
}

pub fn k_strata_kernel_rules_missing_policy_power_4c70fa41_u_ke40a9fcc() -> Arc<String> { __nm_konst(11313760805111832532u64, "k_strata_kernel_rules_missing_policy_power_4c70fa41_u_ke40a9fcc", k_strata_kernel_rules_missing_policy_power_4c70fa41_u_ke40a9fcc__nm_init) }

pub fn k_strata_kernel_rules_missing_policy_power_4c70fa41_u_l_2(mut cp_3: Tstrata_types_RoleId, mut a0: Tstrata_types_PolicyDef) -> u8 {
return k_strata_types_RoleId_eq_72a603d0_u(a0.f_1, cp_3);
}

pub fn k_strata_kernel_rules_powers_added_d2e25d20_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SchemaChange) -> Arc<Vec<Tstd_Tuple2_4313eb96>> {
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
let mut t_19: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut x_22: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_23: Arc<Vec<Tstd_Tuple2_4313eb96>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Tstd_Tuple2_4313eb96>> = Arc::new(Vec::new());
let mut t_25: Tstrata_types_Permission = Tstrata_types_Permission::__nm_zero();
let mut t_26: u64 = 0u64;
let mut t_27: u64 = 0u64;
let mut t_29: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Tstd_Tuple2_4313eb96>> = Arc::new(Vec::new());
let mut t_31: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_32: u64 = 0u64;
let mut t_33: u64 = 0u64;
let mut t_35: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_36: u8 = 0u8;
let mut t_37: u8 = 0u8;
let mut t_38: Tstrata_kernel_rules_RolePower = Tstrata_kernel_rules_RolePower::__nm_zero();
let mut t_39: Tstd_Tuple2_4313eb96 = Tstd_Tuple2_4313eb96::__nm_zero();
let mut r_40: Arc<Vec<Tstd_Tuple2_4313eb96>> = Arc::new(Vec::new());
let mut r_41: Arc<Vec<Tstd_Tuple2_4313eb96>> = Arc::new(Vec::new());
let mut v_42: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_43: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>);
let mut x_44: Tstd_Option_827ff9e5 = Tstd_Option_827ff9e5::__nm_zero();
let mut t_60: Arc<dyn Fn(Tstrata_types_Action) -> u8> = (Arc::new(|_p0: Tstrata_types_Action| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> u8>);
let mut t_61: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut x_62: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_69: Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Tuple2_4313eb96> = (Arc::new(|_p0: Tstrata_types_Action| -> Tstd_Tuple2_4313eb96 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Tuple2_4313eb96>);
let mut t_70: Arc<Vec<Tstd_Tuple2_4313eb96>> = Arc::new(Vec::new());
let mut t_71: u64 = 0u64;
let mut t_72: u64 = 0u64;
let mut v_74: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_75: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_76: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_77: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_78: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_79: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_80: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_81: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_82: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_83: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_84: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_85: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_86: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_87: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_88: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_89: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_90: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_91: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_92: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_93: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_94: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_95: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_96: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_97: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_98: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_99: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_100: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_101: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_102: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_103: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_104: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_105: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_106: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_107: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_108: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_109: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_110: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_111: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_112: u8 = 0u8;
let mut v_113: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_114: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_115: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_116: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_117: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_118: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_119: Arc<String> = Arc::new(String::new());
let mut v_120: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_121: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_122: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_123: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_124: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_125: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_126: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_127: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_128: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_129: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_130: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_131: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_132: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_133: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_134: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_135: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_136: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_137: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_138: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_139: Arc<String> = Arc::new(String::new());
let mut v_140: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_141: Arc<String> = Arc::new(String::new());
let mut v_142: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_143: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_144: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_145: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_146: Arc<Vec<Tstd_Tuple2_4313eb96>> = Arc::new(Vec::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_2 = __f0;
v_3 = __f1;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_4 = __f0;
v_5 = __f1;
v_6 = __f2;
v_7 = __f3;
v_8 = __f4;
v_9 = __f5;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_10 = __f0;
v_11 = __f1;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_12 = __f0;
v_13 = __f1;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_14 = __f0;
v_15 = __f1;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_16 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_17 = __f0;
v_18 = __f1;
t_19 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_20 = k_std_map_has_17017063_u(t_19, a0.f_2.clone(), v_17.clone());
t_21 = ((t_20) ^ (1u8));
if (t_21) != 0 {
r_41 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
} else {
x_22 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(a0, v_17.clone());
t_23 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
t_24 = t_23;
t_26 = 0u64;
t_27 = (v_18.len() as u64);
'l_L_28: loop {
__nm_tick("strata.kernel.rules.powers_added");
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
t_25 = v_18[__nm_ix(t_26)].clone();
t_29 = k_strata_kernel_schema_Permission_grants_2675fc16(t_25);
t_30 = t_24;
t_32 = 0u64;
t_33 = (t_29.len() as u64);
'l_L_34: loop {
__nm_tick("strata.kernel.rules.powers_added");
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
t_31 = t_29[__nm_ix(t_32)].clone();
t_35 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_36 = k_std_set_has_81408bc7_u(t_35, x_22.clone(), t_31.clone());
t_37 = ((t_36) ^ (1u8));
if (t_37) != 0 {
t_38 = Tstrata_kernel_rules_RolePower { v: Arc::new(__nm_Tstrata_kernel_rules_RolePower::C0(t_31)) };
t_39 = Tstd_Tuple2_4313eb96 { f_0: v_17.clone(), f_1: t_38 };
r_40 = { let mut __t = t_30; let __v = t_39; __nm_push("strata.kernel.rules.powers_added", &mut __t, __v); __t };
} else {
r_40 = t_30;
}
t_30 = r_40;
t_32 = (t_32).wrapping_add(1u64);
}
t_24 = t_30;
t_26 = (t_26).wrapping_add(1u64);
}
r_41 = t_24;
}
r_146 = r_41;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_42 = __f0;
t_43 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { k_strata_types_PolicyId_cmp_5090e73e(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>) };
x_44 = k_std_map_get_6d22c7d4_u(t_43, a0.f_6, v_42.f_0.clone());
t_60 = { let __c0 = x_44; let __c1 = v_42.f_1.clone(); let __c2 = v_42.f_2.clone(); let __c3 = v_42.f_4.clone(); (Arc::new(move |_a0: Tstrata_types_Action| -> u8 { k_strata_kernel_rules_powers_added_d2e25d20_u_l_45(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> u8>) };
t_61 = k_std_set_elements_39aac489(v_42.f_3);
x_62 = k_std_array_filter_2c14c909_u(t_60, t_61);
t_69 = { let __c0 = v_42.f_1; let __c1 = v_42.f_0; let __c2 = v_42.f_2; let __c3 = v_42.f_4; (Arc::new(move |_a0: Tstrata_types_Action| -> Tstd_Tuple2_4313eb96 { k_strata_kernel_rules_powers_added_d2e25d20_u_l_63(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Tuple2_4313eb96>) };
t_70 = Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
t_71 = 0u64;
t_72 = (x_62.len() as u64);
'l_L_73: loop {
__nm_tick("strata.kernel.rules.powers_added");
if ((((t_71) >= (t_72)) as u8)) != 0 {
break 'l_L_73;
} else {
}
{ let __v = (&*(t_69.clone()))(x_62[__nm_ix(t_71)].clone()); __nm_push("strata.kernel.rules.powers_added", &mut t_70, __v); }
t_71 = (t_71).wrapping_add(1u64);
}
r_146 = t_70;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_74 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_75 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_76 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_77 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_78 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_79 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_80 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_81 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_82 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_83 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_84 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_85 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_86 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_87 = __f0;
v_88 = __f1;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_89 = __f0;
v_90 = __f1;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_91 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_92 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_93 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_94 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_95 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_96 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_97 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_98 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_99 = __f0;
v_100 = __f1;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_101 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_102 = __f0;
v_103 = __f1;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_104 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_105 = __f0;
v_106 = __f1;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_107 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_108 = __f0;
v_109 = __f1;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_110 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_111 = __f0;
v_112 = __f1;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_113 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_114 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_115 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_116 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_117 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_118 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_119 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_120 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_121 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_122 = __f0;
v_123 = __f1;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_124 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_125 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_126 = __f0;
v_127 = __f1;
v_128 = __f2;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_129 = __f0;
v_130 = __f1;
v_131 = __f2;
v_132 = __f3;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_133 = __f0;
v_134 = __f1;
v_135 = __f2;
v_136 = __f3;
v_137 = __f4;
v_138 = __f5;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_139 = __f0;
v_140 = __f1;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_141 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_142 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_143 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_144 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_145 = __f0;
r_146 = k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc();
}
_ => {
__nm_trap();
}
}
}
return r_146;
}

fn k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc__nm_init() -> Arc<Vec<Tstd_Tuple2_4313eb96>> {
return Arc::new(Vec::<Tstd_Tuple2_4313eb96>::new());
}

pub fn k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc() -> Arc<Vec<Tstd_Tuple2_4313eb96>> { __nm_konst(16878626897314452068u64, "k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc", k_strata_kernel_rules_powers_added_d2e25d20_u_kbb5e7ebc__nm_init) }

pub fn k_strata_kernel_rules_powers_added_d2e25d20_u_l_45(mut cp_46: Tstd_Option_827ff9e5, mut cp_48: Tstrata_types_RoleId, mut cp_50: Tstrata_types_Resource, mut cp_53: Tstd_Option_28e54c83, mut a0: Tstrata_types_Action) -> u8 {
let mut v_47: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_49: u8 = 0u8;
let mut t_51: u8 = 0u8;
let mut t_52: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>> = (Arc::new(|_p0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>);
let mut t_54: u8 = 0u8;
let mut t_55: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_56: u8 = 0u8;
let mut t_57: u8 = 0u8;
let mut t_58: u8 = 0u8;
let mut r_59: u8 = 0u8;
{ let __nm_s = cp_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_827ff9e5::C0 => {
r_59 = 0u8;
}
__nm_Tstd_Option_827ff9e5::C1(__f0) => {
v_47 = __f0;
t_49 = k_strata_types_RoleId_eq_72a603d0_u(v_47.f_1, cp_48);
t_51 = k_strata_types_Resource_eq_ea274497_u(v_47.f_2, cp_50);
t_52 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
t_54 = k_std_Option_eq_bcc6a724_u(t_52, v_47.f_4, cp_53);
t_55 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_56 = k_std_set_has_996aac9e_u(t_55, v_47.f_3, a0);
t_57 = ((t_54) & (t_56));
t_58 = ((t_51) & (t_57));
r_59 = ((t_49) & (t_58));
}
_ => {
__nm_trap();
}
}
}
return ((r_59) ^ (1u8));
}

pub fn k_strata_kernel_rules_powers_added_d2e25d20_u_l_63(mut cp_64: Tstrata_types_RoleId, mut cp_65: Tstrata_types_PolicyId, mut cp_66: Tstrata_types_Resource, mut cp_67: Tstd_Option_28e54c83, mut a0: Tstrata_types_Action) -> Tstd_Tuple2_4313eb96 {
let mut t_68: Tstrata_kernel_rules_RolePower = Tstrata_kernel_rules_RolePower::__nm_zero();
t_68 = Tstrata_kernel_rules_RolePower { v: Arc::new(__nm_Tstrata_kernel_rules_RolePower::C1(cp_65, a0, cp_66, cp_67)) };
return Tstd_Tuple2_4313eb96 { f_0: cp_64, f_1: t_68 };
}

pub fn k_strata_kernel_rules_resource_covers_f6c63b48_u(mut a0: Tstrata_types_Resource, mut a1: Tstrata_types_Resource) -> u8 {
let mut t_0: u8 = 0u8;
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_4: u8 = 0u8;
let mut v_5: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_6: u8 = 0u8;
let mut r_7: u8 = 0u8;
t_0 = k_strata_types_Resource_eq_ea274497_u(a0.clone(), a1.clone());
if (t_0) != 0 {
r_7 = 1u8;
} else {
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_1 = __f0;
r_6 = 0u8;
}
__nm_Tstrata_types_Resource::C1 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_2 = __f0;
r_4 = 1u8;
}
__nm_Tstrata_types_Resource::C1 => {
r_4 = 1u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_4 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_4 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_3 = __f0;
r_4 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_6 = r_4;
}
__nm_Tstrata_types_Resource::C2 => {
r_6 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_6 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_5 = __f0;
r_6 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_7 = r_6;
}
return r_7;
}

pub fn k_strata_kernel_schema_ObjectAction_action_977fa07f(mut a0: Tstrata_types_ObjectAction) -> Tstrata_types_Action {
let mut r_0: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ObjectAction::C0 => {
r_0 = k_strata_kernel_schema_ObjectAction_action_977fa07f_k6771e9e1();
}
__nm_Tstrata_types_ObjectAction::C1 => {
r_0 = k_strata_kernel_schema_ObjectAction_action_977fa07f_k7f83d03f();
}
__nm_Tstrata_types_ObjectAction::C2 => {
r_0 = k_strata_kernel_schema_ObjectAction_action_977fa07f_k41f42ca3();
}
__nm_Tstrata_types_ObjectAction::C3 => {
r_0 = k_strata_kernel_schema_ObjectAction_action_977fa07f_k5c25de19();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_schema_ObjectAction_action_977fa07f_k41f42ca3__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C2) };
}

pub fn k_strata_kernel_schema_ObjectAction_action_977fa07f_k41f42ca3() -> Tstrata_types_Action { __nm_konst(4790101331623386029u64, "k_strata_kernel_schema_ObjectAction_action_977fa07f_k41f42ca3", k_strata_kernel_schema_ObjectAction_action_977fa07f_k41f42ca3__nm_init) }

fn k_strata_kernel_schema_ObjectAction_action_977fa07f_k5c25de19__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C3) };
}

pub fn k_strata_kernel_schema_ObjectAction_action_977fa07f_k5c25de19() -> Tstrata_types_Action { __nm_konst(6679201179964042190u64, "k_strata_kernel_schema_ObjectAction_action_977fa07f_k5c25de19", k_strata_kernel_schema_ObjectAction_action_977fa07f_k5c25de19__nm_init) }

fn k_strata_kernel_schema_ObjectAction_action_977fa07f_k6771e9e1__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
}

pub fn k_strata_kernel_schema_ObjectAction_action_977fa07f_k6771e9e1() -> Tstrata_types_Action { __nm_konst(5635706059759399388u64, "k_strata_kernel_schema_ObjectAction_action_977fa07f_k6771e9e1", k_strata_kernel_schema_ObjectAction_action_977fa07f_k6771e9e1__nm_init) }

fn k_strata_kernel_schema_ObjectAction_action_977fa07f_k7f83d03f__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C1) };
}

pub fn k_strata_kernel_schema_ObjectAction_action_977fa07f_k7f83d03f() -> Tstrata_types_Action { __nm_konst(14287603954667240134u64, "k_strata_kernel_schema_ObjectAction_action_977fa07f_k7f83d03f", k_strata_kernel_schema_ObjectAction_action_977fa07f_k7f83d03f__nm_init) }

pub fn k_strata_kernel_schema_TenantSchema_all_in_f85f0ee1(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_types_InvitationDef>> {
let mut v_0: Tstd_Map_ba2d27d0 = Tstd_Map_ba2d27d0::__nm_zero();
let mut r_1: Arc<Vec<Tstrata_types_InvitationDef>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e14a480e::C0 => {
r_1 = k_strata_kernel_schema_TenantSchema_all_in_f85f0ee1_kcbee17d4();
}
__nm_Tstd_Option_e14a480e::C1(__f0) => {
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
let mut v_1032: Arc<String> = Arc::new(String::new());
let mut v_1033: Arc<String> = Arc::new(String::new());
let mut v_1034: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1035: Arc<String> = Arc::new(String::new());
let mut v_1036: Arc<String> = Arc::new(String::new());
let mut v_1037: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_1038: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_1032 = __f0;
r_1038 = 0u8;
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_1033 = __f0;
r_1038 = 0u8;
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_1034 = __f0;
r_1038 = 0u8;
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_1035 = __f0;
v_1036 = __f1;
r_1038 = 1u8;
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_1037 = __f0;
r_1038 = 0u8;
}
__nm_Tstrata_types_ArgSource::C5 => {
r_1038 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_1038;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_l_323(mut a0: Tstrata_types_FieldDef) -> u8 {
let mut v_324: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut r_325: u8 = 0u8;
{ let __nm_s = a0.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d492c3dc::C0 => {
r_325 = 0u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_324 = __f0;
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
let mut t_685: u8 = 0u8;
let mut t_686: u8 = 0u8;
let mut t_688: u8 = 0u8;
let mut t_690: u8 = 0u8;
let mut t_691: u8 = 0u8;
t_685 = k_strata_types_WorkflowId_eq_48098d37_u(a0.f_0, cp_684);
t_686 = ((t_685) ^ (1u8));
t_688 = k_strata_types_ObjectTypeId_eq_ee014195_u(a0.f_1, cp_687);
t_690 = k_strata_types_FieldId_eq_929a38f5_u(a0.f_2, cp_689);
t_691 = ((t_688) & (t_690));
return ((t_686) & (t_691));
}

pub fn k_strata_kernel_schema_WorkflowDef_states_4fe6fe87(mut a0: Tstrata_types_WorkflowDef) -> Tstd_Set_284063f7 {
let mut t_0: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_1: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_7: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
t_0 = a0.f_3;
t_2 = 0u64;
t_3 = (a0.f_4.len() as u64);
'l_L_4: loop {
__nm_tick("strata.kernel.schema.WorkflowDef.states");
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
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: u8 = 0u8;
let mut v_5: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_6: Arc<String> = Arc::new(String::new());
let mut v_7: Arc<String> = Arc::new(String::new());
let mut v_8: Arc<String> = Arc::new(String::new());
let mut v_9: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_11: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_12: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut v_13: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_14: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut v_15: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_16: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_17: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut v_20: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_21: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut v_24: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_25: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_26: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_27: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_28: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_29: u8 = 0u8;
let mut t_30: u8 = 0u8;
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_32: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_33: u8 = 0u8;
let mut t_34: u8 = 0u8;
let mut v_35: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_36: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_42: u8 = 0u8;
let mut t_43: u8 = 0u8;
let mut t_44: u8 = 0u8;
let mut t_45: u8 = 0u8;
let mut t_46: u8 = 0u8;
let mut t_47: u8 = 0u8;
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_50: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_51: u8 = 0u8;
let mut t_52: u8 = 0u8;
let mut t_53: u8 = 0u8;
let mut t_54: u8 = 0u8;
let mut v_55: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_56: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_57: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_58: u8 = 0u8;
let mut t_59: u8 = 0u8;
let mut v_60: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_61: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_62: u8 = 0u8;
let mut t_63: u8 = 0u8;
let mut v_64: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_65: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_66: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_67: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_68: u8 = 0u8;
let mut t_69: u8 = 0u8;
let mut v_70: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_71: u8 = 0u8;
let mut tcp_a0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.schema.mentions_field");
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0;
r_71 = 0u8;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0;
v_2 = __f1;
t_3 = k_strata_kernel_schema_mentions_field_f70e150d_kbb5a0724();
t_4 = k_std_str_starts_with_27c40306_u(v_2, t_3);
r_71 = ((t_4) ^ (1u8));
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_5 = __f0;
v_6 = __f1;
v_7 = __f2;
r_71 = 1u8;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_8 = __f0;
r_71 = 0u8;
}
__nm_Tstrata_types_Expr::C4 => {
r_71 = 0u8;
}
__nm_Tstrata_types_Expr::C5 => {
r_71 = 0u8;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_9 = __f0;
r_71 = 0u8;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_10 = __f0;
tcp_a0 = v_10;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_11 = __f0;
t_12 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_schema_mentions_field_f70e150d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
r_71 = k_std_array_any_69022441_u(t_12, v_11);
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_13 = __f0;
t_14 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_schema_mentions_field_f70e150d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
r_71 = k_std_array_any_69022441_u(t_14, v_13);
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_15 = __f0;
v_16 = __f1;
v_17 = __f2;
t_18 = k_strata_kernel_schema_mentions_field_f70e150d(v_16);
t_19 = k_strata_kernel_schema_mentions_field_f70e150d(v_17);
r_71 = ((t_18) | (t_19));
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_20 = __f0;
v_21 = __f1;
t_22 = k_strata_kernel_schema_mentions_field_f70e150d(v_20);
t_23 = k_strata_kernel_schema_mentions_field_f70e150d(v_21);
r_71 = ((t_22) | (t_23));
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_24 = __f0;
tcp_a0 = v_24;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_25 = __f0;
tcp_a0 = v_25;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_26 = __f0;
tcp_a0 = v_26;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_27 = __f0;
v_28 = __f1;
t_29 = k_strata_kernel_schema_mentions_field_f70e150d(v_27);
t_30 = k_strata_kernel_schema_mentions_field_f70e150d(v_28);
r_71 = ((t_29) | (t_30));
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_31 = __f0;
v_32 = __f1;
t_33 = k_strata_kernel_schema_mentions_field_f70e150d(v_31);
t_34 = k_strata_kernel_schema_mentions_field_f70e150d(v_32);
r_71 = ((t_33) | (t_34));
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_35 = __f0;
tcp_a0 = v_35;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_36 = __f0;
tcp_a0 = v_36;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_37 = __f0;
tcp_a0 = v_37;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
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
v_55 = __f0;
v_56 = __f1;
v_57 = __f2;
t_58 = k_strata_kernel_schema_mentions_field_f70e150d(v_56);
t_59 = k_strata_kernel_schema_mentions_field_f70e150d(v_57);
r_71 = ((t_58) | (t_59));
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_60 = __f0;
v_61 = __f1;
t_62 = k_strata_kernel_schema_mentions_field_f70e150d(v_60);
t_63 = k_strata_kernel_schema_mentions_field_f70e150d(v_61);
r_71 = ((t_62) | (t_63));
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_64 = __f0;
v_65 = __f1;
tcp_a0 = v_65;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_66 = __f0;
v_67 = __f1;
t_68 = k_strata_kernel_schema_mentions_field_f70e150d(v_66);
t_69 = k_strata_kernel_schema_mentions_field_f70e150d(v_67);
r_71 = ((t_68) | (t_69));
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_70 = __f0;
tcp_a0 = v_70;
a0 = tcp_a0;
continue 'l_tail;
}
_ => {
__nm_trap();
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

pub fn k_strata_kernel_scoped_MAX_SCOPED_ROLES_7f55dc31(mut a0: u8) -> Big {
return Big::S(10000i64);
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_Expr) -> Tstd_Option_01f6520e {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_2: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_7: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_8: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_9: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_10: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut x_11: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut t_12: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut x_13: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_14: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_15: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_16: u8 = 0u8;
let mut t_17: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_22: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut v_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: u8 = 0u8;
let mut t_26: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut t_33: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_37: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut r_38: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut r_39: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_72d7be2b_u(t_0, a0.f_1.clone(), a1.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_2 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_kbe33143f();
t_3 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_kac85548a();
t_4 = __nm_cat(t_3, &*{a1.f_0});
t_5 = Tstd_Tuple2_72ac6b2c { f_0: t_2, f_1: t_4 };
r_39 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_5)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_6 = __f0;
t_7 = k_std_set_empty_f00da84b();
t_8 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_9 = k_std_map_keys_ba6a3fde(a0.f_2);
t_10 = k_std_set_of_array_d69bd383_u(t_8, t_9);
x_11 = Tstrata_kernel_expr_TypeEnv { f_0: v_6.f_2, f_1: t_7, f_2: t_10, f_3: a0.f_1 };
t_12 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_11);
x_13 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(a2, t_12);
{ let __nm_s = x_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_14 = __f0;
t_15 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_k1b1a6052();
t_16 = k_strata_types_Shape_eq_003b5d33_u(v_14.clone(), t_15);
if (t_16) != 0 {
r_22 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_k57b9905f();
} else {
t_17 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_k5d112e11();
t_18 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_k9a11b436();
t_19 = k_strata_kernel_debug_types_Shape_d236c0b5(v_14);
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = Tstd_Tuple2_72ac6b2c { f_0: t_17, f_1: t_20 };
r_22 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_21)) };
}
r_38 = r_22;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_23 = __f0;
t_24 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_kd108e050();
t_25 = k_std_str_contains_d3ca5232_u(v_23.clone(), t_24);
if (t_25) != 0 {
t_26 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_k6b2af690();
t_27 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_k0deb764b();
t_28 = __nm_cat(t_27, &*{a1.f_0});
t_29 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_k21bafde5();
t_30 = __nm_cat(t_28, &*{t_29});
t_31 = __nm_cat(t_30, &*{v_23});
t_32 = Tstd_Tuple2_72ac6b2c { f_0: t_26, f_1: t_31 };
r_37 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_32)) };
} else {
t_33 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_k5d112e11();
t_34 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_kb362d489();
t_35 = __nm_cat(t_34, &*{v_23});
t_36 = Tstd_Tuple2_72ac6b2c { f_0: t_33, f_1: t_35 };
r_37 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_36)) };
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
_ => {
__nm_trap();
}
}
}
return r_39;
}

fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k0deb764b__nm_init() -> Arc<String> {
return Arc::new(String::from("the scope names a field "));
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k0deb764b() -> Arc<String> { __nm_konst(14017739942719757051u64, "k_strata_kernel_scoped_predicate_problem_cb79191d_u_k0deb764b", k_strata_kernel_scoped_predicate_problem_cb79191d_u_k0deb764b__nm_init) }

fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k1b1a6052__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k1b1a6052() -> Tstrata_types_Shape { __nm_konst(151859409924415991u64, "k_strata_kernel_scoped_predicate_problem_cb79191d_u_k1b1a6052", k_strata_kernel_scoped_predicate_problem_cb79191d_u_k1b1a6052__nm_init) }

fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k21bafde5__nm_init() -> Arc<String> {
return Arc::new(String::from(" does not declare: "));
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k21bafde5() -> Arc<String> { __nm_konst(703191802335265591u64, "k_strata_kernel_scoped_predicate_problem_cb79191d_u_k21bafde5", k_strata_kernel_scoped_predicate_problem_cb79191d_u_k21bafde5__nm_init) }

fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k57b9905f__nm_init() -> Tstd_Option_01f6520e {
return Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C0) };
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k57b9905f() -> Tstd_Option_01f6520e { __nm_konst(17061554798312351077u64, "k_strata_kernel_scoped_predicate_problem_cb79191d_u_k57b9905f", k_strata_kernel_scoped_predicate_problem_cb79191d_u_k57b9905f__nm_init) }

fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k5d112e11__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k5d112e11() -> Tstrata_types_ErrorKind { __nm_konst(1943309046847634114u64, "k_strata_kernel_scoped_predicate_problem_cb79191d_u_k5d112e11", k_strata_kernel_scoped_predicate_problem_cb79191d_u_k5d112e11__nm_init) }

fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k6b2af690__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C28) };
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k6b2af690() -> Tstrata_types_ErrorKind { __nm_konst(10235753917351057173u64, "k_strata_kernel_scoped_predicate_problem_cb79191d_u_k6b2af690", k_strata_kernel_scoped_predicate_problem_cb79191d_u_k6b2af690__nm_init) }

fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k9a11b436__nm_init() -> Arc<String> {
return Arc::new(String::from("a scope predicate is a truth value, not "));
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k9a11b436() -> Arc<String> { __nm_konst(15710768087015223540u64, "k_strata_kernel_scoped_predicate_problem_cb79191d_u_k9a11b436", k_strata_kernel_scoped_predicate_problem_cb79191d_u_k9a11b436__nm_init) }

fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_kac85548a__nm_init() -> Arc<String> {
return Arc::new(String::from("no object type "));
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_kac85548a() -> Arc<String> { __nm_konst(14216401337143419812u64, "k_strata_kernel_scoped_predicate_problem_cb79191d_u_kac85548a", k_strata_kernel_scoped_predicate_problem_cb79191d_u_kac85548a__nm_init) }

fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_kb362d489__nm_init() -> Arc<String> {
return Arc::new(String::from("the scope: "));
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_kb362d489() -> Arc<String> { __nm_konst(16368470621179999418u64, "k_strata_kernel_scoped_predicate_problem_cb79191d_u_kb362d489", k_strata_kernel_scoped_predicate_problem_cb79191d_u_kb362d489__nm_init) }

fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_kbe33143f__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_kbe33143f() -> Tstrata_types_ErrorKind { __nm_konst(5737526684795204750u64, "k_strata_kernel_scoped_predicate_problem_cb79191d_u_kbe33143f", k_strata_kernel_scoped_predicate_problem_cb79191d_u_kbe33143f__nm_init) }

fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_kd108e050__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown field"));
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_kd108e050() -> Arc<String> { __nm_konst(6956702800675046430u64, "k_strata_kernel_scoped_predicate_problem_cb79191d_u_kd108e050", k_strata_kernel_scoped_predicate_problem_cb79191d_u_kd108e050__nm_init) }

pub fn k_strata_kernel_scoped_problems_a1b41f88_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut v_0: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Big = Big::default();
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut r_12: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_13: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_14: Tstd_Map_3ac76d80 = Tstd_Map_3ac76d80::__nm_zero();
let mut t_15: Tstd_Tuple2_ab385f68 = Tstd_Tuple2_ab385f68::__nm_zero();
let mut t_16: Tstd_Tuple2_ab385f68 = Tstd_Tuple2_ab385f68::__nm_zero();
let mut t_17: Tstrata_types_ScopedRole = Tstrata_types_ScopedRole::__nm_zero();
let mut t_18: u64 = 0u64;
let mut t_19: u64 = 0u64;
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut x_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_33: u8 = 0u8;
let mut t_34: u8 = 0u8;
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut r_37: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_38: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_39: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_40: u8 = 0u8;
let mut t_41: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_42: u8 = 0u8;
let mut t_43: u8 = 0u8;
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut r_46: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_47: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_48: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut v_49: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut r_53: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_54: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_55: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_56: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>>>);
let mut t_57: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_58: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>>);
let mut t_59: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_60: Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple3_5490c036| -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>);
let mut t_61: Tstd_Tuple3_5490c036 = Tstd_Tuple3_5490c036::__nm_zero();
let mut t_62: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_63: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>>>);
let mut t_64: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_65: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>>);
let mut t_66: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_67: Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple3_5490c036| -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>);
let mut t_68: Tstd_Tuple3_5490c036 = Tstd_Tuple3_5490c036::__nm_zero();
let mut t_69: Big = Big::default();
let mut t_70: Big = Big::default();
let mut t_71: Big = Big::default();
let mut t_72: Big = Big::default();
let mut t_73: Tstd_Map_3ac76d80 = Tstd_Map_3ac76d80::__nm_zero();
let mut x_74: Tstd_Tuple2_ab385f68 = Tstd_Tuple2_ab385f68::__nm_zero();
let mut x_75: Tstd_Map_3ac76d80 = Tstd_Map_3ac76d80::__nm_zero();
let mut x_76: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_77: Arc<Vec<Tstd_Tuple2_beea50e4>> = Arc::new(Vec::new());
let mut t_78: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_79: Tstd_Tuple2_beea50e4 = Tstd_Tuple2_beea50e4::__nm_zero();
let mut t_80: u64 = 0u64;
let mut t_81: u64 = 0u64;
let mut t_83: Big = Big::default();
let mut t_84: u8 = 0u8;
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
let mut r_102: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_103: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_21.clone();
match &*__nm_s.v {
__nm_Tstd_Option_5ecd551b::C0 => {
r_103 = a1;
}
__nm_Tstd_Option_5ecd551b::C1(__f0) => {
v_0 = __f0.clone();
x_1 = __nm_bofu((((v_0.len() as u64)) as u128));
t_2 = k_strata_kernel_scoped_MAX_SCOPED_ROLES_7f55dc31(0u8);
t_3 = __nm_blt(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = k_strata_kernel_scoped_problems_a1b41f88_u_kad5d85f0();
t_5 = __nm_bdec(x_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_scoped_problems_a1b41f88_u_k763b13a9();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_scoped_MAX_SCOPED_ROLES_7f55dc31(0u8);
t_10 = __nm_bdec(t_9);
t_11 = __nm_cat(t_8, &*{t_10});
r_12 = { let mut __t = a1; let __v = t_11; __nm_push("strata.kernel.scoped.problems", &mut __t, __v); __t };
} else {
r_12 = a1;
}
x_13 = r_12;
t_14 = k_std_map_empty_6e9bd860();
t_15 = Tstd_Tuple2_ab385f68 { f_0: x_13, f_1: t_14 };
t_16 = t_15;
t_18 = 0u64;
t_19 = (v_0.len() as u64);
'l_L_20: loop {
__nm_tick("strata.kernel.scoped.problems");
if ((((t_18) >= (t_19)) as u8)) != 0 {
break 'l_L_20;
} else {
}
t_17 = v_0[__nm_ix(t_18)].clone();
t_21 = k_strata_kernel_scoped_problems_a1b41f88_u_k0d1aff5f();
t_22 = t_17.f_1.f_0.clone();
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = k_strata_kernel_scoped_problems_a1b41f88_u_k11ae878d();
t_25 = __nm_cat(t_23, &*{t_24});
t_26 = t_17.f_0.f_0.clone();
t_27 = __nm_cat(t_25, &*{t_26});
t_28 = k_strata_kernel_scoped_problems_a1b41f88_u_kd0c08288();
t_29 = __nm_cat(t_27, &*{t_28});
t_30 = t_17.f_2.f_0.clone();
x_31 = __nm_cat(t_29, &*{t_30});
t_32 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_33 = k_std_map_has_17017063_u(t_32, a0.f_2.clone(), t_17.f_1.clone());
t_34 = ((t_33) ^ (1u8));
if (t_34) != 0 {
t_35 = k_strata_kernel_scoped_problems_a1b41f88_u_k5647b34c();
t_36 = __nm_cat(x_31.clone(), &*{t_35});
r_37 = { let mut __t = t_16.f_0; let __v = t_36; __nm_push("strata.kernel.scoped.problems", &mut __t, __v); __t };
} else {
r_37 = t_16.f_0;
}
x_38 = r_37;
t_39 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_40 = k_strata_types_RoleId_eq_72a603d0_u(t_17.f_1.clone(), t_39);
t_41 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_42 = k_strata_types_RoleId_eq_72a603d0_u(t_17.f_1.clone(), t_41);
t_43 = ((t_40) | (t_42));
if (t_43) != 0 {
t_44 = k_strata_kernel_scoped_problems_a1b41f88_u_k439d24ba();
t_45 = __nm_cat(x_31.clone(), &*{t_44});
r_46 = { let mut __t = x_38; let __v = t_45; __nm_push("strata.kernel.scoped.problems", &mut __t, __v); __t };
} else {
r_46 = x_38;
}
x_47 = r_46;
t_48 = k_strata_kernel_scoped_predicate_problem_cb79191d_u(a0.clone(), t_17.f_2.clone(), t_17.f_3);
{ let __nm_s = t_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_01f6520e::C0 => {
r_53 = x_47;
}
__nm_Tstd_Option_01f6520e::C1(__f0) => {
v_49 = __f0;
t_50 = k_strata_kernel_scoped_problems_a1b41f88_u_k0d7ed6de();
t_51 = __nm_cat(x_31, &*{t_50});
t_52 = __nm_cat(t_51, &*{v_49.f_1});
r_53 = { let mut __t = x_47; let __v = t_52; __nm_push("strata.kernel.scoped.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_54 = r_53;
t_55 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_56 = k_std_Tuple3_cmp_10996f90(t_55);
t_57 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_58 = (&*(t_56))(t_57);
t_59 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_60 = (&*(t_58))(t_59);
t_61 = Tstd_Tuple3_5490c036 { f_0: t_17.f_0.clone(), f_1: t_17.f_1.clone(), f_2: t_17.f_2.clone() };
t_62 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_63 = k_std_Tuple3_cmp_10996f90(t_62);
t_64 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_65 = (&*(t_63))(t_64);
t_66 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_67 = (&*(t_65))(t_66);
t_68 = Tstd_Tuple3_5490c036 { f_0: t_17.f_0, f_1: t_17.f_1, f_2: t_17.f_2 };
t_69 = Big::S(0i64);
t_70 = k_std_map_get_or_5107f015_u(t_67, t_16.f_1.clone(), t_68, t_69);
t_71 = Big::S(1i64);
t_72 = __nm_badd(t_70, t_71);
t_73 = k_std_map_insert_4e160822_u(t_60, t_16.f_1, t_61, t_72);
t_16 = Tstd_Tuple2_ab385f68 { f_0: x_54, f_1: t_73 };
t_18 = (t_18).wrapping_add(1u64);
}
x_74 = t_16;
x_75 = x_74.f_1;
x_76 = x_74.f_0;
t_77 = k_std_map_entries_7e78d808(x_75);
t_78 = x_76;
t_80 = 0u64;
t_81 = (t_77.len() as u64);
'l_L_82: loop {
__nm_tick("strata.kernel.scoped.problems");
if ((((t_80) >= (t_81)) as u8)) != 0 {
break 'l_L_82;
} else {
}
t_79 = t_77[__nm_ix(t_80)].clone();
t_83 = Big::S(1i64);
t_84 = __nm_blt(t_83, t_79.f_1.clone());
if (t_84) != 0 {
t_85 = k_strata_kernel_scoped_problems_a1b41f88_u_k0d1aff5f();
t_86 = t_79.f_0.f_1.clone();
t_87 = __nm_cat(t_85, &*{t_86.f_0});
t_88 = k_strata_kernel_scoped_problems_a1b41f88_u_k11ae878d();
t_89 = __nm_cat(t_87, &*{t_88});
t_90 = t_79.f_0.f_0.clone();
t_91 = __nm_cat(t_89, &*{t_90.f_0});
t_92 = k_strata_kernel_scoped_problems_a1b41f88_u_kd0c08288();
t_93 = __nm_cat(t_91, &*{t_92});
t_94 = t_79.f_0.f_2;
t_95 = __nm_cat(t_93, &*{t_94.f_0});
t_96 = k_strata_kernel_scoped_problems_a1b41f88_u_k6f541b18();
t_97 = __nm_cat(t_95, &*{t_96});
t_98 = __nm_bdec(t_79.f_1);
t_99 = __nm_cat(t_97, &*{t_98});
t_100 = k_strata_kernel_scoped_problems_a1b41f88_u_k537c5a29();
t_101 = __nm_cat(t_99, &*{t_100});
r_102 = { let mut __t = t_78; let __v = t_101; __nm_push("strata.kernel.scoped.problems", &mut __t, __v); __t };
} else {
r_102 = t_78;
}
t_78 = r_102;
t_80 = (t_80).wrapping_add(1u64);
}
r_103 = t_78;
}
_ => {
__nm_trap();
}
}
}
return r_103;
}

fn k_strata_kernel_scoped_problems_a1b41f88_u_k0d1aff5f__nm_init() -> Arc<String> {
return Arc::new(String::from("scoped role "));
}

pub fn k_strata_kernel_scoped_problems_a1b41f88_u_k0d1aff5f() -> Arc<String> { __nm_konst(17436052673194944179u64, "k_strata_kernel_scoped_problems_a1b41f88_u_k0d1aff5f", k_strata_kernel_scoped_problems_a1b41f88_u_k0d1aff5f__nm_init) }

fn k_strata_kernel_scoped_problems_a1b41f88_u_k0d7ed6de__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_scoped_problems_a1b41f88_u_k0d7ed6de() -> Arc<String> { __nm_konst(3959273291056804988u64, "k_strata_kernel_scoped_problems_a1b41f88_u_k0d7ed6de", k_strata_kernel_scoped_problems_a1b41f88_u_k0d7ed6de__nm_init) }

fn k_strata_kernel_scoped_problems_a1b41f88_u_k11ae878d__nm_init() -> Arc<String> {
return Arc::new(String::from(" of "));
}

pub fn k_strata_kernel_scoped_problems_a1b41f88_u_k11ae878d() -> Arc<String> { __nm_konst(5258019429374340046u64, "k_strata_kernel_scoped_problems_a1b41f88_u_k11ae878d", k_strata_kernel_scoped_problems_a1b41f88_u_k11ae878d__nm_init) }

fn k_strata_kernel_scoped_problems_a1b41f88_u_k439d24ba__nm_init() -> Arc<String> {
return Arc::new(String::from(": the role is not narrowed by a scope"));
}

pub fn k_strata_kernel_scoped_problems_a1b41f88_u_k439d24ba() -> Arc<String> { __nm_konst(10187533014256102161u64, "k_strata_kernel_scoped_problems_a1b41f88_u_k439d24ba", k_strata_kernel_scoped_problems_a1b41f88_u_k439d24ba__nm_init) }

fn k_strata_kernel_scoped_problems_a1b41f88_u_k537c5a29__nm_init() -> Arc<String> {
return Arc::new(String::from(" times"));
}

pub fn k_strata_kernel_scoped_problems_a1b41f88_u_k537c5a29() -> Arc<String> { __nm_konst(15676234518647758090u64, "k_strata_kernel_scoped_problems_a1b41f88_u_k537c5a29", k_strata_kernel_scoped_problems_a1b41f88_u_k537c5a29__nm_init) }

fn k_strata_kernel_scoped_problems_a1b41f88_u_k5647b34c__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown role"));
}

pub fn k_strata_kernel_scoped_problems_a1b41f88_u_k5647b34c() -> Arc<String> { __nm_konst(3026168494524707773u64, "k_strata_kernel_scoped_problems_a1b41f88_u_k5647b34c", k_strata_kernel_scoped_problems_a1b41f88_u_k5647b34c__nm_init) }

fn k_strata_kernel_scoped_problems_a1b41f88_u_k6f541b18__nm_init() -> Arc<String> {
return Arc::new(String::from(" is assigned "));
}

pub fn k_strata_kernel_scoped_problems_a1b41f88_u_k6f541b18() -> Arc<String> { __nm_konst(16836875733721644542u64, "k_strata_kernel_scoped_problems_a1b41f88_u_k6f541b18", k_strata_kernel_scoped_problems_a1b41f88_u_k6f541b18__nm_init) }

fn k_strata_kernel_scoped_problems_a1b41f88_u_k763b13a9__nm_init() -> Arc<String> {
return Arc::new(String::from(" scoped role assignments is more than the maximum of "));
}

pub fn k_strata_kernel_scoped_problems_a1b41f88_u_k763b13a9() -> Arc<String> { __nm_konst(5063238339480672978u64, "k_strata_kernel_scoped_problems_a1b41f88_u_k763b13a9", k_strata_kernel_scoped_problems_a1b41f88_u_k763b13a9__nm_init) }

fn k_strata_kernel_scoped_problems_a1b41f88_u_kad5d85f0__nm_init() -> Arc<String> {
return Arc::new(String::from("limit: "));
}

pub fn k_strata_kernel_scoped_problems_a1b41f88_u_kad5d85f0() -> Arc<String> { __nm_konst(14431589993830641340u64, "k_strata_kernel_scoped_problems_a1b41f88_u_kad5d85f0", k_strata_kernel_scoped_problems_a1b41f88_u_kad5d85f0__nm_init) }

fn k_strata_kernel_scoped_problems_a1b41f88_u_kd0c08288__nm_init() -> Arc<String> {
return Arc::new(String::from(" on "));
}

pub fn k_strata_kernel_scoped_problems_a1b41f88_u_kd0c08288() -> Arc<String> { __nm_konst(15177502420725724422u64, "k_strata_kernel_scoped_problems_a1b41f88_u_kd0c08288", k_strata_kernel_scoped_problems_a1b41f88_u_kd0c08288__nm_init) }

pub fn k_strata_kernel_settings_MEMBER_NAMES_b8dc7a3a(mut a0: u8) -> Arc<String> {
return k_strata_kernel_settings_MEMBER_NAMES_b8dc7a3a_ka3d941d6();
}

fn k_strata_kernel_settings_MEMBER_NAMES_b8dc7a3a_ka3d941d6__nm_init() -> Arc<String> {
return Arc::new(String::from("member_names"));
}

pub fn k_strata_kernel_settings_MEMBER_NAMES_b8dc7a3a_ka3d941d6() -> Arc<String> { __nm_konst(7348296301315742753u64, "k_strata_kernel_settings_MEMBER_NAMES_b8dc7a3a_ka3d941d6", k_strata_kernel_settings_MEMBER_NAMES_b8dc7a3a_ka3d941d6__nm_init) }

pub fn k_strata_kernel_settings_PLATFORM_SETTINGS_4a77ca1f(mut a0: u8) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_settings_PLATFORM_SETTINGS_4a77ca1f_kacb42663();
t_1 = k_strata_kernel_settings_MEMBER_NAMES_b8dc7a3a(0u8);
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.settings.PLATFORM_SETTINGS", &mut __t, __v); __t };
}

fn k_strata_kernel_settings_PLATFORM_SETTINGS_4a77ca1f_kacb42663__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_settings_PLATFORM_SETTINGS_4a77ca1f_kacb42663() -> Arc<Vec<Arc<String>>> { __nm_konst(15939319361315318318u64, "k_strata_kernel_settings_PLATFORM_SETTINGS_4a77ca1f_kacb42663", k_strata_kernel_settings_PLATFORM_SETTINGS_4a77ca1f_kacb42663__nm_init) }

pub fn k_strata_kernel_settings_definition_4873b07d_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SettingId) -> Tstd_Option_81423e43 {
let mut x_0: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut v_1: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut r_3: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut x_4: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_SettingDef>> = Arc::new(Vec::new());
let mut t_6: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut t_7: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut t_8: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: u8 = 0u8;
let mut r_13: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut v_14: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut r_15: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut v_16: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut r_17: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
x_0 = a0.f_13;
{ let __nm_s = x_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d569fa66::C0 => {
r_3 = k_strata_kernel_settings_definition_4873b07d_u_k42c17bab();
}
__nm_Tstd_Option_d569fa66::C1(__f0) => {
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
t_5 = k_strata_kernel_settings_platform_definiti_0b489131(0u8);
t_6 = k_strata_kernel_settings_definition_4873b07d_u_k42c17bab();
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.settings.definition");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
{ let __nm_s = t_7.clone();
match &*__nm_s.v {
__nm_Tstd_Option_81423e43::C0 => {
t_12 = k_strata_types_SettingId_eq_2c123bba_u(t_8.f_0.clone(), a1.clone());
if (t_12) != 0 {
r_13 = Tstd_Option_81423e43 { v: Arc::new(__nm_Tstd_Option_81423e43::C1(t_8)) };
} else {
r_13 = k_strata_kernel_settings_definition_4873b07d_u_k42c17bab();
}
r_15 = r_13;
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
v_14 = __f0.clone();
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

pub fn k_strata_kernel_settings_is_setting_change_2af0567c(mut a0: Tstrata_types_SchemaChange) -> u8 {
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
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_38 = __f0;
r_92 = 1u8;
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
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_75 = __f0;
v_76 = __f1;
v_77 = __f2;
v_78 = __f3;
r_92 = 0u8;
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

pub fn k_strata_kernel_settings_platform_definiti_0b489131(mut a0: u8) -> Arc<Vec<Tstrata_types_SettingDef>> {
let mut t_0: Arc<Vec<Tstrata_types_SettingDef>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_4: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_5: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_6: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_7: Tstd_Option_0a901e80 = Tstd_Option_0a901e80::__nm_zero();
let mut t_8: Tstd_Option_3c059af0 = Tstd_Option_3c059af0::__nm_zero();
let mut t_9: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_10: Tstd_Option_94b86190 = Tstd_Option_94b86190::__nm_zero();
let mut t_11: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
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
let mut t_0: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_7: Tstrata_types_SettingAllowed = Tstrata_types_SettingAllowed::__nm_zero();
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

pub fn k_strata_kernel_settings_view_argument_pro_ad5724a0_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SettingId) -> Tstd_Option_ac72a09a {
return k_strata_kernel_definitions_setting_refere_52ff3485_u(a0, a1);
}

pub fn k_strata_kernel_transition_Draft_reject_11a534ca_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_ErrorKind, mut a2: Arc<String>) -> Tstrata_types_DomainError {
let mut t_1: Arc<dyn Fn(Tstrata_types_Check) -> u8> = (Arc::new(|_p0: Tstrata_types_Check| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Check) -> u8>);
let mut x_2: u8 = 0u8;
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut x_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut r_8: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_9: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_10: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
t_1 = { (Arc::new(move |_a0: Tstrata_types_Check| -> u8 { k_strata_kernel_transition_Draft_reject_11a534ca_u_l_0(_a0) }) as Arc<dyn Fn(Tstrata_types_Check) -> u8>) };
x_2 = k_std_array_all_18fb828a_u(t_1, a0.f_6.clone());
t_3 = k_strata_kernel_transition_Draft_reject_11a534ca_u_k6cf94d41();
t_4 = k_strata_kernel_debug_types_ErrorKind_76831db8(a1.clone());
t_5 = k_strata_kernel_transition_snake_case_e1b9ced2(t_4);
x_6 = __nm_cat(t_3, &*{t_5});
if (x_2) != 0 {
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

pub fn k_strata_kernel_transition_Draft_require_932cbb15_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_Action, mut a2: Tstrata_types_Resource, mut a3: Tstrata_kernel_rules_Subject) -> Tstd_Tuple2_3701589a {
let mut x_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_1: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_2: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_3: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_4: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut x_5: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_6: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_7: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_8: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_19: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_20: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_21: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_22: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_23: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut r_24: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
x_0 = a0.f_0.f_5.clone();
x_1 = a0.f_1.f_1.clone();
x_2 = a0.f_1.f_3.clone();
t_3 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a0.f_2.clone())) };
x_4 = k_strata_kernel_rules_authorize_needing_68404312_u(a0.f_0.clone(), x_0, x_1.clone(), x_2, a1.clone(), a2.clone(), a3, t_3);
x_5 = k_std_array_concat_a022c4f7_u(a0.f_6, x_4.f_1);
x_6 = Tstrata_kernel_transition_Draft { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: x_5, f_7: a0.f_7 };
if (x_4.f_0) != 0 {
t_7 = k_strata_kernel_transition_Draft_require_932cbb15_u_k3baf4c9b();
r_24 = Tstd_Tuple2_3701589a { f_0: t_7, f_1: x_6 };
} else {
{ let __nm_s = x_4.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
t_8 = k_strata_kernel_transition_Draft_require_932cbb15_u_kb2dada45();
t_9 = k_strata_kernel_debug_types_Principal_e782b42d(x_1);
t_10 = k_strata_kernel_transition_Draft_require_932cbb15_u_k1ab6d111();
t_11 = k_strata_kernel_debug_types_Action_c1269c7d(a1);
t_12 = k_strata_kernel_transition_Draft_require_932cbb15_u_k3a543d03();
t_13 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a2);
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = __nm_cat(t_11, &*{t_14});
t_16 = __nm_cat(t_10, &*{t_15});
t_17 = __nm_cat(t_9, &*{t_16});
t_18 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_6.clone(), t_8, t_17);
t_19 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_18)) };
r_23 = Tstd_Tuple2_3701589a { f_0: t_19, f_1: x_6 };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_20 = __f0;
t_21 = k_strata_kernel_rules_insufficient_f1fa08ec(v_20);
t_22 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_21)) };
r_23 = Tstd_Tuple2_3701589a { f_0: t_22, f_1: x_6 };
}
_ => {
__nm_trap();
}
}
}
r_24 = r_23;
}
return r_24;
}

fn k_strata_kernel_transition_Draft_require_932cbb15_u_k1ab6d111__nm_init() -> Arc<String> {
return Arc::new(String::from(" may not "));
}

pub fn k_strata_kernel_transition_Draft_require_932cbb15_u_k1ab6d111() -> Arc<String> { __nm_konst(12333144140752275509u64, "k_strata_kernel_transition_Draft_require_932cbb15_u_k1ab6d111", k_strata_kernel_transition_Draft_require_932cbb15_u_k1ab6d111__nm_init) }

fn k_strata_kernel_transition_Draft_require_932cbb15_u_k3a543d03__nm_init() -> Arc<String> {
return Arc::new(String::from(" "));
}

pub fn k_strata_kernel_transition_Draft_require_932cbb15_u_k3a543d03() -> Arc<String> { __nm_konst(11246590503325332862u64, "k_strata_kernel_transition_Draft_require_932cbb15_u_k3a543d03", k_strata_kernel_transition_Draft_require_932cbb15_u_k3a543d03__nm_init) }

fn k_strata_kernel_transition_Draft_require_932cbb15_u_k3baf4c9b__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_transition_Draft_require_932cbb15_u_k3baf4c9b() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(2407705408584851929u64, "k_strata_kernel_transition_Draft_require_932cbb15_u_k3baf4c9b", k_strata_kernel_transition_Draft_require_932cbb15_u_k3baf4c9b__nm_init) }

fn k_strata_kernel_transition_Draft_require_932cbb15_u_kb2dada45__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
}

pub fn k_strata_kernel_transition_Draft_require_932cbb15_u_kb2dada45() -> Tstrata_types_ErrorKind { __nm_konst(5705693705123695989u64, "k_strata_kernel_transition_Draft_require_932cbb15_u_kb2dada45", k_strata_kernel_transition_Draft_require_932cbb15_u_kb2dada45__nm_init) }

pub fn k_strata_kernel_transition_assess_changes__4a28f3b6_u(mut a0: Big, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>, mut a2: Tstd_Tuple3_a2a81e51) -> Arc<Vec<Tstd_Tuple5_c2e1e322>> {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut x_2: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut x_3: Tstrata_kernel_dependencies_ChangeClass = Tstrata_kernel_dependencies_ChangeClass::__nm_zero();
let mut x_4: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut r_5: u8 = 0u8;
let mut x_6: u8 = 0u8;
let mut x_7: Tstrata_kernel_dependencies_DependencyGraph = Tstrata_kernel_dependencies_DependencyGraph::__nm_zero();
let mut t_8: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut r_9: Tstd_Option_feeb1bd6 = Tstd_Option_feeb1bd6::__nm_zero();
let mut x_10: Tstd_Option_feeb1bd6 = Tstd_Option_feeb1bd6::__nm_zero();
let mut t_11: Tstd_Tuple2_5af82ece = Tstd_Tuple2_5af82ece::__nm_zero();
let mut v_12: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut v_13: Arc<String> = Arc::new(String::new());
let mut r_14: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut r_15: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut x_16: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut x_17: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_18: Arc<String> = Arc::new(String::new());
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: Tstd_Tuple5_c2e1e322 = Tstd_Tuple5_c2e1e322::__nm_zero();
let mut t_22: Arc<Vec<Tstd_Tuple5_c2e1e322>> = Arc::new(Vec::new());
let mut t_23: Tstd_Tuple3_a2a81e51 = Tstd_Tuple3_a2a81e51::__nm_zero();
let mut v_24: Arc<String> = Arc::new(String::new());
let mut r_25: Arc<Vec<Tstd_Tuple5_c2e1e322>> = Arc::new(Vec::new());
let mut r_26: Arc<Vec<Tstd_Tuple5_c2e1e322>> = Arc::new(Vec::new());
let mut tcp_a0: Big = Big::default();
let mut tcp_a1: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut tcp_a2: Tstd_Tuple3_a2a81e51 = Tstd_Tuple3_a2a81e51::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.transition.assess_changes/loop0");
t_0 = __nm_ble(a0.clone(), a2.f_0.clone());
if (t_0) != 0 {
r_26 = a2.f_2;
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
x_7 = k_strata_kernel_dependencies_DependencyGra_2f45dfad(a2.f_1.clone());
t_8 = k_strata_kernel_dependencies_impact_betwee_82a95028_u(x_4.clone(), x_7.clone(), x_7.clone());
r_9 = Tstd_Option_feeb1bd6 { v: Arc::new(__nm_Tstd_Option_feeb1bd6::C1(t_8)) };
} else {
r_9 = k_strata_kernel_transition_assess_changes__4a28f3b6_u_k781525da();
}
x_10 = r_9;
if (x_6) != 0 {
t_11 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u(x_2.clone(), a2.f_1.clone());
{ let __nm_s = t_11.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af8d8444::C0(__f0) => {
v_12 = __f0;
r_14 = v_12;
}
__nm_Tstrata_types_Result_af8d8444::C1(__f0) => {
v_13 = __f0;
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
v_24 = __f0;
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

pub fn k_strata_kernel_transition_assess_changes_d7975aed_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>, mut a2: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_kernel_dependencies_Assessment>> {
let mut x_0: Big = Big::default();
let mut x_1: Tstrata_kernel_dependencies_DependencyGraph = Tstrata_kernel_dependencies_DependencyGraph::__nm_zero();
let mut x_2: Tstrata_kernel_dependencies_DependencyGraph = Tstrata_kernel_dependencies_DependencyGraph::__nm_zero();
let mut x_3: Arc<Vec<Tstd_Tuple4_6e012bfc>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Arc<Vec<Tstd_Tuple5_c2e1e322>> = Arc::new(Vec::new());
let mut t_6: Tstd_Tuple3_a2a81e51 = Tstd_Tuple3_a2a81e51::__nm_zero();
let mut x_7: Arc<Vec<Tstd_Tuple5_c2e1e322>> = Arc::new(Vec::new());
let mut t_12: Arc<dyn Fn(Tstd_Tuple5_c2e1e322) -> Tstrata_kernel_dependencies_Assessment> = (Arc::new(|_p0: Tstd_Tuple5_c2e1e322| -> Tstrata_kernel_dependencies_Assessment { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple5_c2e1e322) -> Tstrata_kernel_dependencies_Assessment>);
let mut t_13: Arc<Vec<Tstrata_kernel_dependencies_Assessment>> = Arc::new(Vec::new());
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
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

pub fn k_strata_kernel_transition_effective_owner_2b882dbe_u(mut a0: Tstd_Map_b4c7e4e8, mut a1: Tstrata_types_TenantSchema) -> Tstd_Set_129b97bf {
let mut t_0: Arc<Vec<Tstrata_types_TeamDef>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_2: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_3: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_4: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_9: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_10: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_11: u64 = 0u64;
let mut t_12: u64 = 0u64;
let mut t_14: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_15: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_16: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_17: u64 = 0u64;
let mut t_18: u64 = 0u64;
let mut t_20: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_21: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_22: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_23: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_24: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_25: u64 = 0u64;
let mut t_26: u64 = 0u64;
let mut t_28: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_29: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_30: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_31: u8 = 0u8;
let mut t_32: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut r_33: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
t_0 = k_strata_kernel_schema_TenantSchema_all_te_331d645c(a1.clone());
t_1 = k_std_map_keys_3a6562bb(a0.clone());
t_2 = k_std_set_empty_f826041f();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.transition.effective_owners");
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

pub fn k_strata_kernel_transition_require_capabil_46260479_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Arc<String>) -> Tstd_Tuple2_3701589a {
let mut t_0: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_2: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_3: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_4: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_11: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_12: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_13: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_19: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_20: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_21: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_25: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_26: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
t_0 = a0.f_1.f_1.clone();
t_1 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_2 = k_std_set_empty_8023d987();
t_3 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(a1.clone())) };
t_4 = k_std_set_insert_1ab7fcf5_u(t_1, t_2, t_3);
t_5 = k_strata_kernel_rules_holds_any_eacfda35_u(a0.f_0.clone(), t_0, t_4);
if (t_5) != 0 {
t_6 = k_strata_kernel_transition_require_capabil_46260479_u_k162cc84d();
t_7 = __nm_cat(t_6, &*{a1.clone()});
t_8 = k_strata_kernel_transition_require_capabil_46260479_u_ka5e62f5b();
t_9 = __nm_cat(t_8, &*{a1});
t_10 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_7, t_9);
t_11 = { let mut __t = a0.f_6; let __v = t_10; __nm_push("strata.kernel.transition.require_capability", &mut __t, __v); __t };
x_12 = Tstrata_kernel_transition_Draft { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: t_11, f_7: a0.f_7 };
t_13 = k_strata_kernel_transition_require_capabil_46260479_u_ka73229e9();
r_26 = Tstd_Tuple2_3701589a { f_0: t_13, f_1: x_12 };
} else {
t_14 = k_strata_kernel_transition_require_capabil_46260479_u_k162cc84d();
t_15 = __nm_cat(t_14, &*{a1.clone()});
t_16 = k_strata_kernel_transition_require_capabil_46260479_u_ka852a50d();
t_17 = __nm_cat(t_16, &*{a1.clone()});
t_18 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_15, t_17);
t_19 = { let mut __t = a0.f_6; let __v = t_18; __nm_push("strata.kernel.transition.require_capability", &mut __t, __v); __t };
x_20 = Tstrata_kernel_transition_Draft { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: t_19, f_7: a0.f_7 };
t_21 = k_strata_kernel_transition_require_capabil_46260479_u_k57140881();
t_22 = k_strata_kernel_transition_require_capabil_46260479_u_k46bbbdb4();
t_23 = __nm_cat(t_22, &*{a1});
t_24 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_20.clone(), t_21, t_23);
t_25 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_24)) };
r_26 = Tstd_Tuple2_3701589a { f_0: t_25, f_1: x_20 };
}
return r_26;
}

fn k_strata_kernel_transition_require_capabil_46260479_u_k162cc84d__nm_init() -> Arc<String> {
return Arc::new(String::from("permission:capability:"));
}

pub fn k_strata_kernel_transition_require_capabil_46260479_u_k162cc84d() -> Arc<String> { __nm_konst(6812053134922364152u64, "k_strata_kernel_transition_require_capabil_46260479_u_k162cc84d", k_strata_kernel_transition_require_capabil_46260479_u_k162cc84d__nm_init) }

fn k_strata_kernel_transition_require_capabil_46260479_u_k46bbbdb4__nm_init() -> Arc<String> {
return Arc::new(String::from("the change needs the capability "));
}

pub fn k_strata_kernel_transition_require_capabil_46260479_u_k46bbbdb4() -> Arc<String> { __nm_konst(5122982774353850172u64, "k_strata_kernel_transition_require_capabil_46260479_u_k46bbbdb4", k_strata_kernel_transition_require_capabil_46260479_u_k46bbbdb4__nm_init) }

fn k_strata_kernel_transition_require_capabil_46260479_u_k57140881__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
}

pub fn k_strata_kernel_transition_require_capabil_46260479_u_k57140881() -> Tstrata_types_ErrorKind { __nm_konst(12102067981446487143u64, "k_strata_kernel_transition_require_capabil_46260479_u_k57140881", k_strata_kernel_transition_require_capabil_46260479_u_k57140881__nm_init) }

fn k_strata_kernel_transition_require_capabil_46260479_u_ka5e62f5b__nm_init() -> Arc<String> {
return Arc::new(String::from("holds "));
}

pub fn k_strata_kernel_transition_require_capabil_46260479_u_ka5e62f5b() -> Arc<String> { __nm_konst(14766613762673435077u64, "k_strata_kernel_transition_require_capabil_46260479_u_ka5e62f5b", k_strata_kernel_transition_require_capabil_46260479_u_ka5e62f5b__nm_init) }

fn k_strata_kernel_transition_require_capabil_46260479_u_ka73229e9__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_transition_require_capabil_46260479_u_ka73229e9() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(17754823341772648416u64, "k_strata_kernel_transition_require_capabil_46260479_u_ka73229e9", k_strata_kernel_transition_require_capabil_46260479_u_ka73229e9__nm_init) }

fn k_strata_kernel_transition_require_capabil_46260479_u_ka852a50d__nm_init() -> Arc<String> {
return Arc::new(String::from("does not hold "));
}

pub fn k_strata_kernel_transition_require_capabil_46260479_u_ka852a50d() -> Arc<String> { __nm_konst(10068142210942322006u64, "k_strata_kernel_transition_require_capabil_46260479_u_ka852a50d", k_strata_kernel_transition_require_capabil_46260479_u_ka852a50d__nm_init) }

pub fn k_strata_kernel_transition_require_conferr_c2af8fb6_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Arc<Vec<Tstrata_types_RoleId>>) -> Tstd_Tuple2_3701589a {
let mut t_0: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_1: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_2: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_3: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut v_7: u8 = 0u8;
let mut t_8: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_9: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut x_10: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_11: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_13: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_14: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_15: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_22: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_23: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_24: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_25: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_26: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
t_0 = k_strata_kernel_transition_require_conferr_c2af8fb6_u_k0a7440ca();
t_1 = Tstd_Tuple2_3701589a { f_0: t_0, f_1: a0 };
t_2 = t_1;
t_4 = 0u64;
t_5 = (a1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.transition.require_conferrable");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a1[__nm_ix(t_4)].clone();
{ let __nm_s = t_2.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_7 = __f0;
t_8 = t_2.f_1.f_0.clone();
t_9 = t_2.f_1.f_1.clone();
x_10 = k_strata_kernel_rules_may_confer_3bddaea8_u(t_8, t_9.f_1, t_3.clone());
t_11 = t_2.f_1.f_6.clone();
t_12 = { let mut __t = t_11; let __v = x_10.clone(); __nm_push("strata.kernel.transition.require_conferrable", &mut __t, __v); __t };
x_13 = Tstrata_kernel_transition_Draft { f_6: t_12, ..t_2.f_1 };
if (x_10.f_1) != 0 {
t_14 = k_strata_kernel_transition_require_conferr_c2af8fb6_u_k0a7440ca();
r_23 = Tstd_Tuple2_3701589a { f_0: t_14, f_1: x_13 };
} else {
t_15 = k_strata_kernel_transition_require_conferr_c2af8fb6_u_k6665dfe6();
t_16 = k_strata_kernel_transition_require_conferr_c2af8fb6_u_k35f7f8b6();
t_17 = __nm_cat(t_16, &*{t_3.f_0});
t_18 = k_strata_kernel_transition_require_conferr_c2af8fb6_u_kd146ca39();
t_19 = __nm_cat(t_17, &*{t_18});
t_20 = __nm_cat(t_19, &*{x_10.f_2});
t_21 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_13.clone(), t_15, t_20);
t_22 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_21)) };
r_23 = Tstd_Tuple2_3701589a { f_0: t_22, f_1: x_13 };
}
r_26 = r_23;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_24 = __f0;
t_25 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_24)) };
r_26 = Tstd_Tuple2_3701589a { f_0: t_25, f_1: t_2.f_1 };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_26;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

fn k_strata_kernel_transition_require_conferr_c2af8fb6_u_k0a7440ca__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_transition_require_conferr_c2af8fb6_u_k0a7440ca() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(15371523602894101253u64, "k_strata_kernel_transition_require_conferr_c2af8fb6_u_k0a7440ca", k_strata_kernel_transition_require_conferr_c2af8fb6_u_k0a7440ca__nm_init) }

fn k_strata_kernel_transition_require_conferr_c2af8fb6_u_k35f7f8b6__nm_init() -> Arc<String> {
return Arc::new(String::from("may not confer role "));
}

pub fn k_strata_kernel_transition_require_conferr_c2af8fb6_u_k35f7f8b6() -> Arc<String> { __nm_konst(12812484118886563577u64, "k_strata_kernel_transition_require_conferr_c2af8fb6_u_k35f7f8b6", k_strata_kernel_transition_require_conferr_c2af8fb6_u_k35f7f8b6__nm_init) }

fn k_strata_kernel_transition_require_conferr_c2af8fb6_u_k6665dfe6__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
}

pub fn k_strata_kernel_transition_require_conferr_c2af8fb6_u_k6665dfe6() -> Tstrata_types_ErrorKind { __nm_konst(9862692958354888676u64, "k_strata_kernel_transition_require_conferr_c2af8fb6_u_k6665dfe6", k_strata_kernel_transition_require_conferr_c2af8fb6_u_k6665dfe6__nm_init) }

fn k_strata_kernel_transition_require_conferr_c2af8fb6_u_kd146ca39__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_transition_require_conferr_c2af8fb6_u_kd146ca39() -> Arc<String> { __nm_konst(7303636084264219597u64, "k_strata_kernel_transition_require_conferr_c2af8fb6_u_kd146ca39", k_strata_kernel_transition_require_conferr_c2af8fb6_u_kd146ca39__nm_init) }

pub fn k_strata_kernel_transition_require_definit_0f9684e2_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstd_Tuple2_3701589a {
let mut t_94: Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8> = (Arc::new(|_p0: Tstrata_types_SchemaChange| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>);
let mut t_95: u8 = 0u8;
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_98: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_99: u8 = 0u8;
let mut t_101: Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8> = (Arc::new(|_p0: Tstrata_types_SchemaChange| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>);
let mut t_102: u8 = 0u8;
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_105: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_106: u8 = 0u8;
let mut t_108: Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8> = (Arc::new(|_p0: Tstrata_types_SchemaChange| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>);
let mut t_109: u8 = 0u8;
let mut t_110: Arc<String> = Arc::new(String::new());
let mut t_111: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_112: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_113: u8 = 0u8;
let mut t_115: Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8> = (Arc::new(|_p0: Tstrata_types_SchemaChange| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>);
let mut t_116: u8 = 0u8;
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_119: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_120: u8 = 0u8;
let mut t_122: Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8> = (Arc::new(|_p0: Tstrata_types_SchemaChange| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>);
let mut t_123: u8 = 0u8;
let mut t_124: Arc<String> = Arc::new(String::new());
let mut t_125: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_126: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_127: u8 = 0u8;
let mut t_129: Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8> = (Arc::new(|_p0: Tstrata_types_SchemaChange| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>);
let mut t_130: u8 = 0u8;
let mut t_131: Arc<String> = Arc::new(String::new());
let mut t_132: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_133: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_134: u8 = 0u8;
let mut t_135: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_136: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_137: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_138: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_139: u64 = 0u64;
let mut t_140: u64 = 0u64;
let mut v_142: u8 = 0u8;
let mut v_143: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_144: Arc<String> = Arc::new(String::new());
let mut t_145: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_146: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_147: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_148: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_149: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_150: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_151: Arc<String> = Arc::new(String::new());
let mut v_152: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_153: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_154: u8 = 0u8;
let mut t_155: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_156: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_157: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_158: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_159: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_160: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_161: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_162: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_163: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_164: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_165: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_166: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_167: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_168: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_169: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_170: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_171: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_172: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_173: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_174: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_175: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_176: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_177: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_178: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_179: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_180: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_181: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_182: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_183: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_184: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_185: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_186: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_187: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_188: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_189: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_190: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_191: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_192: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut v_193: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_194: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_195: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_196: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_197: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_198: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_199: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_200: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_201: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_202: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_203: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_204: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_205: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_206: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_207: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_208: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_209: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_210: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_211: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_212: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_213: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_214: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_215: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_216: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_217: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_218: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_219: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_220: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_221: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_222: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_223: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_224: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_225: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_226: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_227: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_228: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_229: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_230: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_231: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_232: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_233: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_234: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_235: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_236: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_237: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_238: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_239: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_240: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_241: u8 = 0u8;
let mut t_242: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_243: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_244: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_245: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_246: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_247: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_248: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_249: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_250: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_251: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_252: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_253: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_254: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_255: Arc<String> = Arc::new(String::new());
let mut t_256: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_257: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_258: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_259: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_260: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_261: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_262: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_263: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_264: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_265: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_266: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_267: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_268: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_269: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_270: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_271: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_272: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_273: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_274: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_275: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_276: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_277: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_278: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_279: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_280: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_281: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_282: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_283: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_284: Arc<String> = Arc::new(String::new());
let mut v_285: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_286: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_287: Arc<String> = Arc::new(String::new());
let mut t_288: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_289: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_290: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_291: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_292: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_293: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_294: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_295: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_296: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_297: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_298: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_299: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_300: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_301: u8 = 0u8;
let mut t_302: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_303: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_304: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_305: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_306: u64 = 0u64;
let mut t_307: u64 = 0u64;
let mut v_309: u8 = 0u8;
let mut v_310: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_311: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_312: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_313: u8 = 0u8;
let mut t_314: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_315: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_316: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_317: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_318: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_319: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_320: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_321: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_322: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_323: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_324: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_325: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_326: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_327: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_328: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_329: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_330: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_331: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_332: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_333: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_334: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_335: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_336: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_337: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_338: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
t_94 = { (Arc::new(move |_a0: Tstrata_types_SchemaChange| -> u8 { k_strata_kernel_transition_require_definit_0f9684e2_u_l_0(_a0) }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>) };
t_95 = k_std_array_any_fdb59c1b_u(t_94, a1.clone());
if (t_95) != 0 {
t_96 = k_strata_kernel_definitions_AUTOMATIONS_DE_8d954601(0u8);
r_98 = k_strata_kernel_transition_require_capabil_46260479_u(a0, t_96);
} else {
t_97 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_98 = Tstd_Tuple2_3701589a { f_0: t_97, f_1: a0 };
}
{ let __nm_s = r_98.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_99 = __f0;
t_101 = { (Arc::new(move |_a0: Tstrata_types_SchemaChange| -> u8 { k_strata_kernel_transition_require_definit_0f9684e2_u_l_100(_a0) }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>) };
t_102 = k_std_array_any_fdb59c1b_u(t_101, a1.clone());
if (t_102) != 0 {
t_103 = k_strata_kernel_settings_SETTING_DEFINE_338b7429(0u8);
r_105 = k_strata_kernel_transition_require_capabil_46260479_u(r_98.f_1, t_103);
} else {
t_104 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_105 = Tstd_Tuple2_3701589a { f_0: t_104, f_1: r_98.f_1 };
}
{ let __nm_s = r_105.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_106 = __f0;
t_108 = { (Arc::new(move |_a0: Tstrata_types_SchemaChange| -> u8 { k_strata_kernel_transition_require_definit_0f9684e2_u_l_107(_a0) }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>) };
t_109 = k_std_array_any_fdb59c1b_u(t_108, a1.clone());
if (t_109) != 0 {
t_110 = k_strata_kernel_holds_HOLDS_DEFINE_1028fd36(0u8);
r_112 = k_strata_kernel_transition_require_capabil_46260479_u(r_105.f_1, t_110);
} else {
t_111 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_112 = Tstd_Tuple2_3701589a { f_0: t_111, f_1: r_105.f_1 };
}
{ let __nm_s = r_112.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_113 = __f0;
t_115 = { (Arc::new(move |_a0: Tstrata_types_SchemaChange| -> u8 { k_strata_kernel_transition_require_definit_0f9684e2_u_l_114(_a0) }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>) };
t_116 = k_std_array_any_fdb59c1b_u(t_115, a1.clone());
if (t_116) != 0 {
t_117 = k_strata_kernel_duties_SEPARATIONS_DEFINE_9cff49a5(0u8);
r_119 = k_strata_kernel_transition_require_capabil_46260479_u(r_112.f_1, t_117);
} else {
t_118 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_119 = Tstd_Tuple2_3701589a { f_0: t_118, f_1: r_112.f_1 };
}
{ let __nm_s = r_119.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_120 = __f0;
t_122 = { (Arc::new(move |_a0: Tstrata_types_SchemaChange| -> u8 { k_strata_kernel_transition_require_definit_0f9684e2_u_l_121(_a0) }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>) };
t_123 = k_std_array_any_fdb59c1b_u(t_122, a1.clone());
if (t_123) != 0 {
t_124 = k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c(0u8);
r_126 = k_strata_kernel_transition_require_capabil_46260479_u(r_119.f_1, t_124);
} else {
t_125 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_126 = Tstd_Tuple2_3701589a { f_0: t_125, f_1: r_119.f_1 };
}
{ let __nm_s = r_126.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_127 = __f0;
t_129 = { (Arc::new(move |_a0: Tstrata_types_SchemaChange| -> u8 { k_strata_kernel_transition_require_definit_0f9684e2_u_l_128(_a0) }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>) };
t_130 = k_std_array_any_fdb59c1b_u(t_129, a1.clone());
if (t_130) != 0 {
t_131 = k_strata_kernel_products_BUNDLE_INSTALL_83de7545(0u8);
r_133 = k_strata_kernel_transition_require_capabil_46260479_u(r_126.f_1, t_131);
} else {
t_132 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_133 = Tstd_Tuple2_3701589a { f_0: t_132, f_1: r_126.f_1 };
}
{ let __nm_s = r_133.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_134 = __f0;
t_135 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
t_136 = Tstd_Tuple2_3701589a { f_0: t_135, f_1: r_133.f_1 };
t_137 = t_136;
t_139 = 0u64;
t_140 = (a1.len() as u64);
'l_L_141: loop {
__nm_tick("strata.kernel.transition.require_definition_authority");
if ((((t_139) >= (t_140)) as u8)) != 0 {
break 'l_L_141;
} else {
}
t_138 = a1[__nm_ix(t_139)].clone();
{ let __nm_s = t_137.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_142 = __f0;
{ let __nm_s = t_138;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_143 = __f0;
v_144 = __f1;
t_145 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_145, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_146 = __f0;
v_147 = __f1;
t_148 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_148, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_149 = __f0;
v_150 = __f1;
v_151 = __f2;
v_152 = __f3;
v_153 = __f4;
v_154 = __f5;
t_155 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_155, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_156 = __f0;
v_157 = __f1;
t_158 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_158, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_159 = __f0;
v_160 = __f1;
t_161 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_161, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_162 = __f0;
v_163 = __f1;
t_164 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_164, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_165 = __f0;
t_166 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_166, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_167 = __f0;
v_168 = __f1;
t_169 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_169, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_170 = __f0;
t_171 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_171, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_172 = __f0;
t_173 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_173, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_174 = __f0;
t_175 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_175, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_176 = __f0;
t_177 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_177, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_178 = __f0;
t_179 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_179, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_180 = __f0;
t_181 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_181, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_182 = __f0;
t_183 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_183, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_184 = __f0;
t_185 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_185, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_186 = __f0;
t_187 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_187, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_188 = __f0;
t_189 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_189, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_190 = __f0;
t_191 = v_190.f_2.f_0;
t_192 = k_std_set_elements_7ed4fff1(t_191);
r_297 = k_strata_kernel_transition_require_conferr_c2af8fb6_u(t_137.f_1, t_192);
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_193 = __f0;
t_194 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_194, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_195 = __f0;
r_297 = k_strata_kernel_transition_require_operati_3c25290c_u(t_137.f_1, v_195);
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_196 = __f0;
t_197 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_197, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_198 = __f0;
v_199 = __f1;
t_200 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_200, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_201 = __f0;
v_202 = __f1;
t_203 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_203, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_204 = __f0;
t_205 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_205, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_206 = __f0;
t_207 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_207, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_208 = __f0;
t_209 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_209, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_210 = __f0;
t_211 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_211, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_212 = __f0;
t_213 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_213, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_214 = __f0;
t_215 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_215, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_216 = __f0;
t_217 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_217, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_218 = __f0;
t_219 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_219, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_220 = __f0;
v_221 = __f1;
t_222 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_222, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_223 = __f0;
t_224 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_224, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_225 = __f0;
v_226 = __f1;
t_227 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_227, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_228 = __f0;
t_229 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_229, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_230 = __f0;
v_231 = __f1;
t_232 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_232, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_233 = __f0;
t_234 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_234, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_235 = __f0;
v_236 = __f1;
t_237 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_237, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_238 = __f0;
t_239 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_239, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_240 = __f0;
v_241 = __f1;
t_242 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_242, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_243 = __f0;
t_244 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_244, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_245 = __f0;
t_246 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_246, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_247 = __f0;
t_248 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_248, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_249 = __f0;
t_250 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_250, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_251 = __f0;
t_252 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_252, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_253 = __f0;
t_254 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_254, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_255 = __f0;
t_256 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_256, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_257 = __f0;
t_258 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_258, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_259 = __f0;
t_260 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_260, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_261 = __f0;
v_262 = __f1;
t_263 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_263, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_264 = __f0;
t_265 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_265, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_266 = __f0;
t_267 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_267, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_268 = __f0;
v_269 = __f1;
v_270 = __f2;
t_271 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_271, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_272 = __f0;
v_273 = __f1;
v_274 = __f2;
v_275 = __f3;
t_276 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_276, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_277 = __f0;
v_278 = __f1;
v_279 = __f2;
v_280 = __f3;
v_281 = __f4;
v_282 = __f5;
t_283 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_283, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_284 = __f0;
v_285 = __f1;
t_286 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_286, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_287 = __f0;
t_288 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_288, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_289 = __f0;
t_290 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_290, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_291 = __f0;
t_292 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_292, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_293 = __f0;
t_294 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_294, f_1: t_137.f_1 };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_295 = __f0;
t_296 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_297 = Tstd_Tuple2_3701589a { f_0: t_296, f_1: t_137.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_300 = r_297;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_298 = __f0;
t_299 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_298)) };
r_300 = Tstd_Tuple2_3701589a { f_0: t_299, f_1: t_137.f_1 };
}
_ => {
__nm_trap();
}
}
}
t_137 = r_300;
t_139 = (t_139).wrapping_add(1u64);
}
{ let __nm_s = t_137.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_301 = __f0;
t_302 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
t_303 = Tstd_Tuple2_3701589a { f_0: t_302, f_1: t_137.f_1 };
t_304 = t_303;
t_306 = 0u64;
t_307 = (a1.len() as u64);
'l_L_308: loop {
__nm_tick("strata.kernel.transition.require_definition_authority");
if ((((t_306) >= (t_307)) as u8)) != 0 {
break 'l_L_308;
} else {
}
t_305 = a1[__nm_ix(t_306)].clone();
{ let __nm_s = t_304.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_309 = __f0;
r_312 = k_strata_kernel_transition_require_powers__f94a5882_u(t_304.f_1, t_305);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_310 = __f0;
t_311 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_310)) };
r_312 = Tstd_Tuple2_3701589a { f_0: t_311, f_1: t_304.f_1 };
}
_ => {
__nm_trap();
}
}
}
t_304 = r_312;
t_306 = (t_306).wrapping_add(1u64);
}
{ let __nm_s = t_304.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_313 = __f0;
t_314 = k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4();
r_317 = Tstd_Tuple2_3701589a { f_0: t_314, f_1: t_304.f_1 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_315 = __f0;
t_316 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_315)) };
r_317 = Tstd_Tuple2_3701589a { f_0: t_316, f_1: t_304.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_320 = r_317;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_318 = __f0;
t_319 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_318)) };
r_320 = Tstd_Tuple2_3701589a { f_0: t_319, f_1: t_137.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_323 = r_320;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_321 = __f0;
t_322 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_321)) };
r_323 = Tstd_Tuple2_3701589a { f_0: t_322, f_1: r_133.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_326 = r_323;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_324 = __f0;
t_325 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_324)) };
r_326 = Tstd_Tuple2_3701589a { f_0: t_325, f_1: r_126.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_329 = r_326;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_327 = __f0;
t_328 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_327)) };
r_329 = Tstd_Tuple2_3701589a { f_0: t_328, f_1: r_119.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_332 = r_329;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_330 = __f0;
t_331 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_330)) };
r_332 = Tstd_Tuple2_3701589a { f_0: t_331, f_1: r_112.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_335 = r_332;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_333 = __f0;
t_334 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_333)) };
r_335 = Tstd_Tuple2_3701589a { f_0: t_334, f_1: r_105.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_338 = r_335;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_336 = __f0;
t_337 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_336)) };
r_338 = Tstd_Tuple2_3701589a { f_0: t_337, f_1: r_98.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_338;
}

fn k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(977455909120348121u64, "k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4", k_strata_kernel_transition_require_definit_0f9684e2_u_ka3f96fc4__nm_init) }

pub fn k_strata_kernel_transition_require_definit_0f9684e2_u_l_0(mut a0: Tstrata_types_SchemaChange) -> u8 {
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_6: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_7: Arc<String> = Arc::new(String::new());
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_10: u8 = 0u8;
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_17: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_18: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_19: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_20: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_21: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_22: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_23: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_24: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_25: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_26: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_27: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_28: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_29: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_30: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_31: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_32: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_33: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_34: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_35: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_36: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_37: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_38: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_39: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_40: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_41: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_42: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_43: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_44: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_45: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_46: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_47: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_48: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_49: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_50: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_51: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_52: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_53: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_54: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_55: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_56: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_57: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_59: u8 = 0u8;
let mut v_60: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_61: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_62: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_63: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_64: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_65: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_66: Arc<String> = Arc::new(String::new());
let mut v_67: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_68: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_69: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_70: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_71: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_72: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_73: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_74: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_75: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_76: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_77: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_78: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_79: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_81: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_82: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_83: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_84: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_85: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_86: Arc<String> = Arc::new(String::new());
let mut v_87: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_88: Arc<String> = Arc::new(String::new());
let mut v_89: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_90: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_91: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_92: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_93: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_1 = __f0;
v_2 = __f1;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_3 = __f0;
v_4 = __f1;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_5 = __f0;
v_6 = __f1;
v_7 = __f2;
v_8 = __f3;
v_9 = __f4;
v_10 = __f5;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_11 = __f0;
v_12 = __f1;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_13 = __f0;
v_14 = __f1;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_15 = __f0;
v_16 = __f1;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_17 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_18 = __f0;
v_19 = __f1;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_20 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_21 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_22 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_23 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_24 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_25 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_26 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_27 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_28 = __f0;
r_93 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_29 = __f0;
r_93 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_30 = __f0;
r_93 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_31 = __f0;
r_93 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_32 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_33 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_34 = __f0;
v_35 = __f1;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_36 = __f0;
v_37 = __f1;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_38 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_39 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_40 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_41 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_42 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_43 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_44 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_45 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_46 = __f0;
v_47 = __f1;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_48 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_49 = __f0;
v_50 = __f1;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_51 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_52 = __f0;
v_53 = __f1;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_54 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_55 = __f0;
v_56 = __f1;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_57 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_58 = __f0;
v_59 = __f1;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_60 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_61 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_62 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_63 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_64 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_65 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_66 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_67 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_68 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_69 = __f0;
v_70 = __f1;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_71 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_72 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_73 = __f0;
v_74 = __f1;
v_75 = __f2;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_76 = __f0;
v_77 = __f1;
v_78 = __f2;
v_79 = __f3;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_80 = __f0;
v_81 = __f1;
v_82 = __f2;
v_83 = __f3;
v_84 = __f4;
v_85 = __f5;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_86 = __f0;
v_87 = __f1;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_88 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_89 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_90 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_91 = __f0;
r_93 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_92 = __f0;
r_93 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_93;
}

pub fn k_strata_kernel_transition_require_definit_0f9684e2_u_l_100(mut a0: Tstrata_types_SchemaChange) -> u8 {
return k_strata_kernel_settings_is_setting_change_2af0567c(a0);
}

pub fn k_strata_kernel_transition_require_definit_0f9684e2_u_l_107(mut a0: Tstrata_types_SchemaChange) -> u8 {
return k_strata_kernel_holds_is_hold_change_cdab3f1e(a0);
}

pub fn k_strata_kernel_transition_require_definit_0f9684e2_u_l_114(mut a0: Tstrata_types_SchemaChange) -> u8 {
return k_strata_kernel_duties_is_separation_chang_11fa8cec(a0);
}

pub fn k_strata_kernel_transition_require_definit_0f9684e2_u_l_121(mut a0: Tstrata_types_SchemaChange) -> u8 {
return k_strata_kernel_ledger_is_ledger_change_bd215d0d(a0);
}

pub fn k_strata_kernel_transition_require_definit_0f9684e2_u_l_128(mut a0: Tstrata_types_SchemaChange) -> u8 {
return k_strata_kernel_products_is_product_change_25453d2b(a0);
}

pub fn k_strata_kernel_transition_require_operati_3c25290c_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_TenantOperationDef) -> Tstd_Tuple2_3701589a {
let mut x_0: Arc<String> = Arc::new(String::new());
let mut x_1: Tstd_Tuple2_6f51de83 = Tstd_Tuple2_6f51de83::__nm_zero();
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_4: Tstd_Tuple2_33a57399 = Tstd_Tuple2_33a57399::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_9: u8 = 0u8;
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut r_15: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_16: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_17: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_18: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_20: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Grant> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Grant { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Grant>);
let mut t_21: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_22: u64 = 0u64;
let mut t_23: u64 = 0u64;
let mut x_25: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_26: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_27: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_28: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_30: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_31: u64 = 0u64;
let mut t_32: u64 = 0u64;
let mut v_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut v_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_38: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut r_39: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_40: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut x_44: Arc<String> = Arc::new(String::new());
let mut t_45: Big = Big::default();
let mut t_46: Big = Big::default();
let mut t_47: u8 = 0u8;
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_50: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_51: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_52: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_53: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_54: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: u64 = 0u64;
let mut t_57: u64 = 0u64;
let mut v_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut r_63: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_64: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_65: Arc<String> = Arc::new(String::new());
let mut r_66: Arc<String> = Arc::new(String::new());
let mut x_67: Arc<String> = Arc::new(String::new());
let mut t_68: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_69: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_70: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_71: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_78: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_79: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
x_0 = a1.f_0.f_0.clone();
x_1 = k_strata_kernel_definitions_operation_powe_04f6f68e(a1);
t_2 = k_strata_kernel_transition_require_operati_3c25290c_u_k9190aa7c();
t_3 = t_2;
t_5 = 0u64;
t_6 = (x_1.f_0.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.transition.require_operation_powers");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = x_1.f_0[__nm_ix(t_5)].clone();
t_8 = a0.f_1.f_1.clone();
t_9 = k_strata_kernel_rules_holds_power_ba340abd_u(a0.f_0.clone(), t_8, t_4.f_0.clone(), t_4.f_1.clone());
if (t_9) != 0 {
r_15 = t_3;
} else {
t_10 = k_strata_kernel_debug_types_Action_c1269c7d(t_4.f_0);
t_11 = k_strata_kernel_transition_require_operati_3c25290c_u_ked266e7a();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_debug_types_Resource_2b5dfc2e(t_4.f_1);
t_14 = __nm_cat(t_12, &*{t_13});
r_15 = { let mut __t = t_3; let __v = t_14; __nm_push("strata.kernel.transition.require_operation_powers", &mut __t, __v); __t };
}
t_3 = r_15;
t_5 = (t_5).wrapping_add(1u64);
}
x_16 = t_3;
t_17 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_18 = k_std_set_elements_d9bfcab4(x_1.f_1);
t_20 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Grant { k_strata_kernel_transition_require_operati_3c25290c_u_l_19(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Grant>) };
t_21 = Arc::new(Vec::<Tstrata_types_Grant>::new());
t_22 = 0u64;
t_23 = (t_18.len() as u64);
'l_L_24: loop {
__nm_tick("strata.kernel.transition.require_operation_powers");
if ((((t_22) >= (t_23)) as u8)) != 0 {
break 'l_L_24;
} else {
}
{ let __v = (&*(t_20.clone()))(t_18[__nm_ix(t_22)].clone()); __nm_push("strata.kernel.transition.require_operation_powers", &mut t_21, __v); }
t_22 = (t_22).wrapping_add(1u64);
}
x_25 = k_std_set_of_array_893d8d87_u(t_17, t_21);
t_26 = a0.f_1.f_1.clone();
x_27 = k_strata_kernel_rules_missing_grants_892c1137_u(a0.f_0.clone(), t_26, x_25);
t_28 = k_std_set_elements_900ebbb8(x_27);
t_29 = x_16;
t_31 = 0u64;
t_32 = (t_28.len() as u64);
'l_L_33: loop {
__nm_tick("strata.kernel.transition.require_operation_powers");
if ((((t_31) >= (t_32)) as u8)) != 0 {
break 'l_L_33;
} else {
}
t_30 = t_28[__nm_ix(t_31)].clone();
{ let __nm_s = t_30;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Grant::C0(__f0) => {
v_34 = __f0;
t_35 = k_strata_kernel_transition_require_operati_3c25290c_u_kbf6200b5();
t_36 = __nm_cat(t_35, &*{v_34});
r_39 = { let mut __t = t_29; let __v = t_36; __nm_push("strata.kernel.transition.require_operation_powers", &mut __t, __v); __t };
}
__nm_Tstrata_types_Grant::C1(__f0, __f1) => {
v_37 = __f0;
v_38 = __f1;
r_39 = t_29;
}
_ => {
__nm_trap();
}
}
}
t_29 = r_39;
t_31 = (t_31).wrapping_add(1u64);
}
x_40 = t_29;
t_41 = k_strata_kernel_transition_require_operati_3c25290c_u_k0e33948b();
t_42 = __nm_cat(t_41, &*{x_0.clone()});
t_43 = k_strata_kernel_transition_require_operati_3c25290c_u_kd7147405();
x_44 = __nm_cat(t_42, &*{t_43});
t_45 = __nm_bofu((((x_40.len() as u64)) as u128));
t_46 = Big::S(0i64);
t_47 = __nm_beq(t_45, t_46);
if (t_47) != 0 {
t_48 = k_strata_kernel_transition_require_operati_3c25290c_u_k105cdb7b();
t_49 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(x_44, t_48);
x_50 = { let mut __t = a0.f_6; let __v = t_49; __nm_push("strata.kernel.transition.require_operation_powers", &mut __t, __v); __t };
t_51 = k_strata_kernel_transition_require_operati_3c25290c_u_k074755a3();
t_52 = Tstrata_kernel_transition_Draft { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: x_50, f_7: a0.f_7 };
r_79 = Tstd_Tuple2_3701589a { f_0: t_51, f_1: t_52 };
} else {
t_53 = k_strata_kernel_transition_require_operati_3c25290c_u_kc28ce1df();
t_54 = t_53;
t_56 = 0u64;
t_57 = (x_40.len() as u64);
'l_L_58: loop {
__nm_tick("strata.kernel.transition.require_operation_powers");
if ((((t_56) >= (t_57)) as u8)) != 0 {
break 'l_L_58;
} else {
}
t_55 = x_40[__nm_ix(t_56)].clone();
{ let __nm_s = t_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_63 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_55)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_59 = __f0;
t_60 = k_strata_kernel_transition_require_operati_3c25290c_u_kb3dcf2c1();
t_61 = __nm_cat(v_59, &*{t_60});
t_62 = __nm_cat(t_61, &*{t_55});
r_63 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_62)) };
}
_ => {
__nm_trap();
}
}
}
t_54 = r_63;
t_56 = (t_56).wrapping_add(1u64);
}
x_64 = t_54;
{ let __nm_s = x_64;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_66 = k_strata_kernel_transition_require_operati_3c25290c_u_kbcacf7eb();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_65 = __f0;
r_66 = v_65;
}
_ => {
__nm_trap();
}
}
}
x_67 = r_66;
t_68 = k_strata_kernel_intent_Check_fail_a37ca752_u(x_44, x_67.clone());
x_69 = { let mut __t = a0.f_6; let __v = t_68; __nm_push("strata.kernel.transition.require_operation_powers", &mut __t, __v); __t };
x_70 = Tstrata_kernel_transition_Draft { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: x_69, f_7: a0.f_7 };
t_71 = k_strata_kernel_transition_require_operati_3c25290c_u_kc4716257();
t_72 = k_strata_kernel_transition_require_operati_3c25290c_u_k5a907f33();
t_73 = __nm_cat(t_72, &*{x_0});
t_74 = k_strata_kernel_transition_require_operati_3c25290c_u_k1dd24834();
t_75 = __nm_cat(t_74, &*{x_67});
t_76 = __nm_cat(t_73, &*{t_75});
t_77 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_70.clone(), t_71, t_76);
t_78 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_77)) };
r_79 = Tstd_Tuple2_3701589a { f_0: t_78, f_1: x_70 };
}
return r_79;
}

fn k_strata_kernel_transition_require_operati_3c25290c_u_k074755a3__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_transition_require_operati_3c25290c_u_k074755a3() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(16286777892897855297u64, "k_strata_kernel_transition_require_operati_3c25290c_u_k074755a3", k_strata_kernel_transition_require_operati_3c25290c_u_k074755a3__nm_init) }

fn k_strata_kernel_transition_require_operati_3c25290c_u_k0e33948b__nm_init() -> Arc<String> {
return Arc::new(String::from("operation:"));
}

pub fn k_strata_kernel_transition_require_operati_3c25290c_u_k0e33948b() -> Arc<String> { __nm_konst(18182317350843979224u64, "k_strata_kernel_transition_require_operati_3c25290c_u_k0e33948b", k_strata_kernel_transition_require_operati_3c25290c_u_k0e33948b__nm_init) }

fn k_strata_kernel_transition_require_operati_3c25290c_u_k105cdb7b__nm_init() -> Arc<String> {
return Arc::new(String::from("the definer holds every power the steps use"));
}

pub fn k_strata_kernel_transition_require_operati_3c25290c_u_k105cdb7b() -> Arc<String> { __nm_konst(15812277293800203987u64, "k_strata_kernel_transition_require_operati_3c25290c_u_k105cdb7b", k_strata_kernel_transition_require_operati_3c25290c_u_k105cdb7b__nm_init) }

fn k_strata_kernel_transition_require_operati_3c25290c_u_k1dd24834__nm_init() -> Arc<String> {
return Arc::new(String::from(": lacks "));
}

pub fn k_strata_kernel_transition_require_operati_3c25290c_u_k1dd24834() -> Arc<String> { __nm_konst(3798890315265864979u64, "k_strata_kernel_transition_require_operati_3c25290c_u_k1dd24834", k_strata_kernel_transition_require_operati_3c25290c_u_k1dd24834__nm_init) }

fn k_strata_kernel_transition_require_operati_3c25290c_u_k5a907f33__nm_init() -> Arc<String> {
return Arc::new(String::from("may not define operation "));
}

pub fn k_strata_kernel_transition_require_operati_3c25290c_u_k5a907f33() -> Arc<String> { __nm_konst(8193006090964320525u64, "k_strata_kernel_transition_require_operati_3c25290c_u_k5a907f33", k_strata_kernel_transition_require_operati_3c25290c_u_k5a907f33__nm_init) }

fn k_strata_kernel_transition_require_operati_3c25290c_u_k9190aa7c__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_transition_require_operati_3c25290c_u_k9190aa7c() -> Arc<Vec<Arc<String>>> { __nm_konst(5022881879530207812u64, "k_strata_kernel_transition_require_operati_3c25290c_u_k9190aa7c", k_strata_kernel_transition_require_operati_3c25290c_u_k9190aa7c__nm_init) }

fn k_strata_kernel_transition_require_operati_3c25290c_u_kb3dcf2c1__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_transition_require_operati_3c25290c_u_kb3dcf2c1() -> Arc<String> { __nm_konst(10606991938060614511u64, "k_strata_kernel_transition_require_operati_3c25290c_u_kb3dcf2c1", k_strata_kernel_transition_require_operati_3c25290c_u_kb3dcf2c1__nm_init) }

fn k_strata_kernel_transition_require_operati_3c25290c_u_kbcacf7eb__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_transition_require_operati_3c25290c_u_kbcacf7eb() -> Arc<String> { __nm_konst(10945255285317960308u64, "k_strata_kernel_transition_require_operati_3c25290c_u_kbcacf7eb", k_strata_kernel_transition_require_operati_3c25290c_u_kbcacf7eb__nm_init) }

fn k_strata_kernel_transition_require_operati_3c25290c_u_kbf6200b5__nm_init() -> Arc<String> {
return Arc::new(String::from("capability "));
}

pub fn k_strata_kernel_transition_require_operati_3c25290c_u_kbf6200b5() -> Arc<String> { __nm_konst(6677919469799749094u64, "k_strata_kernel_transition_require_operati_3c25290c_u_kbf6200b5", k_strata_kernel_transition_require_operati_3c25290c_u_kbf6200b5__nm_init) }

fn k_strata_kernel_transition_require_operati_3c25290c_u_kc28ce1df__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_transition_require_operati_3c25290c_u_kc28ce1df() -> Tstd_Option_ac72a09a { __nm_konst(8406403809592938542u64, "k_strata_kernel_transition_require_operati_3c25290c_u_kc28ce1df", k_strata_kernel_transition_require_operati_3c25290c_u_kc28ce1df__nm_init) }

fn k_strata_kernel_transition_require_operati_3c25290c_u_kc4716257__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
}

pub fn k_strata_kernel_transition_require_operati_3c25290c_u_kc4716257() -> Tstrata_types_ErrorKind { __nm_konst(6521934641391733667u64, "k_strata_kernel_transition_require_operati_3c25290c_u_kc4716257", k_strata_kernel_transition_require_operati_3c25290c_u_kc4716257__nm_init) }

fn k_strata_kernel_transition_require_operati_3c25290c_u_kd7147405__nm_init() -> Arc<String> {
return Arc::new(String::from(":definer_powers"));
}

pub fn k_strata_kernel_transition_require_operati_3c25290c_u_kd7147405() -> Arc<String> { __nm_konst(10355642161526301288u64, "k_strata_kernel_transition_require_operati_3c25290c_u_kd7147405", k_strata_kernel_transition_require_operati_3c25290c_u_kd7147405__nm_init) }

fn k_strata_kernel_transition_require_operati_3c25290c_u_ked266e7a__nm_init() -> Arc<String> {
return Arc::new(String::from(" on "));
}

pub fn k_strata_kernel_transition_require_operati_3c25290c_u_ked266e7a() -> Arc<String> { __nm_konst(4072300632631379242u64, "k_strata_kernel_transition_require_operati_3c25290c_u_ked266e7a", k_strata_kernel_transition_require_operati_3c25290c_u_ked266e7a__nm_init) }

pub fn k_strata_kernel_transition_require_operati_3c25290c_u_l_19(mut a0: Arc<String>) -> Tstrata_types_Grant {
return Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(a0)) };
}

pub fn k_strata_kernel_transition_require_owner_r_6df2385b_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstrata_types_Result_bf6b37d9 {
let mut t_96: Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8> = (Arc::new(|_p0: Tstrata_types_SchemaChange| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>);
let mut t_97: u8 = 0u8;
let mut t_98: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_99: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_100: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_101: Big = Big::default();
let mut t_102: Big = Big::default();
let mut t_103: u8 = 0u8;
let mut t_104: u8 = 0u8;
let mut t_105: u8 = 0u8;
let mut t_106: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_109: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
t_96 = { (Arc::new(move |_a0: Tstrata_types_SchemaChange| -> u8 { k_strata_kernel_transition_require_owner_r_6df2385b_u_l_0(_a0) }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>) };
t_97 = k_std_array_any_fdb59c1b_u(t_96, a1);
t_98 = a0.f_0.f_6.clone();
t_99 = a0.f_0.f_5.clone();
t_100 = k_strata_kernel_transition_effective_owner_2b882dbe_u(t_98, t_99);
t_101 = k_std_set_size_fe7323d7(t_100);
t_102 = Big::S(0i64);
t_103 = __nm_beq(t_101, t_102);
t_104 = ((t_103) ^ (1u8));
t_105 = ((t_97) & (t_104));
if (t_105) != 0 {
t_106 = k_strata_kernel_transition_require_owner_r_6df2385b_u_k1dcc8620();
t_107 = k_strata_kernel_transition_require_owner_r_6df2385b_u_k6cb47cce();
t_108 = k_strata_kernel_transition_Draft_reject_11a534ca_u(a0, t_106, t_107);
r_109 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_108)) };
} else {
r_109 = k_strata_kernel_transition_require_owner_r_6df2385b_u_k6a437363();
}
return r_109;
}

fn k_strata_kernel_transition_require_owner_r_6df2385b_u_k1dcc8620__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C26) };
}

pub fn k_strata_kernel_transition_require_owner_r_6df2385b_u_k1dcc8620() -> Tstrata_types_ErrorKind { __nm_konst(10214562458472699196u64, "k_strata_kernel_transition_require_owner_r_6df2385b_u_k1dcc8620", k_strata_kernel_transition_require_owner_r_6df2385b_u_k1dcc8620__nm_init) }

fn k_strata_kernel_transition_require_owner_r_6df2385b_u_k6a437363__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_transition_require_owner_r_6df2385b_u_k6a437363() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(14586699383625081823u64, "k_strata_kernel_transition_require_owner_r_6df2385b_u_k6a437363", k_strata_kernel_transition_require_owner_r_6df2385b_u_k6a437363__nm_init) }

fn k_strata_kernel_transition_require_owner_r_6df2385b_u_k6cb47cce__nm_init() -> Arc<String> {
return Arc::new(String::from("a tenant keeps at least one owner: the owner role is not redefined or removed"));
}

pub fn k_strata_kernel_transition_require_owner_r_6df2385b_u_k6cb47cce() -> Arc<String> { __nm_konst(5136163542016615492u64, "k_strata_kernel_transition_require_owner_r_6df2385b_u_k6cb47cce", k_strata_kernel_transition_require_owner_r_6df2385b_u_k6cb47cce__nm_init) }

pub fn k_strata_kernel_transition_require_owner_r_6df2385b_u_l_0(mut a0: Tstrata_types_SchemaChange) -> u8 {
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_6: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_7: Arc<String> = Arc::new(String::new());
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_10: u8 = 0u8;
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_17: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_18: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_19: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_20: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_21: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_22: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_23: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_24: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_25: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_26: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_27: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_28: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_29: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_30: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_31: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_32: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_33: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_34: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_36: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_38: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_39: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_40: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_41: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_42: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_43: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_44: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_45: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_46: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_47: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_48: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_49: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_50: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_51: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_52: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_53: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_54: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_55: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_57: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_59: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_60: u8 = 0u8;
let mut v_61: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_62: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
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
let mut r_95: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_1 = __f0;
v_2 = __f1;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_3 = __f0;
v_4 = __f1;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_5 = __f0;
v_6 = __f1;
v_7 = __f2;
v_8 = __f3;
v_9 = __f4;
v_10 = __f5;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_11 = __f0;
v_12 = __f1;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_13 = __f0;
v_14 = __f1;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_15 = __f0;
v_16 = __f1;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_17 = __f0;
t_18 = k_strata_kernel_types_owner_role_01c29659(0u8);
r_95 = k_strata_types_RoleId_eq_72a603d0_u(v_17.f_0, t_18);
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_19 = __f0;
v_20 = __f1;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_21 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_22 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_23 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_24 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_25 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_26 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_27 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_28 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_29 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_30 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_31 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_32 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_33 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_34 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_35 = __f0;
v_36 = __f1;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_37 = __f0;
v_38 = __f1;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_39 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_40 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_41 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_42 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_43 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_44 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_45 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_46 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_47 = __f0;
v_48 = __f1;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_49 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_50 = __f0;
v_51 = __f1;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_52 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_53 = __f0;
v_54 = __f1;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_55 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_56 = __f0;
v_57 = __f1;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_58 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_59 = __f0;
v_60 = __f1;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_61 = __f0;
t_62 = k_strata_kernel_types_owner_role_01c29659(0u8);
r_95 = k_strata_types_RoleId_eq_72a603d0_u(v_61, t_62);
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_63 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_64 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_65 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_66 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_67 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_68 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_69 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_70 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_71 = __f0;
v_72 = __f1;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_73 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_74 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_75 = __f0;
v_76 = __f1;
v_77 = __f2;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_78 = __f0;
v_79 = __f1;
v_80 = __f2;
v_81 = __f3;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_82 = __f0;
v_83 = __f1;
v_84 = __f2;
v_85 = __f3;
v_86 = __f4;
v_87 = __f5;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_88 = __f0;
v_89 = __f1;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_90 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_91 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_92 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_93 = __f0;
r_95 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_94 = __f0;
r_95 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_95;
}

pub fn k_strata_kernel_transition_require_powers__f94a5882_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_SchemaChange) -> Tstd_Tuple2_3701589a {
let mut t_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Arc<Vec<Tstd_Tuple2_4313eb96>> = Arc::new(Vec::new());
let mut t_2: Tstd_Option_9106fc70 = Tstd_Option_9106fc70::__nm_zero();
let mut t_3: Tstd_Option_9106fc70 = Tstd_Option_9106fc70::__nm_zero();
let mut t_4: Tstd_Tuple2_4313eb96 = Tstd_Tuple2_4313eb96::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut v_8: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut r_9: Tstd_Option_9106fc70 = Tstd_Option_9106fc70::__nm_zero();
let mut x_10: Tstd_Option_9106fc70 = Tstd_Option_9106fc70::__nm_zero();
let mut t_11: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_12: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_13: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_14: Arc<Vec<Tstd_Tuple2_4313eb96>> = Arc::new(Vec::new());
let mut t_15: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_16: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_17: Tstd_Tuple2_4313eb96 = Tstd_Tuple2_4313eb96::__nm_zero();
let mut t_18: u64 = 0u64;
let mut t_19: u64 = 0u64;
let mut t_21: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_22: u8 = 0u8;
let mut x_23: Arc<String> = Arc::new(String::new());
let mut v_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut r_28: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_29: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_30: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_36: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_37: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_38: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_43: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_44: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_45: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_52: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_53: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut r_54: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
t_0 = a0.f_0.f_5.clone();
t_1 = k_strata_kernel_rules_powers_added_d2e25d20_u(t_0, a1.clone());
t_2 = k_strata_kernel_transition_require_powers__f94a5882_u_kc23be6f7();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.transition.require_powers_held");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_9106fc70::C0 => {
r_9 = Tstd_Option_9106fc70 { v: Arc::new(__nm_Tstd_Option_9106fc70::C1(t_4.f_0)) };
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
v_8 = __f0.clone();
r_9 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_9;
t_5 = (t_5).wrapping_add(1u64);
}
x_10 = t_3;
{ let __nm_s = x_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9106fc70::C0 => {
t_11 = k_strata_kernel_transition_require_powers__f94a5882_u_k6da39f4d();
r_54 = Tstd_Tuple2_3701589a { f_0: t_11, f_1: a0 };
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
v_12 = __f0;
t_13 = a0.f_0.f_5.clone();
t_14 = k_strata_kernel_rules_powers_added_d2e25d20_u(t_13, a1);
t_15 = k_strata_kernel_transition_require_powers__f94a5882_u_k337ac9cc();
t_16 = t_15;
t_18 = 0u64;
t_19 = (t_14.len() as u64);
'l_L_20: loop {
__nm_tick("strata.kernel.transition.require_powers_held");
if ((((t_18) >= (t_19)) as u8)) != 0 {
break 'l_L_20;
} else {
}
t_17 = t_14[__nm_ix(t_18)].clone();
t_21 = a0.f_1.f_1.clone();
t_22 = k_strata_kernel_rules_holds_role_power_b4350241_u(a0.f_0.clone(), t_21, t_17.f_1.clone());
if (t_22) != 0 {
r_29 = t_16;
} else {
x_23 = k_strata_kernel_rules_describe_role_power_cffebf7f(t_17.f_1);
{ let __nm_s = t_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_28 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_23)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_24 = __f0;
t_25 = k_strata_kernel_transition_require_powers__f94a5882_u_k18a92014();
t_26 = __nm_cat(v_24, &*{t_25});
t_27 = __nm_cat(t_26, &*{x_23});
r_28 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_27)) };
}
_ => {
__nm_trap();
}
}
}
r_29 = r_28;
}
t_16 = r_29;
t_18 = (t_18).wrapping_add(1u64);
}
x_30 = t_16;
{ let __nm_s = x_30;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_31 = k_strata_kernel_transition_require_powers__f94a5882_u_k9a254c61();
t_32 = __nm_cat(t_31, &*{v_12.f_0.clone()});
t_33 = k_strata_kernel_transition_require_powers__f94a5882_u_kd91957cf();
t_34 = __nm_cat(t_33, &*{v_12.f_0});
t_35 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_32, t_34);
t_36 = { let mut __t = a0.f_6; let __v = t_35; __nm_push("strata.kernel.transition.require_powers_held", &mut __t, __v); __t };
x_37 = Tstrata_kernel_transition_Draft { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: t_36, f_7: a0.f_7 };
t_38 = k_strata_kernel_transition_require_powers__f94a5882_u_k6da39f4d();
r_53 = Tstd_Tuple2_3701589a { f_0: t_38, f_1: x_37 };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_39 = __f0;
t_40 = k_strata_kernel_transition_require_powers__f94a5882_u_k9a254c61();
t_41 = __nm_cat(t_40, &*{v_12.f_0.clone()});
t_42 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_41, v_39.clone());
t_43 = { let mut __t = a0.f_6; let __v = t_42; __nm_push("strata.kernel.transition.require_powers_held", &mut __t, __v); __t };
x_44 = Tstrata_kernel_transition_Draft { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: t_43, f_7: a0.f_7 };
t_45 = k_strata_kernel_transition_require_powers__f94a5882_u_k1d49b217();
t_46 = k_strata_kernel_transition_require_powers__f94a5882_u_k61343731();
t_47 = __nm_cat(t_46, &*{v_12.f_0});
t_48 = k_strata_kernel_transition_require_powers__f94a5882_u_k5fd4d31e();
t_49 = __nm_cat(t_47, &*{t_48});
t_50 = __nm_cat(t_49, &*{v_39});
t_51 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_44.clone(), t_45, t_50);
t_52 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_51)) };
r_53 = Tstd_Tuple2_3701589a { f_0: t_52, f_1: x_44 };
}
_ => {
__nm_trap();
}
}
}
r_54 = r_53;
}
_ => {
__nm_trap();
}
}
}
return r_54;
}

fn k_strata_kernel_transition_require_powers__f94a5882_u_k18a92014__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_transition_require_powers__f94a5882_u_k18a92014() -> Arc<String> { __nm_konst(10056428858092261643u64, "k_strata_kernel_transition_require_powers__f94a5882_u_k18a92014", k_strata_kernel_transition_require_powers__f94a5882_u_k18a92014__nm_init) }

fn k_strata_kernel_transition_require_powers__f94a5882_u_k1d49b217__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
}

pub fn k_strata_kernel_transition_require_powers__f94a5882_u_k1d49b217() -> Tstrata_types_ErrorKind { __nm_konst(6370744182653844531u64, "k_strata_kernel_transition_require_powers__f94a5882_u_k1d49b217", k_strata_kernel_transition_require_powers__f94a5882_u_k1d49b217__nm_init) }

fn k_strata_kernel_transition_require_powers__f94a5882_u_k337ac9cc__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_transition_require_powers__f94a5882_u_k337ac9cc() -> Tstd_Option_ac72a09a { __nm_konst(10798449185965547594u64, "k_strata_kernel_transition_require_powers__f94a5882_u_k337ac9cc", k_strata_kernel_transition_require_powers__f94a5882_u_k337ac9cc__nm_init) }

fn k_strata_kernel_transition_require_powers__f94a5882_u_k5fd4d31e__nm_init() -> Arc<String> {
return Arc::new(String::from(": lacks "));
}

pub fn k_strata_kernel_transition_require_powers__f94a5882_u_k5fd4d31e() -> Arc<String> { __nm_konst(3873381652734808698u64, "k_strata_kernel_transition_require_powers__f94a5882_u_k5fd4d31e", k_strata_kernel_transition_require_powers__f94a5882_u_k5fd4d31e__nm_init) }

fn k_strata_kernel_transition_require_powers__f94a5882_u_k61343731__nm_init() -> Arc<String> {
return Arc::new(String::from("may not widen role "));
}

pub fn k_strata_kernel_transition_require_powers__f94a5882_u_k61343731() -> Arc<String> { __nm_konst(13800515273216651469u64, "k_strata_kernel_transition_require_powers__f94a5882_u_k61343731", k_strata_kernel_transition_require_powers__f94a5882_u_k61343731__nm_init) }

fn k_strata_kernel_transition_require_powers__f94a5882_u_k6da39f4d__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_transition_require_powers__f94a5882_u_k6da39f4d() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(2739112387152304617u64, "k_strata_kernel_transition_require_powers__f94a5882_u_k6da39f4d", k_strata_kernel_transition_require_powers__f94a5882_u_k6da39f4d__nm_init) }

fn k_strata_kernel_transition_require_powers__f94a5882_u_k9a254c61__nm_init() -> Arc<String> {
return Arc::new(String::from("permission:widen:"));
}

pub fn k_strata_kernel_transition_require_powers__f94a5882_u_k9a254c61() -> Arc<String> { __nm_konst(1439019375462220361u64, "k_strata_kernel_transition_require_powers__f94a5882_u_k9a254c61", k_strata_kernel_transition_require_powers__f94a5882_u_k9a254c61__nm_init) }

fn k_strata_kernel_transition_require_powers__f94a5882_u_kc23be6f7__nm_init() -> Tstd_Option_9106fc70 {
return Tstd_Option_9106fc70 { v: Arc::new(__nm_Tstd_Option_9106fc70::C0) };
}

pub fn k_strata_kernel_transition_require_powers__f94a5882_u_kc23be6f7() -> Tstd_Option_9106fc70 { __nm_konst(10008978502673893545u64, "k_strata_kernel_transition_require_powers__f94a5882_u_kc23be6f7", k_strata_kernel_transition_require_powers__f94a5882_u_kc23be6f7__nm_init) }

fn k_strata_kernel_transition_require_powers__f94a5882_u_kd91957cf__nm_init() -> Arc<String> {
return Arc::new(String::from("holds every power the change adds to role "));
}

pub fn k_strata_kernel_transition_require_powers__f94a5882_u_kd91957cf() -> Arc<String> { __nm_konst(6390611131752987547u64, "k_strata_kernel_transition_require_powers__f94a5882_u_kd91957cf", k_strata_kernel_transition_require_powers__f94a5882_u_kd91957cf__nm_init) }

pub fn k_strata_kernel_transition_snake_case_e1b9ced2(mut a0: Arc<String>) -> Arc<String> {
let mut t_0: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_3: u32 = 0u32;
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut x_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut t_12: Big = Big::default();
let mut r_13: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut x_14: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut r_17: Arc<Vec<Big>> = Arc::new(Vec::new());
t_0 = k_std_str_chars_34ebed42(a0);
t_1 = k_strata_kernel_transition_snake_case_e1b9ced2_k042413af();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.transition.snake_case");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
x_7 = k_std_char_code_b1b749bb(t_3);
t_8 = k_std_char_is_ascii_upper_b365f6bf(t_3);
if (t_8) != 0 {
t_9 = __nm_bofu((((t_2.len() as u64)) as u128));
t_10 = Big::S(0i64);
t_11 = __nm_beq(t_9, t_10);
if (t_11) != 0 {
r_13 = t_2;
} else {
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

pub fn k_strata_kernel_triggers_stamp_definitions_4124b3b0_u(mut a0: Arc<Vec<Tstrata_types_SchemaChange>>, mut a1: Tstrata_types_Context) -> Arc<Vec<Tstrata_types_SchemaChange>> {
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_1: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut x_2: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_104: Arc<dyn Fn(Tstrata_types_SchemaChange) -> Tstrata_types_SchemaChange> = (Arc::new(|_p0: Tstrata_types_SchemaChange| -> Tstrata_types_SchemaChange { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> Tstrata_types_SchemaChange>);
let mut t_105: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_106: u64 = 0u64;
let mut t_107: u64 = 0u64;
{ let __nm_s = a1.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_1 = k_strata_kernel_triggers_stamp_definitions_4124b3b0_u_k2757ff57();
}
__nm_Tstrata_types_Principal::C1 => {
r_1 = k_strata_kernel_triggers_stamp_definitions_4124b3b0_u_k2757ff57();
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_0 = __f0;
r_1 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_0)) };
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
t_104 = { let __c0 = x_2; let __c1 = a1.f_3; (Arc::new(move |_a0: Tstrata_types_SchemaChange| -> Tstrata_types_SchemaChange { k_strata_kernel_triggers_stamp_definitions_4124b3b0_u_l_3(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> Tstrata_types_SchemaChange>) };
t_105 = Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
t_106 = 0u64;
t_107 = (a0.len() as u64);
'l_L_108: loop {
__nm_tick("strata.kernel.triggers.stamp_definitions");
if ((((t_106) >= (t_107)) as u8)) != 0 {
break 'l_L_108;
} else {
}
{ let __v = (&*(t_104.clone()))(a0[__nm_ix(t_106)].clone()); __nm_push("strata.kernel.triggers.stamp_definitions", &mut t_105, __v); }
t_106 = (t_106).wrapping_add(1u64);
}
return t_105;
}

fn k_strata_kernel_triggers_stamp_definitions_4124b3b0_u_k2757ff57__nm_init() -> Tstd_Option_1e1b3699 {
return Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}

pub fn k_strata_kernel_triggers_stamp_definitions_4124b3b0_u_k2757ff57() -> Tstd_Option_1e1b3699 { __nm_konst(14083930160024998102u64, "k_strata_kernel_triggers_stamp_definitions_4124b3b0_u_k2757ff57", k_strata_kernel_triggers_stamp_definitions_4124b3b0_u_k2757ff57__nm_init) }

fn k_strata_kernel_triggers_stamp_definitions_4124b3b0_u_kf15bfafb__nm_init() -> Tstd_Option_9106fc70 {
return Tstd_Option_9106fc70 { v: Arc::new(__nm_Tstd_Option_9106fc70::C0) };
}

pub fn k_strata_kernel_triggers_stamp_definitions_4124b3b0_u_kf15bfafb() -> Tstd_Option_9106fc70 { __nm_konst(17302255061470651063u64, "k_strata_kernel_triggers_stamp_definitions_4124b3b0_u_kf15bfafb", k_strata_kernel_triggers_stamp_definitions_4124b3b0_u_kf15bfafb__nm_init) }

pub fn k_strata_kernel_triggers_stamp_definitions_4124b3b0_u_l_3(mut cp_32: Tstd_Option_1e1b3699, mut cp_33: Tstrata_types_Timestamp, mut a0: Tstrata_types_SchemaChange) -> Tstrata_types_SchemaChange {
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Arc<String> = Arc::new(String::new());
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_10: Arc<String> = Arc::new(String::new());
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_13: u8 = 0u8;
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_19: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_20: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_21: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_22: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_23: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_24: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_25: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_26: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_27: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_28: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_29: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_30: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_31: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_34: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_35: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_36: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_37: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_38: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_39: Tstd_Option_9106fc70 = Tstd_Option_9106fc70::__nm_zero();
let mut t_40: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_41: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_42: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_43: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_44: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_45: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_46: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_47: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_48: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_49: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_50: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_51: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_52: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_53: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_54: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_55: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_57: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_59: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_60: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_61: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_62: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_63: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_64: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_65: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_66: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_67: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_68: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_69: u8 = 0u8;
let mut v_70: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_71: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_72: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_73: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_74: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_75: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_76: Arc<String> = Arc::new(String::new());
let mut v_77: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_78: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_79: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_80: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_81: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_83: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_84: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_85: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_86: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_87: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_88: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_89: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_90: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_91: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_92: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_93: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_94: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_95: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_96: Arc<String> = Arc::new(String::new());
let mut v_97: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_98: Arc<String> = Arc::new(String::new());
let mut v_99: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_100: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_101: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_102: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_103: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
v_10 = __f2.clone();
v_11 = __f3.clone();
v_12 = __f4.clone();
v_13 = __f5.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_18 = __f0.clone();
v_19 = __f1.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_20 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_23 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_24 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_25 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_26 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_27 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_28 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_29 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_30 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_31 = __f0.clone();
t_34 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(cp_33)) };
t_35 = Tstrata_types_TriggerDef { f_0: v_31.f_0, f_1: v_31.f_1, f_2: v_31.f_2, f_3: v_31.f_3, f_4: v_31.f_4, f_5: cp_32, f_6: t_34 };
r_103 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C16(t_35)) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_36 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_37 = __f0.clone();
t_38 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(cp_33)) };
t_39 = k_strata_kernel_triggers_stamp_definitions_4124b3b0_u_kf15bfafb();
t_40 = Tstrata_types_AutomationDef { f_0: v_37.f_0, f_1: v_37.f_1, f_2: v_37.f_2, f_3: v_37.f_3, f_4: v_37.f_4, f_5: v_37.f_5, f_6: cp_32, f_7: t_38, f_8: t_39, f_9: v_37.f_9 };
r_103 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C18(t_40)) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_41 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_42 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_43 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_44 = __f0.clone();
v_45 = __f1.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_46 = __f0.clone();
v_47 = __f1.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_48 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_49 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_50 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_51 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_52 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_53 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_54 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_55 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_56 = __f0.clone();
v_57 = __f1.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_58 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_59 = __f0.clone();
v_60 = __f1.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_61 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_62 = __f0.clone();
v_63 = __f1.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_64 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_65 = __f0.clone();
v_66 = __f1.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_67 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_68 = __f0.clone();
v_69 = __f1.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_70 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_71 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_72 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_73 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_74 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_75 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_76 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_77 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_78 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_79 = __f0.clone();
v_80 = __f1.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_81 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_82 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_83 = __f0.clone();
v_84 = __f1.clone();
v_85 = __f2.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_86 = __f0.clone();
v_87 = __f1.clone();
v_88 = __f2.clone();
v_89 = __f3.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_90 = __f0.clone();
v_91 = __f1.clone();
v_92 = __f2.clone();
v_93 = __f3.clone();
v_94 = __f4.clone();
v_95 = __f5.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_96 = __f0.clone();
v_97 = __f1.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_98 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_99 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_100 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_101 = __f0.clone();
r_103 = a0;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_102 = __f0.clone();
r_103 = a0;
}
_ => {
__nm_trap();
}
}
}
return r_103;
}

