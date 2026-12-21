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
use nmk_strata_kernel_activation::*;
use nmk_strata_kernel_agents_cyc_1::*;
use nmk_strata_kernel_agents_cyc_2::*;
use nmk_strata_kernel_agents_cyc_3::*;
use nmk_strata_kernel_agents_cyc_4::*;
use nmk_strata_kernel_agents_cyc_5::*;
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

#[derive(Clone)]
pub enum __nm_Tstd_Option_552c482f {
C0,
C1(Tstrata_kernel_triggers_Scopes),
}
#[derive(Clone)]
pub struct Tstd_Option_552c482f { pub v: Arc<__nm_Tstd_Option_552c482f> }

impl Tstd_Option_552c482f {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_552c482f { v: Arc::new(__nm_Tstd_Option_552c482f::C0) } }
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
pub struct Tstrata_kernel_triggers_LostAuthority {
pub f_0: Tstrata_types_WorkflowId,
pub f_1: Tstrata_types_PrincipalId,
pub f_2: Tstrata_types_RoleId,
pub f_3: Arc<String>,
}

impl Tstrata_kernel_triggers_LostAuthority {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_triggers_LostAuthority { f_0: Tstrata_types_WorkflowId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_PrincipalId { f_0: Arc::new(String::new()) }, f_2: Tstrata_types_RoleId { f_0: Arc::new(String::new()) }, f_3: Arc::new(String::new()) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_triggers_Reads {
C0(Tstrata_types_Scope, Arc<String>),
C1(Tstrata_types_Scope, Arc<String>, Arc<String>),
}
#[derive(Clone)]
pub struct Tstrata_kernel_triggers_Reads { pub v: Arc<__nm_Tstrata_kernel_triggers_Reads> }

impl Tstrata_kernel_triggers_Reads {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_triggers_Reads { v: Arc::new(__nm_Tstrata_kernel_triggers_Reads::C0(Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) }, Arc::new(String::new()))) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_triggers_Scopes {
pub f_0: Tstd_Option_f8e46209,
pub f_1: Tstd_Option_f8e46209,
pub f_2: Tstd_Option_f8e46209,
}

impl Tstrata_kernel_triggers_Scopes {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_triggers_Scopes { f_0: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_1: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_2: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) } } }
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
pub enum __nm_Tstrata_types_Result_cd1932ba {
C0(Tstd_Option_552c482f),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_cd1932ba { pub v: Arc<__nm_Tstrata_types_Result_cd1932ba> }

impl Tstrata_types_Result_cd1932ba {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_cd1932ba { v: Arc::new(__nm_Tstrata_types_Result_cd1932ba::C0(Tstd_Option_552c482f { v: Arc::new(__nm_Tstd_Option_552c482f::C0) })) } }
}

pub fn k_std_array_filter_47e910cb_u(mut a0: Arc<dyn Fn(Tstrata_kernel_computed_Dependent) -> u8>, mut a1: Arc<Vec<Tstrata_kernel_computed_Dependent>>) -> Arc<Vec<Tstrata_kernel_computed_Dependent>> {
let mut t_0: Arc<Vec<Tstrata_kernel_computed_Dependent>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_kernel_computed_Dependent>> = Arc::new(Vec::new());
let mut t_2: Tstrata_kernel_computed_Dependent = Tstrata_kernel_computed_Dependent::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut r_7: Arc<Vec<Tstrata_kernel_computed_Dependent>> = Arc::new(Vec::new());
t_0 = k_std_array_filter_47e910cb_u_k26e42637();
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

fn k_std_array_filter_47e910cb_u_k26e42637__nm_init() -> Arc<Vec<Tstrata_kernel_computed_Dependent>> {
return Arc::new(Vec::<Tstrata_kernel_computed_Dependent>::new());
}

pub fn k_std_array_filter_47e910cb_u_k26e42637() -> Arc<Vec<Tstrata_kernel_computed_Dependent>> { __nm_konst(12167044450131220772u64, "k_std_array_filter_47e910cb_u_k26e42637", k_std_array_filter_47e910cb_u_k26e42637__nm_init) }

pub fn k_strata_kernel_agents_agents_of_f294e576_u(mut a0: Tstd_Map_b4c7e4e8, mut a1: Tstrata_types_TenantSchema) -> Tstd_Set_129b97bf {
let mut t_0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_1: Arc<Vec<Tstrata_types_TeamDef>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut v_9: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_11: Arc<dyn Fn(Tstrata_types_ScopedRole) -> Tstrata_types_PrincipalId> = (Arc::new(|_p0: Tstrata_types_ScopedRole| -> Tstrata_types_PrincipalId { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> Tstrata_types_PrincipalId>);
let mut t_12: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut r_16: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_20: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_21: u64 = 0u64;
let mut t_22: u64 = 0u64;
let mut t_24: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_25: Arc<String> = Arc::new(String::new());
let mut r_26: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_schema_TenantSchema_all_te_331d645c(a1.clone());
t_2 = k_std_map_keys_3a6562bb(a0);
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.agents.agents_of");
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
v_25 = __f0;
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

pub fn k_strata_kernel_agents_made_by_b9c03b91_u(mut a0: Tstd_Tuple2_aa4f8bcf, mut a1: Tstd_Tuple2_aa4f8bcf) -> Tstd_Option_ac72a09a {
let mut t_0: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_4: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_9: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_10: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_11: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut t_16: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_17: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut r_25: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_26: Arc<String> = Arc::new(String::new());
let mut r_27: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_28: Arc<String> = Arc::new(String::new());
let mut r_29: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = k_strata_kernel_agents_agents_of_f294e576_u(a1.f_0.clone(), a1.f_1.clone());
t_1 = k_std_set_elements_46e3272e(t_0);
t_2 = k_strata_kernel_agents_made_by_b9c03b91_u_k78b23b6e();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.agents.made_by");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_8 = k_strata_kernel_agents_admin_powers_9aa32daf_u(a1.f_0.clone(), a1.f_1.clone(), t_4.clone());
t_9 = k_std_set_elements_d9bfcab4(t_8);
t_10 = k_strata_kernel_agents_made_by_b9c03b91_u_k78b23b6e();
t_11 = t_10;
t_13 = 0u64;
t_14 = (t_9.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.agents.made_by");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = t_9[__nm_ix(t_13)].clone();
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_16 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_17 = k_strata_kernel_agents_admin_powers_9aa32daf_u(a0.f_0.clone(), a0.f_1.clone(), t_4.clone());
t_18 = k_std_set_has_d3ea80de_u(t_16, t_17, t_12.clone());
t_19 = ((t_18) ^ (1u8));
if (t_19) != 0 {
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

fn k_strata_kernel_computed_refer_9b2d4aeb_u_k58d421b2__nm_init() -> Arc<String> {
return Arc::new(String::from(" referring records through computed fields, more than the maximum of "));
}

pub fn k_strata_kernel_computed_refer_9b2d4aeb_u_k58d421b2() -> Arc<String> { __nm_konst(9762989101846334893u64, "k_strata_kernel_computed_refer_9b2d4aeb_u_k58d421b2", k_strata_kernel_computed_refer_9b2d4aeb_u_k58d421b2__nm_init) }

fn k_strata_kernel_computed_refer_9b2d4aeb_u_k7031b70d__nm_init() -> Tstrata_types_Result_17930b3c {
let mut t_0: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_3: Tstrata_kernel_computed_Recomputed = Tstrata_kernel_computed_Recomputed::__nm_zero();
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
let mut t_0: Tstd_Set_b3bc1daf = Tstd_Set_b3bc1daf::__nm_zero();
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
let mut t_92: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_92 = k_strata_kernel_state_Record_get_4ef205d7_u(cp_91, a0.f_0);
return k_strata_types_Value_eq_f48447d0_u(t_92, a0.f_1);
}

pub fn k_strata_kernel_computed_triggered_c0c899d6_u(mut a0: Tstrata_kernel_computed_Dependent, mut a1: Tstrata_types_Record, mut a2: Tstrata_types_Record) -> u8 {
let mut t_32: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_33: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_32 = { let __c0 = a1; let __c1 = a2; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_computed_triggered_c0c899d6_u_l_0(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_33 = k_std_set_elements_d9bfcab4(a0.f_2);
return k_std_array_any_2cbde623_u(t_32, t_33);
}

fn k_strata_kernel_computed_triggered_c0c899d6_u_k85007557__nm_init() -> Arc<String> {
return Arc::new(String::from("$"));
}

pub fn k_strata_kernel_computed_triggered_c0c899d6_u_k85007557() -> Arc<String> { __nm_konst(872246215626985880u64, "k_strata_kernel_computed_triggered_c0c899d6_u_k85007557", k_strata_kernel_computed_triggered_c0c899d6_u_k85007557__nm_init) }

pub fn k_strata_kernel_computed_triggered_c0c899d6_u_l_0(mut cp_23: Tstrata_types_Record, mut cp_26: Tstrata_types_Record, mut a0: Arc<String>) -> u8 {
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: u8 = 0u8;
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
let mut t_24: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_25: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_27: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_28: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_29: u8 = 0u8;
let mut r_30: u8 = 0u8;
let mut r_31: u8 = 0u8;
t_1 = k_strata_kernel_computed_triggered_c0c899d6_u_k85007557();
t_2 = k_std_str_starts_with_27c40306_u(a0.clone(), t_1);
if (t_2) != 0 {
r_31 = 1u8;
} else {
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

pub fn k_strata_kernel_computed_written_4b12226a_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Tstd_Map_53439446) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_8: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_9: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut r_20: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_21: Arc<String> = Arc::new(String::new());
let mut r_22: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = k_std_map_entries_53c3aff2(a1);
t_1 = k_strata_kernel_computed_written_4b12226a_u_k4697438d();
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
t_8 = k_std_map_get_57f6cd71_u(t_7, a0.f_2.clone(), t_3.f_0.clone());
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_12 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_9 = __f0;
{ let __nm_s = v_9.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_11 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_10 = __f0;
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
v_21 = __f0.clone();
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

pub fn k_strata_kernel_duties_conflicts_f8895411_u(mut a0: Tstd_Map_b4c7e4e8, mut a1: Tstrata_types_TenantSchema) -> Tstd_Set_dc075c48 {
let mut t_0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_1: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_2: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_3: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_4: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_TeamDef>> = Arc::new(Vec::new());
let mut t_6: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_7: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_8: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_13: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut v_14: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_15: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_17: Arc<dyn Fn(Tstrata_types_ScopedRole) -> Tstrata_types_PrincipalId> = (Arc::new(|_p0: Tstrata_types_ScopedRole| -> Tstrata_types_PrincipalId { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> Tstrata_types_PrincipalId>);
let mut t_18: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_19: u64 = 0u64;
let mut t_20: u64 = 0u64;
let mut r_22: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_23: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_24: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_25: Tstd_Set_dc075c48 = Tstd_Set_dc075c48::__nm_zero();
let mut t_26: Tstd_Set_dc075c48 = Tstd_Set_dc075c48::__nm_zero();
let mut t_27: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_28: u64 = 0u64;
let mut t_29: u64 = 0u64;
let mut x_31: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_32: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_33: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_34: u8 = 0u8;
let mut t_35: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_36: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_37: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_38: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_39: u64 = 0u64;
let mut t_40: u64 = 0u64;
let mut t_42: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_43: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_44: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_45: Arc<Vec<Tstrata_types_SeparationDef>> = Arc::new(Vec::new());
let mut t_46: Tstd_Set_dc075c48 = Tstd_Set_dc075c48::__nm_zero();
let mut t_47: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_48: u64 = 0u64;
let mut t_49: u64 = 0u64;
let mut t_51: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: u8 = 0u8;
let mut t_54: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: u8 = 0u8;
let mut t_57: u8 = 0u8;
let mut t_58: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_59: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>| -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>>>);
let mut t_60: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_61: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>| -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>>);
let mut t_62: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_63: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>);
let mut t_64: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_65: Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple4_ff2235b7| -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>);
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Tstd_Tuple4_ff2235b7 = Tstd_Tuple4_ff2235b7::__nm_zero();
let mut r_70: Tstd_Set_dc075c48 = Tstd_Set_dc075c48::__nm_zero();
let mut r_71: Tstd_Set_dc075c48 = Tstd_Set_dc075c48::__nm_zero();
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
t_35 = k_std_set_elements_7ed4fff1(x_31);
t_36 = k_std_set_empty_f00da84b();
t_37 = t_36;
t_39 = 0u64;
t_40 = (t_35.len() as u64);
'l_L_41: loop {
__nm_tick("strata.kernel.duties.conflicts");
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
let mut t_0: Arc<Vec<Tstrata_kernel_duties_Separation>> = Arc::new(Vec::new());
let mut t_5: Arc<dyn Fn(Tstrata_kernel_duties_Separation) -> Tstrata_types_SeparationDef> = (Arc::new(|_p0: Tstrata_kernel_duties_Separation| -> Tstrata_types_SeparationDef { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_duties_Separation) -> Tstrata_types_SeparationDef>);
let mut t_6: Arc<Vec<Tstrata_types_SeparationDef>> = Arc::new(Vec::new());
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut v_10: Tstd_Map_f76c967d = Tstd_Map_f76c967d::__nm_zero();
let mut r_11: Arc<Vec<Tstrata_types_SeparationDef>> = Arc::new(Vec::new());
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
let mut t_2: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_3: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_4: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
t_2 = Tstrata_types_SeparationId { f_0: a0.f_0 };
t_3 = Tstrata_types_CapabilityName { f_0: a0.f_2 };
t_4 = Tstrata_types_CapabilityName { f_0: a0.f_4 };
return Tstrata_types_SeparationDef { f_0: t_2, f_1: t_3, f_2: a0.f_1, f_3: t_4, f_4: a0.f_3 };
}

pub fn k_strata_kernel_duties_made_by_87134150_u(mut a0: Tstd_Tuple2_aa4f8bcf, mut a1: Tstd_Tuple2_aa4f8bcf) -> Tstd_Option_ac72a09a {
let mut t_13: Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> u8> = (Arc::new(|_p0: Tstd_Tuple4_ff2235b7| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> u8>);
let mut t_14: Tstd_Set_dc075c48 = Tstd_Set_dc075c48::__nm_zero();
let mut t_15: Arc<Vec<Tstd_Tuple4_ff2235b7>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Tstd_Tuple4_ff2235b7>> = Arc::new(Vec::new());
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_33: Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> u8> = (Arc::new(|_p0: Tstd_Tuple4_ff2235b7| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> u8>);
let mut t_34: Tstd_Set_dc075c48 = Tstd_Set_dc075c48::__nm_zero();
let mut t_35: Arc<Vec<Tstd_Tuple4_ff2235b7>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<Tstd_Tuple4_ff2235b7>> = Arc::new(Vec::new());
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut x_39: Tstd_Tuple4_ff2235b7 = Tstd_Tuple4_ff2235b7::__nm_zero();
let mut t_51: Arc<dyn Fn(Tstrata_types_SeparationDef) -> u8> = (Arc::new(|_p0: Tstrata_types_SeparationDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SeparationDef) -> u8>);
let mut t_52: Arc<Vec<Tstrata_types_SeparationDef>> = Arc::new(Vec::new());
let mut t_53: Arc<Vec<Tstrata_types_SeparationDef>> = Arc::new(Vec::new());
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut t_56: u8 = 0u8;
let mut t_68: Arc<dyn Fn(Tstrata_types_SeparationDef) -> u8> = (Arc::new(|_p0: Tstrata_types_SeparationDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SeparationDef) -> u8>);
let mut t_69: Arc<Vec<Tstrata_types_SeparationDef>> = Arc::new(Vec::new());
let mut t_70: Arc<Vec<Tstrata_types_SeparationDef>> = Arc::new(Vec::new());
let mut t_71: Big = Big::default();
let mut t_72: Big = Big::default();
let mut x_73: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut r_81: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_82: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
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
let mut t_1: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_2: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>| -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>>>);
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_4: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>| -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>>);
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_6: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>);
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_8: Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple4_ff2235b7| -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>);
let mut t_11: Tstd_Set_dc075c48 = Tstd_Set_dc075c48::__nm_zero();
let mut t_12: u8 = 0u8;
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
let mut t_21: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_22: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>| -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>>>);
let mut t_23: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_24: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>| -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>>);
let mut t_25: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_26: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>>);
let mut t_27: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_28: Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple4_ff2235b7| -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Arc<dyn Fn(Tstd_Tuple4_ff2235b7) -> Tstd_Ordering>>);
let mut t_31: Tstd_Set_dc075c48 = Tstd_Set_dc075c48::__nm_zero();
let mut t_32: u8 = 0u8;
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
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_43: u8 = 0u8;
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_46: u8 = 0u8;
let mut t_47: u8 = 0u8;
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_50: u8 = 0u8;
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
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_60: u8 = 0u8;
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_63: u8 = 0u8;
let mut t_64: u8 = 0u8;
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_67: u8 = 0u8;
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
let mut t_0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_3: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_5: Arc<dyn Fn(Tstrata_types_ScopedRole) -> Tstrata_types_RoleId> = (Arc::new(|_p0: Tstrata_types_ScopedRole| -> Tstrata_types_RoleId { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> Tstrata_types_RoleId>);
let mut t_6: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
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

pub fn k_strata_kernel_ledger_account_key_30bdee25(mut a0: Tstrata_types_LedgerAccountId) -> Arc<String> {
return a0.f_0.f_0;
}

pub fn k_strata_kernel_ledger_apply_6e91e61b_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_LedgerDelta) -> Tstrata_types_TenantState {
let mut v_0: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut r_1: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut x_2: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut v_3: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut v_7: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Tstd_Option_b0fec59b = Tstd_Option_b0fec59b::__nm_zero();
let mut v_16: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_17: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_18: u8 = 0u8;
let mut t_19: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Tstd_Option_b0fec59b = Tstd_Option_b0fec59b::__nm_zero();
let mut v_22: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_23: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_24: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Tstd_Option_b0fec59b = Tstd_Option_b0fec59b::__nm_zero();
let mut v_27: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_28: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_32: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_33: u64 = 0u64;
let mut t_34: u64 = 0u64;
let mut t_39: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_40: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_41: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_42: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_43: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_48: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_49: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_50: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_51: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut v_52: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut x_53: Arc<String> = Arc::new(String::new());
let mut v_54: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_55: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut x_56: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_62: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_63: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_64: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_65: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_66: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_67: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_68: u64 = 0u64;
let mut t_69: u64 = 0u64;
let mut t_75: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_76: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_77: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_78: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_79: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_84: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_85: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_86: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_87: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_88: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_89: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut x_90: Arc<String> = Arc::new(String::new());
let mut v_91: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_97: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_98: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_99: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut r_100: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut x_101: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_102: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
{ let __nm_s = a0.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7f437f1b::C0 => {
r_1 = k_strata_kernel_ledger_empty_state_890defb4(0u8);
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
v_0 = __f0;
r_1 = v_0;
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerDelta::C0(__f0) => {
v_3 = __f0;
t_4 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_ledger_account_key_30bdee25(v_3.f_0.clone());
t_6 = k_std_map_insert_c33152ce_u(t_4, x_2.f_0, t_5, v_3);
r_100 = Tstrata_types_LedgerState { f_0: t_6, f_1: x_2.f_1, f_2: x_2.f_2 };
}
__nm_Tstrata_types_LedgerDelta::C1(__f0) => {
v_7 = __f0;
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_strata_kernel_ledger_account_key_30bdee25(v_7.f_0.clone());
t_12 = { let __c0 = v_7.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_apply_6e91e61b_u_l_10(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_ledger_account_key_30bdee25(v_7.f_0.clone());
t_15 = k_std_map_get_1c58c2e9_u(t_13, x_2.f_1.clone(), t_14);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b0fec59b::C0 => {
r_17 = k_strata_kernel_ledger_apply_6e91e61b_u_k7eebcb01();
}
__nm_Tstd_Option_b0fec59b::C1(__f0) => {
v_16 = __f0;
r_17 = v_16;
}
_ => {
__nm_trap();
}
}
}
t_18 = k_std_array_any_618d8fc9_u(t_12, r_17);
if (t_18) != 0 {
t_19 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_20 = k_strata_kernel_ledger_account_key_30bdee25(v_7.f_0);
t_21 = k_std_map_get_1c58c2e9_u(t_19, x_2.f_1.clone(), t_20);
{ let __nm_s = t_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b0fec59b::C0 => {
r_23 = k_strata_kernel_ledger_apply_6e91e61b_u_k7eebcb01();
}
__nm_Tstd_Option_b0fec59b::C1(__f0) => {
v_22 = __f0;
r_23 = v_22;
}
_ => {
__nm_trap();
}
}
}
r_50 = r_23;
} else {
t_24 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_25 = k_strata_kernel_ledger_account_key_30bdee25(v_7.f_0.clone());
t_26 = k_std_map_get_1c58c2e9_u(t_24, x_2.f_1.clone(), t_25);
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b0fec59b::C0 => {
r_28 = k_strata_kernel_ledger_apply_6e91e61b_u_k7eebcb01();
}
__nm_Tstd_Option_b0fec59b::C1(__f0) => {
v_27 = __f0;
r_28 = v_27;
}
_ => {
__nm_trap();
}
}
}
t_29 = { let mut __t = r_28; let __v = v_7; __nm_push("strata.kernel.ledger.apply", &mut __t, __v); __t };
t_30 = k_strata_kernel_ledger_apply_6e91e61b_u_k7eebcb01();
t_31 = t_30;
t_33 = 0u64;
t_34 = (t_29.len() as u64);
'l_L_35: loop {
__nm_tick("strata.kernel.ledger.apply");
if ((((t_33) >= (t_34)) as u8)) != 0 {
break 'l_L_35;
} else {
}
t_32 = t_29[__nm_ix(t_33)].clone();
t_39 = { let __c0 = t_32.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_apply_6e91e61b_u_l_36(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_40 = k_std_array_filter_b5f35768_u(t_39, t_31.clone());
t_41 = k_strata_kernel_ledger_apply_6e91e61b_u_k7eebcb01();
t_42 = { let mut __t = t_41; let __v = t_32.clone(); __nm_push("strata.kernel.ledger.apply", &mut __t, __v); __t };
t_43 = k_std_array_concat_da9859ec_u(t_40, t_42);
t_48 = { let __c0 = t_32; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_apply_6e91e61b_u_l_44(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_49 = k_std_array_filter_b5f35768_u(t_48, t_31);
t_31 = k_std_array_concat_da9859ec_u(t_43, t_49);
t_33 = (t_33).wrapping_add(1u64);
}
r_50 = t_31;
}
t_51 = k_std_map_insert_9dcaf6ae_u(t_8, x_2.f_1, t_9, r_50);
r_100 = Tstrata_types_LedgerState { f_0: x_2.f_0, f_1: t_51, f_2: x_2.f_2 };
}
__nm_Tstrata_types_LedgerDelta::C2(__f0) => {
v_52 = __f0;
x_53 = k_strata_kernel_ledger_scope_text_dc8db58d(v_52.f_6.clone());
{ let __nm_s = x_2.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_55 = k_strata_kernel_ledger_apply_6e91e61b_u_kc5baca6d();
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_54 = __f0;
r_55 = v_54;
}
_ => {
__nm_trap();
}
}
}
x_56 = r_55;
t_62 = { let __c0 = v_52.f_0.clone(); let __c1 = v_52.f_1.clone(); let __c2 = x_53; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_apply_6e91e61b_u_l_57(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_63 = k_std_array_filter_8eab7c17_u(t_62, x_56);
t_64 = { let mut __t = t_63; let __v = v_52; __nm_push("strata.kernel.ledger.apply", &mut __t, __v); __t };
t_65 = k_strata_kernel_ledger_apply_6e91e61b_u_kc5baca6d();
t_66 = t_65;
t_68 = 0u64;
t_69 = (t_64.len() as u64);
'l_L_70: loop {
__nm_tick("strata.kernel.ledger.apply");
if ((((t_68) >= (t_69)) as u8)) != 0 {
break 'l_L_70;
} else {
}
t_67 = t_64[__nm_ix(t_68)].clone();
t_75 = { let __c0 = t_67.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_apply_6e91e61b_u_l_71(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_76 = k_std_array_filter_8eab7c17_u(t_75, t_66.clone());
t_77 = k_strata_kernel_ledger_apply_6e91e61b_u_kc5baca6d();
t_78 = { let mut __t = t_77; let __v = t_67.clone(); __nm_push("strata.kernel.ledger.apply", &mut __t, __v); __t };
t_79 = k_std_array_concat_006338b0_u(t_76, t_78);
t_84 = { let __c0 = t_67; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_apply_6e91e61b_u_l_80(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_85 = k_std_array_filter_8eab7c17_u(t_84, t_66);
t_66 = k_std_array_concat_006338b0_u(t_79, t_85);
t_68 = (t_68).wrapping_add(1u64);
}
t_86 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C1(t_66)) };
r_100 = Tstrata_types_LedgerState { f_0: x_2.f_0, f_1: x_2.f_1, f_2: t_86 };
}
__nm_Tstrata_types_LedgerDelta::C3(__f0, __f1, __f2) => {
v_87 = __f0;
v_88 = __f1;
v_89 = __f2;
x_90 = v_89.f_0;
{ let __nm_s = x_2.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_99 = k_strata_kernel_ledger_apply_6e91e61b_u_k2ab440cd();
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_91 = __f0;
t_97 = { let __c0 = v_87; let __c1 = v_88; let __c2 = x_90; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_apply_6e91e61b_u_l_92(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_98 = k_std_array_filter_8eab7c17_u(t_97, v_91);
r_99 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C1(t_98)) };
}
_ => {
__nm_trap();
}
}
}
r_100 = Tstrata_types_LedgerState { f_0: x_2.f_0, f_1: x_2.f_1, f_2: r_99 };
}
_ => {
__nm_trap();
}
}
}
x_101 = r_100;
t_102 = Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C1(x_101)) };
return Tstrata_types_TenantState { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: t_102, f_10: a0.f_10 };
}

fn k_strata_kernel_ledger_apply_6e91e61b_u_k2ab440cd__nm_init() -> Tstd_Option_e6c55bcd {
return Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C0) };
}

pub fn k_strata_kernel_ledger_apply_6e91e61b_u_k2ab440cd() -> Tstd_Option_e6c55bcd { __nm_konst(1343544648746749023u64, "k_strata_kernel_ledger_apply_6e91e61b_u_k2ab440cd", k_strata_kernel_ledger_apply_6e91e61b_u_k2ab440cd__nm_init) }

fn k_strata_kernel_ledger_apply_6e91e61b_u_k7eebcb01__nm_init() -> Arc<Vec<Tstrata_types_LedgerEntry>> {
return Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
}

pub fn k_strata_kernel_ledger_apply_6e91e61b_u_k7eebcb01() -> Arc<Vec<Tstrata_types_LedgerEntry>> { __nm_konst(8486073155087392726u64, "k_strata_kernel_ledger_apply_6e91e61b_u_k7eebcb01", k_strata_kernel_ledger_apply_6e91e61b_u_k7eebcb01__nm_init) }

fn k_strata_kernel_ledger_apply_6e91e61b_u_kc5baca6d__nm_init() -> Arc<Vec<Tstrata_types_LedgerLimit>> {
return Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}

pub fn k_strata_kernel_ledger_apply_6e91e61b_u_kc5baca6d() -> Arc<Vec<Tstrata_types_LedgerLimit>> { __nm_konst(3455871747329745109u64, "k_strata_kernel_ledger_apply_6e91e61b_u_kc5baca6d", k_strata_kernel_ledger_apply_6e91e61b_u_kc5baca6d__nm_init) }

pub fn k_strata_kernel_ledger_apply_6e91e61b_u_l_10(mut cp_11: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
return (((a0.f_1) == (cp_11.f_1)) as u8);
}

pub fn k_strata_kernel_ledger_apply_6e91e61b_u_l_36(mut cp_37: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_38: u8 = 0u8;
t_38 = (((cp_37.f_1) < (a0.f_1)) as u8);
return ((t_38) ^ (1u8));
}

pub fn k_strata_kernel_ledger_apply_6e91e61b_u_l_44(mut cp_45: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_46: u8 = 0u8;
let mut t_47: u8 = 0u8;
t_46 = (((cp_45.f_1) < (a0.f_1)) as u8);
t_47 = ((t_46) ^ (1u8));
return ((t_47) ^ (1u8));
}

pub fn k_strata_kernel_ledger_apply_6e91e61b_u_l_57(mut cp_58: Tstrata_types_LedgerUnit, mut cp_59: Tstd_Option_fa0a2375, mut cp_60: Arc<String>, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_61: u8 = 0u8;
t_61 = k_strata_kernel_ledger_same_limit_6a2fc594_u(a0, cp_58, cp_59, cp_60);
return ((t_61) ^ (1u8));
}

pub fn k_strata_kernel_ledger_apply_6e91e61b_u_l_71(mut cp_72: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_73: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_74: u8 = 0u8;
t_73 = k_strata_types_LedgerLimit_cmp_9a85570c_u(a0, cp_72);
{ let __nm_s = t_73;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_74 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_74 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_74 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_74;
}

pub fn k_strata_kernel_ledger_apply_6e91e61b_u_l_80(mut cp_81: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_82: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_83: u8 = 0u8;
t_82 = k_strata_types_LedgerLimit_cmp_9a85570c_u(a0, cp_81);
{ let __nm_s = t_82;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_83 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_83 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_83 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return ((r_83) ^ (1u8));
}

pub fn k_strata_kernel_ledger_apply_6e91e61b_u_l_92(mut cp_93: Tstrata_types_LedgerOwner, mut cp_94: Tstrata_types_LedgerUnit, mut cp_95: Arc<String>, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_96: u8 = 0u8;
t_96 = k_strata_kernel_ledger_is_account_limit_446384ee_u(a0, cp_93, cp_94, cp_95);
return ((t_96) ^ (1u8));
}

pub fn k_strata_kernel_ledger_empty_state_890defb4(mut a0: u8) -> Tstrata_types_LedgerState {
return k_strata_kernel_ledger_empty_state_890defb4_k786df856();
}

fn k_strata_kernel_ledger_empty_state_890defb4_k786df856__nm_init() -> Tstrata_types_LedgerState {
let mut t_0: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_1: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_2: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
t_0 = k_std_map_empty_d08444d2();
t_1 = k_std_map_empty_de3b46b4();
t_2 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C0) };
return Tstrata_types_LedgerState { f_0: t_0, f_1: t_1, f_2: t_2 };
}

pub fn k_strata_kernel_ledger_empty_state_890defb4_k786df856() -> Tstrata_types_LedgerState { __nm_konst(17990415096351877018u64, "k_strata_kernel_ledger_empty_state_890defb4_k786df856", k_strata_kernel_ledger_empty_state_890defb4_k786df856__nm_init) }

pub fn k_strata_kernel_object_meta_deleted_record_32b54736_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstrata_types_Result_761ff79a {
let mut t_0: Arc<Vec<Tstd_Tuple2_168a05a7>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Result_761ff79a = Tstrata_types_Result_761ff79a::__nm_zero();
let mut t_2: Tstrata_types_Result_761ff79a = Tstrata_types_Result_761ff79a::__nm_zero();
let mut t_3: Tstd_Tuple2_168a05a7 = Tstd_Tuple2_168a05a7::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut v_7: Tstrata_types_Result_05666df5 = Tstrata_types_Result_05666df5::__nm_zero();
let mut v_8: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_9: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_10: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: Tstrata_types_Result_05666df5 = Tstrata_types_Result_05666df5::__nm_zero();
let mut t_15: u8 = 0u8;
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Big = Big::default();
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Tstrata_types_Result_05666df5 = Tstrata_types_Result_05666df5::__nm_zero();
let mut t_25: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_26: Tstrata_types_Result_05666df5 = Tstrata_types_Result_05666df5::__nm_zero();
let mut r_27: Tstrata_types_Result_761ff79a = Tstrata_types_Result_761ff79a::__nm_zero();
let mut r_28: Tstrata_types_Result_761ff79a = Tstrata_types_Result_761ff79a::__nm_zero();
let mut v_29: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_30: Tstrata_types_Result_761ff79a = Tstrata_types_Result_761ff79a::__nm_zero();
let mut v_31: Arc<String> = Arc::new(String::new());
let mut r_32: Tstrata_types_Result_761ff79a = Tstrata_types_Result_761ff79a::__nm_zero();
let mut v_33: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_34: Tstrata_types_Result_761ff79a = Tstrata_types_Result_761ff79a::__nm_zero();
t_0 = k_strata_kernel_object_meta_removals_063464d0(a1);
t_1 = k_strata_kernel_object_meta_deleted_record_32b54736_u_kd56b48b8();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.object_meta.deleted_records");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_761ff79a::C0(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = v_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_05666df5::C0(__f0) => {
v_8 = __f0;
x_9 = k_strata_kernel_rules_Lookup_all_of_217610a1_u(a0.clone(), t_3.f_0.clone());
{ let __nm_s = x_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_10 = __f0;
t_11 = __nm_bofu((((v_10.len() as u64)) as u128));
t_12 = Big::S(0i64);
t_13 = __nm_beq(t_11, t_12);
if (t_13) != 0 {
t_14 = Tstrata_types_Result_05666df5 { v: Arc::new(__nm_Tstrata_types_Result_05666df5::C0(v_8)) };
r_28 = Tstrata_types_Result_761ff79a { v: Arc::new(__nm_Tstrata_types_Result_761ff79a::C0(t_14)) };
} else {
t_15 = ((t_3.f_1) ^ (1u8));
if (t_15) != 0 {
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
t_25 = k_std_array_concat_4edfa6b5_u(v_8, v_10);
t_26 = Tstrata_types_Result_05666df5 { v: Arc::new(__nm_Tstrata_types_Result_05666df5::C0(t_25)) };
r_27 = Tstrata_types_Result_761ff79a { v: Arc::new(__nm_Tstrata_types_Result_761ff79a::C0(t_26)) };
}
r_28 = r_27;
}
r_30 = r_28;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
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
v_31 = __f0;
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
v_33 = __f0.clone();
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
let mut t_0: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Result_05666df5 = Tstrata_types_Result_05666df5::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Record>::new());
t_1 = Tstrata_types_Result_05666df5 { v: Arc::new(__nm_Tstrata_types_Result_05666df5::C0(t_0)) };
return Tstrata_types_Result_761ff79a { v: Arc::new(__nm_Tstrata_types_Result_761ff79a::C0(t_1)) };
}

pub fn k_strata_kernel_object_meta_deleted_record_32b54736_u_kd56b48b8() -> Tstrata_types_Result_761ff79a { __nm_konst(13144569076489214468u64, "k_strata_kernel_object_meta_deleted_record_32b54736_u_kd56b48b8", k_strata_kernel_object_meta_deleted_record_32b54736_u_kd56b48b8__nm_init) }

pub fn k_strata_kernel_object_meta_held_roles_6a9b8bde_u(mut a0: Tstrata_types_TenantState, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstd_Option_ac72a09a {
let mut t_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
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
let mut v_50: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_51: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_52: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_53: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_54: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_55: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_57: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_58: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_59: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_60: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_61: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_62: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_63: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_64: u8 = 0u8;
let mut v_65: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_66: Arc<Vec<Tstd_Set_a4e5261e>> = Arc::new(Vec::new());
let mut t_67: Big = Big::default();
let mut t_68: Big = Big::default();
let mut t_69: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_70: u64 = 0u64;
let mut t_71: u64 = 0u64;
let mut t_73: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_74: u8 = 0u8;
let mut t_75: Big = Big::default();
let mut r_76: Big = Big::default();
let mut x_77: Big = Big::default();
let mut t_78: Big = Big::default();
let mut t_79: u8 = 0u8;
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut r_88: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_89: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_90: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_91: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_92: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_93: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_94: Arc<String> = Arc::new(String::new());
let mut v_95: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_96: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_97: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_98: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_99: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_100: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_101: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_102: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_103: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_104: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_105: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_106: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_107: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_108: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_109: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_110: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_111: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_112: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_113: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_114: Arc<String> = Arc::new(String::new());
let mut v_115: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_116: Arc<String> = Arc::new(String::new());
let mut v_117: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_118: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_119: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_120: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_121: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_122: Arc<String> = Arc::new(String::new());
let mut r_123: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.object_meta.held_roles");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_6 = __f0;
v_7 = __f1;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_8 = __f0;
v_9 = __f1;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_10 = __f0;
v_11 = __f1;
v_12 = __f2;
v_13 = __f3;
v_14 = __f4;
v_15 = __f5;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_16 = __f0;
v_17 = __f1;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_18 = __f0;
v_19 = __f1;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_20 = __f0;
v_21 = __f1;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_22 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_23 = __f0;
v_24 = __f1;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_25 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_26 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_27 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_28 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_29 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_30 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_31 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_32 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_33 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_34 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_35 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_36 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_37 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_38 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_39 = __f0;
v_40 = __f1;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_41 = __f0;
v_42 = __f1;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_43 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_44 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_45 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_46 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_47 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_48 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_49 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_50 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_51 = __f0;
v_52 = __f1;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_53 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_54 = __f0;
v_55 = __f1;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_56 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_57 = __f0;
v_58 = __f1;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_59 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_60 = __f0;
v_61 = __f1;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_62 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_63 = __f0;
v_64 = __f1;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_65 = __f0;
t_66 = k_std_map_values_87b83d1c(a0.f_6.clone());
t_67 = Big::S(0i64);
t_68 = t_67;
t_70 = 0u64;
t_71 = (t_66.len() as u64);
'l_L_72: loop {
__nm_tick("strata.kernel.object_meta.held_roles");
if ((((t_70) >= (t_71)) as u8)) != 0 {
break 'l_L_72;
} else {
}
t_69 = t_66[__nm_ix(t_70)].clone();
t_73 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_74 = k_std_set_has_4580e789_u(t_73, t_69, v_65.clone());
if (t_74) != 0 {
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
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_89 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_90 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_91 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_92 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_93 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_94 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_95 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_96 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_97 = __f0;
v_98 = __f1;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_99 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_100 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_101 = __f0;
v_102 = __f1;
v_103 = __f2;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_104 = __f0;
v_105 = __f1;
v_106 = __f2;
v_107 = __f3;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_108 = __f0;
v_109 = __f1;
v_110 = __f2;
v_111 = __f3;
v_112 = __f4;
v_113 = __f5;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_114 = __f0;
v_115 = __f1;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_116 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_117 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_118 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_119 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_120 = __f0;
r_121 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u_kf59fbdad();
}
_ => {
__nm_trap();
}
}
}
r_123 = r_121;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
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

pub fn k_strata_kernel_read_redact_690b229f_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Principal, mut a2: Tstd_Set_a4e5261e, mut a3: Tstrata_types_Timestamp, mut a4: Tstrata_types_Record) -> Tstrata_types_Result_41d419d2 {
let mut t_0: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_3: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_4: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_6: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_7: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_8: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_9: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_10: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_11: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_13: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut t_14: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut t_15: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_16: u64 = 0u64;
let mut t_17: u64 = 0u64;
let mut v_19: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_20: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_21: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_22: u8 = 0u8;
let mut x_23: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_24: u8 = 0u8;
let mut t_25: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_26: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut v_27: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_28: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_29: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_30: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_31: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut r_32: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut r_33: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut r_34: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut v_35: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_36: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut x_37: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut t_38: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_39: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut t_40: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut t_41: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_42: u64 = 0u64;
let mut t_43: u64 = 0u64;
let mut v_45: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_46: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_47: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_48: u8 = 0u8;
let mut x_49: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_50: u8 = 0u8;
let mut t_51: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut r_52: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut v_53: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_54: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_55: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_56: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_57: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut r_58: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut r_59: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut r_60: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut v_61: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_62: Tstrata_types_Result_ad5e655a = Tstrata_types_Result_ad5e655a::__nm_zero();
let mut v_63: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_64: Big = Big::default();
let mut t_65: Big = Big::default();
let mut t_66: u8 = 0u8;
let mut t_67: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_68: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_69: u64 = 0u64;
let mut t_70: u64 = 0u64;
let mut t_72: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_73: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_74: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut v_75: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_76: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut r_77: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut r_78: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
t_0 = k_strata_kernel_read_redact_690b229f_u_k8a3d5fe2();
t_1 = k_strata_types_Principal_eq_daf11ec5_u(a1.clone(), t_0);
if (t_1) != 0 {
r_78 = Tstrata_types_Result_41d419d2 { v: Arc::new(__nm_Tstrata_types_Result_41d419d2::C0(a4)) };
} else {
t_2 = a0.f_0.f_5.clone();
t_3 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_4 = k_std_map_get_72d7be2b_u(t_3, t_2.f_1, a4.f_1.clone());
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_77 = Tstrata_types_Result_41d419d2 { v: Arc::new(__nm_Tstrata_types_Result_41d419d2::C0(a4)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_5 = __f0;
t_6 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a4.clone())) };
t_7 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a4.clone())) };
t_8 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a4.clone())) };
t_9 = k_std_map_empty_a5915e25();
t_10 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a0)) };
x_11 = Tstrata_kernel_expr_Env { f_0: t_6, f_1: t_7, f_2: t_8, f_3: t_9, f_4: a3, f_5: a1, f_6: a2, f_7: t_10 };
t_12 = k_std_map_values_e3472a93(v_5.f_2.clone());
t_13 = k_strata_kernel_read_redact_690b229f_u_ke05cbc2f();
t_14 = t_13;
t_16 = 0u64;
t_17 = (t_12.len() as u64);
'l_L_18: loop {
__nm_tick("strata.kernel.read.redact");
if ((((t_16) >= (t_17)) as u8)) != 0 {
break 'l_L_18;
} else {
}
t_15 = t_12[__nm_ix(t_16)].clone();
{ let __nm_s = t_14.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_ad5e655a::C0(__f0) => {
v_19 = __f0.clone();
{ let __nm_s = t_15.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_34 = t_14;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_20 = __f0;
t_21 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_22 = k_std_map_has_2134c802_u(t_21, a4.f_6.clone(), t_15.f_0.clone());
if (t_22) != 0 {
x_23 = k_strata_kernel_expr_holds_7b3c8b1f_u(v_20.clone(), x_11.clone());
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_24 = __f0;
if (v_24) != 0 {
r_26 = t_14;
} else {
t_25 = { let mut __t = v_19; let __v = t_15.f_0; __nm_push("strata.kernel.read.redact", &mut __t, __v); __t };
r_26 = Tstrata_types_Result_ad5e655a { v: Arc::new(__nm_Tstrata_types_Result_ad5e655a::C0(t_25)) };
}
r_32 = r_26;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_27 = __f0;
t_28 = k_strata_kernel_rules_missing_error_4c4b271b_u(v_20, x_11.clone());
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
t_29 = { let mut __t = v_19; let __v = t_15.f_0; __nm_push("strata.kernel.read.redact", &mut __t, __v); __t };
r_31 = Tstrata_types_Result_ad5e655a { v: Arc::new(__nm_Tstrata_types_Result_ad5e655a::C0(t_29)) };
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_30 = __f0;
r_31 = Tstrata_types_Result_ad5e655a { v: Arc::new(__nm_Tstrata_types_Result_ad5e655a::C1(v_30)) };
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
r_33 = r_32;
} else {
r_33 = t_14;
}
r_34 = r_33;
}
_ => {
__nm_trap();
}
}
}
r_36 = r_34;
}
__nm_Tstrata_types_Result_ad5e655a::C1(__f0) => {
v_35 = __f0.clone();
r_36 = t_14;
}
_ => {
__nm_trap();
}
}
}
t_14 = r_36;
t_16 = (t_16).wrapping_add(1u64);
}
x_37 = t_14;
t_38 = k_std_map_values_e3472a93(v_5.f_2);
t_39 = k_strata_kernel_read_redact_690b229f_u_ke05cbc2f();
t_40 = t_39;
t_42 = 0u64;
t_43 = (t_38.len() as u64);
'l_L_44: loop {
__nm_tick("strata.kernel.read.redact");
if ((((t_42) >= (t_43)) as u8)) != 0 {
break 'l_L_44;
} else {
}
t_41 = t_38[__nm_ix(t_42)].clone();
{ let __nm_s = t_40.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_ad5e655a::C0(__f0) => {
v_45 = __f0.clone();
{ let __nm_s = t_41.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_60 = t_40;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_46 = __f0;
t_47 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_48 = k_std_map_has_2134c802_u(t_47, a4.f_6.clone(), t_41.f_0.clone());
if (t_48) != 0 {
x_49 = k_strata_kernel_expr_holds_7b3c8b1f_u(v_46.clone(), x_11.clone());
{ let __nm_s = x_49;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_50 = __f0;
if (v_50) != 0 {
r_52 = t_40;
} else {
t_51 = { let mut __t = v_45; let __v = t_41.f_0; __nm_push("strata.kernel.read.redact", &mut __t, __v); __t };
r_52 = Tstrata_types_Result_ad5e655a { v: Arc::new(__nm_Tstrata_types_Result_ad5e655a::C0(t_51)) };
}
r_58 = r_52;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_53 = __f0;
t_54 = k_strata_kernel_rules_missing_error_4c4b271b_u(v_46, x_11.clone());
{ let __nm_s = t_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
t_55 = { let mut __t = v_45; let __v = t_41.f_0; __nm_push("strata.kernel.read.redact", &mut __t, __v); __t };
r_57 = Tstrata_types_Result_ad5e655a { v: Arc::new(__nm_Tstrata_types_Result_ad5e655a::C0(t_55)) };
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_56 = __f0;
r_57 = Tstrata_types_Result_ad5e655a { v: Arc::new(__nm_Tstrata_types_Result_ad5e655a::C1(v_56)) };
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
r_59 = r_58;
} else {
r_59 = t_40;
}
r_60 = r_59;
}
_ => {
__nm_trap();
}
}
}
r_62 = r_60;
}
__nm_Tstrata_types_Result_ad5e655a::C1(__f0) => {
v_61 = __f0.clone();
r_62 = t_40;
}
_ => {
__nm_trap();
}
}
}
t_40 = r_62;
t_42 = (t_42).wrapping_add(1u64);
}
{ let __nm_s = t_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ad5e655a::C0(__f0) => {
v_63 = __f0;
t_64 = __nm_bofu((((v_63.len() as u64)) as u128));
t_65 = Big::S(0i64);
t_66 = __nm_beq(t_64, t_65);
if (t_66) != 0 {
r_74 = Tstrata_types_Result_41d419d2 { v: Arc::new(__nm_Tstrata_types_Result_41d419d2::C0(a4)) };
} else {
t_67 = a4.f_6;
t_69 = 0u64;
t_70 = (v_63.len() as u64);
'l_L_71: loop {
__nm_tick("strata.kernel.read.redact");
if ((((t_69) >= (t_70)) as u8)) != 0 {
break 'l_L_71;
} else {
}
t_68 = v_63[__nm_ix(t_69)].clone();
t_72 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_67 = k_std_map_remove_2e3a8cee_u(t_72, t_67, t_68);
t_69 = (t_69).wrapping_add(1u64);
}
t_73 = Tstrata_types_Record { f_0: a4.f_0, f_1: a4.f_1, f_2: a4.f_2, f_3: a4.f_3, f_4: a4.f_4, f_5: a4.f_5, f_6: t_67 };
r_74 = Tstrata_types_Result_41d419d2 { v: Arc::new(__nm_Tstrata_types_Result_41d419d2::C0(t_73)) };
}
r_76 = r_74;
}
__nm_Tstrata_types_Result_ad5e655a::C1(__f0) => {
v_75 = __f0;
r_76 = Tstrata_types_Result_41d419d2 { v: Arc::new(__nm_Tstrata_types_Result_41d419d2::C1(v_75)) };
}
_ => {
__nm_trap();
}
}
}
r_77 = r_76;
}
_ => {
__nm_trap();
}
}
}
r_78 = r_77;
}
return r_78;
}

fn k_strata_kernel_read_redact_690b229f_u_k8a3d5fe2__nm_init() -> Tstrata_types_Principal {
return Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) };
}

pub fn k_strata_kernel_read_redact_690b229f_u_k8a3d5fe2() -> Tstrata_types_Principal { __nm_konst(4706477741298797530u64, "k_strata_kernel_read_redact_690b229f_u_k8a3d5fe2", k_strata_kernel_read_redact_690b229f_u_k8a3d5fe2__nm_init) }

fn k_strata_kernel_read_redact_690b229f_u_ke05cbc2f__nm_init() -> Tstrata_types_Result_ad5e655a {
let mut t_0: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
return Tstrata_types_Result_ad5e655a { v: Arc::new(__nm_Tstrata_types_Result_ad5e655a::C0(t_0)) };
}

pub fn k_strata_kernel_read_redact_690b229f_u_ke05cbc2f() -> Tstrata_types_Result_ad5e655a { __nm_konst(5599437486072399012u64, "k_strata_kernel_read_redact_690b229f_u_ke05cbc2f", k_strata_kernel_read_redact_690b229f_u_ke05cbc2f__nm_init) }

pub fn k_strata_kernel_rules_Validation_into_resu_bdd715b0_u(mut a0: Tstrata_kernel_rules_Validation, mut a1: Arc<Vec<Tstrata_types_Check>>) -> Tstd_Tuple2_4e3a805f {
let mut x_0: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut x_6: Tstrata_kernel_rules_Failure = Tstrata_kernel_rules_Failure::__nm_zero();
let mut t_8: Arc<dyn Fn(Tstrata_kernel_rules_Failure) -> Tstrata_types_Check> = (Arc::new(|_p0: Tstrata_kernel_rules_Failure| -> Tstrata_types_Check { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_rules_Failure) -> Tstrata_types_Check>);
let mut t_9: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut x_13: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_20: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_21: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_22: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_23: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
x_0 = k_std_array_concat_a022c4f7_u(a1, a0.f_0);
t_1 = Big::S(0i64);
t_2 = __nm_bofu((((a0.f_1.len() as u64)) as u128));
t_3 = __nm_blt(t_1, t_2);
if (t_3) != 0 {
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

pub fn k_strata_kernel_schema_TenantSchema_invita_241ceb39_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_InvitationId, mut a2: Tstrata_types_InvitationDef) -> Tstrata_types_TenantSchema {
let mut v_0: Tstd_Map_ba2d27d0 = Tstd_Map_ba2d27d0::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_InvitationId| -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>);
let mut t_2: u8 = 0u8;
let mut t_3: Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_InvitationId| -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>);
let mut t_4: Tstd_Map_ba2d27d0 = Tstd_Map_ba2d27d0::__nm_zero();
let mut t_5: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut r_6: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_7: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
{ let __nm_s = a0.f_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e14a480e::C0 => {
r_7 = a0;
}
__nm_Tstd_Option_e14a480e::C1(__f0) => {
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: Tstrata_types_InvitationId| -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering> { k_strata_types_InvitationId_cmp_faf3d958(_a0) }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>) };
t_2 = k_std_map_has_bcf68d4e_u(t_1, v_0.clone(), a1.clone());
if (t_2) != 0 {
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
let mut v_0: Tstd_Map_ba2d27d0 = Tstd_Map_ba2d27d0::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_InvitationId| -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>);
let mut r_2: Tstd_Option_03224bf2 = Tstd_Option_03224bf2::__nm_zero();
{ let __nm_s = a0.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e14a480e::C0 => {
r_2 = k_strata_kernel_schema_TenantSchema_invita_4d0bd579_u_k4ab1d80f();
}
__nm_Tstd_Option_e14a480e::C1(__f0) => {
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
let mut v_0: Tstd_Map_ba2d27d0 = Tstd_Map_ba2d27d0::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_InvitationId| -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>);
let mut r_2: Tstd_Option_03224bf2 = Tstd_Option_03224bf2::__nm_zero();
{ let __nm_s = a0.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e14a480e::C0 => {
r_2 = k_strata_kernel_schema_TenantSchema_invita_d937a4e4_u_ke4111694();
}
__nm_Tstd_Option_e14a480e::C1(__f0) => {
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
let mut v_0: Tstd_Map_ba2d27d0 = Tstd_Map_ba2d27d0::__nm_zero();
let mut r_1: Tstd_Map_ba2d27d0 = Tstd_Map_ba2d27d0::__nm_zero();
let mut x_2: Tstd_Map_ba2d27d0 = Tstd_Map_ba2d27d0::__nm_zero();
let mut t_3: Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_InvitationId| -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_InvitationId) -> Arc<dyn Fn(Tstrata_types_InvitationId) -> Tstd_Ordering>>);
let mut x_4: Tstd_Map_ba2d27d0 = Tstd_Map_ba2d27d0::__nm_zero();
let mut t_5: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
{ let __nm_s = a0.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e14a480e::C0 => {
r_1 = k_std_map_empty_27ab29ea();
}
__nm_Tstd_Option_e14a480e::C1(__f0) => {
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
let mut v_0: Tstd_Map_190c4ff7 = Tstd_Map_190c4ff7::__nm_zero();
let mut r_1: Tstd_Map_190c4ff7 = Tstd_Map_190c4ff7::__nm_zero();
let mut x_2: Tstd_Map_190c4ff7 = Tstd_Map_190c4ff7::__nm_zero();
let mut t_3: Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TeamId| -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>);
let mut x_4: Tstd_Map_190c4ff7 = Tstd_Map_190c4ff7::__nm_zero();
let mut t_5: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
{ let __nm_s = a0.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c530722e::C0 => {
r_1 = k_std_map_empty_6e622362();
}
__nm_Tstd_Option_c530722e::C1(__f0) => {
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

pub fn k_strata_kernel_schema_TenantSchema_team_03cda6cd_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_TeamId) -> Tstd_Option_f234e490 {
let mut v_0: Tstd_Map_190c4ff7 = Tstd_Map_190c4ff7::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TeamId| -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>);
let mut r_2: Tstd_Option_f234e490 = Tstd_Option_f234e490::__nm_zero();
{ let __nm_s = a0.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c530722e::C0 => {
r_2 = k_strata_kernel_schema_TenantSchema_team_03cda6cd_u_k2d23452d();
}
__nm_Tstd_Option_c530722e::C1(__f0) => {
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
let mut t_0: Arc<String> = Arc::new(String::new());
t_0 = k_std_str_trim_f3b21b62(a0);
return k_std_str_lower_ascii_e68674d5(t_0);
}

pub fn k_strata_kernel_scoped_without_4e02bb34_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_types_RoleId) -> Tstd_Tuple2_ed9b306f {
let mut v_0: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_7: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8> = (Arc::new(|_p0: Tstrata_types_ScopedRole| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>);
let mut x_8: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut r_12: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut r_17: Tstd_Tuple2_ed9b306f = Tstd_Tuple2_ed9b306f::__nm_zero();
{ let __nm_s = a0.f_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_5ecd551b::C0 => {
r_17 = k_strata_kernel_scoped_without_4e02bb34_u_k4eb777b7();
}
__nm_Tstd_Option_5ecd551b::C1(__f0) => {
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
let mut t_0: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
t_0 = Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) };
return Tstd_Tuple2_ed9b306f { f_0: t_0, f_1: 0u8 };
}

pub fn k_strata_kernel_scoped_without_4e02bb34_u_k4eb777b7() -> Tstd_Tuple2_ed9b306f { __nm_konst(7924578130470849925u64, "k_strata_kernel_scoped_without_4e02bb34_u_k4eb777b7", k_strata_kernel_scoped_without_4e02bb34_u_k4eb777b7__nm_init) }

fn k_strata_kernel_scoped_without_4e02bb34_u_kb57bce87__nm_init() -> Tstd_Option_5ecd551b {
return Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) };
}

pub fn k_strata_kernel_scoped_without_4e02bb34_u_kb57bce87() -> Tstd_Option_5ecd551b { __nm_konst(3275491029252033033u64, "k_strata_kernel_scoped_without_4e02bb34_u_kb57bce87", k_strata_kernel_scoped_without_4e02bb34_u_kb57bce87__nm_init) }

pub fn k_strata_kernel_scoped_without_4e02bb34_u_l_1(mut cp_2: Tstrata_types_PrincipalId, mut cp_4: Tstrata_types_RoleId, mut a0: Tstrata_types_ScopedRole) -> u8 {
let mut t_3: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
t_3 = k_strata_types_PrincipalId_eq_f32e258b_u(a0.f_0, cp_2);
t_5 = k_strata_types_RoleId_eq_72a603d0_u(a0.f_1, cp_4);
t_6 = ((t_3) & (t_5));
return ((t_6) ^ (1u8));
}

pub fn k_strata_kernel_scoped_without_one_97ca4600_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_types_RoleId, mut a3: Tstrata_types_ObjectTypeId) -> Tstd_Option_7beab53f {
let mut v_0: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_10: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8> = (Arc::new(|_p0: Tstrata_types_ScopedRole| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>);
let mut x_11: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut r_18: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_19: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_20: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut r_21: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
{ let __nm_s = a0.f_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_5ecd551b::C0 => {
r_21 = k_strata_kernel_scoped_without_one_97ca4600_u_k3d9af30d();
}
__nm_Tstd_Option_5ecd551b::C1(__f0) => {
v_0 = __f0;
t_10 = { let __c0 = a1; let __c1 = a2; let __c2 = a3; (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_scoped_without_one_97ca4600_u_l_1(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
x_11 = k_std_array_filter_718768e5_u(t_10, v_0.clone());
t_12 = __nm_bofu((((x_11.len() as u64)) as u128));
t_13 = __nm_bofu(((({v_0}.len() as u64)) as u128));
t_14 = __nm_beq(t_12, t_13);
if (t_14) != 0 {
r_20 = k_strata_kernel_scoped_without_one_97ca4600_u_k3d9af30d();
} else {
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
let mut t_3: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
t_3 = k_strata_types_PrincipalId_eq_f32e258b_u(a0.f_0, cp_2);
t_5 = k_strata_types_RoleId_eq_72a603d0_u(a0.f_1, cp_4);
t_7 = k_strata_types_ObjectTypeId_eq_ee014195_u(a0.f_2, cp_6);
t_8 = ((t_5) & (t_7));
t_9 = ((t_3) & (t_8));
return ((t_9) ^ (1u8));
}

pub fn k_strata_kernel_settings_apply_op_718af6f7_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_DeltaOp) -> Tstrata_types_TenantState {
let mut v_0: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut r_1: Tstd_Map_dc9deafb = Tstd_Map_dc9deafb::__nm_zero();
let mut x_2: Tstd_Map_dc9deafb = Tstd_Map_dc9deafb::__nm_zero();
let mut v_3: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut r_4: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut x_5: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut v_6: Arc<String> = Arc::new(String::new());
let mut v_7: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_8: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_9: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_10: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_13: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut t_14: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_15: Arc<String> = Arc::new(String::new());
let mut x_16: Tstd_Map_dc9deafb = Tstd_Map_dc9deafb::__nm_zero();
let mut x_17: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: u8 = 0u8;
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut r_26: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_27: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_28: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_31: Arc<String> = Arc::new(String::new());
let mut x_32: Tstd_Map_dc9deafb = Tstd_Map_dc9deafb::__nm_zero();
let mut x_33: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: u8 = 0u8;
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: u8 = 0u8;
let mut t_40: u8 = 0u8;
let mut t_41: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut r_42: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_43: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_44: u64 = 0u64;
let mut x_45: Tstd_Map_dc9deafb = Tstd_Map_dc9deafb::__nm_zero();
let mut t_46: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut x_47: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_48: Big = Big::default();
let mut t_49: Big = Big::default();
let mut t_50: u8 = 0u8;
let mut t_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: u8 = 0u8;
let mut t_54: u8 = 0u8;
let mut t_55: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut r_56: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_57: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_58: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut r_59: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
{ let __nm_s = a0.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_1 = k_std_map_empty_e87ef72b();
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_0 = __f0.clone();
r_1 = v_0.f_0;
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a0.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_4 = k_std_map_empty_42b325fd();
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_3 = __f0.clone();
r_4 = v_3.f_1;
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_6 = __f0;
r_59 = a0;
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_7 = __f0;
r_59 = a0;
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_8 = __f0;
v_9 = __f1;
r_59 = a0;
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_10 = __f0;
r_59 = a0;
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_11 = __f0;
v_12 = __f1;
r_59 = a0;
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_13 = __f0;
t_14 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_15 = k_strata_kernel_settings_override_key_33b5d0f9_u(v_13.f_0.clone(), v_13.f_1.clone(), v_13.f_2.clone());
x_16 = k_std_map_insert_6f4e044f_u(t_14, x_2, t_15, v_13);
x_17 = x_5;
t_18 = k_std_map_size_7f8d5389(x_16.clone());
t_19 = Big::S(0i64);
t_20 = __nm_beq(t_18, t_19);
t_21 = k_std_map_size_cfc933bd(x_17.clone());
t_22 = Big::S(0i64);
t_23 = __nm_beq(t_21, t_22);
t_24 = ((t_20) & (t_23));
if (t_24) != 0 {
r_26 = k_strata_kernel_settings_apply_op_718af6f7_u_ke82cff64();
} else {
t_25 = Tstrata_types_SettingValues { f_0: x_16, f_1: x_17 };
r_26 = Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C1(t_25)) };
}
r_59 = Tstrata_types_TenantState { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: r_26, f_9: a0.f_9, f_10: a0.f_10 };
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_27 = __f0;
v_28 = __f1;
v_29 = __f2;
t_30 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_31 = k_strata_kernel_settings_override_key_33b5d0f9_u(v_27, v_28, v_29);
x_32 = k_std_map_remove_6ba76847_u(t_30, x_2, t_31);
x_33 = x_5;
t_34 = k_std_map_size_7f8d5389(x_32.clone());
t_35 = Big::S(0i64);
t_36 = __nm_beq(t_34, t_35);
t_37 = k_std_map_size_cfc933bd(x_33.clone());
t_38 = Big::S(0i64);
t_39 = __nm_beq(t_37, t_38);
t_40 = ((t_36) & (t_39));
if (t_40) != 0 {
r_42 = k_strata_kernel_settings_apply_op_718af6f7_u_ke82cff64();
} else {
t_41 = Tstrata_types_SettingValues { f_0: x_32, f_1: x_33 };
r_42 = Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C1(t_41)) };
}
r_59 = Tstrata_types_TenantState { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: r_42, f_9: a0.f_9, f_10: a0.f_10 };
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_43 = __f0;
v_44 = __f1;
x_45 = x_2;
t_46 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
x_47 = k_std_map_insert_29616172_u(t_46, x_5, v_43, v_44);
t_48 = k_std_map_size_7f8d5389(x_45.clone());
t_49 = Big::S(0i64);
t_50 = __nm_beq(t_48, t_49);
t_51 = k_std_map_size_cfc933bd(x_47.clone());
t_52 = Big::S(0i64);
t_53 = __nm_beq(t_51, t_52);
t_54 = ((t_50) & (t_53));
if (t_54) != 0 {
r_56 = k_strata_kernel_settings_apply_op_718af6f7_u_ke82cff64();
} else {
t_55 = Tstrata_types_SettingValues { f_0: x_45, f_1: x_47 };
r_56 = Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C1(t_55)) };
}
r_59 = Tstrata_types_TenantState { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: r_56, f_9: a0.f_9, f_10: a0.f_10 };
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_57 = __f0;
r_59 = a0;
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_58 = __f0;
r_59 = a0;
}
_ => {
__nm_trap();
}
}
}
return r_59;
}

fn k_strata_kernel_settings_apply_op_718af6f7_u_ke82cff64__nm_init() -> Tstd_Option_f1560149 {
return Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) };
}

pub fn k_strata_kernel_settings_apply_op_718af6f7_u_ke82cff64() -> Tstd_Option_f1560149 { __nm_konst(16807047064983757301u64, "k_strata_kernel_settings_apply_op_718af6f7_u_ke82cff64", k_strata_kernel_settings_apply_op_718af6f7_u_ke82cff64__nm_init) }

pub fn k_strata_kernel_settings_override_key_33b5d0f9_u(mut a0: Tstrata_types_SettingId, mut a1: Tstrata_types_SettingLevel, mut a2: Arc<String>) -> Arc<String> {
let mut x_0: Arc<String> = Arc::new(String::new());
let mut r_1: Arc<String> = Arc::new(String::new());
let mut x_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
x_0 = a0.f_0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingLevel::C0 => {
r_1 = k_strata_kernel_settings_override_key_33b5d0f9_u_kc3fbff7a();
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_1 = k_strata_kernel_settings_override_key_33b5d0f9_u_kdedba5e6();
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_1 = k_strata_kernel_settings_override_key_33b5d0f9_u_k1a7955b8();
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_1 = k_strata_kernel_settings_override_key_33b5d0f9_u_kdd7b0547();
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
t_3 = k_strata_kernel_settings_override_key_33b5d0f9_u_kf69e00f7();
t_4 = k_strata_kernel_settings_override_key_33b5d0f9_u_kf69e00f7();
t_5 = __nm_cat(t_4, &*{a2});
t_6 = __nm_cat(x_2, &*{t_5});
t_7 = __nm_cat(t_3, &*{t_6});
return __nm_cat(x_0, &*{t_7});
}

fn k_strata_kernel_settings_override_key_33b5d0f9_u_k1a7955b8__nm_init() -> Arc<String> {
return Arc::new(String::from("team"));
}

pub fn k_strata_kernel_settings_override_key_33b5d0f9_u_k1a7955b8() -> Arc<String> { __nm_konst(3759719275251800973u64, "k_strata_kernel_settings_override_key_33b5d0f9_u_k1a7955b8", k_strata_kernel_settings_override_key_33b5d0f9_u_k1a7955b8__nm_init) }

fn k_strata_kernel_settings_override_key_33b5d0f9_u_kc3fbff7a__nm_init() -> Arc<String> {
return Arc::new(String::from("platform"));
}

pub fn k_strata_kernel_settings_override_key_33b5d0f9_u_kc3fbff7a() -> Arc<String> { __nm_konst(8193423029718142135u64, "k_strata_kernel_settings_override_key_33b5d0f9_u_kc3fbff7a", k_strata_kernel_settings_override_key_33b5d0f9_u_kc3fbff7a__nm_init) }

fn k_strata_kernel_settings_override_key_33b5d0f9_u_kdd7b0547__nm_init() -> Arc<String> {
return Arc::new(String::from("person"));
}

pub fn k_strata_kernel_settings_override_key_33b5d0f9_u_kdd7b0547() -> Arc<String> { __nm_konst(12658369662872242949u64, "k_strata_kernel_settings_override_key_33b5d0f9_u_kdd7b0547", k_strata_kernel_settings_override_key_33b5d0f9_u_kdd7b0547__nm_init) }

fn k_strata_kernel_settings_override_key_33b5d0f9_u_kdedba5e6__nm_init() -> Arc<String> {
return Arc::new(String::from("tenant"));
}

pub fn k_strata_kernel_settings_override_key_33b5d0f9_u_kdedba5e6() -> Arc<String> { __nm_konst(17260792161855516979u64, "k_strata_kernel_settings_override_key_33b5d0f9_u_kdedba5e6", k_strata_kernel_settings_override_key_33b5d0f9_u_kdedba5e6__nm_init) }

fn k_strata_kernel_settings_override_key_33b5d0f9_u_kf69e00f7__nm_init() -> Arc<String> {
return Arc::new(String::from("/"));
}

pub fn k_strata_kernel_settings_override_key_33b5d0f9_u_kf69e00f7() -> Arc<String> { __nm_konst(13764474773224253003u64, "k_strata_kernel_settings_override_key_33b5d0f9_u_kf69e00f7", k_strata_kernel_settings_override_key_33b5d0f9_u_kf69e00f7__nm_init) }

pub fn k_strata_kernel_settings_schema_change_eff_ad8477e8_u(mut a0: Tstrata_types_TenantState, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstrata_types_Result_7e8a13cb {
let mut t_0: Tstrata_types_Result_fc0e846d = Tstrata_types_Result_fc0e846d::__nm_zero();
let mut t_1: Tstrata_types_Result_fc0e846d = Tstrata_types_Result_fc0e846d::__nm_zero();
let mut t_2: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut v_6: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_8: Arc<String> = Arc::new(String::new());
let mut t_9: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_12: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_15: Arc<String> = Arc::new(String::new());
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_18: u8 = 0u8;
let mut t_19: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_20: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_21: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_22: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_23: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_24: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_25: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_26: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_27: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_28: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_29: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_30: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_31: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_32: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_33: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_34: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_35: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_36: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_37: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_38: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_39: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_40: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_41: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_42: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_43: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_44: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_45: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_46: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_47: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_48: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_49: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_50: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_51: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_52: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_53: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_54: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_55: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_56: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_57: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_58: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_59: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_60: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_61: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_62: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_63: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_64: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_65: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_66: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_67: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_68: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut x_69: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut x_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_72: Tstd_Option_8996bc76 = Tstd_Option_8996bc76::__nm_zero();
let mut t_73: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut v_74: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_75: Arc<String> = Arc::new(String::new());
let mut r_76: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_77: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_78: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_79: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_80: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_81: u8 = 0u8;
let mut t_82: u8 = 0u8;
let mut t_83: Big = Big::default();
let mut t_84: Arc<Vec<Tstrata_types_SettingOverride>> = Arc::new(Vec::new());
let mut t_85: Big = Big::default();
let mut t_86: u8 = 0u8;
let mut t_87: u8 = 0u8;
let mut v_88: Arc<String> = Arc::new(String::new());
let mut t_89: u8 = 0u8;
let mut t_90: u8 = 0u8;
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut r_101: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_102: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_103: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_104: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_105: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_106: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_107: u64 = 0u64;
let mut r_108: u64 = 0u64;
let mut x_109: u64 = 0u64;
let mut t_110: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut x_111: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_112: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_113: Arc<String> = Arc::new(String::new());
let mut t_114: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut x_115: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_116: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_117: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_118: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_119: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_120: Arc<String> = Arc::new(String::new());
let mut r_121: Tstrata_types_Result_fc0e846d = Tstrata_types_Result_fc0e846d::__nm_zero();
let mut v_122: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_123: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_124: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_125: u64 = 0u64;
let mut r_126: u64 = 0u64;
let mut x_127: u64 = 0u64;
let mut t_128: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut x_129: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_130: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_131: Arc<String> = Arc::new(String::new());
let mut t_132: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut x_133: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_134: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_135: u8 = 0u8;
let mut t_136: Arc<Vec<Tstrata_types_SettingOverride>> = Arc::new(Vec::new());
let mut t_137: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_138: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut t_139: u64 = 0u64;
let mut t_140: u64 = 0u64;
let mut t_142: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut r_143: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_144: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_145: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_146: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_147: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_148: u8 = 0u8;
let mut t_149: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut r_150: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_151: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_152: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_153: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_154: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_155: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_156: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_157: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_158: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_159: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_160: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_161: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_162: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_163: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_164: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_165: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_166: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_167: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_168: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_169: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_170: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_171: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_172: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_173: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_174: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_175: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_176: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_177: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_178: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_179: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_180: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_181: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_182: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_183: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_184: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_185: u8 = 0u8;
let mut t_186: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_187: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_188: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_189: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_190: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_191: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_192: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_193: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_194: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_195: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_196: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_197: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_198: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_199: Arc<String> = Arc::new(String::new());
let mut t_200: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_201: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_202: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_203: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_204: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_205: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_206: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_207: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_208: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_209: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_210: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_211: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_212: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_213: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_214: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_215: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_216: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_217: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_218: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_219: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_220: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_221: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_222: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_223: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_224: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_225: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_226: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_227: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_228: Arc<String> = Arc::new(String::new());
let mut v_229: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_230: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_231: Arc<String> = Arc::new(String::new());
let mut t_232: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_233: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_234: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_235: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_236: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_237: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_238: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_239: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_240: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut r_241: Tstrata_types_Result_fc0e846d = Tstrata_types_Result_fc0e846d::__nm_zero();
let mut v_242: Arc<String> = Arc::new(String::new());
let mut r_243: Tstrata_types_Result_fc0e846d = Tstrata_types_Result_fc0e846d::__nm_zero();
let mut v_244: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut t_245: Arc<Vec<Tstd_Tuple2_b1f478a3>> = Arc::new(Vec::new());
let mut t_246: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_247: Tstd_Tuple2_b1f478a3 = Tstd_Tuple2_b1f478a3::__nm_zero();
let mut t_248: u64 = 0u64;
let mut t_249: u64 = 0u64;
let mut t_251: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_252: Tstrata_kernel_settings_SchemaEffects = Tstrata_kernel_settings_SchemaEffects::__nm_zero();
let mut v_253: Arc<String> = Arc::new(String::new());
let mut r_254: Tstrata_types_Result_7e8a13cb = Tstrata_types_Result_7e8a13cb::__nm_zero();
t_0 = k_strata_kernel_settings_schema_change_eff_ad8477e8_u_kf6602664();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.settings.schema_change_effects");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fc0e846d::C0(__f0) => {
v_6 = __f0;
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_7 = __f0;
v_8 = __f1;
t_9 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_9)) };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_10 = __f0;
v_11 = __f1;
t_12 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_12)) };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_13 = __f0;
v_14 = __f1;
v_15 = __f2;
v_16 = __f3;
v_17 = __f4;
v_18 = __f5;
t_19 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_19)) };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_20 = __f0;
v_21 = __f1;
t_22 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_22)) };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_23 = __f0;
v_24 = __f1;
t_25 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_25)) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_26 = __f0;
v_27 = __f1;
t_28 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_28)) };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_29 = __f0;
t_30 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_30)) };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_31 = __f0;
v_32 = __f1;
t_33 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_33)) };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_34 = __f0;
t_35 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_35)) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_36 = __f0;
t_37 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_37)) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_38 = __f0;
t_39 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_39)) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_40 = __f0;
t_41 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_41)) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_42 = __f0;
t_43 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_43)) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_44 = __f0;
t_45 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_45)) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_46 = __f0;
t_47 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_47)) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_48 = __f0;
t_49 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_49)) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_50 = __f0;
t_51 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_51)) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_52 = __f0;
t_53 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_53)) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_54 = __f0;
t_55 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_55)) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_56 = __f0;
t_57 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_57)) };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_58 = __f0;
t_59 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_59)) };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_60 = __f0;
t_61 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_61)) };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_62 = __f0;
v_63 = __f1;
t_64 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_64)) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_65 = __f0;
v_66 = __f1;
t_67 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_67)) };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_68 = __f0;
x_69 = v_68.f_0;
x_70 = v_68.f_2.f_0;
t_71 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_72 = k_std_map_get_2cc4e412_u(t_71, v_6.f_3.clone(), x_69.clone());
{ let __nm_s = t_72;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8996bc76::C0 => {
t_73 = k_strata_kernel_settings_definition_4873b07d_u(a0.f_5.clone(), x_69.clone());
{ let __nm_s = t_73;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_81423e43::C0 => {
r_76 = k_strata_kernel_settings_schema_change_eff_ad8477e8_u_kdd162fa7();
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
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
{ let __nm_s = x_79;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_102 = k_strata_kernel_settings_schema_change_eff_ad8477e8_u_kdd162fa7();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_88 = __f0;
t_89 = __nm_seq(&*{v_88.clone()}, &*{x_70.clone()});
t_90 = ((t_89) ^ (1u8));
if (t_90) != 0 {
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
t_105 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_106 = k_std_map_get_9c42037d_u(t_105, v_6.f_2.clone(), x_69.clone());
{ let __nm_s = t_106;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_108 = k_strata_kernel_settings_tenant_revision_e2978f36_u(a0.clone(), x_69.clone());
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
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
t_113 = a0.f_0.f_0.clone();
t_114 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C7(x_69.clone(), t_112, t_113)) };
x_115 = { let mut __t = v_6.f_1; let __v = t_114; __nm_push("strata.kernel.settings.schema_change_effects", &mut __t, __v); __t };
t_116 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_117 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_70)) };
t_118 = k_std_map_insert_7ede08ac_u(t_116, v_6.f_3, x_69, t_117);
t_119 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: x_115, f_2: x_111, f_3: t_118, f_4: v_6.f_4 };
r_121 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_119)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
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
v_122 = __f0;
t_123 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_124 = k_std_map_get_9c42037d_u(t_123, v_6.f_2.clone(), v_122.clone());
{ let __nm_s = t_124;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_126 = k_strata_kernel_settings_tenant_revision_e2978f36_u(a0.clone(), v_122.clone());
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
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
t_136 = k_strata_kernel_settings_overrides_of_40b54414_u(a0.clone(), v_122.clone());
t_137 = v_6.f_0;
t_139 = 0u64;
t_140 = (t_136.len() as u64);
'l_L_141: loop {
__nm_tick("strata.kernel.settings.schema_change_effects");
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
t_149 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
r_150 = k_std_set_insert_b2ba1b2d_u(t_149, v_6.f_4, v_122);
}
t_151 = Tstd_Tuple5_e5fdf935 { f_0: r_143, f_1: x_133, f_2: x_129, f_3: t_146, f_4: r_150 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_151)) };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_152 = __f0;
t_153 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_153)) };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_154 = __f0;
t_155 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_155)) };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_156 = __f0;
t_157 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_157)) };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_158 = __f0;
t_159 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_159)) };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_160 = __f0;
t_161 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_161)) };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_162 = __f0;
t_163 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_163)) };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_164 = __f0;
v_165 = __f1;
t_166 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_166)) };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_167 = __f0;
t_168 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_168)) };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_169 = __f0;
v_170 = __f1;
t_171 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_171)) };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_172 = __f0;
t_173 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_173)) };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_174 = __f0;
v_175 = __f1;
t_176 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_176)) };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_177 = __f0;
t_178 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_178)) };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_179 = __f0;
v_180 = __f1;
t_181 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_181)) };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_182 = __f0;
t_183 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_183)) };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_184 = __f0;
v_185 = __f1;
t_186 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_186)) };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_187 = __f0;
t_188 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_188)) };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_189 = __f0;
t_190 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_190)) };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_191 = __f0;
t_192 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_192)) };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_193 = __f0;
t_194 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_194)) };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_195 = __f0;
t_196 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_196)) };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_197 = __f0;
t_198 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_198)) };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_199 = __f0;
t_200 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_200)) };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_201 = __f0;
t_202 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_202)) };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_203 = __f0;
t_204 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_204)) };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_205 = __f0;
v_206 = __f1;
t_207 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_207)) };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_208 = __f0;
t_209 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_209)) };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_210 = __f0;
t_211 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_211)) };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_212 = __f0;
v_213 = __f1;
v_214 = __f2;
t_215 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_215)) };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_216 = __f0;
v_217 = __f1;
v_218 = __f2;
v_219 = __f3;
t_220 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_220)) };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_221 = __f0;
v_222 = __f1;
v_223 = __f2;
v_224 = __f3;
v_225 = __f4;
v_226 = __f5;
t_227 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_227)) };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_228 = __f0;
v_229 = __f1;
t_230 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_230)) };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_231 = __f0;
t_232 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_232)) };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_233 = __f0;
t_234 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_234)) };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_235 = __f0;
t_236 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_236)) };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_237 = __f0;
t_238 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_238)) };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_239 = __f0;
t_240 = Tstd_Tuple5_e5fdf935 { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2, f_3: v_6.f_3, f_4: v_6.f_4 };
r_241 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_240)) };
}
_ => {
__nm_trap();
}
}
}
r_243 = r_241;
}
__nm_Tstrata_types_Result_fc0e846d::C1(__f0) => {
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
v_244 = __f0;
t_245 = k_std_map_entries_25629316(v_244.f_2);
t_246 = v_244.f_0;
t_248 = 0u64;
t_249 = (t_245.len() as u64);
'l_L_250: loop {
__nm_tick("strata.kernel.settings.schema_change_effects");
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
}
__nm_Tstrata_types_Result_fc0e846d::C1(__f0) => {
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

pub fn k_strata_kernel_summary_Acc_add_8375f4ba_u(mut a0: Tstrata_kernel_summary_Acc, mut a1: Tstrata_kernel_summary_Acc) -> Tstrata_kernel_summary_Acc {
let mut t_0: i128 = 0i128;
let mut t_1: i128 = 0i128;
let mut t_2: i128 = 0i128;
let mut t_3: Arc<Vec<Tstd_Tuple2_ce8b803a>> = Arc::new(Vec::new());
let mut t_4: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut t_5: Tstd_Tuple2_ce8b803a = Tstd_Tuple2_ce8b803a::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_10: Tstd_Option_187c1f22 = Tstd_Option_187c1f22::__nm_zero();
let mut t_11: Big = Big::default();
let mut v_12: i128 = 0i128;
let mut r_13: i128 = 0i128;
let mut x_14: i128 = 0i128;
let mut t_15: i128 = 0i128;
let mut x_16: i128 = 0i128;
let mut t_17: Big = Big::default();
let mut t_18: i128 = 0i128;
let mut t_19: u8 = 0u8;
let mut t_20: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_21: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut r_22: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
t_0 = (a0.f_0.clone()).wrapping_add(a1.f_0.clone());
if ((((((((a0.f_0) ^ (t_0))) & (((a1.f_0) ^ (t_0))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.Acc.add", &*{Arc::new(String::from("i128 overflow"))});
} else {
}
t_1 = (a0.f_1.clone()).wrapping_add(a1.f_1.clone());
if ((((((((a0.f_1) ^ (t_1))) & (((a1.f_1) ^ (t_1))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.Acc.add", &*{Arc::new(String::from("i128 overflow"))});
} else {
}
t_2 = (a0.f_2.clone()).wrapping_add(a1.f_2.clone());
if ((((((((a0.f_2) ^ (t_2))) & (((a1.f_2) ^ (t_2))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.Acc.add", &*{Arc::new(String::from("i128 overflow"))});
} else {
}
t_3 = k_std_map_entries_3ef09933(a1.f_3);
t_4 = a0.f_3;
t_6 = 0u64;
t_7 = (t_3.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.summary.Acc.add");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_3[__nm_ix(t_6)].clone();
t_9 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_10 = k_std_map_get_ad644dec_u(t_9, t_4.clone(), t_5.f_0.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_187c1f22::C0 => {
t_11 = Big::S(0i64);
if (((__nm_blt(t_11.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_11.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Acc.add", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
r_13 = ((__nm_btos(t_11)) as i128);
}
__nm_Tstd_Option_187c1f22::C1(__f0) => {
v_12 = __f0;
r_13 = v_12;
}
_ => {
__nm_trap();
}
}
}
x_14 = r_13;
t_15 = (x_14).wrapping_add(t_5.f_1.clone());
if ((((((((x_14) ^ (t_15))) & (((t_5.f_1) ^ (t_15))))) < ((0u128 as i128))) as u8)) != 0 {
__nm_fail("strata.kernel.summary.Acc.add", &*{Arc::new(String::from("i128 overflow"))});
} else {
}
x_16 = t_15;
t_17 = Big::S(0i64);
if (((__nm_blt(t_17.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_17.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Acc.add", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_18 = ((__nm_btos(t_17)) as i128);
t_19 = (((x_16) == (t_18)) as u8);
if (t_19) != 0 {
t_20 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
r_22 = k_std_map_remove_a2a9cecd_u(t_20, t_4, t_5.f_0);
} else {
t_21 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
r_22 = k_std_map_insert_a1f5ebd0_u(t_21, t_4, t_5.f_0, x_16);
}
t_4 = r_22;
t_6 = (t_6).wrapping_add(1u64);
}
return Tstrata_kernel_summary_Acc { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_4 };
}

pub fn k_strata_kernel_summary_Acc_group_c45bc7f4_u(mut a0: Tstrata_kernel_summary_Acc, mut a1: Arc<Vec<Tstrata_types_Value>>) -> Tstrata_types_SummaryGroup {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: Big = Big::default();
let mut r_6: i64 = 0i64;
let mut r_7: i64 = 0i64;
let mut x_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_12: u8 = 0u8;
let mut t_13: Big = Big::default();
let mut r_14: i64 = 0i64;
let mut r_15: i64 = 0i64;
let mut t_16: Big = Big::default();
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<Vec<Tstd_Tuple2_ce8b803a>> = Arc::new(Vec::new());
let mut t_28: Arc<dyn Fn(Tstd_Tuple2_ce8b803a) -> Tstrata_types_SummaryCount> = (Arc::new(|_p0: Tstd_Tuple2_ce8b803a| -> Tstrata_types_SummaryCount { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ce8b803a) -> Tstrata_types_SummaryCount>);
let mut t_29: Arc<Vec<Tstrata_types_SummaryCount>> = Arc::new(Vec::new());
let mut t_30: u64 = 0u64;
let mut t_31: u64 = 0u64;
x_0 = __nm_bofs(((a0.f_0) as i128));
t_1 = k_strata_kernel_summary_Acc_group_c45bc7f4_u_kaec8d8c4();
t_2 = __nm_blt(x_0.clone(), t_1);
if (t_2) != 0 {
r_7 = k_strata_kernel_summary_Acc_group_c45bc7f4_u_kbf6dfa0f();
} else {
t_3 = Big::S(9223372036854775807i64);
t_4 = __nm_blt(t_3, x_0.clone());
if (t_4) != 0 {
t_5 = Big::S(9223372036854775807i64);
if (((__nm_blt(t_5.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_5.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Acc.group", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_6 = ((__nm_btos(t_5)) as i64);
} else {
if (((__nm_blt(x_0.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_0.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Acc.group", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_6 = ((__nm_btos(x_0)) as i64);
}
r_7 = r_6;
}
x_8 = __nm_bofs(((a0.f_1) as i128));
t_9 = k_strata_kernel_summary_Acc_group_c45bc7f4_u_kaec8d8c4();
t_10 = __nm_blt(x_8.clone(), t_9);
if (t_10) != 0 {
r_15 = k_strata_kernel_summary_Acc_group_c45bc7f4_u_kbf6dfa0f();
} else {
t_11 = Big::S(9223372036854775807i64);
t_12 = __nm_blt(t_11, x_8.clone());
if (t_12) != 0 {
t_13 = Big::S(9223372036854775807i64);
if (((__nm_blt(t_13.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_13.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Acc.group", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_14 = ((__nm_btos(t_13)) as i64);
} else {
if (((__nm_blt(x_8.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_8.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Acc.group", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_14 = ((__nm_btos(x_8)) as i64);
}
r_15 = r_14;
}
t_16 = __nm_bofs(((a0.f_2) as i128));
t_17 = __nm_bdec(t_16);
t_18 = k_std_map_entries_3ef09933(a0.f_3);
t_28 = { (Arc::new(move |_a0: Tstd_Tuple2_ce8b803a| -> Tstrata_types_SummaryCount { k_strata_kernel_summary_Acc_group_c45bc7f4_u_l_19(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_ce8b803a) -> Tstrata_types_SummaryCount>) };
t_29 = Arc::new(Vec::<Tstrata_types_SummaryCount>::new());
t_30 = 0u64;
t_31 = (t_18.len() as u64);
'l_L_32: loop {
__nm_tick("strata.kernel.summary.Acc.group");
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
{ let __v = (&*(t_28.clone()))(t_18[__nm_ix(t_30)].clone()); __nm_push("strata.kernel.summary.Acc.group", &mut t_29, __v); }
t_30 = (t_30).wrapping_add(1u64);
}
return Tstrata_types_SummaryGroup { f_0: a1, f_1: r_7, f_2: r_15, f_3: t_17, f_4: t_29 };
}

fn k_strata_kernel_summary_Acc_group_c45bc7f4_u_kaec8d8c4__nm_init() -> Big {
let mut t_0: Big = Big::default();
t_0 = __nm_blit("9223372036854775808");
return __nm_bneg(t_0);
}

pub fn k_strata_kernel_summary_Acc_group_c45bc7f4_u_kaec8d8c4() -> Big { __nm_konst(3720861636922742923u64, "k_strata_kernel_summary_Acc_group_c45bc7f4_u_kaec8d8c4", k_strata_kernel_summary_Acc_group_c45bc7f4_u_kaec8d8c4__nm_init) }

fn k_strata_kernel_summary_Acc_group_c45bc7f4_u_kbf6dfa0f__nm_init() -> i64 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = __nm_blit("9223372036854775808");
t_1 = __nm_bneg(t_0);
if (((__nm_blt(t_1.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_1.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Acc.group", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
return ((__nm_btos(t_1)) as i64);
}

pub fn k_strata_kernel_summary_Acc_group_c45bc7f4_u_kbf6dfa0f() -> i64 { __nm_konst(18125205482954083757u64, "k_strata_kernel_summary_Acc_group_c45bc7f4_u_kbf6dfa0f", k_strata_kernel_summary_Acc_group_c45bc7f4_u_kbf6dfa0f__nm_init) }

pub fn k_strata_kernel_summary_Acc_group_c45bc7f4_u_l_19(mut a0: Tstd_Tuple2_ce8b803a) -> Tstrata_types_SummaryCount {
let mut x_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: u8 = 0u8;
let mut t_23: Big = Big::default();
let mut t_24: u8 = 0u8;
let mut t_25: Big = Big::default();
let mut r_26: i64 = 0i64;
let mut r_27: i64 = 0i64;
x_20 = __nm_bofs(((a0.f_1) as i128));
t_21 = k_strata_kernel_summary_Acc_group_c45bc7f4_u_kaec8d8c4();
t_22 = __nm_blt(x_20.clone(), t_21);
if (t_22) != 0 {
r_27 = k_strata_kernel_summary_Acc_group_c45bc7f4_u_kbf6dfa0f();
} else {
t_23 = Big::S(9223372036854775807i64);
t_24 = __nm_blt(t_23, x_20.clone());
if (t_24) != 0 {
t_25 = Big::S(9223372036854775807i64);
if (((__nm_blt(t_25.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_25.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Acc.group", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_26 = ((__nm_btos(t_25)) as i64);
} else {
if (((__nm_blt(x_20.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_20.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Acc.group", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_26 = ((__nm_btos(x_20)) as i64);
}
r_27 = r_26;
}
return Tstrata_types_SummaryCount { f_0: a0.f_0, f_1: r_27 };
}

pub fn k_strata_kernel_summary_Acc_is_zero_08d3e92c(mut a0: Tstrata_kernel_summary_Acc) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: i128 = 0i128;
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: i128 = 0i128;
let mut t_5: u8 = 0u8;
let mut t_6: Big = Big::default();
let mut t_7: i128 = 0i128;
let mut t_8: u8 = 0u8;
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
t_0 = Big::S(0i64);
if (((__nm_blt(t_0.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_0.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Acc.is_zero", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_1 = ((__nm_btos(t_0)) as i128);
t_2 = (((a0.f_0) == (t_1)) as u8);
t_3 = Big::S(0i64);
if (((__nm_blt(t_3.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_3.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Acc.is_zero", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_4 = ((__nm_btos(t_3)) as i128);
t_5 = (((a0.f_1) == (t_4)) as u8);
t_6 = Big::S(0i64);
if (((__nm_blt(t_6.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_6.clone())))) != 0 {
__nm_fail("strata.kernel.summary.Acc.is_zero", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_7 = ((__nm_btos(t_6)) as i128);
t_8 = (((a0.f_2) == (t_7)) as u8);
t_9 = k_std_map_size_0c77bbd6(a0.f_3);
t_10 = Big::S(0i64);
t_11 = __nm_beq(t_9, t_10);
t_12 = ((t_8) & (t_11));
t_13 = ((t_5) & (t_12));
return ((t_2) & (t_13));
}

pub fn k_strata_kernel_summary_apply_7b783b12_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_SummaryDelta, mut a2: Tstrata_types_SchemaVersion) -> Tstrata_types_TenantState {
let mut v_0: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut r_1: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut x_2: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut v_3: Arc<Vec<Tstrata_types_SummaryGroup>> = Arc::new(Vec::new());
let mut t_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_5: Tstd_Option_987ee14d = Tstd_Option_987ee14d::__nm_zero();
let mut t_6: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut v_7: Tstrata_types_SummaryState = Tstrata_types_SummaryState::__nm_zero();
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_11: Tstrata_types_SummaryState = Tstrata_types_SummaryState::__nm_zero();
let mut x_12: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: u8 = 0u8;
let mut t_16: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut t_17: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut r_18: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_19: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_20: Tstrata_types_SummaryState = Tstrata_types_SummaryState::__nm_zero();
let mut x_21: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: u8 = 0u8;
let mut t_25: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut t_26: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut r_27: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut r_28: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut r_29: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut v_30: u8 = 0u8;
let mut t_31: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_32: Tstd_Map_37b1562c = Tstd_Map_37b1562c::__nm_zero();
let mut t_33: Tstrata_types_SummaryState = Tstrata_types_SummaryState::__nm_zero();
let mut x_34: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut t_35: Big = Big::default();
let mut t_36: Big = Big::default();
let mut t_37: u8 = 0u8;
let mut t_38: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut t_39: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut r_40: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_41: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut x_42: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut t_45: u8 = 0u8;
let mut t_46: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut t_47: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut r_48: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut v_49: Tstrata_types_SummaryState = Tstrata_types_SummaryState::__nm_zero();
let mut t_50: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_51: u8 = 0u8;
let mut t_52: u8 = 0u8;
let mut t_53: Tstrata_types_SummaryState = Tstrata_types_SummaryState::__nm_zero();
let mut x_54: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut t_55: Big = Big::default();
let mut t_56: Big = Big::default();
let mut t_57: u8 = 0u8;
let mut t_58: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut t_59: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut r_60: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut r_61: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
{ let __nm_s = a0.f_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac97cff9::C0 => {
r_1 = k_std_map_empty_6e90bdda();
}
__nm_Tstd_Option_ac97cff9::C1(__f0) => {
v_0 = __f0;
r_1 = v_0;
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a1.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SummaryChange::C0(__f0) => {
v_3 = __f0;
t_4 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_5 = k_std_map_get_38819e79_u(t_4, x_2.clone(), a1.f_0.clone());
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_987ee14d::C0 => {
t_6 = Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C1(x_2)) };
r_29 = Tstrata_types_TenantState { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: t_6 };
}
__nm_Tstd_Option_987ee14d::C1(__f0) => {
v_7 = __f0;
t_8 = k_strata_types_SchemaVersion_eq_e65f4111_u(a1.f_1, a2);
t_9 = ((t_8) ^ (1u8));
if (t_9) != 0 {
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = Tstrata_types_SummaryState { f_0: v_7.f_0, f_1: 0u8, f_2: v_7.f_2 };
x_12 = k_std_map_insert_cbc07ee3_u(t_10, x_2, a1.f_0, t_11);
t_13 = k_std_map_size_8a98bbe4(x_12.clone());
t_14 = Big::S(0i64);
t_15 = __nm_beq(t_13, t_14);
if (t_15) != 0 {
t_16 = k_strata_kernel_summary_apply_7b783b12_u_kea968289();
r_18 = Tstrata_types_TenantState { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: t_16 };
} else {
t_17 = Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C1(x_12)) };
r_18 = Tstrata_types_TenantState { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: t_17 };
}
r_28 = r_18;
} else {
t_19 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_20 = k_strata_kernel_summary_merge_1d4f0ad0_u(v_7, v_3);
x_21 = k_std_map_insert_cbc07ee3_u(t_19, x_2, a1.f_0, t_20);
t_22 = k_std_map_size_8a98bbe4(x_21.clone());
t_23 = Big::S(0i64);
t_24 = __nm_beq(t_22, t_23);
if (t_24) != 0 {
t_25 = k_strata_kernel_summary_apply_7b783b12_u_kea968289();
r_27 = Tstrata_types_TenantState { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: t_25 };
} else {
t_26 = Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C1(x_21)) };
r_27 = Tstrata_types_TenantState { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: t_26 };
}
r_28 = r_27;
}
r_29 = r_28;
}
_ => {
__nm_trap();
}
}
}
r_61 = r_29;
}
__nm_Tstrata_types_SummaryChange::C1(__f0) => {
v_30 = __f0;
t_31 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_32 = k_std_map_empty_1055b310();
t_33 = Tstrata_types_SummaryState { f_0: a2, f_1: v_30, f_2: t_32 };
x_34 = k_std_map_insert_cbc07ee3_u(t_31, x_2, a1.f_0, t_33);
t_35 = k_std_map_size_8a98bbe4(x_34.clone());
t_36 = Big::S(0i64);
t_37 = __nm_beq(t_35, t_36);
if (t_37) != 0 {
t_38 = k_strata_kernel_summary_apply_7b783b12_u_kea968289();
r_40 = Tstrata_types_TenantState { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: t_38 };
} else {
t_39 = Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C1(x_34)) };
r_40 = Tstrata_types_TenantState { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: t_39 };
}
r_61 = r_40;
}
__nm_Tstrata_types_SummaryChange::C2 => {
t_41 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_42 = k_std_map_remove_f6f7325e_u(t_41, x_2, a1.f_0);
t_43 = k_std_map_size_8a98bbe4(x_42.clone());
t_44 = Big::S(0i64);
t_45 = __nm_beq(t_43, t_44);
if (t_45) != 0 {
t_46 = k_strata_kernel_summary_apply_7b783b12_u_kea968289();
r_48 = Tstrata_types_TenantState { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: t_46 };
} else {
t_47 = Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C1(x_42)) };
r_48 = Tstrata_types_TenantState { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: t_47 };
}
r_61 = r_48;
}
__nm_Tstrata_types_SummaryChange::C3(__f0) => {
v_49 = __f0;
t_50 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_51 = k_strata_types_SchemaVersion_eq_e65f4111_u(v_49.f_0.clone(), a2);
t_52 = ((v_49.f_1) & (t_51));
t_53 = Tstrata_types_SummaryState { f_0: v_49.f_0, f_1: t_52, f_2: v_49.f_2 };
x_54 = k_std_map_insert_cbc07ee3_u(t_50, x_2, a1.f_0, t_53);
t_55 = k_std_map_size_8a98bbe4(x_54.clone());
t_56 = Big::S(0i64);
t_57 = __nm_beq(t_55, t_56);
if (t_57) != 0 {
t_58 = k_strata_kernel_summary_apply_7b783b12_u_kea968289();
r_60 = Tstrata_types_TenantState { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: t_58 };
} else {
t_59 = Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C1(x_54)) };
r_60 = Tstrata_types_TenantState { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: t_59 };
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

fn k_strata_kernel_summary_apply_7b783b12_u_kea968289__nm_init() -> Tstd_Option_ac97cff9 {
return Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) };
}

pub fn k_strata_kernel_summary_apply_7b783b12_u_kea968289() -> Tstd_Option_ac97cff9 { __nm_konst(5790481071947900588u64, "k_strata_kernel_summary_apply_7b783b12_u_kea968289", k_strata_kernel_summary_apply_7b783b12_u_kea968289__nm_init) }

pub fn k_strata_kernel_summary_group_id_cddc7b72(mut a0: Arc<Vec<Tstrata_types_Value>>) -> Arc<String> {
let mut t_0: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Value| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>);
let mut t_1: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Tstrata_types_Json { k_strata_kernel_json_types_Value_9f8198f0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>) };
t_1 = k_strata_kernel_json_array_36516a42_u(t_0, a0);
return k_strata_kernel_canon_canonical_json_57023ca2(t_1);
}

pub fn k_strata_kernel_summary_merge_1d4f0ad0_u(mut a0: Tstrata_types_SummaryState, mut a1: Arc<Vec<Tstrata_types_SummaryGroup>>) -> Tstrata_types_SummaryState {
let mut t_0: Tstd_Map_37b1562c = Tstd_Map_37b1562c::__nm_zero();
let mut t_1: Tstrata_types_SummaryGroup = Tstrata_types_SummaryGroup::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut x_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_7: Tstd_Option_bf1896d2 = Tstd_Option_bf1896d2::__nm_zero();
let mut t_8: Big = Big::default();
let mut t_9: i128 = 0i128;
let mut t_10: Big = Big::default();
let mut t_11: i128 = 0i128;
let mut t_12: Big = Big::default();
let mut t_13: i128 = 0i128;
let mut t_14: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut v_15: Tstrata_types_SummaryGroup = Tstrata_types_SummaryGroup::__nm_zero();
let mut r_16: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut x_17: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut t_18: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut x_19: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut t_20: u8 = 0u8;
let mut t_21: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_22: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_23: Tstrata_types_SummaryGroup = Tstrata_types_SummaryGroup::__nm_zero();
let mut r_24: Tstd_Map_37b1562c = Tstd_Map_37b1562c::__nm_zero();
t_0 = a0.f_2;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("strata.kernel.summary.merge");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
x_5 = k_strata_kernel_summary_group_id_cddc7b72(t_1.f_0.clone());
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_7 = k_std_map_get_4d6dc625_u(t_6, t_0.clone(), x_5.clone());
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bf1896d2::C0 => {
t_8 = Big::S(0i64);
if (((__nm_blt(t_8.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_8.clone())))) != 0 {
__nm_fail("strata.kernel.summary.merge", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_9 = ((__nm_btos(t_8)) as i128);
t_10 = Big::S(0i64);
if (((__nm_blt(t_10.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_10.clone())))) != 0 {
__nm_fail("strata.kernel.summary.merge", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_11 = ((__nm_btos(t_10)) as i128);
t_12 = Big::S(0i64);
if (((__nm_blt(t_12.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_12.clone())))) != 0 {
__nm_fail("strata.kernel.summary.merge", &*{Arc::new(String::from("i128 out of range"))});
} else {
}
t_13 = ((__nm_btos(t_12)) as i128);
t_14 = k_std_map_empty_7a2b7f79();
r_16 = Tstrata_kernel_summary_Acc { f_0: t_9, f_1: t_11, f_2: t_13, f_3: t_14 };
}
__nm_Tstd_Option_bf1896d2::C1(__f0) => {
v_15 = __f0;
r_16 = k_strata_kernel_summary_Acc_of_e3839de6(v_15);
}
_ => {
__nm_trap();
}
}
}
x_17 = r_16;
t_18 = k_strata_kernel_summary_Acc_of_e3839de6(t_1.clone());
x_19 = k_strata_kernel_summary_Acc_add_8375f4ba_u(x_17, t_18);
t_20 = k_strata_kernel_summary_Acc_is_zero_08d3e92c(x_19.clone());
if (t_20) != 0 {
t_21 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_24 = k_std_map_remove_c2813d52_u(t_21, t_0, x_5);
} else {
t_22 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_23 = k_strata_kernel_summary_Acc_group_c45bc7f4_u(x_19, t_1.f_0);
r_24 = k_std_map_insert_b3541b3d_u(t_22, t_0, x_5, t_23);
}
t_0 = r_24;
t_2 = (t_2).wrapping_add(1u64);
}
return Tstrata_types_SummaryState { f_0: a0.f_0, f_1: a0.f_1, f_2: t_0 };
}

pub fn k_strata_kernel_transition_Draft_finish_0dd371bb_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_Output) -> Tstrata_types_TransitionResult {
let mut t_0: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut x_1: u64 = 0u64;
let mut t_2: u64 = 0u64;
let mut x_3: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_4: u64 = 0u64;
let mut x_5: u64 = 0u64;
let mut t_6: Big = Big::default();
let mut t_19: Arc<dyn Fn(Big) -> Tstrata_types_DomainEvent> = (Arc::new(|_p0: Big| -> Tstrata_types_DomainEvent { __nm_trap() }) as Arc<dyn Fn(Big) -> Tstrata_types_DomainEvent>);
let mut x_20: Arc<Vec<Tstrata_types_DomainEvent>> = Arc::new(Vec::new());
let mut t_22: Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstrata_types_Effect> = (Arc::new(|_p0: Tstrata_types_DomainEvent| -> Tstrata_types_Effect { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstrata_types_Effect>);
let mut t_23: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_24: u64 = 0u64;
let mut t_25: u64 = 0u64;
let mut x_27: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut x_28: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_29: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_30: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_31: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut t_32: u64 = 0u64;
let mut t_33: Big = Big::default();
let mut t_34: u64 = 0u64;
let mut t_35: u64 = 0u64;
let mut t_36: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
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
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_17: Big = Big::default();
let mut t_18: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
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

pub fn k_strata_kernel_transition_apply_delta_42a1018f_u(mut a0: Tstd_Option_6085bea9, mut a1: Tstrata_types_StateDelta) -> Tstrata_types_Result_11ae3666 {
let mut t_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut v_6: Arc<String> = Arc::new(String::new());
let mut v_7: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_8: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_9: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_10: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_13: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut v_14: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_15: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_16: Arc<String> = Arc::new(String::new());
let mut v_17: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_18: u64 = 0u64;
let mut v_19: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_20: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut r_21: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_22: Arc<String> = Arc::new(String::new());
let mut r_23: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_24: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_27: Arc<String> = Arc::new(String::new());
let mut t_28: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_29: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_30: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_31: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_32: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_33: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_34: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut t_35: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut r_36: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_37: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_38: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_StateRevision| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<String>>);
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_StateRevision| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<String>>);
let mut t_45: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_50: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_51: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_52: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_StateRevision| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<String>>);
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_StateRevision| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<String>>);
let mut t_59: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_64: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_65: u8 = 0u8;
let mut t_66: u8 = 0u8;
let mut t_67: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_StateRevision| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<String>>);
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_StateRevision| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<String>>);
let mut t_74: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_79: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut t_80: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_StateRevision| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<String>>);
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_StateRevision| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<String>>);
let mut t_87: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_92: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut r_93: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut r_94: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_95: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_96: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_97: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_98: u64 = 0u64;
let mut t_99: u64 = 0u64;
let mut v_101: Arc<String> = Arc::new(String::new());
let mut v_102: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_103: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_104: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_105: Big = Big::default();
let mut t_106: Big = Big::default();
let mut t_107: u8 = 0u8;
let mut t_108: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_109: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut r_110: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut v_111: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_112: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_113: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_114: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_115: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_116: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut x_117: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_118: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_119: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut v_120: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_121: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_122: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_123: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_124: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_125: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut x_126: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_127: Big = Big::default();
let mut t_128: Big = Big::default();
let mut t_129: u8 = 0u8;
let mut t_130: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_131: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut r_132: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut r_133: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut v_134: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut v_135: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_136: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_137: Arc<String> = Arc::new(String::new());
let mut v_138: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_139: u64 = 0u64;
let mut v_140: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_141: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut t_142: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut r_143: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_144: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_145: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut v_146: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_147: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
{ let __nm_s = a1.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_41bef1c5::C0 => {
t_0 = k_strata_kernel_transition_apply_delta_42a1018f_u_k1a064cb7();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.f_5.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.transition.apply_delta");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1.f_5[__nm_ix(t_3)].clone();
{ let __nm_s = t_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_6 = __f0;
r_21 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_6)) };
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_7 = __f0;
r_21 = k_strata_kernel_transition_apply_delta_42a1018f_u_k1a064cb7();
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_8 = __f0;
v_9 = __f1;
r_21 = k_strata_kernel_transition_apply_delta_42a1018f_u_k1a064cb7();
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_10 = __f0;
r_21 = k_strata_kernel_transition_apply_delta_42a1018f_u_k1a064cb7();
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_11 = __f0;
v_12 = __f1;
r_21 = k_strata_kernel_transition_apply_delta_42a1018f_u_k1a064cb7();
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_13 = __f0;
r_21 = k_strata_kernel_transition_apply_delta_42a1018f_u_k1a064cb7();
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_14 = __f0;
v_15 = __f1;
v_16 = __f2;
r_21 = k_strata_kernel_transition_apply_delta_42a1018f_u_k1a064cb7();
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_17 = __f0;
v_18 = __f1;
r_21 = k_strata_kernel_transition_apply_delta_42a1018f_u_k1a064cb7();
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_19 = __f0;
r_21 = k_strata_kernel_transition_apply_delta_42a1018f_u_k1a064cb7();
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_20 = __f0;
r_21 = k_strata_kernel_transition_apply_delta_42a1018f_u_k1a064cb7();
}
_ => {
__nm_trap();
}
}
}
r_23 = r_21;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_22 = __f0.clone();
r_23 = t_1;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_23;
t_3 = (t_3).wrapping_add(1u64);
}
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_24 = k_strata_kernel_transition_apply_delta_42a1018f_u_k140b2194();
t_25 = k_strata_kernel_transition_apply_delta_42a1018f_u_k9e9032eb();
t_26 = k_strata_kernel_intent_DomainError_new_996df661_u(t_24, t_25);
r_36 = Tstrata_types_Result_11ae3666 { v: Arc::new(__nm_Tstrata_types_Result_11ae3666::C1(t_26)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_27 = __f0;
t_28 = Tstrata_types_StateRevision { f_0: 0u64 };
t_29 = k_strata_kernel_schema_TenantSchema_genesi_b4ea7512(0u8);
t_30 = k_std_map_empty_de116854();
t_31 = k_std_map_empty_9d4dbf2a();
t_32 = k_strata_kernel_transition_apply_delta_42a1018f_u_keb7723b8();
t_33 = k_strata_kernel_transition_apply_delta_42a1018f_u_k6ca42e65();
t_34 = k_strata_kernel_transition_apply_delta_42a1018f_u_kd912b4ac();
t_35 = Tstrata_types_TenantState { f_0: a1.f_0, f_1: v_27, f_2: t_28, f_3: 1u64, f_4: 0u64, f_5: t_29, f_6: t_30, f_7: t_31, f_8: t_32, f_9: t_33, f_10: t_34 };
r_36 = Tstrata_types_Result_11ae3666 { v: Arc::new(__nm_Tstrata_types_Result_11ae3666::C0(t_35)) };
}
_ => {
__nm_trap();
}
}
}
r_50 = r_36;
}
__nm_Tstd_Option_41bef1c5::C1(__f0) => {
v_37 = __f0.clone();
t_38 = k_strata_kernel_transition_apply_delta_42a1018f_u_kdd17bfeb();
t_39 = k_strata_kernel_transition_apply_delta_42a1018f_u_k493257a2();
t_40 = { (Arc::new(move |_a0: Tstrata_types_StateRevision| -> Arc<String> { k_strata_kernel_debug_types_StateRevision_b86e51a4(_a0) }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<String>>) };
t_41 = k_strata_kernel_debug_option_2ff81389_u(t_40, a1.f_1);
t_42 = __nm_cat(t_39, &*{t_41});
t_43 = k_strata_kernel_transition_apply_delta_42a1018f_u_kbe7d103d();
t_44 = { (Arc::new(move |_a0: Tstrata_types_StateRevision| -> Arc<String> { k_strata_kernel_debug_types_StateRevision_b86e51a4(_a0) }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<String>>) };
t_45 = k_strata_kernel_transition_apply_delta_42a1018f_u_kf3f0ff25();
t_46 = k_strata_kernel_debug_option_2ff81389_u(t_44, t_45);
t_47 = __nm_cat(t_43, &*{t_46});
t_48 = __nm_cat(t_42, &*{t_47});
t_49 = k_strata_kernel_intent_DomainError_new_996df661_u(t_38, t_48);
r_50 = Tstrata_types_Result_11ae3666 { v: Arc::new(__nm_Tstrata_types_Result_11ae3666::C1(t_49)) };
}
_ => {
__nm_trap();
}
}
}
r_94 = r_50;
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_51 = __f0;
{ let __nm_s = a1.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_41bef1c5::C0 => {
t_52 = k_strata_kernel_transition_apply_delta_42a1018f_u_kdd17bfeb();
t_53 = k_strata_kernel_transition_apply_delta_42a1018f_u_k493257a2();
t_54 = { (Arc::new(move |_a0: Tstrata_types_StateRevision| -> Arc<String> { k_strata_kernel_debug_types_StateRevision_b86e51a4(_a0) }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<String>>) };
t_55 = k_strata_kernel_debug_option_2ff81389_u(t_54, a1.f_1);
t_56 = __nm_cat(t_53, &*{t_55});
t_57 = k_strata_kernel_transition_apply_delta_42a1018f_u_kbe7d103d();
t_58 = { (Arc::new(move |_a0: Tstrata_types_StateRevision| -> Arc<String> { k_strata_kernel_debug_types_StateRevision_b86e51a4(_a0) }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<String>>) };
t_59 = Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C1(v_51.f_2)) };
t_60 = k_strata_kernel_debug_option_2ff81389_u(t_58, t_59);
t_61 = __nm_cat(t_57, &*{t_60});
t_62 = __nm_cat(t_56, &*{t_61});
t_63 = k_strata_kernel_intent_DomainError_new_996df661_u(t_52, t_62);
r_93 = Tstrata_types_Result_11ae3666 { v: Arc::new(__nm_Tstrata_types_Result_11ae3666::C1(t_63)) };
}
__nm_Tstd_Option_41bef1c5::C1(__f0) => {
v_64 = __f0.clone();
t_65 = k_strata_types_StateRevision_eq_1e628264_u(v_51.f_2.clone(), v_64);
if (t_65) != 0 {
t_66 = k_strata_types_TenantId_eq_dc38ce95_u(v_51.f_0.clone(), a1.f_0);
if (t_66) != 0 {
r_79 = Tstrata_types_Result_11ae3666 { v: Arc::new(__nm_Tstrata_types_Result_11ae3666::C0(v_51)) };
} else {
t_67 = k_strata_kernel_transition_apply_delta_42a1018f_u_kdd17bfeb();
t_68 = k_strata_kernel_transition_apply_delta_42a1018f_u_k493257a2();
t_69 = { (Arc::new(move |_a0: Tstrata_types_StateRevision| -> Arc<String> { k_strata_kernel_debug_types_StateRevision_b86e51a4(_a0) }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<String>>) };
t_70 = k_strata_kernel_debug_option_2ff81389_u(t_69, a1.f_1);
t_71 = __nm_cat(t_68, &*{t_70});
t_72 = k_strata_kernel_transition_apply_delta_42a1018f_u_kbe7d103d();
t_73 = { (Arc::new(move |_a0: Tstrata_types_StateRevision| -> Arc<String> { k_strata_kernel_debug_types_StateRevision_b86e51a4(_a0) }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<String>>) };
t_74 = Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C1(v_51.f_2)) };
t_75 = k_strata_kernel_debug_option_2ff81389_u(t_73, t_74);
t_76 = __nm_cat(t_72, &*{t_75});
t_77 = __nm_cat(t_71, &*{t_76});
t_78 = k_strata_kernel_intent_DomainError_new_996df661_u(t_67, t_77);
r_79 = Tstrata_types_Result_11ae3666 { v: Arc::new(__nm_Tstrata_types_Result_11ae3666::C1(t_78)) };
}
r_92 = r_79;
} else {
t_80 = k_strata_kernel_transition_apply_delta_42a1018f_u_kdd17bfeb();
t_81 = k_strata_kernel_transition_apply_delta_42a1018f_u_k493257a2();
t_82 = { (Arc::new(move |_a0: Tstrata_types_StateRevision| -> Arc<String> { k_strata_kernel_debug_types_StateRevision_b86e51a4(_a0) }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<String>>) };
t_83 = k_strata_kernel_debug_option_2ff81389_u(t_82, a1.f_1);
t_84 = __nm_cat(t_81, &*{t_83});
t_85 = k_strata_kernel_transition_apply_delta_42a1018f_u_kbe7d103d();
t_86 = { (Arc::new(move |_a0: Tstrata_types_StateRevision| -> Arc<String> { k_strata_kernel_debug_types_StateRevision_b86e51a4(_a0) }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<String>>) };
t_87 = Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C1(v_51.f_2)) };
t_88 = k_strata_kernel_debug_option_2ff81389_u(t_86, t_87);
t_89 = __nm_cat(t_85, &*{t_88});
t_90 = __nm_cat(t_84, &*{t_89});
t_91 = k_strata_kernel_intent_DomainError_new_996df661_u(t_80, t_90);
r_92 = Tstrata_types_Result_11ae3666 { v: Arc::new(__nm_Tstrata_types_Result_11ae3666::C1(t_91)) };
}
r_93 = r_92;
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
{ let __nm_s = r_94;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_95 = __f0;
t_96 = v_95;
t_98 = 0u64;
t_99 = (a1.f_5.len() as u64);
'l_L_100: loop {
__nm_tick("strata.kernel.transition.apply_delta");
if ((((t_98) >= (t_99)) as u8)) != 0 {
break 'l_L_100;
} else {
}
t_97 = a1.f_5[__nm_ix(t_98)].clone();
{ let __nm_s = t_97.clone();
match &*__nm_s.v {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_101 = __f0.clone();
r_143 = t_96;
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_102 = __f0.clone();
r_143 = Tstrata_types_TenantState { f_0: t_96.f_0, f_1: t_96.f_1, f_2: t_96.f_2, f_3: t_96.f_3, f_4: t_96.f_4, f_5: v_102, f_6: t_96.f_6, f_7: t_96.f_7, f_8: t_96.f_8, f_9: t_96.f_9, f_10: t_96.f_10 };
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_103 = __f0.clone();
v_104 = __f1.clone();
t_105 = k_std_set_size_906a4d9b(v_104.clone());
t_106 = Big::S(0i64);
t_107 = __nm_beq(t_105, t_106);
if (t_107) != 0 {
t_108 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
r_110 = k_std_map_remove_65b1cf9c_u(t_108, t_96.f_6, v_103);
} else {
t_109 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
r_110 = k_std_map_insert_ab8055dc_u(t_109, t_96.f_6, v_103, v_104);
}
r_143 = Tstrata_types_TenantState { f_0: t_96.f_0, f_1: t_96.f_1, f_2: t_96.f_2, f_3: t_96.f_3, f_4: t_96.f_4, f_5: t_96.f_5, f_6: r_110, f_7: t_96.f_7, f_8: t_96.f_8, f_9: t_96.f_9, f_10: t_96.f_10 };
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_111 = __f0.clone();
t_112 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_113 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_114 = k_std_map_get_c0f25c9a_u(t_113, t_96.f_7.clone(), v_111.f_1.clone());
{ let __nm_s = t_114;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_91f6afcc::C0 => {
r_116 = k_std_map_empty_cca1c725();
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_115 = __f0;
r_116 = v_115;
}
_ => {
__nm_trap();
}
}
}
x_117 = k_std_map_insert_7a9d6b06_u(t_112, r_116, v_111.f_0.clone(), v_111.clone());
t_118 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_119 = k_std_map_insert_f262bfb6_u(t_118, t_96.f_7, v_111.f_1, x_117);
r_143 = Tstrata_types_TenantState { f_0: t_96.f_0, f_1: t_96.f_1, f_2: t_96.f_2, f_3: t_96.f_3, f_4: t_96.f_4, f_5: t_96.f_5, f_6: t_96.f_6, f_7: t_119, f_8: t_96.f_8, f_9: t_96.f_9, f_10: t_96.f_10 };
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_120 = __f0.clone();
v_121 = __f1.clone();
t_122 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_123 = k_std_map_get_c0f25c9a_u(t_122, t_96.f_7.clone(), v_120.clone());
{ let __nm_s = t_123;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_91f6afcc::C0 => {
r_133 = t_96.f_7;
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_124 = __f0;
t_125 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
x_126 = k_std_map_remove_de2b604d_u(t_125, v_124, v_121);
t_127 = k_std_map_size_83c467e1(x_126.clone());
t_128 = Big::S(0i64);
t_129 = __nm_beq(t_127, t_128);
if (t_129) != 0 {
t_130 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_132 = k_std_map_remove_b207105e_u(t_130, t_96.f_7, v_120);
} else {
t_131 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_132 = k_std_map_insert_f262bfb6_u(t_131, t_96.f_7, v_120, x_126);
}
r_133 = r_132;
}
_ => {
__nm_trap();
}
}
}
r_143 = Tstrata_types_TenantState { f_0: t_96.f_0, f_1: t_96.f_1, f_2: t_96.f_2, f_3: t_96.f_3, f_4: t_96.f_4, f_5: t_96.f_5, f_6: t_96.f_6, f_7: r_133, f_8: t_96.f_8, f_9: t_96.f_9, f_10: t_96.f_10 };
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_134 = __f0.clone();
r_143 = k_strata_kernel_settings_apply_op_718af6f7_u(t_96, t_97);
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_135 = __f0.clone();
v_136 = __f1.clone();
v_137 = __f2.clone();
r_143 = k_strata_kernel_settings_apply_op_718af6f7_u(t_96, t_97);
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_138 = __f0.clone();
v_139 = __f1.clone();
r_143 = k_strata_kernel_settings_apply_op_718af6f7_u(t_96, t_97);
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_140 = __f0.clone();
r_143 = k_strata_kernel_ledger_apply_6e91e61b_u(t_96, v_140);
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_141 = __f0.clone();
t_142 = t_96.f_5.f_0.clone();
r_143 = k_strata_kernel_summary_apply_7b783b12_u(t_96, v_141, t_142);
}
_ => {
__nm_trap();
}
}
}
t_96 = r_143;
t_98 = (t_98).wrapping_add(1u64);
}
x_144 = t_96;
t_145 = Tstrata_types_TenantState { f_0: x_144.f_0, f_1: x_144.f_1, f_2: a1.f_2, f_3: a1.f_3, f_4: a1.f_4, f_5: x_144.f_5, f_6: x_144.f_6, f_7: x_144.f_7, f_8: x_144.f_8, f_9: x_144.f_9, f_10: x_144.f_10 };
r_147 = Tstrata_types_Result_11ae3666 { v: Arc::new(__nm_Tstrata_types_Result_11ae3666::C0(t_145)) };
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_146 = __f0;
r_147 = Tstrata_types_Result_11ae3666 { v: Arc::new(__nm_Tstrata_types_Result_11ae3666::C1(v_146)) };
}
_ => {
__nm_trap();
}
}
}
return r_147;
}

fn k_strata_kernel_transition_apply_delta_42a1018f_u_k140b2194__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_transition_apply_delta_42a1018f_u_k140b2194() -> Tstrata_types_ErrorKind { __nm_konst(16593449035331879613u64, "k_strata_kernel_transition_apply_delta_42a1018f_u_k140b2194", k_strata_kernel_transition_apply_delta_42a1018f_u_k140b2194__nm_init) }

fn k_strata_kernel_transition_apply_delta_42a1018f_u_k1a064cb7__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_transition_apply_delta_42a1018f_u_k1a064cb7() -> Tstd_Option_ac72a09a { __nm_konst(7613917398571353631u64, "k_strata_kernel_transition_apply_delta_42a1018f_u_k1a064cb7", k_strata_kernel_transition_apply_delta_42a1018f_u_k1a064cb7__nm_init) }

fn k_strata_kernel_transition_apply_delta_42a1018f_u_k493257a2__nm_init() -> Arc<String> {
return Arc::new(String::from("delta is based on "));
}

pub fn k_strata_kernel_transition_apply_delta_42a1018f_u_k493257a2() -> Arc<String> { __nm_konst(12691501866866834390u64, "k_strata_kernel_transition_apply_delta_42a1018f_u_k493257a2", k_strata_kernel_transition_apply_delta_42a1018f_u_k493257a2__nm_init) }

fn k_strata_kernel_transition_apply_delta_42a1018f_u_k6ca42e65__nm_init() -> Tstd_Option_7f437f1b {
return Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) };
}

pub fn k_strata_kernel_transition_apply_delta_42a1018f_u_k6ca42e65() -> Tstd_Option_7f437f1b { __nm_konst(2450592881293856438u64, "k_strata_kernel_transition_apply_delta_42a1018f_u_k6ca42e65", k_strata_kernel_transition_apply_delta_42a1018f_u_k6ca42e65__nm_init) }

fn k_strata_kernel_transition_apply_delta_42a1018f_u_k9e9032eb__nm_init() -> Arc<String> {
return Arc::new(String::from("delta creates no tenant"));
}

pub fn k_strata_kernel_transition_apply_delta_42a1018f_u_k9e9032eb() -> Arc<String> { __nm_konst(3052637633963303955u64, "k_strata_kernel_transition_apply_delta_42a1018f_u_k9e9032eb", k_strata_kernel_transition_apply_delta_42a1018f_u_k9e9032eb__nm_init) }

fn k_strata_kernel_transition_apply_delta_42a1018f_u_kbe7d103d__nm_init() -> Arc<String> {
return Arc::new(String::from(", state is at "));
}

pub fn k_strata_kernel_transition_apply_delta_42a1018f_u_kbe7d103d() -> Arc<String> { __nm_konst(15192959861722448994u64, "k_strata_kernel_transition_apply_delta_42a1018f_u_kbe7d103d", k_strata_kernel_transition_apply_delta_42a1018f_u_kbe7d103d__nm_init) }

fn k_strata_kernel_transition_apply_delta_42a1018f_u_kd912b4ac__nm_init() -> Tstd_Option_ac97cff9 {
return Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) };
}

pub fn k_strata_kernel_transition_apply_delta_42a1018f_u_kd912b4ac() -> Tstd_Option_ac97cff9 { __nm_konst(13780258259358972639u64, "k_strata_kernel_transition_apply_delta_42a1018f_u_kd912b4ac", k_strata_kernel_transition_apply_delta_42a1018f_u_kd912b4ac__nm_init) }

fn k_strata_kernel_transition_apply_delta_42a1018f_u_kdd17bfeb__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C16) };
}

pub fn k_strata_kernel_transition_apply_delta_42a1018f_u_kdd17bfeb() -> Tstrata_types_ErrorKind { __nm_konst(5721876370872786211u64, "k_strata_kernel_transition_apply_delta_42a1018f_u_kdd17bfeb", k_strata_kernel_transition_apply_delta_42a1018f_u_kdd17bfeb__nm_init) }

fn k_strata_kernel_transition_apply_delta_42a1018f_u_keb7723b8__nm_init() -> Tstd_Option_f1560149 {
return Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) };
}

pub fn k_strata_kernel_transition_apply_delta_42a1018f_u_keb7723b8() -> Tstd_Option_f1560149 { __nm_konst(9816571345307890931u64, "k_strata_kernel_transition_apply_delta_42a1018f_u_keb7723b8", k_strata_kernel_transition_apply_delta_42a1018f_u_keb7723b8__nm_init) }

fn k_strata_kernel_transition_apply_delta_42a1018f_u_kf3f0ff25__nm_init() -> Tstd_Option_41bef1c5 {
return Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C0) };
}

pub fn k_strata_kernel_transition_apply_delta_42a1018f_u_kf3f0ff25() -> Tstd_Option_41bef1c5 { __nm_konst(4390256039506845755u64, "k_strata_kernel_transition_apply_delta_42a1018f_u_kf3f0ff25", k_strata_kernel_transition_apply_delta_42a1018f_u_kf3f0ff25__nm_init) }

pub fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_types_RoleId, mut a3: Tstrata_types_ObjectTypeId, mut a4: Tstrata_types_Expr) -> Tstd_Tuple2_a1f209cb {
let mut t_0: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_1: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_2: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_3: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_4: u8 = 0u8;
let mut t_5: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_7: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut t_10: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_14: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_15: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_16: u8 = 0u8;
let mut t_17: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut t_20: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_26: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_27: u8 = 0u8;
let mut t_28: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_34: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_35: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_36: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut v_37: Tstd_Map_b34b1416 = Tstd_Map_b34b1416::__nm_zero();
let mut t_38: Arc<Vec<Tstd_Tuple2_01560dd5>> = Arc::new(Vec::new());
let mut t_39: u8 = 0u8;
let mut t_40: Tstd_Tuple2_01560dd5 = Tstd_Tuple2_01560dd5::__nm_zero();
let mut t_41: u64 = 0u64;
let mut t_42: u64 = 0u64;
let mut t_44: Tstrata_types_HoldTarget = Tstrata_types_HoldTarget::__nm_zero();
let mut v_45: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_46: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_47: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_48: u8 = 0u8;
let mut r_49: u8 = 0u8;
let mut t_50: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_56: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_57: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_58: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_59: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_60: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_61: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_62: u8 = 0u8;
let mut t_63: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_64: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut t_65: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut v_66: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_67: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_68: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_69: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut t_70: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut v_71: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_72: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_73: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut r_74: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_75: Tstrata_types_ScopedRole = Tstrata_types_ScopedRole::__nm_zero();
let mut t_76: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_77: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut x_78: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_79: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_80: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut t_81: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut v_82: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_83: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_84: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut r_85: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_86: Tstrata_types_ScopedRole = Tstrata_types_ScopedRole::__nm_zero();
let mut t_87: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_88: Big = Big::default();
let mut t_89: Big = Big::default();
let mut t_90: u8 = 0u8;
let mut t_91: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_92: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_93: u8 = 0u8;
let mut t_94: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_95: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_96: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_97: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_98: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_99: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_100: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_101: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut t_102: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Big = Big::default();
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Arc<String> = Arc::new(String::new());
let mut t_109: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_110: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_111: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_112: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_113: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_114: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_115: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut t_116: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_119: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_120: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_121: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_122: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_123: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_124: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_125: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_126: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_127: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_128: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_129: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_130: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
t_0 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k506ad971();
t_1 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k2b33d771();
t_2 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k117ac709();
t_3 = k_strata_kernel_transition_Draft_require_932cbb15_u(a0, t_0, t_1, t_2);
{ let __nm_s = t_3.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_4 = __f0;
t_5 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_6 = t_3.f_1.f_0.clone();
t_7 = t_6.f_5.f_2;
t_8 = k_std_map_has_17017063_u(t_5, t_7, a2.clone());
t_9 = ((t_8) ^ (1u8));
if (t_9) != 0 {
t_10 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k1dc74afd();
t_11 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k4aa33118();
t_12 = __nm_cat(t_11, &*{a2.f_0});
t_13 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_10, t_12);
t_14 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_13)) };
r_127 = Tstd_Tuple2_a1f209cb { f_0: t_14, f_1: t_3.f_1 };
} else {
t_15 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_16 = k_strata_types_RoleId_eq_72a603d0_u(a2.clone(), t_15);
t_17 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_18 = k_strata_types_RoleId_eq_72a603d0_u(a2.clone(), t_17);
t_19 = ((t_16) | (t_18));
if (t_19) != 0 {
t_20 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kaf95af70();
t_21 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k5d48dc67();
t_22 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k646664be();
t_23 = __nm_cat(a2.f_0, &*{t_22});
t_24 = __nm_cat(t_21, &*{t_23});
t_25 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_20, t_24);
t_26 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_25)) };
r_126 = Tstd_Tuple2_a1f209cb { f_0: t_26, f_1: t_3.f_1 };
} else {
t_27 = k_strata_kernel_products_is_staging_role_7ec0bfc5(a2.f_0.clone());
if (t_27) != 0 {
t_28 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kaf95af70();
t_29 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k5d48dc67();
t_30 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kecd13dde();
t_31 = __nm_cat(a2.f_0, &*{t_30});
t_32 = __nm_cat(t_29, &*{t_31});
t_33 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_28, t_32);
t_34 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_33)) };
r_125 = Tstd_Tuple2_a1f209cb { f_0: t_34, f_1: t_3.f_1 };
} else {
t_35 = t_3.f_1.f_0.clone();
t_36 = t_35.f_5.f_22;
{ let __nm_s = t_36;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ad3387a8::C0 => {
r_49 = 0u8;
}
__nm_Tstd_Option_ad3387a8::C1(__f0) => {
v_37 = __f0;
t_38 = k_std_map_entries_2fe3e1f8(v_37);
t_39 = 0u8;
t_41 = 0u64;
t_42 = (t_38.len() as u64);
'l_L_43: loop {
__nm_tick("strata.kernel.transition.assign_scoped_role");
if ((((t_41) >= (t_42)) as u8)) != 0 {
break 'l_L_43;
} else {
}
t_40 = t_38[__nm_ix(t_41)].clone();
t_44 = t_40.f_1.f_2;
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_HoldTarget::C0(__f0) => {
v_45 = __f0;
r_48 = 0u8;
}
__nm_Tstrata_types_HoldTarget::C1(__f0) => {
v_46 = __f0;
r_48 = k_strata_types_RoleId_eq_72a603d0_u(v_46, a2.clone());
}
__nm_Tstrata_types_HoldTarget::C2(__f0) => {
v_47 = __f0;
r_48 = 0u8;
}
_ => {
__nm_trap();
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
t_50 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kaf95af70();
t_51 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k5d48dc67();
t_52 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_k3c697d21();
t_53 = __nm_cat(a2.f_0, &*{t_52});
t_54 = __nm_cat(t_51, &*{t_53});
t_55 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_50, t_54);
t_56 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_55)) };
r_124 = Tstd_Tuple2_a1f209cb { f_0: t_56, f_1: t_3.f_1 };
} else {
t_57 = t_3.f_1.f_0.clone();
t_58 = k_strata_kernel_scoped_predicate_problem_cb79191d_u(t_57.f_5, a3.clone(), a4.clone());
{ let __nm_s = t_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_01f6520e::C0 => {
t_59 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_ke6707148();
t_60 = { let mut __t = t_59; let __v = a2.clone(); __nm_push("strata.kernel.transition.assign_scoped_role", &mut __t, __v); __t };
t_61 = k_strata_kernel_transition_require_conferr_c2af8fb6_u(t_3.f_1, t_60);
{ let __nm_s = t_61.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_62 = __f0;
t_63 = t_61.f_1.f_0.clone();
t_64 = k_strata_kernel_scoped_without_one_97ca4600_u(t_63.f_5, a1.clone(), a2.clone(), a3.clone());
{ let __nm_s = t_64;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7beab53f::C0 => {
t_65 = t_61.f_1.f_0.clone();
r_67 = t_65.f_5;
}
__nm_Tstd_Option_7beab53f::C1(__f0) => {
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
t_70 = t_61.f_1.f_0.clone();
r_72 = t_70.f_5;
}
__nm_Tstd_Option_7beab53f::C1(__f0) => {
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
t_81 = t_61.f_1.f_0.clone();
r_83 = t_81.f_5;
}
__nm_Tstd_Option_7beab53f::C1(__f0) => {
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
t_91 = t_61.f_1.f_0.clone();
t_92 = k_strata_kernel_transition_require_duties__361bdafa_u(t_61.f_1.clone(), t_91.f_6, x_78.clone());
{ let __nm_s = t_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_93 = __f0;
t_94 = k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kee723760();
t_95 = t_61.f_1.f_3.clone();
t_96 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(x_78)) };
t_97 = { let mut __t = t_95; let __v = t_96; __nm_push("strata.kernel.transition.assign_scoped_role", &mut __t, __v); __t };
t_98 = Tstrata_kernel_transition_Draft { f_3: t_97, ..t_61.f_1 };
r_101 = Tstd_Tuple2_a1f209cb { f_0: t_94, f_1: t_98 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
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
}
r_126 = r_125;
}
r_127 = r_126;
}
r_130 = r_127;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_128 = __f0;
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
let mut t_0: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_1: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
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
let mut t_0: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
t_0 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C2) };
return Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_0)) };
}

pub fn k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kee723760() -> Tstrata_types_Result_a3dd50c8 { __nm_konst(2222164576664027698u64, "k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kee723760", k_strata_kernel_transition_assign_scoped_r_01e2e0f2_u_kee723760__nm_init) }

pub fn k_strata_kernel_transition_change_member_0a3a873d_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_types_RoleId, mut a3: u8) -> Tstd_Tuple2_a1f209cb {
let mut t_0: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_1: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_2: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_3: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_4: u8 = 0u8;
let mut t_5: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_7: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut t_10: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_14: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_15: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_16: u8 = 0u8;
let mut t_17: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_20: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut t_23: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_29: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_30: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_32: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_33: u8 = 0u8;
let mut t_34: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_35: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_36: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_37: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
let mut v_38: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_39: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_40: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_41: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_42: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_43: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
let mut v_44: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_45: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_46: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut x_47: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_48: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_49: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_50: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_51: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_52: Tstd_Tuple2_ed9b306f = Tstd_Tuple2_ed9b306f::__nm_zero();
let mut t_53: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_54: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_55: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut r_56: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut x_57: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut t_58: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_59: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_60: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_61: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_62: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_63: u8 = 0u8;
let mut t_64: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_65: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_66: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut v_67: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_68: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_69: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_70: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_71: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut r_72: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_73: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_74: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_75: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_76: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_77: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_78: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_79: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_80: Big = Big::default();
let mut t_81: Big = Big::default();
let mut t_82: u8 = 0u8;
let mut t_83: Big = Big::default();
let mut t_84: Big = Big::default();
let mut t_85: u8 = 0u8;
let mut t_86: u8 = 0u8;
let mut t_87: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_88: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut r_89: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_90: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_91: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_92: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_93: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut t_94: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_95: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_96: u8 = 0u8;
let mut t_97: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_98: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_99: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut v_100: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_101: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_102: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_103: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_104: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut r_105: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_106: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_107: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_108: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_109: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_110: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_111: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_112: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_113: Big = Big::default();
let mut t_114: Big = Big::default();
let mut t_115: u8 = 0u8;
let mut t_116: Big = Big::default();
let mut t_117: Big = Big::default();
let mut t_118: u8 = 0u8;
let mut t_119: u8 = 0u8;
let mut t_120: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_121: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut r_122: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_123: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_124: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_125: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_126: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_127: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_128: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_129: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_130: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_131: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_132: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_133: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_134: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_135: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_136: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
t_0 = k_strata_kernel_transition_change_member_0a3a873d_u_ka9b2a243();
t_1 = k_strata_kernel_transition_change_member_0a3a873d_u_keb510cf4();
t_2 = k_strata_kernel_transition_change_member_0a3a873d_u_k96cb8736();
t_3 = k_strata_kernel_transition_Draft_require_932cbb15_u(a0, t_0, t_1, t_2);
{ let __nm_s = t_3.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_4 = __f0;
t_5 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_6 = t_3.f_1.f_0.clone();
t_7 = t_6.f_5.f_2;
t_8 = k_std_map_has_17017063_u(t_5, t_7, a2.clone());
t_9 = ((t_8) ^ (1u8));
if (t_9) != 0 {
t_10 = k_strata_kernel_transition_change_member_0a3a873d_u_kb1061ab6();
t_11 = k_strata_kernel_transition_change_member_0a3a873d_u_k5c380645();
t_12 = __nm_cat(t_11, &*{a2.f_0});
t_13 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_10, t_12);
t_14 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_13)) };
r_133 = Tstd_Tuple2_a1f209cb { f_0: t_14, f_1: t_3.f_1 };
} else {
t_15 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_16 = k_strata_types_RoleId_eq_72a603d0_u(a2.clone(), t_15);
if (t_16) != 0 {
t_17 = k_strata_kernel_transition_change_member_0a3a873d_u_k0d666d73();
t_18 = k_strata_kernel_transition_change_member_0a3a873d_u_k92eec689();
t_19 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_17, t_18);
t_20 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_19)) };
r_132 = Tstd_Tuple2_a1f209cb { f_0: t_20, f_1: t_3.f_1 };
} else {
t_21 = k_strata_kernel_products_is_staging_role_7ec0bfc5(a2.f_0.clone());
t_22 = ((a3) & (t_21));
if (t_22) != 0 {
t_23 = k_strata_kernel_transition_change_member_0a3a873d_u_k0d666d73();
t_24 = k_strata_kernel_transition_change_member_0a3a873d_u_k8bcc3b94();
t_25 = k_strata_kernel_transition_change_member_0a3a873d_u_k5a1e2deb();
t_26 = __nm_cat(a2.f_0, &*{t_25});
t_27 = __nm_cat(t_24, &*{t_26});
t_28 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_23, t_27);
t_29 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_28)) };
r_131 = Tstd_Tuple2_a1f209cb { f_0: t_29, f_1: t_3.f_1 };
} else {
t_30 = k_strata_kernel_transition_change_member_0a3a873d_u_k7d9639dd();
t_31 = { let mut __t = t_30; let __v = a2.clone(); __nm_push("strata.kernel.transition.change_member", &mut __t, __v); __t };
t_32 = k_strata_kernel_transition_require_conferr_c2af8fb6_u(t_3.f_1, t_31);
{ let __nm_s = t_32.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_33 = __f0;
if (a3) != 0 {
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
t_51 = t_32.f_1.f_0.clone();
t_52 = k_strata_kernel_scoped_without_4e02bb34_u(t_51.f_5, a1.clone(), a2);
if (t_52.f_1) != 0 {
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
t_61 = t_32.f_1.f_0.clone();
t_62 = k_strata_kernel_transition_require_duties__361bdafa_u(t_32.f_1.clone(), x_50, t_61.f_5);
{ let __nm_s = t_62;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_63 = __f0;
t_64 = k_strata_kernel_transition_change_member_0a3a873d_u_k09620fd9();
{ let __nm_s = x_57;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7beab53f::C0 => {
t_65 = t_32.f_1.f_3.clone();
t_66 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C2(a1.clone(), x_47.clone())) };
r_72 = { let mut __t = t_65; let __v = t_66; __nm_push("strata.kernel.transition.change_member", &mut __t, __v); __t };
}
__nm_Tstd_Option_7beab53f::C1(__f0) => {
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
t_94 = t_32.f_1.f_0.clone();
t_95 = k_strata_kernel_transition_require_an_owne_0cfe2d36_u(t_32.f_1.clone(), x_50, t_94.f_5);
{ let __nm_s = t_95;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_96 = __f0;
t_97 = k_strata_kernel_transition_change_member_0a3a873d_u_k09620fd9();
{ let __nm_s = x_57;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7beab53f::C0 => {
t_98 = t_32.f_1.f_3.clone();
t_99 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C2(a1.clone(), x_47.clone())) };
r_105 = { let mut __t = t_98; let __v = t_99; __nm_push("strata.kernel.transition.change_member", &mut __t, __v); __t };
}
__nm_Tstd_Option_7beab53f::C1(__f0) => {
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
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_128 = __f0;
t_129 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_128)) };
r_130 = Tstd_Tuple2_a1f209cb { f_0: t_129, f_1: t_32.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_131 = r_130;
}
r_132 = r_131;
}
r_133 = r_132;
}
r_136 = r_133;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_134 = __f0;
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
let mut t_0: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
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
let mut t_0: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_1: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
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

pub fn k_strata_kernel_transition_change_schema_546d09e2_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_kernel_rules_Lookup, mut a2: Arc<Vec<Tstrata_types_SchemaChange>>, mut a3: Tstd_Option_5fb31810, mut a4: Tstrata_types_ExistingData, mut a5: Tstrata_kernel_evolution_PinBook) -> Tstd_Tuple3_181949d9 {
let mut t_0: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_1: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_2: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_3: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_4: u8 = 0u8;
let mut t_5: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut x_6: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_7: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_8: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_9: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Big = Big::default();
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Big = Big::default();
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut r_21: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_22: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_23: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_26: u8 = 0u8;
let mut t_27: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_30: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_31: Big = Big::default();
let mut t_32: i64 = 0i64;
let mut t_33: Big = Big::default();
let mut t_34: i64 = 0i64;
let mut t_35: u8 = 0u8;
let mut t_36: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_37: Big = Big::default();
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Big = Big::default();
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_45: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_46: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_47: u8 = 0u8;
let mut t_48: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_49: u8 = 0u8;
let mut t_50: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_51: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_52: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_53: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut x_54: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_55: u8 = 0u8;
let mut t_56: Big = Big::default();
let mut t_57: Big = Big::default();
let mut t_58: u8 = 0u8;
let mut t_59: u8 = 0u8;
let mut t_60: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_61: Tstd_Tuple3_4d7ab815 = Tstd_Tuple3_4d7ab815::__nm_zero();
let mut t_62: Tstrata_types_Result_5b590681 = Tstrata_types_Result_5b590681::__nm_zero();
let mut t_63: Tstrata_types_Result_5b590681 = Tstrata_types_Result_5b590681::__nm_zero();
let mut t_64: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_65: u64 = 0u64;
let mut t_66: u64 = 0u64;
let mut v_68: Tstd_Tuple3_4d7ab815 = Tstd_Tuple3_4d7ab815::__nm_zero();
let mut t_69: Tstrata_kernel_dependencies_ChangeClass = Tstrata_kernel_dependencies_ChangeClass::__nm_zero();
let mut t_70: Tstrata_kernel_dependencies_ChangeClass = Tstrata_kernel_dependencies_ChangeClass::__nm_zero();
let mut t_71: u8 = 0u8;
let mut v_72: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_73: Arc<String> = Arc::new(String::new());
let mut v_74: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_75: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_76: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_77: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_78: Arc<String> = Arc::new(String::new());
let mut v_79: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_80: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_81: u8 = 0u8;
let mut v_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_83: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_84: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_85: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_86: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_87: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_88: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_89: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_90: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_91: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_92: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_93: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_94: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_95: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_96: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_97: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_98: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_99: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_100: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_101: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_102: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_103: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_104: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_105: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_106: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_107: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_108: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_109: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_110: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_111: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_112: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_113: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_114: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_115: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_116: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_117: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_118: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_119: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_120: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_121: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_122: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_123: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_124: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_125: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_126: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_127: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_128: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_129: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_130: u8 = 0u8;
let mut v_131: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_132: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_133: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_134: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_135: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_136: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_137: Arc<String> = Arc::new(String::new());
let mut v_138: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_139: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_140: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_141: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_142: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_143: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_144: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_145: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_146: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_147: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_148: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_149: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_150: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_151: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_152: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_153: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_154: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_155: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_156: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_157: Arc<String> = Arc::new(String::new());
let mut v_158: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_159: Arc<String> = Arc::new(String::new());
let mut v_160: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_161: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_162: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_163: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_164: u8 = 0u8;
let mut t_165: u8 = 0u8;
let mut t_168: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>);
let mut t_169: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_170: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_171: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_173: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>>);
let mut t_174: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_175: u64 = 0u64;
let mut t_176: u64 = 0u64;
let mut t_178: Big = Big::default();
let mut t_179: Big = Big::default();
let mut t_180: u8 = 0u8;
let mut t_181: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_182: Arc<String> = Arc::new(String::new());
let mut v_183: Arc<String> = Arc::new(String::new());
let mut r_184: Arc<String> = Arc::new(String::new());
let mut t_185: Arc<String> = Arc::new(String::new());
let mut t_188: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>);
let mut t_189: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_190: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_191: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_193: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>>);
let mut t_194: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_195: u64 = 0u64;
let mut t_196: u64 = 0u64;
let mut t_198: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_199: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_200: Arc<String> = Arc::new(String::new());
let mut t_201: u64 = 0u64;
let mut t_202: u64 = 0u64;
let mut v_204: Arc<String> = Arc::new(String::new());
let mut t_205: Arc<String> = Arc::new(String::new());
let mut t_206: Arc<String> = Arc::new(String::new());
let mut t_207: Arc<String> = Arc::new(String::new());
let mut r_208: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_209: Arc<String> = Arc::new(String::new());
let mut r_210: Arc<String> = Arc::new(String::new());
let mut t_211: Arc<String> = Arc::new(String::new());
let mut t_212: Arc<String> = Arc::new(String::new());
let mut t_213: Arc<String> = Arc::new(String::new());
let mut t_214: Arc<String> = Arc::new(String::new());
let mut r_215: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_216: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_217: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_218: Arc<String> = Arc::new(String::new());
let mut v_219: Arc<String> = Arc::new(String::new());
let mut r_220: u8 = 0u8;
let mut t_221: Tstd_Tuple3_4d7ab815 = Tstd_Tuple3_4d7ab815::__nm_zero();
let mut v_222: Arc<String> = Arc::new(String::new());
let mut t_223: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_224: Arc<String> = Arc::new(String::new());
let mut t_225: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_226: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_227: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_228: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_229: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_230: Tstrata_types_Result_5b590681 = Tstrata_types_Result_5b590681::__nm_zero();
let mut r_231: Tstrata_types_Result_5b590681 = Tstrata_types_Result_5b590681::__nm_zero();
let mut v_232: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_233: Tstrata_types_Result_5b590681 = Tstrata_types_Result_5b590681::__nm_zero();
let mut t_234: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_235: Tstd_Tuple3_4d7ab815 = Tstd_Tuple3_4d7ab815::__nm_zero();
let mut r_236: Tstrata_types_Result_5b590681 = Tstrata_types_Result_5b590681::__nm_zero();
let mut x_237: Tstrata_types_Result_5b590681 = Tstrata_types_Result_5b590681::__nm_zero();
let mut v_238: Tstd_Tuple3_4d7ab815 = Tstd_Tuple3_4d7ab815::__nm_zero();
let mut t_239: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_240: Tstrata_types_Result_7bb33e90 = Tstrata_types_Result_7bb33e90::__nm_zero();
let mut v_241: Tstrata_kernel_transition_Migration = Tstrata_kernel_transition_Migration::__nm_zero();
let mut t_242: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_243: Arc<Vec<Tstrata_kernel_dependencies_Assessment>> = Arc::new(Vec::new());
let mut t_244: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_245: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_246: u64 = 0u64;
let mut t_247: u64 = 0u64;
let mut t_249: Arc<String> = Arc::new(String::new());
let mut t_250: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_252: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>>);
let mut t_253: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_254: u64 = 0u64;
let mut t_255: u64 = 0u64;
let mut t_257: Big = Big::default();
let mut t_258: Big = Big::default();
let mut t_259: u8 = 0u8;
let mut t_260: Arc<String> = Arc::new(String::new());
let mut t_261: Arc<String> = Arc::new(String::new());
let mut t_262: Arc<String> = Arc::new(String::new());
let mut t_263: Arc<String> = Arc::new(String::new());
let mut t_264: Arc<String> = Arc::new(String::new());
let mut t_265: Arc<String> = Arc::new(String::new());
let mut t_266: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_268: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>>);
let mut t_269: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_270: u64 = 0u64;
let mut t_271: u64 = 0u64;
let mut t_273: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_274: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_275: Arc<String> = Arc::new(String::new());
let mut t_276: u64 = 0u64;
let mut t_277: u64 = 0u64;
let mut v_279: Arc<String> = Arc::new(String::new());
let mut t_280: Arc<String> = Arc::new(String::new());
let mut t_281: Arc<String> = Arc::new(String::new());
let mut t_282: Arc<String> = Arc::new(String::new());
let mut r_283: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_284: Arc<String> = Arc::new(String::new());
let mut r_285: Arc<String> = Arc::new(String::new());
let mut t_286: Arc<String> = Arc::new(String::new());
let mut t_287: Arc<String> = Arc::new(String::new());
let mut t_288: Arc<String> = Arc::new(String::new());
let mut r_289: Arc<String> = Arc::new(String::new());
let mut t_290: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_291: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_292: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_293: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_294: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_295: u64 = 0u64;
let mut t_296: u64 = 0u64;
let mut t_298: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_299: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_300: u64 = 0u64;
let mut t_301: u64 = 0u64;
let mut t_303: Arc<String> = Arc::new(String::new());
let mut t_304: Arc<String> = Arc::new(String::new());
let mut t_305: Arc<String> = Arc::new(String::new());
let mut t_306: Arc<String> = Arc::new(String::new());
let mut t_307: Arc<String> = Arc::new(String::new());
let mut t_308: Arc<String> = Arc::new(String::new());
let mut t_309: Arc<String> = Arc::new(String::new());
let mut t_310: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_311: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_312: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_313: Big = Big::default();
let mut x_314: Big = Big::default();
let mut x_315: Big = Big::default();
let mut t_316: i64 = 0i64;
let mut t_317: i64 = 0i64;
let mut t_318: u8 = 0u8;
let mut r_319: Big = Big::default();
let mut t_320: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_321: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_322: Tstd_Tuple2_676a67dc = Tstd_Tuple2_676a67dc::__nm_zero();
let mut t_323: Tstd_Tuple2_676a67dc = Tstd_Tuple2_676a67dc::__nm_zero();
let mut t_324: Big = Big::default();
let mut t_325: u64 = 0u64;
let mut t_326: u64 = 0u64;
let mut t_328: Big = Big::default();
let mut t_329: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_330: Tstrata_kernel_dependencies_ChangeClass = Tstrata_kernel_dependencies_ChangeClass::__nm_zero();
let mut t_331: u8 = 0u8;
let mut t_332: Big = Big::default();
let mut t_333: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_334: Big = Big::default();
let mut t_335: Big = Big::default();
let mut t_336: u8 = 0u8;
let mut t_337: u8 = 0u8;
let mut t_338: u8 = 0u8;
let mut t_339: Big = Big::default();
let mut t_340: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_341: Big = Big::default();
let mut t_342: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_343: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_344: Tstrata_kernel_evolution_Verdict = Tstrata_kernel_evolution_Verdict::__nm_zero();
let mut t_345: Big = Big::default();
let mut t_346: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_347: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_348: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_349: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_350: u64 = 0u64;
let mut t_351: u64 = 0u64;
let mut t_353: Arc<String> = Arc::new(String::new());
let mut t_354: Big = Big::default();
let mut t_355: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_356: Arc<String> = Arc::new(String::new());
let mut t_357: Arc<String> = Arc::new(String::new());
let mut t_358: Arc<String> = Arc::new(String::new());
let mut t_359: Arc<String> = Arc::new(String::new());
let mut t_360: Arc<String> = Arc::new(String::new());
let mut t_361: Arc<String> = Arc::new(String::new());
let mut t_362: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_363: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_364: Arc<String> = Arc::new(String::new());
let mut t_365: Big = Big::default();
let mut t_366: Big = Big::default();
let mut t_367: u8 = 0u8;
let mut t_368: u8 = 0u8;
let mut t_369: Big = Big::default();
let mut t_370: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_371: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_372: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_373: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_374: u64 = 0u64;
let mut t_375: u64 = 0u64;
let mut t_377: Arc<String> = Arc::new(String::new());
let mut t_378: Big = Big::default();
let mut t_379: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_380: Arc<String> = Arc::new(String::new());
let mut t_381: Arc<String> = Arc::new(String::new());
let mut t_382: Arc<String> = Arc::new(String::new());
let mut t_383: Arc<String> = Arc::new(String::new());
let mut t_384: Arc<String> = Arc::new(String::new());
let mut t_385: Arc<String> = Arc::new(String::new());
let mut t_386: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_387: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_388: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_389: Big = Big::default();
let mut t_390: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_391: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_392: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_393: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_394: u64 = 0u64;
let mut t_395: u64 = 0u64;
let mut t_397: Arc<String> = Arc::new(String::new());
let mut t_398: Big = Big::default();
let mut t_399: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_400: Arc<String> = Arc::new(String::new());
let mut t_401: Arc<String> = Arc::new(String::new());
let mut t_402: Arc<String> = Arc::new(String::new());
let mut t_403: Arc<String> = Arc::new(String::new());
let mut t_404: Arc<String> = Arc::new(String::new());
let mut t_405: Arc<String> = Arc::new(String::new());
let mut t_406: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_407: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_408: Big = Big::default();
let mut t_409: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_410: Arc<String> = Arc::new(String::new());
let mut t_411: Big = Big::default();
let mut t_412: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_413: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_415: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<String>>);
let mut t_416: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_417: u64 = 0u64;
let mut t_418: u64 = 0u64;
let mut t_420: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_421: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_422: Arc<String> = Arc::new(String::new());
let mut t_423: u64 = 0u64;
let mut t_424: u64 = 0u64;
let mut v_426: Arc<String> = Arc::new(String::new());
let mut t_427: Arc<String> = Arc::new(String::new());
let mut t_428: Arc<String> = Arc::new(String::new());
let mut t_429: Arc<String> = Arc::new(String::new());
let mut r_430: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_431: Arc<String> = Arc::new(String::new());
let mut r_432: Arc<String> = Arc::new(String::new());
let mut t_433: Arc<String> = Arc::new(String::new());
let mut t_434: Arc<String> = Arc::new(String::new());
let mut t_435: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_436: Tstd_Tuple2_676a67dc = Tstd_Tuple2_676a67dc::__nm_zero();
let mut r_437: Tstd_Tuple2_676a67dc = Tstd_Tuple2_676a67dc::__nm_zero();
let mut r_438: Tstd_Tuple2_676a67dc = Tstd_Tuple2_676a67dc::__nm_zero();
let mut t_439: Big = Big::default();
let mut t_440: Big = Big::default();
let mut t_441: u8 = 0u8;
let mut t_442: u8 = 0u8;
let mut t_443: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_444: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_445: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_446: Arc<String> = Arc::new(String::new());
let mut t_447: u64 = 0u64;
let mut t_448: u64 = 0u64;
let mut v_450: Arc<String> = Arc::new(String::new());
let mut t_451: Arc<String> = Arc::new(String::new());
let mut t_452: Arc<String> = Arc::new(String::new());
let mut t_453: Arc<String> = Arc::new(String::new());
let mut r_454: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_455: Arc<String> = Arc::new(String::new());
let mut r_456: Arc<String> = Arc::new(String::new());
let mut t_457: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_458: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_459: Big = Big::default();
let mut x_460: Big = Big::default();
let mut x_461: Big = Big::default();
let mut t_462: i64 = 0i64;
let mut t_463: i64 = 0i64;
let mut t_464: u8 = 0u8;
let mut r_465: Big = Big::default();
let mut t_466: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_467: Tstrata_types_Result_d1342142 = Tstrata_types_Result_d1342142::__nm_zero();
let mut t_468: Tstrata_types_Result_d1342142 = Tstrata_types_Result_d1342142::__nm_zero();
let mut t_469: Big = Big::default();
let mut t_470: u64 = 0u64;
let mut t_471: u64 = 0u64;
let mut v_473: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_474: Big = Big::default();
let mut t_475: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_476: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_477: Arc<String> = Arc::new(String::new());
let mut v_478: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_479: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_480: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_481: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_482: Arc<String> = Arc::new(String::new());
let mut v_483: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_484: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_485: u8 = 0u8;
let mut v_486: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_487: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_488: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_489: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_490: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_491: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_492: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_493: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_494: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_495: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_496: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_497: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_498: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_499: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_500: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_501: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_502: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_503: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_504: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_505: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_506: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_507: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_508: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_509: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_510: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_511: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_512: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_513: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_514: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_515: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_516: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_517: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_518: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_519: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_520: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_521: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_522: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_523: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_524: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_525: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_526: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_527: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_528: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_529: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_530: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_531: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_532: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_533: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_534: u8 = 0u8;
let mut v_535: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_536: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_537: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_538: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_539: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_540: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_541: Arc<String> = Arc::new(String::new());
let mut v_542: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_543: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_544: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_545: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_546: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_547: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_548: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_549: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_550: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_551: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_552: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_553: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_554: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_555: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_556: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_557: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_558: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_559: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_560: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_561: Big = Big::default();
let mut t_562: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_563: Tstrata_kernel_dependencies_ChangeClass = Tstrata_kernel_dependencies_ChangeClass::__nm_zero();
let mut t_564: u8 = 0u8;
let mut t_565: Big = Big::default();
let mut t_566: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_567: Big = Big::default();
let mut t_568: Big = Big::default();
let mut t_569: u8 = 0u8;
let mut t_570: u8 = 0u8;
let mut t_571: u8 = 0u8;
let mut t_572: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_573: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_576: Arc<dyn Fn(Tstrata_types_Record) -> Tstrata_types_Value> = (Arc::new(|_p0: Tstrata_types_Record| -> Tstrata_types_Value { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstrata_types_Value>);
let mut t_577: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_578: u64 = 0u64;
let mut t_579: u64 = 0u64;
let mut t_581: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_582: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_583: u8 = 0u8;
let mut t_584: Arc<String> = Arc::new(String::new());
let mut t_585: Big = Big::default();
let mut t_586: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_587: Arc<String> = Arc::new(String::new());
let mut t_588: Arc<String> = Arc::new(String::new());
let mut t_589: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_590: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_591: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_592: Arc<String> = Arc::new(String::new());
let mut t_593: Arc<String> = Arc::new(String::new());
let mut t_594: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_595: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_596: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_597: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_598: Big = Big::default();
let mut t_599: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_600: Arc<String> = Arc::new(String::new());
let mut t_601: Arc<String> = Arc::new(String::new());
let mut t_602: Arc<String> = Arc::new(String::new());
let mut t_603: Arc<String> = Arc::new(String::new());
let mut t_604: Arc<String> = Arc::new(String::new());
let mut t_605: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_606: Tstrata_types_Result_d1342142 = Tstrata_types_Result_d1342142::__nm_zero();
let mut v_607: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_608: Tstrata_types_Result_d1342142 = Tstrata_types_Result_d1342142::__nm_zero();
let mut r_609: Tstrata_types_Result_d1342142 = Tstrata_types_Result_d1342142::__nm_zero();
let mut v_610: Arc<String> = Arc::new(String::new());
let mut v_611: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_612: Arc<String> = Arc::new(String::new());
let mut v_613: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_614: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_615: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_616: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_617: Tstrata_types_Result_d1342142 = Tstrata_types_Result_d1342142::__nm_zero();
let mut v_618: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_619: Tstrata_types_Result_d1342142 = Tstrata_types_Result_d1342142::__nm_zero();
let mut v_620: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut x_621: Tstrata_kernel_evolution_PinBook = Tstrata_kernel_evolution_PinBook::__nm_zero();
let mut t_622: Tstrata_types_Result_7e8a13cb = Tstrata_types_Result_7e8a13cb::__nm_zero();
let mut v_623: Tstrata_kernel_settings_SchemaEffects = Tstrata_kernel_settings_SchemaEffects::__nm_zero();
let mut t_626: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Check> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Check { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Check>);
let mut t_627: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_628: u64 = 0u64;
let mut t_629: u64 = 0u64;
let mut t_631: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_632: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_633: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_634: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_635: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_636: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_637: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_638: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_639: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_640: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_642: Arc<dyn Fn(Tstrata_kernel_transition_Violation) -> Tstd_Tuple2_da862ef4> = (Arc::new(|_p0: Tstrata_kernel_transition_Violation| -> Tstd_Tuple2_da862ef4 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_transition_Violation) -> Tstd_Tuple2_da862ef4>);
let mut t_643: Arc<Vec<Tstd_Tuple2_da862ef4>> = Arc::new(Vec::new());
let mut t_644: u64 = 0u64;
let mut t_645: u64 = 0u64;
let mut x_647: Tstd_Set_b3bc1daf = Tstd_Set_b3bc1daf::__nm_zero();
let mut x_648: Tstd_Set_b3bc1daf = Tstd_Set_b3bc1daf::__nm_zero();
let mut t_649: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_650: Tstrata_kernel_transition_Violation = Tstrata_kernel_transition_Violation::__nm_zero();
let mut t_651: u64 = 0u64;
let mut t_652: u64 = 0u64;
let mut t_654: Arc<String> = Arc::new(String::new());
let mut t_655: Arc<String> = Arc::new(String::new());
let mut t_656: Arc<String> = Arc::new(String::new());
let mut t_657: u64 = 0u64;
let mut t_658: Big = Big::default();
let mut t_659: Arc<String> = Arc::new(String::new());
let mut t_660: Arc<String> = Arc::new(String::new());
let mut t_661: Arc<String> = Arc::new(String::new());
let mut t_662: Arc<String> = Arc::new(String::new());
let mut t_663: Arc<String> = Arc::new(String::new());
let mut t_664: Arc<String> = Arc::new(String::new());
let mut t_665: Arc<String> = Arc::new(String::new());
let mut t_666: Arc<String> = Arc::new(String::new());
let mut t_667: Arc<String> = Arc::new(String::new());
let mut t_668: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_669: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_670: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_671: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut t_672: u8 = 0u8;
let mut t_673: Big = Big::default();
let mut t_674: Big = Big::default();
let mut t_675: u8 = 0u8;
let mut t_676: u8 = 0u8;
let mut t_677: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_678: Big = Big::default();
let mut t_679: Arc<String> = Arc::new(String::new());
let mut t_680: Arc<String> = Arc::new(String::new());
let mut t_681: Arc<String> = Arc::new(String::new());
let mut t_682: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_683: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_684: Tstrata_types_Result_761ff79a = Tstrata_types_Result_761ff79a::__nm_zero();
let mut v_685: Tstrata_types_Result_05666df5 = Tstrata_types_Result_05666df5::__nm_zero();
let mut v_686: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_687: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_688: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_689: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_690: u8 = 0u8;
let mut t_691: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_692: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_693: u8 = 0u8;
let mut t_694: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_695: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_696: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_697: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_698: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_699: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_700: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_701: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_702: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_703: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_704: Big = Big::default();
let mut t_705: u64 = 0u64;
let mut t_706: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_707: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_708: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_709: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_710: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_711: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_712: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_713: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_714: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_715: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_716: Big = Big::default();
let mut t_717: u64 = 0u64;
let mut t_718: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_719: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_720: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_721: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_722: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_723: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_724: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_725: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_726: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_727: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_728: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_729: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_730: Big = Big::default();
let mut t_731: u64 = 0u64;
let mut t_732: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_733: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_734: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_735: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_736: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_737: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_738: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_739: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_740: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_741: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_742: Big = Big::default();
let mut t_743: u64 = 0u64;
let mut t_744: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_745: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_746: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_747: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_748: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_749: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_750: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_751: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_752: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_753: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_754: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_755: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_756: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_757: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_758: Big = Big::default();
let mut t_759: u64 = 0u64;
let mut t_760: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_761: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_762: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_763: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_764: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_765: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_766: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_767: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_768: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_769: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_770: Big = Big::default();
let mut t_771: u64 = 0u64;
let mut t_772: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_773: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_774: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_775: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_776: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_777: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_778: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_779: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_780: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_781: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_782: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_783: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_784: Big = Big::default();
let mut t_785: u64 = 0u64;
let mut t_786: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_787: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_788: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_789: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_790: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_791: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_792: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_793: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_794: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_795: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_796: Big = Big::default();
let mut t_797: u64 = 0u64;
let mut t_798: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_799: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_800: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_801: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_802: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_803: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_804: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_805: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_806: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_807: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_808: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_809: Tstd_Tuple2_2095af4f = Tstd_Tuple2_2095af4f::__nm_zero();
let mut t_810: u64 = 0u64;
let mut t_811: u64 = 0u64;
let mut t_813: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_814: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_815: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_816: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_817: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_818: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_819: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut t_820: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_821: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_822: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_823: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_824: u64 = 0u64;
let mut t_825: u64 = 0u64;
let mut t_827: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_828: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_829: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_830: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_831: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_832: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_833: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_834: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut v_835: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_836: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_837: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut v_838: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_839: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_840: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut v_841: Arc<String> = Arc::new(String::new());
let mut t_842: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_843: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_844: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_845: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut v_846: Arc<String> = Arc::new(String::new());
let mut t_847: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_848: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_849: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_850: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut v_851: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_852: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_853: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut r_854: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut v_855: Arc<String> = Arc::new(String::new());
let mut t_856: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_857: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_858: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_859: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut v_860: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_861: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_862: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut r_863: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut v_864: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_865: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_866: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_867: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_868: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_869: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut v_870: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_871: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_872: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut v_873: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_874: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_875: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut v_876: Arc<String> = Arc::new(String::new());
let mut t_877: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_878: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_879: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_880: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut v_881: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_882: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_883: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut v_884: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_885: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_886: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut r_887: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut r_888: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut v_889: Arc<String> = Arc::new(String::new());
let mut t_890: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_891: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_892: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_893: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
let mut v_894: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_895: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_896: Tstd_Tuple3_181949d9 = Tstd_Tuple3_181949d9::__nm_zero();
t_0 = k_strata_kernel_transition_change_schema_546d09e2_u_k52e51145();
t_1 = k_strata_kernel_transition_change_schema_546d09e2_u_kbd3715f2();
t_2 = k_strata_kernel_transition_change_schema_546d09e2_u_k04c66f33();
t_3 = k_strata_kernel_transition_Draft_require_932cbb15_u(a0, t_0, t_1, t_2);
{ let __nm_s = t_3.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_4 = __f0;
t_5 = t_3.f_1.f_1.clone();
x_6 = k_strata_kernel_triggers_stamp_definitions_4124b3b0_u(a2, t_5);
t_7 = t_3.f_1.f_0.clone();
x_8 = t_7.f_5.f_0;
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_5fb31810::C0 => {
r_22 = k_strata_kernel_transition_change_schema_546d09e2_u_ka044cf29();
}
__nm_Tstd_Option_5fb31810::C1(__f0) => {
v_9 = __f0;
t_10 = k_strata_types_SchemaVersion_eq_e65f4111_u(v_9.clone(), x_8.clone());
t_11 = ((t_10) ^ (1u8));
if (t_11) != 0 {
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
}
_ => {
__nm_trap();
}
}
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_24 = __nm_bofu((((x_6.len() as u64)) as u128));
t_25 = Big::S(0i64);
t_26 = k_std_eq_int_724c01e3_u(t_24, t_25);
if (t_26) != 0 {
t_27 = k_strata_kernel_transition_change_schema_546d09e2_u_kb9d1f113();
t_28 = k_strata_kernel_transition_change_schema_546d09e2_u_k8cf8c652();
t_29 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_27, t_28);
t_30 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_29)) };
r_888 = Tstd_Tuple3_181949d9 { f_0: t_30, f_1: t_3.f_1, f_2: a5 };
} else {
t_31 = __nm_bofu((((x_6.len() as u64)) as u128));
if (((__nm_blt(t_31.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_31.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_32 = ((__nm_btos(t_31)) as i64);
t_33 = k_strata_kernel_limits_MAX_SCHEMA_CHANGES_7b96acc7(0u8);
if (((__nm_blt(t_33.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_33.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_34 = ((__nm_btos(t_33)) as i64);
t_35 = (((t_32) > (t_34)) as u8);
if (t_35) != 0 {
t_36 = k_strata_kernel_transition_change_schema_546d09e2_u_kd6e9b9c6();
t_37 = __nm_bofu(((({x_6}.len() as u64)) as u128));
t_38 = __nm_bdec(t_37);
t_39 = k_strata_kernel_transition_change_schema_546d09e2_u_ka64de63e();
t_40 = k_strata_kernel_limits_MAX_SCHEMA_CHANGES_7b96acc7(0u8);
t_41 = __nm_bdec(t_40);
t_42 = __nm_cat(t_39, &*{t_41});
t_43 = __nm_cat(t_38, &*{t_42});
t_44 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_36, t_43);
t_45 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_44)) };
r_887 = Tstd_Tuple3_181949d9 { f_0: t_45, f_1: t_3.f_1, f_2: a5 };
} else {
t_46 = k_strata_kernel_transition_require_definit_0f9684e2_u(t_3.f_1, x_6.clone());
{ let __nm_s = t_46.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_47 = __f0;
t_48 = k_strata_kernel_transition_require_owner_r_6df2385b_u(t_46.f_1.clone(), x_6.clone());
{ let __nm_s = t_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_49 = __f0;
t_50 = t_46.f_1.f_0.clone();
t_51 = k_strata_kernel_products_foreign_change_01e81e35_u(t_50.f_5, x_6.clone());
{ let __nm_s = t_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_52 = t_46.f_1.f_6.clone();
t_53 = k_strata_kernel_ledger_check_removals_83422f78_u(a1.clone(), x_6.clone(), t_52);
x_54 = Tstrata_kernel_transition_Draft { f_6: t_53.f_1, ..t_46.f_1 };
{ let __nm_s = t_53.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_55 = __f0;
t_56 = k_std_map_size_4fa37540(a5.f_1.clone());
t_57 = Big::S(0i64);
t_58 = k_std_eq_int_724c01e3_u(t_56, t_57);
t_59 = ((t_58) ^ (1u8));
if (t_59) != 0 {
t_60 = x_54.f_0.f_5.clone();
t_61 = Tstd_Tuple3_4d7ab815 { f_0: 0u8, f_1: t_60, f_2: x_54.clone() };
t_62 = Tstrata_types_Result_5b590681 { v: Arc::new(__nm_Tstrata_types_Result_5b590681::C0(t_61)) };
t_63 = t_62;
t_65 = 0u64;
t_66 = (x_6.len() as u64);
'l_L_67: loop {
__nm_tick("strata.kernel.transition.change_schema");
if ((((t_65) >= (t_66)) as u8)) != 0 {
break 'l_L_67;
} else {
}
t_64 = x_6[__nm_ix(t_65)].clone();
{ let __nm_s = t_63.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_5b590681::C0(__f0) => {
v_68 = __f0.clone();
if (v_68.f_0) != 0 {
r_231 = t_63;
} else {
t_69 = k_strata_kernel_dependencies_classify_e5e4b57f_u(t_64.clone(), v_68.f_1.clone());
t_70 = k_strata_kernel_transition_change_schema_546d09e2_u_k448edf67();
t_71 = k_strata_kernel_dependencies_ChangeClass_e_2838fd95_u(t_69, t_70);
{ let __nm_s = t_64.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_72 = __f0.clone();
v_73 = __f1.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_74 = __f0.clone();
v_75 = __f1.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_76 = __f0.clone();
v_77 = __f1.clone();
v_78 = __f2.clone();
v_79 = __f3.clone();
v_80 = __f4.clone();
v_81 = __f5.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_82 = __f0.clone();
v_83 = __f1.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_84 = __f0.clone();
v_85 = __f1.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_86 = __f0.clone();
v_87 = __f1.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_88 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_89 = __f0.clone();
v_90 = __f1.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_91 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_92 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_93 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_94 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_95 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_96 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_97 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_98 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_99 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_100 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_101 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_102 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_103 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_104 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_105 = __f0.clone();
v_106 = __f1.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_107 = __f0.clone();
v_108 = __f1.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_109 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_110 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_111 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_112 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_113 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_114 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_115 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_116 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_117 = __f0.clone();
v_118 = __f1.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_119 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_120 = __f0.clone();
v_121 = __f1.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_122 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_123 = __f0.clone();
v_124 = __f1.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_125 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_126 = __f0.clone();
v_127 = __f1.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_128 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_129 = __f0.clone();
v_130 = __f1.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_131 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_132 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_133 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_134 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_135 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_136 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_137 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_138 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_139 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_140 = __f0.clone();
v_141 = __f1.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_142 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_143 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_144 = __f0.clone();
v_145 = __f1.clone();
v_146 = __f2.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_147 = __f0.clone();
v_148 = __f1.clone();
v_149 = __f2.clone();
v_150 = __f3.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_151 = __f0.clone();
v_152 = __f1.clone();
v_153 = __f2.clone();
v_154 = __f3.clone();
v_155 = __f4.clone();
v_156 = __f5.clone();
r_164 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_157 = __f0.clone();
v_158 = __f1.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_159 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_160 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_161 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_162 = __f0.clone();
r_164 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_163 = __f0.clone();
r_164 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_165 = ((t_71) & (r_164));
if (t_165) != 0 {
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
t_181 = k_strata_kernel_transition_apply_change_fec3a354_u(v_68.f_1.clone(), t_64.clone());
{ let __nm_s = t_181.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_182 = __f0;
r_184 = v_182;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_183 = __f0;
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
t_217 = k_strata_kernel_transition_apply_change_fec3a354_u(v_68.f_1, t_64);
{ let __nm_s = t_217.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_218 = __f0;
r_220 = 0u8;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_219 = __f0;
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
} else {
t_234 = x_54.f_0.f_5.clone();
t_235 = Tstd_Tuple3_4d7ab815 { f_0: 0u8, f_1: t_234, f_2: x_54.clone() };
r_236 = Tstrata_types_Result_5b590681 { v: Arc::new(__nm_Tstrata_types_Result_5b590681::C0(t_235)) };
}
x_237 = r_236;
{ let __nm_s = x_237;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5b590681::C0(__f0) => {
v_238 = __f0;
t_239 = v_238.f_2.f_1.clone();
t_240 = k_strata_kernel_transition_plan_migration_8c767184_u(a1.clone(), x_6.clone(), t_239.f_3);
{ let __nm_s = t_240;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7bb33e90::C0(__f0) => {
v_241 = __f0;
t_242 = v_238.f_2.f_0.clone();
x_243 = k_strata_kernel_transition_assess_changes_d7975aed_u(t_242.f_5, x_6.clone(), v_241.f_0.clone());
t_244 = v_238.f_2;
t_246 = 0u64;
t_247 = (x_243.len() as u64);
'l_L_248: loop {
__nm_tick("strata.kernel.transition.change_schema");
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
t_260 = k_strata_kernel_transition_change_schema_546d09e2_u_k44434619();
t_261 = k_strata_kernel_dependencies_ChangeClass_n_6e857d2e(t_245.f_3);
t_262 = __nm_cat(t_260, &*{t_261});
r_289 = __nm_cat(t_245.f_2, &*{t_262});
} else {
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
t_339 = __nm_bofu((((x_6.len() as u64)) as u128));
if (((__nm_blt(t_324.clone(), Big::S(0i64))) | (__nm_ble(t_339, t_324.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_340 = x_6[__nm_ix(((__nm_btos(t_324.clone())) as u64))].clone();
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
}
__nm_Tstrata_kernel_evolution_Verdict::C1(__f0) => {
v_364 = __f0;
t_365 = k_std_map_size_4fa37540(a5.f_1.clone());
t_366 = Big::S(0i64);
t_367 = k_std_eq_int_724c01e3_u(t_365, t_366);
t_368 = ((t_367) ^ (1u8));
if (t_368) != 0 {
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
t_412 = x_243[__nm_ix(((__nm_btos(t_324)) as u64))].clone();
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
}
_ => {
__nm_trap();
}
}
}
r_438 = r_437;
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
t_443 = k_strata_kernel_transition_change_schema_546d09e2_u_k9330554f();
t_444 = k_strata_kernel_transition_change_schema_546d09e2_u_ka044cf29();
t_445 = t_444;
t_447 = 0u64;
t_448 = (t_323.f_1.len() as u64);
'l_L_449: loop {
__nm_tick("strata.kernel.transition.change_schema");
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
} else {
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
if ((((t_470) >= (t_471)) as u8)) != 0 {
break 'l_L_472;
} else {
}
t_469 = t_466[__nm_ix(t_470)].clone();
{ let __nm_s = t_468;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d1342142::C0(__f0) => {
v_473 = __f0;
t_474 = __nm_bofu((((x_6.len() as u64)) as u128));
if (((__nm_blt(t_469.clone(), Big::S(0i64))) | (__nm_ble(t_474, t_469.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_475 = x_6[__nm_ix(((__nm_btos(t_469.clone())) as u64))].clone();
{ let __nm_s = t_475;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_476 = __f0;
v_477 = __f1;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_478 = __f0;
v_479 = __f1;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_480 = __f0;
v_481 = __f1;
v_482 = __f2;
v_483 = __f3;
v_484 = __f4;
v_485 = __f5;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_486 = __f0;
v_487 = __f1;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_488 = __f0;
v_489 = __f1;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_490 = __f0;
v_491 = __f1;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_492 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_493 = __f0;
v_494 = __f1;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_495 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_496 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_497 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_498 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_499 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_500 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_501 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_502 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_503 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_504 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_505 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_506 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_507 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_508 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_509 = __f0;
v_510 = __f1;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_511 = __f0;
v_512 = __f1;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_513 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_514 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_515 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_516 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_517 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_518 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_519 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_520 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_521 = __f0;
v_522 = __f1;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_523 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_524 = __f0;
v_525 = __f1;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_526 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_527 = __f0;
v_528 = __f1;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_529 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_530 = __f0;
v_531 = __f1;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_532 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_533 = __f0;
v_534 = __f1;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_535 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_536 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_537 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_538 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_539 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_540 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_541 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_542 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_543 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_544 = __f0;
v_545 = __f1;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_546 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_547 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_548 = __f0;
v_549 = __f1;
v_550 = __f2;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_551 = __f0;
v_552 = __f1;
v_553 = __f2;
v_554 = __f3;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_555 = __f0;
v_556 = __f1;
v_557 = __f2;
v_558 = __f3;
v_559 = __f4;
v_560 = __f5;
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
t_572 = k_strata_kernel_rules_Lookup_all_of_217610a1_u(a1.clone(), v_555);
{ let __nm_s = t_572;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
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
v_583 = __f0;
t_584 = k_strata_kernel_transition_change_schema_546d09e2_u_k59974dd2();
t_585 = __nm_bofu((((x_243.len() as u64)) as u128));
if (((__nm_blt(t_469.clone(), Big::S(0i64))) | (__nm_ble(t_585, t_469.clone())))) != 0 {
__nm_fail("strata.kernel.transition.change_schema", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_586 = x_243[__nm_ix(((__nm_btos(t_469)) as u64))].clone();
t_587 = k_strata_kernel_transition_change_schema_546d09e2_u_kbc2bf57d();
t_588 = __nm_cat(t_586.f_2, &*{t_587});
t_589 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_584, t_588);
t_590 = { let mut __t = v_473.f_6; let __v = t_589; __nm_push("strata.kernel.transition.change_schema", &mut __t, __v); __t };
t_591 = Tstrata_kernel_transition_Draft { f_0: v_473.f_0, f_1: v_473.f_1, f_2: v_473.f_2, f_3: v_473.f_3, f_4: v_473.f_4, f_5: v_473.f_5, f_6: t_590, f_7: v_473.f_7 };
r_606 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(t_591)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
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
t_599 = x_243[__nm_ix(((__nm_btos(t_469)) as u64))].clone();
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
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_610 = __f0;
v_611 = __f1;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_612 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_613 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_614 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_615 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_616 = __f0;
r_617 = Tstrata_types_Result_d1342142 { v: Arc::new(__nm_Tstrata_types_Result_d1342142::C0(v_473)) };
}
_ => {
__nm_trap();
}
}
}
r_619 = r_617;
}
__nm_Tstrata_types_Result_d1342142::C1(__f0) => {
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
v_620 = __f0;
x_621 = k_strata_kernel_evolution_advance_82b40373_u(a5, x_6.clone(), x_243);
t_622 = k_strata_kernel_settings_schema_change_eff_ad8477e8_u(v_620.f_0.clone(), x_6.clone());
{ let __nm_s = t_622;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7e8a13cb::C0(__f0) => {
v_623 = __f0;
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
t_677 = k_strata_kernel_transition_change_schema_546d09e2_u_k4b90ab18();
t_678 = k_std_set_size_2cbcf477(x_648);
t_679 = __nm_bdec(t_678);
t_680 = k_strata_kernel_transition_change_schema_546d09e2_u_k0fce97e9();
t_681 = __nm_cat(t_679, &*{t_680});
t_682 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_670.clone(), t_677, t_681);
t_683 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_682)) };
r_854 = Tstd_Tuple3_181949d9 { f_0: t_683, f_1: x_670, f_2: x_621 };
} else {
t_684 = k_strata_kernel_object_meta_deleted_record_32b54736_u(a1.clone(), x_6.clone());
{ let __nm_s = t_684;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_761ff79a::C0(__f0) => {
v_685 = __f0;
{ let __nm_s = v_685;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_05666df5::C0(__f0) => {
v_686 = __f0;
t_687 = k_strata_kernel_object_meta_held_roles_6a9b8bde_u(a1.f_0, x_6.clone());
{ let __nm_s = t_687;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_688 = x_670.f_0.f_6.clone();
t_689 = k_strata_kernel_transition_require_an_owne_0cfe2d36_u(x_670.clone(), t_688, v_241.f_0.clone());
{ let __nm_s = t_689;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_690 = __f0;
t_691 = x_670.f_0.f_6.clone();
t_692 = k_strata_kernel_transition_require_duties__361bdafa_u(x_670.clone(), t_691, v_241.f_0.clone());
{ let __nm_s = t_692;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_693 = __f0;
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
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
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
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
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
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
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
}
__nm_Tstrata_types_Result_05666df5::C1(__f0) => {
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
}
__nm_Tstrata_types_Result_761ff79a::C1(__f0) => {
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
}
r_859 = r_854;
}
__nm_Tstrata_types_Result_7e8a13cb::C1(__f0) => {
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
}
__nm_Tstrata_types_Result_d1342142::C1(__f0) => {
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
}
r_869 = r_863;
}
__nm_Tstrata_types_Result_7bb33e90::C1(__f0) => {
v_864 = __f0;
t_865 = v_238.f_2.f_6.clone();
t_866 = k_std_array_concat_a022c4f7_u(t_865, v_864.f_2);
t_867 = Tstrata_types_DomainError { f_0: v_864.f_0, f_1: v_864.f_1, f_2: t_866, f_3: v_864.f_3 };
t_868 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_867)) };
r_869 = Tstd_Tuple3_181949d9 { f_0: t_868, f_1: v_238.f_2, f_2: a5 };
}
_ => {
__nm_trap();
}
}
}
r_872 = r_869;
}
__nm_Tstrata_types_Result_5b590681::C1(__f0) => {
v_870 = __f0;
t_871 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_870)) };
r_872 = Tstd_Tuple3_181949d9 { f_0: t_871, f_1: x_54, f_2: a5 };
}
_ => {
__nm_trap();
}
}
}
r_875 = r_872;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_873 = __f0;
t_874 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_873)) };
r_875 = Tstd_Tuple3_181949d9 { f_0: t_874, f_1: x_54, f_2: a5 };
}
_ => {
__nm_trap();
}
}
}
r_880 = r_875;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_876 = __f0;
t_877 = k_strata_kernel_transition_change_schema_546d09e2_u_k9330554f();
t_878 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_46.f_1.clone(), t_877, v_876);
t_879 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_878)) };
r_880 = Tstd_Tuple3_181949d9 { f_0: t_879, f_1: t_46.f_1, f_2: a5 };
}
_ => {
__nm_trap();
}
}
}
r_883 = r_880;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_881 = __f0;
t_882 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_881)) };
r_883 = Tstd_Tuple3_181949d9 { f_0: t_882, f_1: t_46.f_1, f_2: a5 };
}
_ => {
__nm_trap();
}
}
}
r_886 = r_883;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_884 = __f0;
t_885 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_884)) };
r_886 = Tstd_Tuple3_181949d9 { f_0: t_885, f_1: t_46.f_1, f_2: a5 };
}
_ => {
__nm_trap();
}
}
}
r_887 = r_886;
}
r_888 = r_887;
}
r_893 = r_888;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_889 = __f0;
t_890 = k_strata_kernel_transition_change_schema_546d09e2_u_k10390f98();
t_891 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_890, v_889);
t_892 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_891)) };
r_893 = Tstd_Tuple3_181949d9 { f_0: t_892, f_1: t_3.f_1, f_2: a5 };
}
_ => {
__nm_trap();
}
}
}
r_896 = r_893;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_894 = __f0;
t_895 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_894)) };
r_896 = Tstd_Tuple3_181949d9 { f_0: t_895, f_1: t_3.f_1, f_2: a5 };
}
_ => {
__nm_trap();
}
}
}
return r_896;
}

pub fn k_strata_kernel_transition_check_version_a6b09e28_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_Record, mut a2: Tstd_Option_dc91a3d8) -> Tstrata_types_Result_bf6b37d9 {
let mut v_0: u64 = 0u64;
let mut t_1: u8 = 0u8;
let mut t_2: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Big = Big::default();
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Big = Big::default();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_13: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_14: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_14 = k_strata_kernel_transition_check_version_a6b09e28_u_k3d930475();
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_0 = __f0;
t_1 = (((v_0) == (a1.f_2.clone())) as u8);
if (t_1) != 0 {
r_13 = k_strata_kernel_transition_check_version_a6b09e28_u_k3d930475();
} else {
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
let mut t_0: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_1: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_2: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_3: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_4: u8 = 0u8;
let mut t_5: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_6: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_9: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_10: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_13: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_14: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut t_19: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_22: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: u8 = 0u8;
let mut t_26: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_29: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_30: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_31: Tstd_Option_03224bf2 = Tstd_Option_03224bf2::__nm_zero();
let mut v_32: Tstrata_types_InvitationDef = Tstrata_types_InvitationDef::__nm_zero();
let mut r_33: u8 = 0u8;
let mut t_34: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_40: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_41: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_42: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_43: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_44: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_45: u64 = 0u64;
let mut t_46: u64 = 0u64;
let mut v_48: u8 = 0u8;
let mut t_49: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_50: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_51: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_52: u8 = 0u8;
let mut t_53: u8 = 0u8;
let mut t_54: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_58: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_59: u8 = 0u8;
let mut t_60: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_63: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_64: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_65: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_66: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_67: u8 = 0u8;
let mut t_68: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_69: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_70: u8 = 0u8;
let mut t_71: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_72: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_73: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_74: i64 = 0i64;
let mut t_75: Big = Big::default();
let mut t_76: i64 = 0i64;
let mut t_77: Big = Big::default();
let mut t_78: Big = Big::default();
let mut t_79: Big = Big::default();
let mut t_80: Big = Big::default();
let mut t_81: Big = Big::default();
let mut t_82: i64 = 0i64;
let mut t_83: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_84: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_85: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_86: Tstrata_types_InvitationDef = Tstrata_types_InvitationDef::__nm_zero();
let mut x_87: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_88: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_89: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_90: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut x_91: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_92: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_93: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_94: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_95: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_96: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_97: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_98: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_99: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_100: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_101: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_102: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_103: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_104: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_105: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
t_0 = k_strata_kernel_transition_create_invitati_32d39bbc_u_k435004b6();
t_1 = k_strata_kernel_transition_create_invitati_32d39bbc_u_keb098b8f();
t_2 = k_strata_kernel_transition_create_invitati_32d39bbc_u_kc0a52f69();
t_3 = k_strata_kernel_transition_Draft_require_932cbb15_u(a0, t_0, t_1, t_2);
{ let __nm_s = t_3.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_4 = __f0;
t_5 = t_3.f_1.f_1.clone();
{ let __nm_s = t_5.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
t_6 = k_strata_kernel_transition_create_invitati_32d39bbc_u_kdb27ef5b();
t_7 = k_strata_kernel_transition_create_invitati_32d39bbc_u_k0cd8e667();
t_8 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_6, t_7);
t_9 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_8)) };
r_102 = Tstd_Tuple2_a1f209cb { f_0: t_9, f_1: t_3.f_1 };
}
__nm_Tstrata_types_Principal::C1 => {
t_10 = k_strata_kernel_transition_create_invitati_32d39bbc_u_kdb27ef5b();
t_11 = k_strata_kernel_transition_create_invitati_32d39bbc_u_k0cd8e667();
t_12 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_10, t_11);
t_13 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_12)) };
r_102 = Tstd_Tuple2_a1f209cb { f_0: t_13, f_1: t_3.f_1 };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_14 = __f0;
x_15 = k_strata_kernel_schema_normalise_address_cdfb9eaa(a2);
t_16 = k_strata_kernel_transition_create_invitati_32d39bbc_u_k64f10846();
t_17 = k_std_str_contains_d3ca5232_u(x_15.clone(), t_16);
t_18 = ((t_17) ^ (1u8));
if (t_18) != 0 {
t_19 = k_strata_kernel_transition_create_invitati_32d39bbc_u_kdb27ef5b();
t_20 = k_strata_kernel_transition_create_invitati_32d39bbc_u_k0d8b332f();
t_21 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_19, t_20);
t_22 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_21)) };
r_101 = Tstd_Tuple2_a1f209cb { f_0: t_22, f_1: t_3.f_1 };
} else {
t_23 = k_std_set_size_906a4d9b(a3.clone());
t_24 = Big::S(0i64);
t_25 = __nm_beq(t_23, t_24);
if (t_25) != 0 {
t_26 = k_strata_kernel_transition_create_invitati_32d39bbc_u_kdb27ef5b();
t_27 = k_strata_kernel_transition_create_invitati_32d39bbc_u_k4585daf5();
t_28 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_26, t_27);
t_29 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_28)) };
r_100 = Tstd_Tuple2_a1f209cb { f_0: t_29, f_1: t_3.f_1 };
} else {
t_30 = t_3.f_1.f_0.clone();
t_31 = k_strata_kernel_schema_TenantSchema_invita_4d0bd579_u(t_30.f_5, a1.clone());
{ let __nm_s = t_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_03224bf2::C0 => {
r_33 = 0u8;
}
__nm_Tstd_Option_03224bf2::C1(__f0) => {
v_32 = __f0;
r_33 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_33) != 0 {
t_34 = k_strata_kernel_transition_create_invitati_32d39bbc_u_kdb27ef5b();
t_35 = k_strata_kernel_transition_create_invitati_32d39bbc_u_k824b8b3d();
t_36 = __nm_cat(t_35, &*{a1.f_0});
t_37 = k_strata_kernel_transition_create_invitati_32d39bbc_u_k59f29b6c();
t_38 = __nm_cat(t_36, &*{t_37});
t_39 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_34, t_38);
t_40 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_39)) };
r_99 = Tstd_Tuple2_a1f209cb { f_0: t_40, f_1: t_3.f_1 };
} else {
t_41 = k_std_set_elements_7ed4fff1(a3.clone());
t_42 = k_strata_kernel_transition_create_invitati_32d39bbc_u_kb08ce645();
t_43 = t_42;
t_45 = 0u64;
t_46 = (t_41.len() as u64);
'l_L_47: loop {
__nm_tick("strata.kernel.transition.create_invitation");
if ((((t_45) >= (t_46)) as u8)) != 0 {
break 'l_L_47;
} else {
}
t_44 = t_41[__nm_ix(t_45)].clone();
{ let __nm_s = t_43.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_48 = __f0.clone();
t_49 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_50 = t_3.f_1.f_0.clone();
t_51 = t_50.f_5.f_2;
t_52 = k_std_map_has_17017063_u(t_49, t_51, t_44.clone());
t_53 = ((t_52) ^ (1u8));
if (t_53) != 0 {
t_54 = k_strata_kernel_transition_create_invitati_32d39bbc_u_k2b1bb46d();
t_55 = k_strata_kernel_transition_create_invitati_32d39bbc_u_kcc602a80();
t_56 = __nm_cat(t_55, &*{t_44.f_0});
t_57 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_54, t_56);
r_64 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_57)) };
} else {
t_58 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_59 = k_strata_types_RoleId_eq_72a603d0_u(t_44, t_58);
if (t_59) != 0 {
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
v_65 = __f0.clone();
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
v_67 = __f0;
t_68 = k_std_set_elements_7ed4fff1(a3.clone());
t_69 = k_strata_kernel_transition_require_conferr_c2af8fb6_u(t_3.f_1, t_68);
{ let __nm_s = t_69.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_70 = __f0;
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
__nm_trap();
}
}
}
r_105 = r_102;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_103 = __f0;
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
let mut t_0: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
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
let mut t_0: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_1: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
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

pub fn k_strata_kernel_transition_create_record_3fbdbfd9_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstd_Map_53439446) -> Tstd_Tuple2_a1f209cb {
let mut t_0: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_1: Tstd_Tuple2_c96303f2 = Tstd_Tuple2_c96303f2::__nm_zero();
let mut v_2: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_3: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut x_4: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_5: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_6: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_7: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_8: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_9: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_10: u8 = 0u8;
let mut x_11: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_12: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_15: Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_dbd99d95| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>);
let mut t_16: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut x_18: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_19: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_20: Tstd_Tuple2_9447b220 = Tstd_Tuple2_9447b220::__nm_zero();
let mut t_21: Tstrata_types_Result_c5f2d6d6 = Tstrata_types_Result_c5f2d6d6::__nm_zero();
let mut t_22: Tstrata_types_Result_c5f2d6d6 = Tstrata_types_Result_c5f2d6d6::__nm_zero();
let mut t_23: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_24: u64 = 0u64;
let mut t_25: u64 = 0u64;
let mut v_27: Tstd_Tuple2_9447b220 = Tstd_Tuple2_9447b220::__nm_zero();
let mut t_28: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_29: u8 = 0u8;
let mut v_30: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_31: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_32: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_33: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_34: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_35: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut t_36: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_37: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_38: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_39: u8 = 0u8;
let mut t_40: Tstd_Tuple2_9447b220 = Tstd_Tuple2_9447b220::__nm_zero();
let mut t_41: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_50: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_51: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_52: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_53: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_54: Tstd_Tuple2_9447b220 = Tstd_Tuple2_9447b220::__nm_zero();
let mut r_55: Tstrata_types_Result_c5f2d6d6 = Tstrata_types_Result_c5f2d6d6::__nm_zero();
let mut v_56: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_57: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_66: Tstd_Tuple2_d1999c5a = Tstd_Tuple2_d1999c5a::__nm_zero();
let mut r_67: Tstrata_types_Result_c5f2d6d6 = Tstrata_types_Result_c5f2d6d6::__nm_zero();
let mut r_68: Tstrata_types_Result_c5f2d6d6 = Tstrata_types_Result_c5f2d6d6::__nm_zero();
let mut r_69: Tstrata_types_Result_c5f2d6d6 = Tstrata_types_Result_c5f2d6d6::__nm_zero();
let mut v_70: Tstd_Tuple2_d1999c5a = Tstd_Tuple2_d1999c5a::__nm_zero();
let mut r_71: Tstrata_types_Result_c5f2d6d6 = Tstrata_types_Result_c5f2d6d6::__nm_zero();
let mut v_72: Tstd_Tuple2_9447b220 = Tstd_Tuple2_9447b220::__nm_zero();
let mut x_73: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_74: u64 = 0u64;
let mut x_75: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_76: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_77: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut x_78: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut x_79: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_80: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut v_81: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_82: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_83: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_84: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_85: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_86: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_87: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_88: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_89: u8 = 0u8;
let mut t_90: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_91: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut t_92: Tstrata_types_Result_62de3c8c = Tstrata_types_Result_62de3c8c::__nm_zero();
let mut t_93: Tstrata_types_Result_62de3c8c = Tstrata_types_Result_62de3c8c::__nm_zero();
let mut t_94: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_95: u64 = 0u64;
let mut t_96: u64 = 0u64;
let mut v_98: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_99: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_100: u8 = 0u8;
let mut v_101: i64 = 0i64;
let mut v_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut v_104: i64 = 0i64;
let mut v_105: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_106: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_107: u8 = 0u8;
let mut t_108: Arc<String> = Arc::new(String::new());
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Arc<String> = Arc::new(String::new());
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Arc<String> = Arc::new(String::new());
let mut t_113: Arc<String> = Arc::new(String::new());
let mut t_114: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_115: u8 = 0u8;
let mut v_116: i64 = 0i64;
let mut v_117: Arc<String> = Arc::new(String::new());
let mut v_118: i64 = 0i64;
let mut v_119: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_120: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_121: Arc<String> = Arc::new(String::new());
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_124: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_125: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_126: Arc<String> = Arc::new(String::new());
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<String> = Arc::new(String::new());
let mut t_130: Arc<String> = Arc::new(String::new());
let mut t_131: Arc<dyn Fn(Arc<String>) -> Arc<String>> = (Arc::new(|_p0: Arc<String>| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>);
let mut t_132: Arc<String> = Arc::new(String::new());
let mut t_133: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_134: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_135: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_136: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_137: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_138: Arc<String> = Arc::new(String::new());
let mut t_139: Arc<String> = Arc::new(String::new());
let mut t_140: Arc<String> = Arc::new(String::new());
let mut t_141: Arc<String> = Arc::new(String::new());
let mut t_142: Arc<String> = Arc::new(String::new());
let mut t_143: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_144: Arc<String> = Arc::new(String::new());
let mut t_145: Arc<String> = Arc::new(String::new());
let mut t_146: Arc<String> = Arc::new(String::new());
let mut t_147: Arc<String> = Arc::new(String::new());
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Arc<dyn Fn(Arc<String>) -> Arc<String>> = (Arc::new(|_p0: Arc<String>| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>);
let mut t_150: Arc<String> = Arc::new(String::new());
let mut t_151: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_152: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_153: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_154: Tstd_Tuple2_d1999c5a = Tstd_Tuple2_d1999c5a::__nm_zero();
let mut r_155: Tstrata_types_Result_62de3c8c = Tstrata_types_Result_62de3c8c::__nm_zero();
let mut v_156: Tstd_Tuple2_d1999c5a = Tstd_Tuple2_d1999c5a::__nm_zero();
let mut r_157: Tstrata_types_Result_62de3c8c = Tstrata_types_Result_62de3c8c::__nm_zero();
let mut v_158: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_159: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_160: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_161: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_162: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_163: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut x_164: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_165: u8 = 0u8;
let mut t_166: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_167: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_168: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_169: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_170: u64 = 0u64;
let mut x_171: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_172: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_173: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_174: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_175: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_176: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_177: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_178: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_179: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_180: Tstd_Tuple2_d1999c5a = Tstd_Tuple2_d1999c5a::__nm_zero();
let mut t_181: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_182: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_183: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_184: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_185: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_186: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_187: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_188: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_189: Tstd_Tuple2_d1999c5a = Tstd_Tuple2_d1999c5a::__nm_zero();
let mut t_190: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_191: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut t_192: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_193: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_194: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_195: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_196: u8 = 0u8;
let mut t_197: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_198: Arc<String> = Arc::new(String::new());
let mut t_199: Arc<String> = Arc::new(String::new());
let mut t_200: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_201: Arc<String> = Arc::new(String::new());
let mut t_202: Arc<String> = Arc::new(String::new());
let mut t_203: Arc<String> = Arc::new(String::new());
let mut t_204: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_205: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_206: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_207: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_208: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_209: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_210: Arc<String> = Arc::new(String::new());
let mut t_211: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_212: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_213: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_214: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_215: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_216: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_217: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
t_0 = k_strata_kernel_transition_create_record_3fbdbfd9_u_k3042aa69();
t_1 = k_strata_kernel_transition_object_def_8a6277c5_u(a0, a2.clone(), t_0);
{ let __nm_s = t_1.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_da398f44::C0(__f0) => {
v_2 = __f0;
x_3 = t_1.f_1.f_1.clone();
x_4 = x_3.f_1;
x_5 = x_3.f_3;
x_6 = t_1.f_1.f_0.clone();
t_7 = k_strata_kernel_computed_written_4b12226a_u(v_2.clone(), a3.clone());
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_8 = k_strata_kernel_transition_create_record_3fbdbfd9_u_k3042aa69();
t_9 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(a2.clone())) };
t_10 = k_strata_kernel_rules_may_attempt_b0c6b353_u(x_6.clone(), x_4.clone(), t_8, t_9);
if (t_10) != 0 {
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
if ((((t_24) >= (t_25)) as u8)) != 0 {
break 'l_L_26;
} else {
}
t_23 = t_19[__nm_ix(t_24)].clone();
{ let __nm_s = t_22.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_c5f2d6d6::C0(__f0) => {
v_27 = __f0.clone();
t_28 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_29 = k_std_map_has_2134c802_u(t_28, a3.clone(), t_23.f_0.clone());
if (t_29) != 0 {
r_69 = t_22;
} else {
{ let __nm_s = t_23.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_68 = t_22;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_30 = __f0;
t_31 = k_strata_kernel_transition_create_record_3fbdbfd9_u_k34b9ac55();
t_32 = k_strata_kernel_transition_create_record_3fbdbfd9_u_k34b9ac55();
t_33 = k_strata_kernel_transition_create_record_3fbdbfd9_u_k34b9ac55();
t_34 = k_std_map_empty_a5915e25();
t_35 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a1.clone())) };
t_36 = Tstrata_kernel_expr_Env { f_0: t_31, f_1: t_32, f_2: t_33, f_3: t_34, f_4: x_5.clone(), f_5: x_4.clone(), f_6: x_11.clone(), f_7: t_35 };
t_37 = k_strata_kernel_expr_eval_1a19cd7b_u(v_30.clone(), t_36);
{ let __nm_s = t_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_38 = __f0;
x_39 = k_strata_kernel_types_Value_is_null_1f043704(v_38.clone());
if (x_39) != 0 {
t_40 = Tstd_Tuple2_9447b220 { f_0: v_27.f_0, f_1: v_27.f_1 };
r_55 = Tstrata_types_Result_c5f2d6d6 { v: Arc::new(__nm_Tstrata_types_Result_c5f2d6d6::C0(t_40)) };
} else {
t_41 = v_27.f_0.f_6.clone();
t_42 = k_strata_kernel_transition_create_record_3fbdbfd9_u_kc9832050();
t_43 = k_strata_kernel_transition_create_record_3fbdbfd9_u_kd1386a4d();
t_44 = t_23.f_0.f_0.clone();
t_45 = __nm_cat(t_43, &*{t_44});
t_46 = __nm_cat(a2.f_0.clone(), &*{t_45});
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
}
__nm_Tstrata_types_Result_c5f2d6d6::C1(__f0) => {
v_70 = __f0.clone();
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
v_72 = __f0;
x_73 = k_strata_kernel_normalise_normalise_fields_03311fbe_u(v_2.clone(), v_72.f_1);
x_74 = v_72.f_0.f_7.clone();
x_75 = Tstrata_types_RecordId { f_0: x_74 };
{ let __nm_s = x_4.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_77 = k_strata_kernel_transition_create_record_3fbdbfd9_u_k2751df4a();
}
__nm_Tstrata_types_Principal::C1 => {
r_77 = k_strata_kernel_transition_create_record_3fbdbfd9_u_k2751df4a();
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_76 = __f0.clone();
r_77 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_76)) };
}
_ => {
__nm_trap();
}
}
}
x_78 = r_77;
x_79 = Tstrata_types_Record { f_0: x_75.clone(), f_1: a2.clone(), f_2: 1u64, f_3: x_78, f_4: x_5.clone(), f_5: x_5.clone(), f_6: x_73 };
x_80 = k_strata_kernel_computed_values_d7eb0ede_u(a1.clone(), v_2.clone(), x_79.clone(), x_4.clone(), x_11, x_5.clone());
{ let __nm_s = x_80;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9baf6166::C0(__f0) => {
v_81 = __f0;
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
v_89 = __f0;
t_90 = t_88.f_1.f_0.clone();
t_91 = k_strata_kernel_schema_TenantSchema_workfl_9b00cdb7_u(t_90.f_5, a2.clone());
t_92 = Tstrata_types_Result_62de3c8c { v: Arc::new(__nm_Tstrata_types_Result_62de3c8c::C0(t_88.f_1)) };
t_93 = t_92;
t_95 = 0u64;
t_96 = (t_91.len() as u64);
'l_L_97: loop {
__nm_tick("strata.kernel.transition.create_record");
if ((((t_95) >= (t_96)) as u8)) != 0 {
break 'l_L_97;
} else {
}
t_94 = t_91[__nm_ix(t_95)].clone();
{ let __nm_s = t_93.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_62de3c8c::C0(__f0) => {
v_98 = __f0.clone();
t_99 = k_strata_kernel_state_Record_get_4ef205d7_u(x_82.clone(), t_94.f_2.clone());
{ let __nm_s = t_99;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_107 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_100 = __f0;
r_107 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_101 = __f0;
r_107 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_102 = __f0;
t_103 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_107 = k_std_set_has_d3ea80de_u(t_103, t_94.f_3.clone(), v_102);
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_104 = __f0;
r_107 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_105 = __f0;
r_107 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_106 = __f0;
r_107 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_107) != 0 {
t_108 = k_strata_kernel_transition_create_record_3fbdbfd9_u_k6b3516d9();
t_109 = t_94.f_0.f_0;
t_110 = k_strata_kernel_transition_create_record_3fbdbfd9_u_kfea0fd0b();
t_111 = __nm_cat(t_109, &*{t_110});
t_112 = __nm_cat(t_108, &*{t_111});
t_113 = k_strata_kernel_transition_create_record_3fbdbfd9_u_k316844a6();
t_114 = k_strata_kernel_state_Record_get_4ef205d7_u(x_82.clone(), t_94.f_2);
{ let __nm_s = t_114;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_121 = k_strata_kernel_transition_create_record_3fbdbfd9_u_ke0e8a85b();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_115 = __f0;
r_121 = k_strata_kernel_transition_create_record_3fbdbfd9_u_ke0e8a85b();
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_116 = __f0;
r_121 = k_strata_kernel_transition_create_record_3fbdbfd9_u_ke0e8a85b();
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_117 = __f0;
r_121 = v_117;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_118 = __f0;
r_121 = k_strata_kernel_transition_create_record_3fbdbfd9_u_ke0e8a85b();
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_119 = __f0;
r_121 = k_strata_kernel_transition_create_record_3fbdbfd9_u_ke0e8a85b();
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_120 = __f0;
r_121 = k_strata_kernel_transition_create_record_3fbdbfd9_u_ke0e8a85b();
}
_ => {
__nm_trap();
}
}
}
t_122 = __nm_cat(t_113, &*{r_121});
t_123 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_112, t_122);
t_124 = { let mut __t = v_98.f_6; let __v = t_123; __nm_push("strata.kernel.transition.create_record", &mut __t, __v); __t };
t_125 = Tstrata_kernel_transition_Draft { f_0: v_98.f_0, f_1: v_98.f_1, f_2: v_98.f_2, f_3: v_98.f_3, f_4: v_98.f_4, f_5: v_98.f_5, f_6: t_124, f_7: v_98.f_7 };
r_155 = Tstrata_types_Result_62de3c8c { v: Arc::new(__nm_Tstrata_types_Result_62de3c8c::C0(t_125)) };
} else {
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
v_156 = __f0.clone();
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
v_158 = __f0;
t_159 = v_158.f_0.f_5.clone();
t_160 = k_strata_kernel_transition_create_record_3fbdbfd9_u_k34b9ac55();
t_161 = k_strata_kernel_rules_validate_record_0aafab07_u(a1, t_159, v_2, x_82.clone(), t_160, x_4, x_5);
{ let __nm_s = t_161;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_162 = __f0;
t_163 = k_strata_kernel_rules_Validation_into_resu_bdd715b0_u(v_162, v_158.f_6);
x_164 = Tstrata_kernel_transition_Draft { f_0: v_158.f_0, f_1: v_158.f_1, f_2: v_158.f_2, f_3: v_158.f_3, f_4: v_158.f_4, f_5: v_158.f_5, f_6: t_163.f_1, f_7: v_158.f_7 };
{ let __nm_s = t_163.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_165 = __f0;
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
}
__nm_Tstrata_types_Result_9baf6166::C1(__f0) => {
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
}
__nm_Tstrata_types_Result_c5f2d6d6::C1(__f0) => {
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
} else {
t_192 = k_strata_kernel_transition_create_record_3fbdbfd9_u_k3042aa69();
t_193 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(a2.clone())) };
t_194 = k_strata_kernel_transition_create_record_3fbdbfd9_u_kcb18180b();
t_195 = k_strata_kernel_transition_Draft_require_932cbb15_u(t_1.f_1, t_192, t_193, t_194);
{ let __nm_s = t_195.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_196 = __f0;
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
}
r_214 = r_209;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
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
}
__nm_Tstrata_types_Result_da398f44::C1(__f0) => {
v_215 = __f0;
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
let mut t_0: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_1: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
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
let mut t_14: u8 = 0u8;
t_14 = k_strata_kernel_types_Value_is_null_1f043704(a0.f_1);
return ((t_14) ^ (1u8));
}

pub fn k_strata_kernel_transition_define_team_7857f300_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_TeamId, mut a2: Arc<String>) -> Tstd_Tuple2_a1f209cb {
let mut t_0: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_1: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_2: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_3: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_4: u8 = 0u8;
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_12: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_13: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_14: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_15: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_16: Tstd_Option_f234e490 = Tstd_Option_f234e490::__nm_zero();
let mut t_17: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_18: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_19: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut r_20: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut x_21: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut x_22: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_23: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_24: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_25: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_26: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_27: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
t_0 = k_strata_kernel_transition_define_team_7857f300_u_kabdab70c();
t_1 = k_strata_kernel_transition_define_team_7857f300_u_k04fba081();
t_2 = k_strata_kernel_transition_define_team_7857f300_u_k82a1b422();
t_3 = k_strata_kernel_transition_Draft_require_932cbb15_u(a0, t_0, t_1, t_2);
{ let __nm_s = t_3.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_4 = __f0;
t_5 = k_std_str_trim_f3b21b62(a2.clone());
t_6 = __nm_bofu(((__nm_sblen(&*{t_5})) as u128));
t_7 = Big::S(0i64);
t_8 = __nm_beq(t_6, t_7);
if (t_8) != 0 {
t_9 = k_strata_kernel_transition_define_team_7857f300_u_k9864c79a();
t_10 = k_strata_kernel_transition_define_team_7857f300_u_k2fc22221();
t_11 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_9, t_10);
t_12 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_11)) };
r_24 = Tstd_Tuple2_a1f209cb { f_0: t_12, f_1: t_3.f_1 };
} else {
t_13 = t_3.f_1.f_0.clone();
x_14 = t_13.f_5;
t_15 = t_3.f_1.f_0.clone();
t_16 = k_strata_kernel_schema_TenantSchema_team_03cda6cd_u(t_15.f_5, a1.clone());
{ let __nm_s = t_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f234e490::C0 => {
t_17 = k_std_set_empty_f826041f();
t_18 = k_std_set_empty_1c7e9b02();
r_20 = Tstrata_types_TeamDef { f_0: a1, f_1: a2, f_2: t_17, f_3: t_18 };
}
__nm_Tstd_Option_f234e490::C1(__f0) => {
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
let mut t_0: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
t_0 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C2) };
return Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_0)) };
}

pub fn k_strata_kernel_transition_define_team_7857f300_u_k591279d1() -> Tstrata_types_Result_a3dd50c8 { __nm_konst(9803800058095610822u64, "k_strata_kernel_transition_define_team_7857f300_u_k591279d1", k_strata_kernel_transition_define_team_7857f300_u_k591279d1__nm_init) }

fn k_strata_kernel_transition_define_team_7857f300_u_k82a1b422__nm_init() -> Tstrata_kernel_rules_Subject {
let mut t_0: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_1: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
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

pub fn k_strata_kernel_transition_object_def_8a6277c5_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_Action) -> Tstd_Tuple2_c96303f2 {
let mut t_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_2: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: Big = Big::default();
let mut t_10: u32 = 0u32;
let mut t_11: u8 = 0u8;
let mut t_17: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut t_18: u8 = 0u8;
let mut r_19: u8 = 0u8;
let mut r_20: u8 = 0u8;
let mut t_21: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>);
let mut t_22: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_29: Tstrata_types_Result_da398f44 = Tstrata_types_Result_da398f44::__nm_zero();
let mut t_30: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_31: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_32: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_33: u8 = 0u8;
let mut t_34: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_38: Tstrata_types_Result_da398f44 = Tstrata_types_Result_da398f44::__nm_zero();
let mut v_39: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_40: Tstrata_types_Result_da398f44 = Tstrata_types_Result_da398f44::__nm_zero();
let mut r_41: Tstd_Tuple2_c96303f2 = Tstd_Tuple2_c96303f2::__nm_zero();
let mut r_42: Tstd_Tuple2_c96303f2 = Tstd_Tuple2_c96303f2::__nm_zero();
let mut v_43: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_44: Tstrata_types_Result_da398f44 = Tstrata_types_Result_da398f44::__nm_zero();
let mut r_45: Tstd_Tuple2_c96303f2 = Tstd_Tuple2_c96303f2::__nm_zero();
t_0 = a0.f_0.f_5.clone();
t_1 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_2 = k_std_map_get_72d7be2b_u(t_1, t_0.f_1, a1.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_3 = k_std_str_char_len_96e96389(a1.f_0.clone());
t_4 = Big::S(64i64);
t_5 = __nm_ble(t_3, t_4);
if (t_5) != 0 {
t_6 = Big::S(1i64);
t_7 = k_std_str_char_len_96e96389(a1.f_0.clone());
t_8 = __nm_ble(t_6, t_7);
if (t_8) != 0 {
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
t_25 = k_strata_kernel_transition_object_def_8a6277c5_u_k7a812f06();
t_26 = k_strata_kernel_transition_object_def_8a6277c5_u_kc34310f7();
t_27 = __nm_cat(a1.f_0, &*{t_26});
t_28 = k_strata_kernel_transition_Draft_reject_11a534ca_u(a0.clone(), t_25, t_27);
t_29 = Tstrata_types_Result_da398f44 { v: Arc::new(__nm_Tstrata_types_Result_da398f44::C1(t_28)) };
r_42 = Tstd_Tuple2_c96303f2 { f_0: t_29, f_1: a0 };
} else {
t_30 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(a1.clone())) };
t_31 = k_strata_kernel_transition_object_def_8a6277c5_u_k501052ed();
t_32 = k_strata_kernel_transition_Draft_require_932cbb15_u(a0, a2, t_30, t_31);
{ let __nm_s = t_32.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_33 = __f0;
t_34 = k_strata_kernel_transition_object_def_8a6277c5_u_k6492418e();
t_35 = k_strata_kernel_transition_object_def_8a6277c5_u_ke9c923fd();
t_36 = __nm_cat(t_35, &*{a1.f_0});
t_37 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_32.f_1.clone(), t_34, t_36);
t_38 = Tstrata_types_Result_da398f44 { v: Arc::new(__nm_Tstrata_types_Result_da398f44::C1(t_37)) };
r_41 = Tstd_Tuple2_c96303f2 { f_0: t_38, f_1: t_32.f_1 };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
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
let mut t_0: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_1: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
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
let mut t_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
t_13 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
t_14 = k_std_char_is_ascii_digit_17c11b4a(a0);
t_15 = (((a0) == (95u32)) as u8);
t_16 = ((t_14) | (t_15));
return ((t_13) | (t_16));
}

pub fn k_strata_kernel_transition_put_team_8d487d2d_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_TeamDef) -> Tstrata_kernel_transition_Draft {
let mut x_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_2: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut x_4: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_6: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_7: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut t_11: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_12: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_13: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut x_15: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_16: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_17: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut x_18: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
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
let mut t_0: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_5: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_6: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_9: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_13: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_14: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_15: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_18: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_19: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_20: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_21: Tstd_Option_03224bf2 = Tstd_Option_03224bf2::__nm_zero();
let mut t_22: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_26: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_27: Tstrata_types_InvitationDef = Tstrata_types_InvitationDef::__nm_zero();
let mut x_28: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_29: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_33: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_34: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_35: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_38: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: u8 = 0u8;
let mut t_42: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_46: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_47: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_51: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_52: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_53: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_56: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_57: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut r_58: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_59: u8 = 0u8;
let mut t_60: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_61: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_65: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_66: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_67: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_68: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_73: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_74: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_75: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_78: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_79: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_80: u8 = 0u8;
let mut t_81: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_82: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_86: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_87: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut v_88: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_89: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_94: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_95: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_96: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_99: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_100: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_101: u8 = 0u8;
let mut t_102: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_106: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_107: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_108: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_111: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_112: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_113: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_114: i64 = 0i64;
let mut t_115: Big = Big::default();
let mut t_116: Big = Big::default();
let mut t_117: u8 = 0u8;
let mut t_118: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_119: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_120: Arc<String> = Arc::new(String::new());
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_123: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_124: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_125: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_126: Arc<String> = Arc::new(String::new());
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_129: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_130: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_131: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_132: Arc<String> = Arc::new(String::new());
let mut t_133: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_134: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_135: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut r_136: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_137: u8 = 0u8;
let mut t_138: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_139: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_140: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_141: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_142: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_143: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_144: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut t_145: Tstd_Tuple2_2c640bef = Tstd_Tuple2_2c640bef::__nm_zero();
let mut t_146: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_147: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Arc<String> = Arc::new(String::new());
let mut t_150: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_151: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_152: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_153: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_154: Arc<String> = Arc::new(String::new());
let mut t_155: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_156: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_157: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_158: u8 = 0u8;
let mut t_159: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_160: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_161: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_162: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut t_163: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_164: u64 = 0u64;
let mut t_165: u64 = 0u64;
let mut v_167: u8 = 0u8;
let mut t_168: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_169: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_170: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_171: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_172: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_173: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_174: Arc<String> = Arc::new(String::new());
let mut t_175: Arc<String> = Arc::new(String::new());
let mut t_176: Arc<String> = Arc::new(String::new());
let mut t_177: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_178: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_179: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_180: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_181: Arc<String> = Arc::new(String::new());
let mut t_182: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_183: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_184: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_185: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_186: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_187: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_188: u8 = 0u8;
let mut t_189: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_190: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_191: Arc<String> = Arc::new(String::new());
let mut t_192: Arc<String> = Arc::new(String::new());
let mut t_193: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_194: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_195: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_196: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_197: u8 = 0u8;
let mut t_198: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_199: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_200: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
let mut v_201: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_202: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut x_203: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_204: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_205: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_206: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_207: u64 = 0u64;
let mut t_208: u64 = 0u64;
let mut t_210: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut x_211: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_212: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_213: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_214: Tstd_Option_03224bf2 = Tstd_Option_03224bf2::__nm_zero();
let mut v_215: Tstrata_types_InvitationDef = Tstrata_types_InvitationDef::__nm_zero();
let mut t_216: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_217: Tstrata_types_InvitationDef = Tstrata_types_InvitationDef::__nm_zero();
let mut r_218: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_219: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_220: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_221: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_222: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_223: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_224: u8 = 0u8;
let mut t_225: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_226: u8 = 0u8;
let mut x_227: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_228: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_229: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_230: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut x_231: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_232: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_233: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut x_234: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_235: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_236: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut x_237: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_238: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_239: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_240: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_241: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_242: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_243: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_244: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_245: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_246: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_247: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_248: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_249: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_250: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_251: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_252: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_253: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_254: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_255: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_256: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_257: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_258: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_259: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_260: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_261: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_262: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_263: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_264: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_265: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_266: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_267: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
t_0 = a0.f_1.f_1.clone();
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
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
__nm_Tstrata_types_Principal::C1 => {
t_10 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k5d5a15ce();
t_11 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k327f8a14();
t_12 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_10, t_11);
t_13 = { let mut __t = a0.f_6; let __v = t_12; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
x_14 = Tstrata_kernel_transition_Draft { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: t_13, f_7: a0.f_7 };
t_15 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_kd0068ee3();
t_16 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k327f8a14();
t_17 = k_strata_kernel_transition_Draft_reject_11a534ca_u(x_14.clone(), t_15, t_16);
t_18 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_17)) };
r_267 = Tstd_Tuple2_a1f209cb { f_0: t_18, f_1: x_14 };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_19 = __f0;
t_20 = a0.f_0.f_5.clone();
x_21 = k_strata_kernel_schema_TenantSchema_invita_4d0bd579_u(t_20, a1.clone());
{ let __nm_s = x_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_03224bf2::C0 => {
t_22 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k37158ce2();
t_23 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k7084f3da();
t_24 = __nm_cat(t_23, &*{a1.f_0});
t_25 = k_strata_kernel_transition_Draft_reject_11a534ca_u(a0.clone(), t_22, t_24);
t_26 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_25)) };
r_266 = Tstd_Tuple2_a1f209cb { f_0: t_26, f_1: a0 };
}
__nm_Tstd_Option_03224bf2::C1(__f0) => {
v_27 = __f0;
x_28 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(v_27.f_3)) };
t_29 = a0.f_1.f_5.clone();
{ let __nm_s = t_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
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
v_39 = __f0;
t_40 = k_strata_kernel_schema_normalise_address_cdfb9eaa(v_39);
t_41 = __nm_seq(&*{t_40}, &*{v_27.f_1});
if (t_41) != 0 {
t_42 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k4b0325c0();
t_43 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k7877fd66();
t_44 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_ka24de51d();
t_45 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_43, t_44);
t_46 = { let mut __t = a0.f_6; let __v = t_45; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
t_47 = Tstrata_kernel_transition_Draft { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: t_46, f_7: a0.f_7 };
r_57 = Tstd_Tuple2_3701589a { f_0: t_42, f_1: t_47 };
} else {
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
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_58.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_59 = __f0;
{ let __nm_s = v_27.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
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
v_67 = __f0;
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
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_79.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_80 = __f0;
{ let __nm_s = v_27.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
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
v_88 = __f0;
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
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_100.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_101 = __f0;
{ let __nm_s = v_27.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b2614e51::C0 => {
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
v_112 = __f0;
t_113 = r_100.f_1.f_1.clone();
t_114 = t_113.f_3.f_0;
t_115 = __nm_bofs(((t_114) as i128));
t_116 = __nm_bofs(((v_112.f_0) as i128));
t_117 = __nm_blt(t_115, t_116);
if (t_117) != 0 {
t_118 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k4b0325c0();
t_119 = r_100.f_1.f_6.clone();
t_120 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k6b6163f8();
t_121 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_kc5f98e30();
t_122 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_120, t_121);
t_123 = { let mut __t = t_119; let __v = t_122; __nm_push("strata.kernel.transition.redeem_invitation", &mut __t, __v); __t };
t_124 = Tstrata_kernel_transition_Draft { f_6: t_123, ..r_100.f_1 };
r_135 = Tstd_Tuple2_3701589a { f_0: t_118, f_1: t_124 };
} else {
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
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_136.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_137 = __f0;
t_138 = r_136.f_1.f_0.clone();
t_139 = r_136.f_1.f_0.clone();
t_140 = r_136.f_1.f_1.clone();
t_141 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_kbf8ea377();
t_142 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_kc1c078c1();
t_143 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_kae67fdaa();
t_144 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k2cd50f74();
t_145 = k_strata_kernel_rules_authorize_6067ffab_u(t_138, t_139.f_5, x_28.clone(), t_140.f_3, t_141, t_142, t_143, t_144);
if (t_145.f_0) != 0 {
t_146 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k4b0325c0();
r_157 = Tstd_Tuple2_3701589a { f_0: t_146, f_1: r_136.f_1 };
} else {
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
{ let __nm_s = r_157.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_158 = __f0;
t_159 = k_std_set_elements_7ed4fff1(v_27.f_2.clone());
t_160 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k4b0325c0();
t_161 = Tstd_Tuple2_3701589a { f_0: t_160, f_1: r_157.f_1 };
t_162 = t_161;
t_164 = 0u64;
t_165 = (t_159.len() as u64);
'l_L_166: loop {
__nm_tick("strata.kernel.transition.redeem_invitation");
if ((((t_164) >= (t_165)) as u8)) != 0 {
break 'l_L_166;
} else {
}
t_163 = t_159[__nm_ix(t_164)].clone();
{ let __nm_s = t_162.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_167 = __f0;
t_168 = t_162.f_1.f_0.clone();
x_169 = k_strata_kernel_rules_may_confer_3bddaea8_u(t_168, x_28.clone(), t_163.clone());
if (x_169.f_1.clone()) != 0 {
t_170 = k_strata_kernel_transition_redeem_invitati_c8abee67_u_k4b0325c0();
r_184 = Tstd_Tuple2_3701589a { f_0: t_170, f_1: t_162.f_1 };
} else {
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
v_188 = __f0;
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
v_197 = __f0;
t_198 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_199 = t_196.f_1.f_0.clone();
t_200 = k_std_map_get_30473c54_u(t_198, t_199.f_6, v_19.clone());
{ let __nm_s = t_200;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c3522f9c::C0 => {
r_202 = k_std_set_empty_1c7e9b02();
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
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
v_224 = __f0;
t_225 = k_strata_kernel_transition_require_an_owne_0cfe2d36_u(t_196.f_1.clone(), x_222.clone(), x_219.clone());
{ let __nm_s = t_225;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_226 = __f0;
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
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_251 = __f0;
t_252 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_251)) };
r_253 = Tstd_Tuple2_a1f209cb { f_0: t_252, f_1: r_157.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_256 = r_253;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_254 = __f0;
t_255 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_254)) };
r_256 = Tstd_Tuple2_a1f209cb { f_0: t_255, f_1: r_136.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_259 = r_256;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_257 = __f0;
t_258 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_257)) };
r_259 = Tstd_Tuple2_a1f209cb { f_0: t_258, f_1: r_100.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_262 = r_259;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_260 = __f0;
t_261 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_260)) };
r_262 = Tstd_Tuple2_a1f209cb { f_0: t_261, f_1: r_79.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_265 = r_262;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_263 = __f0;
t_264 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(v_263)) };
r_265 = Tstd_Tuple2_a1f209cb { f_0: t_264, f_1: r_58.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_266 = r_265;
}
_ => {
__nm_trap();
}
}
}
r_267 = r_266;
}
_ => {
__nm_trap();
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
let mut t_0: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_1: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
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
let mut t_0: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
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

pub fn k_strata_kernel_transition_require_an_owne_0cfe2d36_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstd_Map_b4c7e4e8, mut a2: Tstrata_types_TenantSchema) -> Tstrata_types_Result_bf6b37d9 {
let mut t_0: Big = Big::default();
let mut t_1: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_2: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_3: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_14: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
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
let mut t_0: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_1: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_2: Tstd_Tuple2_aa4f8bcf = Tstd_Tuple2_aa4f8bcf::__nm_zero();
let mut t_3: Tstd_Tuple2_aa4f8bcf = Tstd_Tuple2_aa4f8bcf::__nm_zero();
let mut t_4: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_5: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_6: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_7: Tstd_Tuple2_aa4f8bcf = Tstd_Tuple2_aa4f8bcf::__nm_zero();
let mut t_8: Tstd_Tuple2_aa4f8bcf = Tstd_Tuple2_aa4f8bcf::__nm_zero();
let mut t_9: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_10: Arc<String> = Arc::new(String::new());
let mut t_11: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_12: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_13: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_14: Arc<String> = Arc::new(String::new());
let mut t_15: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_16: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_17: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
t_0 = a0.f_0.f_6.clone();
t_1 = a0.f_0.f_5.clone();
t_2 = Tstd_Tuple2_aa4f8bcf { f_0: t_0, f_1: t_1 };
t_3 = Tstd_Tuple2_aa4f8bcf { f_0: a1.clone(), f_1: a2.clone() };
t_4 = k_strata_kernel_agents_made_by_b9c03b91_u(t_2, t_3);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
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

pub fn k_strata_kernel_transition_revoke_invitati_de52533c_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_InvitationId) -> Tstd_Tuple2_a1f209cb {
let mut t_0: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_1: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_2: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_3: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_4: u8 = 0u8;
let mut t_5: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_6: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_9: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_10: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_13: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_14: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_15: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_16: Tstd_Option_03224bf2 = Tstd_Option_03224bf2::__nm_zero();
let mut t_17: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_21: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_22: Tstrata_types_InvitationDef = Tstrata_types_InvitationDef::__nm_zero();
let mut v_23: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_24: u8 = 0u8;
let mut t_25: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_28: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_29: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_30: u8 = 0u8;
let mut t_31: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_34: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_35: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_36: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_37: u8 = 0u8;
let mut t_38: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_39: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_40: Tstd_Option_03224bf2 = Tstd_Option_03224bf2::__nm_zero();
let mut v_41: Tstrata_types_InvitationDef = Tstrata_types_InvitationDef::__nm_zero();
let mut t_42: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_43: Tstrata_types_InvitationDef = Tstrata_types_InvitationDef::__nm_zero();
let mut r_44: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_45: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_46: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_47: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_48: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut x_49: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_50: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_51: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_52: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_53: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_54: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_55: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_56: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_57: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_58: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_59: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_60: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
t_0 = k_strata_kernel_transition_revoke_invitati_de52533c_u_k844fb45d();
t_1 = k_strata_kernel_transition_revoke_invitati_de52533c_u_ka655b08a();
t_2 = k_strata_kernel_transition_revoke_invitati_de52533c_u_k73ebe6af();
t_3 = k_strata_kernel_transition_Draft_require_932cbb15_u(a0, t_0, t_1, t_2);
{ let __nm_s = t_3.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_4 = __f0;
t_5 = t_3.f_1.f_1.clone();
{ let __nm_s = t_5.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
t_6 = k_strata_kernel_transition_revoke_invitati_de52533c_u_kece13fb7();
t_7 = k_strata_kernel_transition_revoke_invitati_de52533c_u_ke7cc5f55();
t_8 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_6, t_7);
t_9 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_8)) };
r_57 = Tstd_Tuple2_a1f209cb { f_0: t_9, f_1: t_3.f_1 };
}
__nm_Tstrata_types_Principal::C1 => {
t_10 = k_strata_kernel_transition_revoke_invitati_de52533c_u_kece13fb7();
t_11 = k_strata_kernel_transition_revoke_invitati_de52533c_u_ke7cc5f55();
t_12 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_10, t_11);
t_13 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_12)) };
r_57 = Tstd_Tuple2_a1f209cb { f_0: t_13, f_1: t_3.f_1 };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_14 = __f0;
t_15 = t_3.f_1.f_0.clone();
x_16 = k_strata_kernel_schema_TenantSchema_invita_4d0bd579_u(t_15.f_5, a1.clone());
{ let __nm_s = x_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_03224bf2::C0 => {
t_17 = k_strata_kernel_transition_revoke_invitati_de52533c_u_kece13fb7();
t_18 = k_strata_kernel_transition_revoke_invitati_de52533c_u_k825de0bc();
t_19 = __nm_cat(t_18, &*{a1.f_0});
t_20 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_17, t_19);
t_21 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_20)) };
r_56 = Tstd_Tuple2_a1f209cb { f_0: t_21, f_1: t_3.f_1 };
}
__nm_Tstd_Option_03224bf2::C1(__f0) => {
v_22 = __f0;
{ let __nm_s = v_22.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_24 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_23 = __f0;
r_24 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_24) != 0 {
t_25 = k_strata_kernel_transition_revoke_invitati_de52533c_u_kece13fb7();
t_26 = k_strata_kernel_transition_revoke_invitati_de52533c_u_k2de1c076();
t_27 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_25, t_26);
t_28 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_27)) };
r_55 = Tstd_Tuple2_a1f209cb { f_0: t_28, f_1: t_3.f_1 };
} else {
{ let __nm_s = v_22.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_30 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_29 = __f0;
r_30 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_30) != 0 {
t_31 = k_strata_kernel_transition_revoke_invitati_de52533c_u_kece13fb7();
t_32 = k_strata_kernel_transition_revoke_invitati_de52533c_u_ke7c60874();
t_33 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_31, t_32);
t_34 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_33)) };
r_54 = Tstd_Tuple2_a1f209cb { f_0: t_34, f_1: t_3.f_1 };
} else {
t_35 = k_std_set_elements_7ed4fff1(v_22.f_2);
t_36 = k_strata_kernel_transition_require_conferr_c2af8fb6_u(t_3.f_1, t_35);
{ let __nm_s = t_36.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_37 = __f0;
t_38 = t_36.f_1.f_0.clone();
x_39 = t_38.f_5;
x_40 = k_strata_kernel_schema_TenantSchema_invita_d937a4e4_u(x_39.clone(), a1.clone());
{ let __nm_s = x_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_03224bf2::C0 => {
r_44 = x_39;
}
__nm_Tstd_Option_03224bf2::C1(__f0) => {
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
__nm_trap();
}
}
}
r_60 = r_57;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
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
let mut t_0: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
t_0 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C2) };
return Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_0)) };
}

pub fn k_strata_kernel_transition_revoke_invitati_de52533c_u_k3c4c3c98() -> Tstrata_types_Result_a3dd50c8 { __nm_konst(4748245252554786551u64, "k_strata_kernel_transition_revoke_invitati_de52533c_u_k3c4c3c98", k_strata_kernel_transition_revoke_invitati_de52533c_u_k3c4c3c98__nm_init) }

fn k_strata_kernel_transition_revoke_invitati_de52533c_u_k73ebe6af__nm_init() -> Tstrata_kernel_rules_Subject {
let mut t_0: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_1: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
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
let mut t_0: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_1: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_2: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_3: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_4: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_5: u8 = 0u8;
let mut t_6: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Big = Big::default();
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_15: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut v_16: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_17: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut r_18: Tstd_Tuple2_53075dca = Tstd_Tuple2_53075dca::__nm_zero();
let mut v_19: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_20: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut r_21: Tstd_Tuple2_53075dca = Tstd_Tuple2_53075dca::__nm_zero();
let mut v_22: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_23: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut r_24: Tstd_Tuple2_53075dca = Tstd_Tuple2_53075dca::__nm_zero();
t_0 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a1, a2.clone(), a3.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_1 = __f0;
{ let __nm_s = v_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
t_2 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(a2.clone())) };
t_3 = k_strata_kernel_transition_stored_92b5147f_u_k9ae88540();
t_4 = k_strata_kernel_transition_Draft_require_932cbb15_u(a0, a4, t_2, t_3);
{ let __nm_s = t_4.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_5 = __f0;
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
let mut t_0: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_1: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_1 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
return Tstrata_kernel_rules_Subject { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_transition_stored_92b5147f_u_k9ae88540() -> Tstrata_kernel_rules_Subject { __nm_konst(8186703438852470020u64, "k_strata_kernel_transition_stored_92b5147f_u_k9ae88540", k_strata_kernel_transition_stored_92b5147f_u_k9ae88540__nm_init) }

pub fn k_strata_kernel_transition_team_member_9506b316_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_TeamId, mut a2: Tstrata_types_PrincipalId, mut a3: u8) -> Tstd_Tuple2_a1f209cb {
let mut t_0: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_1: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_2: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_3: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_4: u8 = 0u8;
let mut t_5: Tstrata_types_Result_1c10e43d = Tstrata_types_Result_1c10e43d::__nm_zero();
let mut v_6: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_7: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_8: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_9: u8 = 0u8;
let mut t_10: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_11: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut r_12: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut x_13: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut x_14: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_15: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_16: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_17: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_18: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_19: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_20: u8 = 0u8;
let mut t_21: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_22: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_23: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_24: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_25: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut x_26: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: u8 = 0u8;
let mut t_30: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_31: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut r_32: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_33: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut x_34: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut x_35: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_36: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_37: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_38: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_39: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut t_40: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_41: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_42: u8 = 0u8;
let mut t_43: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_44: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_45: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_46: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_47: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut x_48: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_49: Big = Big::default();
let mut t_50: Big = Big::default();
let mut t_51: u8 = 0u8;
let mut t_52: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_53: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut r_54: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut r_55: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut x_56: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut x_57: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_58: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_59: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_60: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_61: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_62: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_63: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_64: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_65: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_66: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_67: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_68: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_69: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_70: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_71: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
t_0 = k_strata_kernel_transition_team_member_9506b316_u_k99cf1bdc();
t_1 = k_strata_kernel_transition_team_member_9506b316_u_kc51164b3();
t_2 = k_strata_kernel_transition_team_member_9506b316_u_kf05fa2c9();
t_3 = k_strata_kernel_transition_Draft_require_932cbb15_u(a0, t_0, t_1, t_2);
{ let __nm_s = t_3.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_4 = __f0;
t_5 = k_strata_kernel_transition_team_of_9e81689b_u(t_3.f_1.clone(), a1);
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c10e43d::C0(__f0) => {
v_6 = __f0;
t_7 = k_std_set_elements_7ed4fff1(v_6.f_3.clone());
t_8 = k_strata_kernel_transition_require_conferr_c2af8fb6_u(t_3.f_1, t_7);
{ let __nm_s = t_8.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_9 = __f0;
if (a3) != 0 {
t_10 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
r_12 = k_std_set_insert_76d61f50_u(t_10, v_6.f_2, a2.clone());
} else {
t_11 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
r_12 = k_std_set_remove_f37f5f55_u(t_11, v_6.f_2, a2.clone());
}
x_13 = r_12;
x_14 = Tstrata_types_TeamDef { f_0: v_6.f_0, f_1: v_6.f_1, f_2: x_13, f_3: v_6.f_3 };
t_15 = t_8.f_1.f_0.clone();
x_16 = t_15.f_5;
x_17 = k_strata_kernel_schema_TenantSchema_put_te_b4ec7810_u(x_16.clone(), x_14.clone());
if (a3) != 0 {
t_18 = t_8.f_1.f_0.clone();
t_19 = k_strata_kernel_transition_require_duties__361bdafa_u(t_8.f_1.clone(), t_18.f_6, x_17.clone());
{ let __nm_s = t_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_20 = __f0;
t_21 = t_8.f_1.f_0.clone();
x_22 = k_strata_kernel_rules_assigned_roles_a8e09eeb_u(t_21.f_6, x_17, a2.clone());
if (a3) != 0 {
r_33 = t_8.f_1;
} else {
t_23 = t_8.f_1.f_4.clone();
t_24 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C2(a2.clone(), x_22.clone())) };
t_25 = { let mut __t = t_23; let __v = t_24; __nm_push("strata.kernel.transition.team_member", &mut __t, __v); __t };
x_26 = Tstrata_kernel_transition_Draft { f_4: t_25, ..t_8.f_1 };
t_27 = k_std_set_size_906a4d9b(x_22);
t_28 = Big::S(0i64);
t_29 = __nm_beq(t_27, t_28);
if (t_29) != 0 {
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
t_40 = t_8.f_1.f_0.clone();
t_41 = k_strata_kernel_transition_require_an_owne_0cfe2d36_u(t_8.f_1.clone(), t_40.f_6, x_17.clone());
{ let __nm_s = t_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_42 = __f0;
t_43 = t_8.f_1.f_0.clone();
x_44 = k_strata_kernel_rules_assigned_roles_a8e09eeb_u(t_43.f_6, x_17, a2.clone());
if (a3) != 0 {
r_55 = t_8.f_1;
} else {
t_45 = t_8.f_1.f_4.clone();
t_46 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C2(a2.clone(), x_44.clone())) };
t_47 = { let mut __t = t_45; let __v = t_46; __nm_push("strata.kernel.transition.team_member", &mut __t, __v); __t };
x_48 = Tstrata_kernel_transition_Draft { f_4: t_47, ..t_8.f_1 };
t_49 = k_std_set_size_906a4d9b(x_44);
t_50 = Big::S(0i64);
t_51 = __nm_beq(t_49, t_50);
if (t_51) != 0 {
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
let mut t_0: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
t_0 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C2) };
return Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C0(t_0)) };
}

pub fn k_strata_kernel_transition_team_member_9506b316_u_kcb7ee0f1() -> Tstrata_types_Result_a3dd50c8 { __nm_konst(15754350653652097241u64, "k_strata_kernel_transition_team_member_9506b316_u_kcb7ee0f1", k_strata_kernel_transition_team_member_9506b316_u_kcb7ee0f1__nm_init) }

fn k_strata_kernel_transition_team_member_9506b316_u_kf05fa2c9__nm_init() -> Tstrata_kernel_rules_Subject {
let mut t_0: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_1: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_1 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
return Tstrata_kernel_rules_Subject { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_transition_team_member_9506b316_u_kf05fa2c9() -> Tstrata_kernel_rules_Subject { __nm_konst(15606761139056161798u64, "k_strata_kernel_transition_team_member_9506b316_u_kf05fa2c9", k_strata_kernel_transition_team_member_9506b316_u_kf05fa2c9__nm_init) }

pub fn k_strata_kernel_transition_team_of_9e81689b_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_TeamId) -> Tstrata_types_Result_1c10e43d {
let mut t_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Tstd_Option_f234e490 = Tstd_Option_f234e490::__nm_zero();
let mut t_2: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_6: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut r_7: Tstrata_types_Result_1c10e43d = Tstrata_types_Result_1c10e43d::__nm_zero();
t_0 = a0.f_0.f_5.clone();
t_1 = k_strata_kernel_schema_TenantSchema_team_03cda6cd_u(t_0, a1.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f234e490::C0 => {
t_2 = k_strata_kernel_transition_team_of_9e81689b_u_k1403807c();
t_3 = k_strata_kernel_transition_team_of_9e81689b_u_k05c1620a();
t_4 = __nm_cat(t_3, &*{a1.f_0});
t_5 = k_strata_kernel_transition_Draft_reject_11a534ca_u(a0, t_2, t_4);
r_7 = Tstrata_types_Result_1c10e43d { v: Arc::new(__nm_Tstrata_types_Result_1c10e43d::C1(t_5)) };
}
__nm_Tstd_Option_f234e490::C1(__f0) => {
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
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_transition_team_principal_7f05087d_kc693b011();
t_1 = __nm_cat(t_0, &*{a0.f_0});
return Tstrata_types_PrincipalId { f_0: t_1 };
}

fn k_strata_kernel_transition_team_principal_7f05087d_kc693b011__nm_init() -> Arc<String> {
return Arc::new(String::from("team:"));
}

pub fn k_strata_kernel_transition_team_principal_7f05087d_kc693b011() -> Arc<String> { __nm_konst(18222970134993084341u64, "k_strata_kernel_transition_team_principal_7f05087d_kc693b011", k_strata_kernel_transition_team_principal_7f05087d_kc693b011__nm_init) }

pub fn k_strata_kernel_transition_team_role_b7431923_u(mut a0: Tstrata_kernel_transition_Draft, mut a1: Tstrata_types_TeamId, mut a2: Tstrata_types_RoleId, mut a3: u8) -> Tstd_Tuple2_a1f209cb {
let mut t_0: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_1: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_2: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_3: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_4: u8 = 0u8;
let mut t_5: Tstrata_types_Result_1c10e43d = Tstrata_types_Result_1c10e43d::__nm_zero();
let mut v_6: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_7: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_9: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_16: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_17: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_18: u8 = 0u8;
let mut t_19: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_22: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut t_23: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_25: Tstd_Tuple2_3701589a = Tstd_Tuple2_3701589a::__nm_zero();
let mut v_26: u8 = 0u8;
let mut x_27: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_28: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_29: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut r_30: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut x_31: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut x_32: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_33: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_34: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_35: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_36: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_37: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_38: u8 = 0u8;
let mut t_39: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_40: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_41: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_42: u64 = 0u64;
let mut t_43: u64 = 0u64;
let mut t_45: u8 = 0u8;
let mut t_46: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_47: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_48: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
let mut v_49: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_50: Big = Big::default();
let mut t_51: Big = Big::default();
let mut r_52: u8 = 0u8;
let mut t_53: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_54: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_55: Big = Big::default();
let mut t_56: Big = Big::default();
let mut t_57: u8 = 0u8;
let mut t_58: u8 = 0u8;
let mut t_59: u8 = 0u8;
let mut t_60: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_61: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut r_62: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut x_63: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut x_64: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_65: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_66: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_67: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_68: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut t_69: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_70: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_71: u8 = 0u8;
let mut t_72: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_73: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_74: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_75: u64 = 0u64;
let mut t_76: u64 = 0u64;
let mut t_78: u8 = 0u8;
let mut t_79: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_80: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_81: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
let mut v_82: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_83: Big = Big::default();
let mut t_84: Big = Big::default();
let mut r_85: u8 = 0u8;
let mut t_86: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_87: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_88: Big = Big::default();
let mut t_89: Big = Big::default();
let mut t_90: u8 = 0u8;
let mut t_91: u8 = 0u8;
let mut t_92: u8 = 0u8;
let mut t_93: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_94: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut r_95: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut x_96: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut x_97: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_98: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut v_99: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_100: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_101: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_102: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_103: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_104: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_105: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_106: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut r_107: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_108: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_109: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_110: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
let mut v_111: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_112: Tstrata_types_Result_a3dd50c8 = Tstrata_types_Result_a3dd50c8::__nm_zero();
let mut r_113: Tstd_Tuple2_a1f209cb = Tstd_Tuple2_a1f209cb::__nm_zero();
t_0 = k_strata_kernel_transition_team_role_b7431923_u_ke18236d0();
t_1 = k_strata_kernel_transition_team_role_b7431923_u_k32dbaeac();
t_2 = k_strata_kernel_transition_team_role_b7431923_u_k2e53e5ce();
t_3 = k_strata_kernel_transition_Draft_require_932cbb15_u(a0, t_0, t_1, t_2);
{ let __nm_s = t_3.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_4 = __f0;
t_5 = k_strata_kernel_transition_team_of_9e81689b_u(t_3.f_1.clone(), a1);
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c10e43d::C0(__f0) => {
v_6 = __f0;
t_7 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_8 = t_3.f_1.f_0.clone();
t_9 = t_8.f_5.f_2;
t_10 = k_std_map_has_17017063_u(t_7, t_9, a2.clone());
t_11 = ((t_10) ^ (1u8));
if (t_11) != 0 {
t_12 = k_strata_kernel_transition_team_role_b7431923_u_kb3f4757f();
t_13 = k_strata_kernel_transition_team_role_b7431923_u_k8f7a5200();
t_14 = __nm_cat(t_13, &*{a2.f_0});
t_15 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_12, t_14);
t_16 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_15)) };
r_107 = Tstd_Tuple2_a1f209cb { f_0: t_16, f_1: t_3.f_1 };
} else {
t_17 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_18 = k_strata_types_RoleId_eq_72a603d0_u(a2.clone(), t_17);
if (t_18) != 0 {
t_19 = k_strata_kernel_transition_team_role_b7431923_u_k959332ce();
t_20 = k_strata_kernel_transition_team_role_b7431923_u_kb3c8966e();
t_21 = k_strata_kernel_transition_Draft_reject_11a534ca_u(t_3.f_1.clone(), t_19, t_20);
t_22 = Tstrata_types_Result_a3dd50c8 { v: Arc::new(__nm_Tstrata_types_Result_a3dd50c8::C1(t_21)) };
r_106 = Tstd_Tuple2_a1f209cb { f_0: t_22, f_1: t_3.f_1 };
} else {
t_23 = k_strata_kernel_transition_team_role_b7431923_u_ke80288ef();
t_24 = { let mut __t = t_23; let __v = a2.clone(); __nm_push("strata.kernel.transition.team_role", &mut __t, __v); __t };
t_25 = k_strata_kernel_transition_require_conferr_c2af8fb6_u(t_3.f_1, t_24);
{ let __nm_s = t_25.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_26 = __f0;
x_27 = v_6.f_3;
if (a3) != 0 {
t_28 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
r_30 = k_std_set_insert_d807bca6_u(t_28, x_27, a2);
} else {
t_29 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
r_30 = k_std_set_remove_4e204902_u(t_29, x_27, a2);
}
x_31 = r_30;
x_32 = Tstrata_types_TeamDef { f_0: v_6.f_0, f_1: v_6.f_1, f_2: v_6.f_2.clone(), f_3: x_31 };
t_33 = t_25.f_1.f_0.clone();
x_34 = t_33.f_5;
x_35 = k_strata_kernel_schema_TenantSchema_put_te_b4ec7810_u(x_34.clone(), x_32.clone());
if (a3) != 0 {
t_36 = t_25.f_1.f_0.clone();
t_37 = k_strata_kernel_transition_require_duties__361bdafa_u(t_25.f_1.clone(), t_36.f_6, x_35.clone());
{ let __nm_s = t_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_38 = __f0;
t_39 = k_std_set_elements_46e3272e(v_6.f_2);
t_40 = t_25.f_1.clone();
t_42 = 0u64;
t_43 = (t_39.len() as u64);
'l_L_44: loop {
__nm_tick("strata.kernel.transition.team_role");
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
t_69 = t_25.f_1.f_0.clone();
t_70 = k_strata_kernel_transition_require_an_owne_0cfe2d36_u(t_25.f_1.clone(), t_69.f_6, x_35.clone());
{ let __nm_s = t_70;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_71 = __f0;
t_72 = k_std_set_elements_46e3272e(v_6.f_2);
t_73 = t_25.f_1.clone();
t_75 = 0u64;
t_76 = (t_72.len() as u64);
'l_L_77: loop {
__nm_tick("strata.kernel.transition.team_role");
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
}
r_110 = r_107;
}
__nm_Tstrata_types_Result_1c10e43d::C1(__f0) => {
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
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_111 = __f0;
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
let mut t_0: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_1: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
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
let mut t_0: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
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

fn k_strata_kernel_transition_update_record_207d0249_u_k23d8f242__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C2) };
}

pub fn k_strata_kernel_transition_update_record_207d0249_u_k23d8f242() -> Tstrata_types_Action { __nm_konst(12964505869844664770u64, "k_strata_kernel_transition_update_record_207d0249_u_k23d8f242", k_strata_kernel_transition_update_record_207d0249_u_k23d8f242__nm_init) }

fn k_strata_kernel_transition_update_record_207d0249_u_kc6dcd30e__nm_init() -> Tstd_Option_ccceeea5 {
return Tstd_Option_ccceeea5 { v: Arc::new(__nm_Tstd_Option_ccceeea5::C0) };
}

pub fn k_strata_kernel_transition_update_record_207d0249_u_kc6dcd30e() -> Tstd_Option_ccceeea5 { __nm_konst(8007139326028612159u64, "k_strata_kernel_transition_update_record_207d0249_u_kc6dcd30e", k_strata_kernel_transition_update_record_207d0249_u_kc6dcd30e__nm_init) }

pub fn k_strata_kernel_transition_update_record_l_981b729d_u(mut a0: Arc<Vec<Tstrata_types_WorkflowDef>>, mut a1: Tstd_Set_a4e5261e, mut a2: Tstrata_types_Record, mut a3: Tstrata_types_Timestamp, mut a4: Tstrata_types_Principal, mut a5: Tstrata_kernel_rules_Lookup, mut a6: Tstd_Tuple4_f68b2802) -> Tstd_Tuple2_3e8245b2 {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Tstd_Tuple2_020fa183 = Tstd_Tuple2_020fa183::__nm_zero();
let mut t_3: Tstrata_types_Result_c0ca0c52 = Tstrata_types_Result_c0ca0c52::__nm_zero();
let mut t_4: Big = Big::default();
let mut x_5: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut x_6: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut x_7: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_8: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut x_9: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_10: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Tstd_Tuple4_f68b2802 = Tstd_Tuple4_f68b2802::__nm_zero();
let mut t_15: Arc<String> = Arc::new(String::new());
let mut x_16: Arc<String> = Arc::new(String::new());
let mut t_17: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_18: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_19: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_20: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_21: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_22: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_23: Tstd_Tuple3_4ee3b64b = Tstd_Tuple3_4ee3b64b::__nm_zero();
let mut x_24: Tstrata_types_Result_8a7c19ee = Tstrata_types_Result_8a7c19ee::__nm_zero();
let mut v_25: Tstd_Tuple2_f84b82fa = Tstd_Tuple2_f84b82fa::__nm_zero();
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: u8 = 0u8;
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_36: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: u64 = 0u64;
let mut t_39: u64 = 0u64;
let mut v_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut r_45: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_46: Arc<String> = Arc::new(String::new());
let mut r_47: Arc<String> = Arc::new(String::new());
let mut r_48: Arc<String> = Arc::new(String::new());
let mut x_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_51: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_52: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_53: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_54: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_55: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_56: Tstrata_types_Result_c0ca0c52 = Tstrata_types_Result_c0ca0c52::__nm_zero();
let mut v_57: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_58: Tstd_Tuple2_29092c41 = Tstd_Tuple2_29092c41::__nm_zero();
let mut x_59: Tstrata_types_Result_b424fc29 = Tstrata_types_Result_b424fc29::__nm_zero();
let mut v_60: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_61: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_62: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_63: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_64: u64 = 0u64;
let mut t_65: u64 = 0u64;
let mut t_67: u8 = 0u8;
let mut t_68: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_69: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut r_70: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_71: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_72: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_73: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_81: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_82: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut t_83: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut x_84: Tstd_Map_8ccc5199 = Tstd_Map_8ccc5199::__nm_zero();
let mut t_85: Big = Big::default();
let mut t_86: Big = Big::default();
let mut t_87: Tstd_Tuple4_f68b2802 = Tstd_Tuple4_f68b2802::__nm_zero();
let mut v_88: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_89: Tstrata_types_Result_c0ca0c52 = Tstrata_types_Result_c0ca0c52::__nm_zero();
let mut r_90: Tstd_Tuple2_3e8245b2 = Tstd_Tuple2_3e8245b2::__nm_zero();
let mut r_91: Tstd_Tuple2_3e8245b2 = Tstd_Tuple2_3e8245b2::__nm_zero();
let mut v_92: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_93: Tstrata_types_Result_c0ca0c52 = Tstrata_types_Result_c0ca0c52::__nm_zero();
let mut r_94: Tstd_Tuple2_3e8245b2 = Tstd_Tuple2_3e8245b2::__nm_zero();
let mut r_95: Tstd_Tuple2_3e8245b2 = Tstd_Tuple2_3e8245b2::__nm_zero();
let mut r_96: Tstd_Tuple2_3e8245b2 = Tstd_Tuple2_3e8245b2::__nm_zero();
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
t_1 = __nm_ble(t_0, a6.f_0.clone());
if (t_1) != 0 {
t_2 = Tstd_Tuple2_020fa183 { f_0: a6.f_2, f_1: a6.f_3 };
t_3 = Tstrata_types_Result_c0ca0c52 { v: Arc::new(__nm_Tstrata_types_Result_c0ca0c52::C0(t_2)) };
r_96 = Tstd_Tuple2_3e8245b2 { f_0: t_3, f_1: a6.f_1 };
} else {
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
v_25 = __f0;
{ let __nm_s = v_25.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2911ac7::C0 => {
t_26 = __nm_bofu((((v_25.f_1.len() as u64)) as u128));
t_27 = Big::S(0i64);
t_28 = __nm_beq(t_26, t_27);
if (t_28) != 0 {
t_29 = k_strata_kernel_transition_update_record_l_981b729d_u_k4134a71f();
t_30 = k_strata_kernel_debug_types_Value_e585e563(x_9);
t_31 = __nm_cat(t_29, &*{t_30});
t_32 = k_strata_kernel_transition_update_record_l_981b729d_u_kc8d59ff4();
t_33 = __nm_cat(t_31, &*{t_32});
t_34 = k_strata_kernel_debug_types_Value_e585e563(x_10);
r_48 = __nm_cat(t_33, &*{t_34});
} else {
t_35 = k_strata_kernel_transition_update_record_l_981b729d_u_k37e22af1();
t_36 = t_35;
t_38 = 0u64;
t_39 = (v_25.f_1.len() as u64);
'l_L_40: loop {
__nm_tick("strata.kernel.transition.update_record/loop0");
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
}
__nm_Tstd_Option_f2911ac7::C1(__f0) => {
v_57 = __f0;
t_58 = k_strata_kernel_transition_update_record_l_981b729d_u_k27aa8b11();
x_59 = k_strata_kernel_transition_update_record_l_f6c2f177_u(v_57.clone(), x_22, a6.f_1.clone(), t_58);
{ let __nm_s = x_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b424fc29::C0(__f0) => {
v_60 = __f0;
t_61 = a6.f_2.f_6.clone();
t_62 = t_61;
t_64 = 0u64;
t_65 = (v_60.len() as u64);
'l_L_66: loop {
__nm_tick("strata.kernel.transition.update_record/loop0");
if ((((t_64) >= (t_65)) as u8)) != 0 {
break 'l_L_66;
} else {
}
t_63 = v_60[__nm_ix(t_64)].clone();
t_67 = k_strata_kernel_types_Value_is_null_1f043704(t_63.f_1.clone());
if (t_67) != 0 {
t_68 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_70 = k_std_map_remove_2e3a8cee_u(t_68, t_62, t_63.f_0);
} else {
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
let mut t_0: Big = Big::default();
let mut t_1: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = Arc::new(Vec::<Tstd_Tuple2_dbd99d95>::new());
return Tstd_Tuple2_29092c41 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_transition_update_record_l_981b729d_u_k27aa8b11() -> Tstd_Tuple2_29092c41 { __nm_konst(8493081005891049031u64, "k_strata_kernel_transition_update_record_l_981b729d_u_k27aa8b11", k_strata_kernel_transition_update_record_l_981b729d_u_k27aa8b11__nm_init) }

fn k_strata_kernel_transition_update_record_l_981b729d_u_k32fa0fba__nm_init() -> Tstd_Tuple3_4ee3b64b {
let mut t_0: Big = Big::default();
let mut t_1: Tstd_Option_f2911ac7 = Tstd_Option_f2911ac7::__nm_zero();
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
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

pub fn k_strata_kernel_transition_update_record_l_c19f7220_u(mut a0: Tstrata_kernel_expr_Env, mut a1: Tstrata_types_Value, mut a2: Tstrata_types_Value, mut a3: Arc<Vec<Tstrata_types_WorkflowTransition>>, mut a4: Tstd_Tuple3_4ee3b64b) -> Tstrata_types_Result_8a7c19ee {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut v_2: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut r_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: Tstd_Tuple2_f84b82fa = Tstd_Tuple2_f84b82fa::__nm_zero();
let mut t_6: Big = Big::default();
let mut x_7: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>);
let mut t_9: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_10: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>);
let mut t_14: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_15: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: Tstd_Tuple3_4ee3b64b = Tstd_Tuple3_4ee3b64b::__nm_zero();
let mut t_22: Tstd_Option_f2911ac7 = Tstd_Option_f2911ac7::__nm_zero();
let mut t_23: Tstd_Tuple2_f84b82fa = Tstd_Tuple2_f84b82fa::__nm_zero();
let mut v_24: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_25: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_26: u8 = 0u8;
let mut t_27: Tstd_Option_f2911ac7 = Tstd_Option_f2911ac7::__nm_zero();
let mut t_28: Tstd_Tuple2_f84b82fa = Tstd_Tuple2_f84b82fa::__nm_zero();
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_34: Tstd_Tuple3_4ee3b64b = Tstd_Tuple3_4ee3b64b::__nm_zero();
let mut r_35: Tstrata_types_Result_8a7c19ee = Tstrata_types_Result_8a7c19ee::__nm_zero();
let mut v_36: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_37: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_45: Tstd_Tuple3_4ee3b64b = Tstd_Tuple3_4ee3b64b::__nm_zero();
let mut v_46: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_47: Tstrata_types_Result_8a7c19ee = Tstrata_types_Result_8a7c19ee::__nm_zero();
let mut r_48: Tstrata_types_Result_8a7c19ee = Tstrata_types_Result_8a7c19ee::__nm_zero();
let mut r_49: Tstrata_types_Result_8a7c19ee = Tstrata_types_Result_8a7c19ee::__nm_zero();
let mut r_50: Tstrata_types_Result_8a7c19ee = Tstrata_types_Result_8a7c19ee::__nm_zero();
let mut r_51: Tstrata_types_Result_8a7c19ee = Tstrata_types_Result_8a7c19ee::__nm_zero();
let mut tcp_a0: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut tcp_a1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut tcp_a2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut tcp_a3: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut tcp_a4: Tstd_Tuple3_4ee3b64b = Tstd_Tuple3_4ee3b64b::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.transition.update_record/loop0/loop0");
t_0 = __nm_bofu((((a3.len() as u64)) as u128));
t_1 = __nm_ble(t_0, a4.f_0.clone());
{ let __nm_s = a4.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2911ac7::C0 => {
r_3 = 0u8;
}
__nm_Tstd_Option_f2911ac7::C1(__f0) => {
v_2 = __f0.clone();
r_3 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_4 = ((t_1) | (r_3));
if (t_4) != 0 {
t_5 = Tstd_Tuple2_f84b82fa { f_0: a4.f_1, f_1: a4.f_2 };
r_51 = Tstrata_types_Result_8a7c19ee { v: Arc::new(__nm_Tstrata_types_Result_8a7c19ee::C0(t_5)) };
} else {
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
{ let __nm_s = x_7.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_22 = Tstd_Option_f2911ac7 { v: Arc::new(__nm_Tstd_Option_f2911ac7::C1(x_7)) };
t_23 = Tstd_Tuple2_f84b82fa { f_0: t_22, f_1: a4.f_2 };
r_49 = Tstrata_types_Result_8a7c19ee { v: Arc::new(__nm_Tstrata_types_Result_8a7c19ee::C0(t_23)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_24 = __f0.clone();
t_25 = k_strata_kernel_expr_holds_7b3c8b1f_u(v_24.clone(), a0.clone());
{ let __nm_s = t_25;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_26 = __f0;
if (v_26) != 0 {
t_27 = Tstd_Option_f2911ac7 { v: Arc::new(__nm_Tstd_Option_f2911ac7::C1(x_7)) };
t_28 = Tstd_Tuple2_f84b82fa { f_0: t_27, f_1: a4.f_2 };
r_35 = Tstrata_types_Result_8a7c19ee { v: Arc::new(__nm_Tstrata_types_Result_8a7c19ee::C0(t_28)) };
} else {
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
v_36 = __f0;
t_37 = k_strata_kernel_rules_missing_error_4c4b271b_u(v_24, a0.clone());
{ let __nm_s = t_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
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
let mut t_0: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut x_5: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut x_6: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_7: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_11: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_12: Tstd_Tuple2_29092c41 = Tstd_Tuple2_29092c41::__nm_zero();
let mut v_13: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_14: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_15: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_25: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_26: Tstrata_types_Result_b424fc29 = Tstrata_types_Result_b424fc29::__nm_zero();
let mut r_27: Tstrata_types_Result_b424fc29 = Tstrata_types_Result_b424fc29::__nm_zero();
let mut r_28: Tstrata_types_Result_b424fc29 = Tstrata_types_Result_b424fc29::__nm_zero();
let mut tcp_a0: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut tcp_a1: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut tcp_a2: Tstrata_kernel_transition_Draft = Tstrata_kernel_transition_Draft::__nm_zero();
let mut tcp_a3: Tstd_Tuple2_29092c41 = Tstd_Tuple2_29092c41::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.transition.update_record/loop0/loop1");
t_0 = k_std_map_entries_72a575c4(a0.f_4.clone());
t_1 = __nm_bofu(((({t_0}.len() as u64)) as u128));
t_2 = __nm_ble(t_1, a3.f_0.clone());
if (t_2) != 0 {
r_28 = Tstrata_types_Result_b424fc29 { v: Arc::new(__nm_Tstrata_types_Result_b424fc29::C0(a3.f_1)) };
} else {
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
v_13 = __f0;
t_14 = k_strata_kernel_rules_missing_error_4c4b271b_u(x_5.f_1, a1);
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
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

pub fn k_strata_kernel_triggers_HOP_LIMIT_f7030fd7(mut a0: u8) -> u32 {
return 8u32;
}

pub fn k_strata_kernel_triggers_MAX_DETAIL_7898f893(mut a0: u8) -> Big {
return Big::S(256i64);
}

pub fn k_strata_kernel_triggers_after_decision_22e27e8d_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_TransitionResult) -> Tstrata_types_Result_738e0f60 {
let mut t_17: Arc<dyn Fn(Tstrata_types_DeltaOp) -> u8> = (Arc::new(|_p0: Tstrata_types_DeltaOp| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_DeltaOp) -> u8>);
let mut t_18: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_30: Arc<dyn Fn(Tstrata_types_TriggerDef) -> u8> = (Arc::new(|_p0: Tstrata_types_TriggerDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TriggerDef) -> u8>);
let mut t_31: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_32: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut r_33: Arc<Vec<Tstrata_types_TriggerDef>> = Arc::new(Vec::new());
let mut t_34: u8 = 0u8;
let mut t_35: u8 = 0u8;
let mut t_36: u8 = 0u8;
let mut t_37: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_38: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_39: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_57: Arc<dyn Fn(Tstrata_types_DeltaOp) -> u8> = (Arc::new(|_p0: Tstrata_types_DeltaOp| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_DeltaOp) -> u8>);
let mut t_58: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_59: u8 = 0u8;
let mut r_60: Tstd_Tuple2_5bad734d = Tstd_Tuple2_5bad734d::__nm_zero();
let mut x_61: Tstd_Tuple2_5bad734d = Tstd_Tuple2_5bad734d::__nm_zero();
let mut t_62: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_63: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut v_64: u32 = 0u32;
let mut r_65: u32 = 0u32;
let mut x_66: u32 = 0u32;
let mut t_67: Arc<Vec<Tstrata_types_DomainEvent>> = Arc::new(Vec::new());
let mut t_68: Tstrata_types_Result_90c6d74e = Tstrata_types_Result_90c6d74e::__nm_zero();
let mut t_69: Tstrata_types_Result_90c6d74e = Tstrata_types_Result_90c6d74e::__nm_zero();
let mut t_70: Tstrata_types_DomainEvent = Tstrata_types_DomainEvent::__nm_zero();
let mut t_71: u64 = 0u64;
let mut t_72: u64 = 0u64;
let mut v_74: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_75: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_76: u8 = 0u8;
let mut t_77: u8 = 0u8;
let mut t_78: Arc<Vec<Tstrata_types_TriggerDef>> = Arc::new(Vec::new());
let mut t_79: Tstrata_types_Result_90c6d74e = Tstrata_types_Result_90c6d74e::__nm_zero();
let mut t_80: Tstrata_types_Result_90c6d74e = Tstrata_types_Result_90c6d74e::__nm_zero();
let mut t_81: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_82: u64 = 0u64;
let mut t_83: u64 = 0u64;
let mut v_85: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_86: u8 = 0u8;
let mut t_87: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_88: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_89: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_90: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_91: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_92: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut r_93: Tstrata_types_Result_90c6d74e = Tstrata_types_Result_90c6d74e::__nm_zero();
let mut v_94: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_95: Tstrata_types_Result_90c6d74e = Tstrata_types_Result_90c6d74e::__nm_zero();
let mut r_96: Tstrata_types_Result_90c6d74e = Tstrata_types_Result_90c6d74e::__nm_zero();
let mut v_97: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_98: Tstrata_types_Result_90c6d74e = Tstrata_types_Result_90c6d74e::__nm_zero();
let mut r_99: Tstrata_types_Result_90c6d74e = Tstrata_types_Result_90c6d74e::__nm_zero();
let mut v_100: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_101: Tstrata_types_Result_90c6d74e = Tstrata_types_Result_90c6d74e::__nm_zero();
let mut v_102: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_103: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_104: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_105: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut v_106: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_107: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_108: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut v_109: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_110: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
let mut r_111: Tstrata_types_Result_738e0f60 = Tstrata_types_Result_738e0f60::__nm_zero();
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
t_37 = Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C1(a0.f_0)) };
t_38 = k_strata_kernel_transition_apply_delta_42a1018f_u(t_37, a2.f_0.clone());
{ let __nm_s = t_38;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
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
v_63 = __f0;
{ let __nm_s = a1.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
r_65 = 0u32;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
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
if ((((t_71) >= (t_72)) as u8)) != 0 {
break 'l_L_73;
} else {
}
t_70 = t_67[__nm_ix(t_71)].clone();
{ let __nm_s = t_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_90c6d74e::C0(__f0) => {
v_74 = __f0;
t_75 = x_61.f_0.f_0.clone();
t_76 = k_strata_types_TenantId_eq_dc38ce95_u(t_70.f_0.clone(), t_75);
t_77 = ((t_76) ^ (1u8));
if (t_77) != 0 {
r_99 = Tstrata_types_Result_90c6d74e { v: Arc::new(__nm_Tstrata_types_Result_90c6d74e::C0(v_74)) };
} else {
t_78 = k_std_map_values_bef05adb(v_63.clone());
t_79 = Tstrata_types_Result_90c6d74e { v: Arc::new(__nm_Tstrata_types_Result_90c6d74e::C0(v_74)) };
t_80 = t_79;
t_82 = 0u64;
t_83 = (t_78.len() as u64);
'l_L_84: loop {
__nm_tick("strata.kernel.triggers.after_decision");
if ((((t_82) >= (t_83)) as u8)) != 0 {
break 'l_L_84;
} else {
}
t_81 = t_78[__nm_ix(t_82)].clone();
{ let __nm_s = t_80;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_90c6d74e::C0(__f0) => {
v_85 = __f0;
t_86 = k_strata_kernel_triggers_matches_32fba31e_u(t_81.f_1.clone(), t_70.f_6.clone());
if (t_86) != 0 {
t_87 = Tstrata_kernel_rules_Lookup { f_0: x_61.f_0.clone(), f_1: a0.f_1.clone() };
t_88 = x_61.f_0.f_5.clone();
t_89 = k_strata_kernel_triggers_decide_ed5e35e5_u(t_87, t_88, a1.clone(), x_66, t_70.clone(), t_81);
{ let __nm_s = t_89;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_435492ef::C0(__f0) => {
v_90 = __f0;
{ let __nm_s = v_90;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2353a9db::C0 => {
r_93 = Tstrata_types_Result_90c6d74e { v: Arc::new(__nm_Tstrata_types_Result_90c6d74e::C0(v_85)) };
}
__nm_Tstd_Option_2353a9db::C1(__f0) => {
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
v_102 = __f0;
t_103 = x_61.f_1.f_2.clone();
t_104 = k_std_array_concat_2bf125dc_u(t_103, v_102);
t_105 = Tstrata_types_TransitionResult { f_2: t_104, ..x_61.f_1 };
r_107 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(t_105)) };
}
__nm_Tstrata_types_Result_90c6d74e::C1(__f0) => {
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

fn k_strata_kernel_triggers_after_decision_22e27e8d_u_k708489ca__nm_init() -> Tstrata_types_Result_90c6d74e {
let mut t_0: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_Effect>::new());
return Tstrata_types_Result_90c6d74e { v: Arc::new(__nm_Tstrata_types_Result_90c6d74e::C0(t_0)) };
}

pub fn k_strata_kernel_triggers_after_decision_22e27e8d_u_k708489ca() -> Tstrata_types_Result_90c6d74e { __nm_konst(534238780053763540u64, "k_strata_kernel_triggers_after_decision_22e27e8d_u_k708489ca", k_strata_kernel_triggers_after_decision_22e27e8d_u_k708489ca__nm_init) }

fn k_strata_kernel_triggers_after_decision_22e27e8d_u_k87790b37__nm_init() -> Arc<Vec<Tstrata_types_TriggerDef>> {
return Arc::new(Vec::<Tstrata_types_TriggerDef>::new());
}

pub fn k_strata_kernel_triggers_after_decision_22e27e8d_u_k87790b37() -> Arc<Vec<Tstrata_types_TriggerDef>> { __nm_konst(8744943561585054221u64, "k_strata_kernel_triggers_after_decision_22e27e8d_u_k87790b37", k_strata_kernel_triggers_after_decision_22e27e8d_u_k87790b37__nm_init) }

pub fn k_strata_kernel_triggers_after_decision_22e27e8d_u_l_0(mut a0: Tstrata_types_DeltaOp) -> u8 {
let mut v_1: Arc<String> = Arc::new(String::new());
let mut v_2: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_3: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_4: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_5: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_8: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut v_9: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_10: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_11: Arc<String> = Arc::new(String::new());
let mut v_12: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_13: u64 = 0u64;
let mut v_14: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_15: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut r_16: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_1 = __f0;
r_16 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_2 = __f0;
r_16 = 1u8;
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_3 = __f0;
v_4 = __f1;
r_16 = 1u8;
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_5 = __f0;
r_16 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_6 = __f0;
v_7 = __f1;
r_16 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_8 = __f0;
r_16 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_9 = __f0;
v_10 = __f1;
v_11 = __f2;
r_16 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_12 = __f0;
v_13 = __f1;
r_16 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_14 = __f0;
r_16 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_15 = __f0;
r_16 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_16;
}

pub fn k_strata_kernel_triggers_after_decision_22e27e8d_u_l_21(mut cp_28: Tstrata_types_TransitionResult, mut a0: Tstrata_types_TriggerDef) -> u8 {
let mut v_22: u8 = 0u8;
let mut r_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_27: Arc<dyn Fn(Tstrata_types_DomainEvent) -> u8> = (Arc::new(|_p0: Tstrata_types_DomainEvent| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_DomainEvent) -> u8>);
let mut t_29: u8 = 0u8;
{ let __nm_s = a0.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_23 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_22 = __f0;
r_23 = v_22;
}
_ => {
__nm_trap();
}
}
}
t_24 = ((r_23) ^ (1u8));
t_27 = { let __c0 = a0.f_1; (Arc::new(move |_a0: Tstrata_types_DomainEvent| -> u8 { k_strata_kernel_triggers_after_decision_22e27e8d_u_l_25(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_DomainEvent) -> u8>) };
t_29 = k_std_array_any_3e685ef3_u(t_27, cp_28.f_1);
return ((t_24) & (t_29));
}

pub fn k_strata_kernel_triggers_after_decision_22e27e8d_u_l_25(mut cp_26: Tstrata_types_TriggerEvent, mut a0: Tstrata_types_DomainEvent) -> u8 {
return k_strata_kernel_triggers_matches_32fba31e_u(cp_26, a0.f_6);
}

pub fn k_strata_kernel_triggers_after_decision_22e27e8d_u_l_40(mut a0: Tstrata_types_DeltaOp) -> u8 {
let mut v_41: Arc<String> = Arc::new(String::new());
let mut v_42: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_43: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_44: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_45: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_46: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_47: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_48: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut v_49: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_50: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_51: Arc<String> = Arc::new(String::new());
let mut v_52: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_53: u64 = 0u64;
let mut v_54: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_55: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut r_56: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_41 = __f0;
r_56 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_42 = __f0;
r_56 = 1u8;
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_43 = __f0;
v_44 = __f1;
r_56 = 1u8;
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_45 = __f0;
r_56 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_46 = __f0;
v_47 = __f1;
r_56 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_48 = __f0;
r_56 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_49 = __f0;
v_50 = __f1;
v_51 = __f2;
r_56 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_52 = __f0;
v_53 = __f1;
r_56 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_54 = __f0;
r_56 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_55 = __f0;
r_56 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_56;
}

pub fn k_strata_kernel_triggers_append_events_7113587c_u(mut a0: Tstrata_types_TransitionResult, mut a1: Tstrata_types_Context, mut a2: Arc<Vec<Tstrata_types_EventBody>>) -> Tstrata_types_TransitionResult {
let mut t_0: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_1: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_6: Big = Big::default();
let mut t_7: u64 = 0u64;
let mut x_8: u64 = 0u64;
let mut t_9: Big = Big::default();
let mut t_10: Tstd_Tuple2_13075b9b = Tstd_Tuple2_13075b9b::__nm_zero();
let mut t_11: Tstd_Tuple2_13075b9b = Tstd_Tuple2_13075b9b::__nm_zero();
let mut t_12: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut v_16: u64 = 0u64;
let mut v_17: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_18: Tstrata_types_AutomationStart = Tstrata_types_AutomationStart::__nm_zero();
let mut v_19: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut r_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut r_24: Tstd_Tuple2_13075b9b = Tstd_Tuple2_13075b9b::__nm_zero();
let mut x_25: Big = Big::default();
let mut t_26: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_27: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut x_28: Tstrata_types_DomainEvent = Tstrata_types_DomainEvent::__nm_zero();
let mut t_29: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_30: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut t_31: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_32: u64 = 0u64;
let mut t_33: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_34: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_35: Arc<Vec<Tstrata_types_DomainEvent>> = Arc::new(Vec::new());
let mut t_36: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_37: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
t_0 = a0;
t_2 = 0u64;
t_3 = (a2.len() as u64);
'l_L_4: loop {
__nm_tick("strata.kernel.triggers.append_events");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a2[__nm_ix(t_2)].clone();
t_5 = t_0.f_0.f_4.clone();
t_6 = Big::S(1i64);
if (((__nm_blt(t_6.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_6.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.append_events", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_7 = ((__nm_btos(t_6)) as u64);
x_8 = (t_5).wrapping_add(t_7);
t_9 = Big::S(0i64);
t_10 = Tstd_Tuple2_13075b9b { f_0: t_9, f_1: 1u8 };
t_11 = t_10;
t_13 = 0u64;
t_14 = (t_0.f_2.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.triggers.append_events");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = t_0.f_2[__nm_ix(t_13)].clone();
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Effect::C0(__f0) => {
v_16 = __f0;
r_20 = 1u8;
}
__nm_Tstrata_types_Effect::C1(__f0) => {
v_17 = __f0;
r_20 = 0u8;
}
__nm_Tstrata_types_Effect::C2(__f0) => {
v_18 = __f0;
r_20 = 0u8;
}
__nm_Tstrata_types_Effect::C3(__f0) => {
v_19 = __f0;
r_20 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_21 = ((t_11.f_1) & (r_20));
if (t_21) != 0 {
t_22 = Big::S(1i64);
t_23 = __nm_badd(t_11.f_0, t_22);
r_24 = Tstd_Tuple2_13075b9b { f_0: t_23, f_1: 1u8 };
} else {
r_24 = Tstd_Tuple2_13075b9b { f_0: t_11.f_0, f_1: 0u8 };
}
t_11 = r_24;
t_13 = (t_13).wrapping_add(1u64);
}
x_25 = t_11.f_0;
t_26 = t_0.f_0.f_0.clone();
t_27 = t_0.f_0.f_2.clone();
x_28 = Tstrata_types_DomainEvent { f_0: t_26, f_1: x_8, f_2: t_27, f_3: a1.f_3.clone(), f_4: a1.f_1.clone(), f_5: a1.f_4.clone(), f_6: t_1 };
t_29 = t_0.f_0.f_0.clone();
t_30 = t_0.f_0.f_1.clone();
t_31 = t_0.f_0.f_2.clone();
t_32 = t_0.f_0.f_3.clone();
t_33 = t_0.f_0.f_5;
t_34 = Tstrata_types_StateDelta { f_0: t_29, f_1: t_30, f_2: t_31, f_3: t_32, f_4: x_8, f_5: t_33 };
t_35 = { let mut __t = t_0.f_1; let __v = x_28; __nm_push("strata.kernel.triggers.append_events", &mut __t, __v); __t };
t_36 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C0(x_8)) };
t_37 = k_std_array_insert_at_1cf64242_u(t_0.f_2, x_25, t_36);
t_0 = Tstrata_types_TransitionResult { f_0: t_34, f_1: t_35, f_2: t_37, f_3: t_0.f_3, f_4: t_0.f_4 };
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_strata_kernel_triggers_decide_ed5e35e5_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_Context, mut a3: u32, mut a4: Tstrata_types_DomainEvent, mut a5: Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef {
let mut x_0: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_1: u8 = 0u8;
let mut r_2: u8 = 0u8;
let mut x_3: u8 = 0u8;
let mut v_4: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_5: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut r_6: Tstd_Option_83b42bd5 = Tstd_Option_83b42bd5::__nm_zero();
let mut t_7: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_15: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_16: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_17: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_18: u8 = 0u8;
let mut t_19: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_20: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_21: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_22: Tstrata_types_Result_cd1932ba = Tstrata_types_Result_cd1932ba::__nm_zero();
let mut v_23: Tstd_Option_552c482f = Tstd_Option_552c482f::__nm_zero();
let mut v_24: Tstrata_kernel_triggers_Scopes = Tstrata_kernel_triggers_Scopes::__nm_zero();
let mut x_25: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_26: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_27: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_28: u32 = 0u32;
let mut t_29: u8 = 0u8;
let mut t_30: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Big = Big::default();
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: u32 = 0u32;
let mut t_36: Big = Big::default();
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_43: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_44: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut t_45: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_46: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_47: Tstrata_types_AutomationStart = Tstrata_types_AutomationStart::__nm_zero();
let mut t_48: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_49: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_50: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_51: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut v_52: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_53: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_54: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_55: u8 = 0u8;
let mut t_56: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_64: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_65: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut t_66: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_67: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_70: Tstrata_types_AutomationStart = Tstrata_types_AutomationStart::__nm_zero();
let mut t_71: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_72: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut r_73: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_74: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_75: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_76: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_84: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_85: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_86: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_87: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_88: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_89: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_90: Arc<String> = Arc::new(String::new());
let mut t_91: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_100: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_101: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut r_102: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_103: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_104: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_105: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_106: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_107: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_108: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut v_109: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_110: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_111: u8 = 0u8;
let mut t_112: u32 = 0u32;
let mut t_113: u8 = 0u8;
let mut t_114: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Big = Big::default();
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: u32 = 0u32;
let mut t_120: Big = Big::default();
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: Arc<String> = Arc::new(String::new());
let mut t_124: Arc<String> = Arc::new(String::new());
let mut t_125: Arc<String> = Arc::new(String::new());
let mut t_126: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_127: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_128: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut t_129: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_130: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_131: Tstrata_types_AutomationStart = Tstrata_types_AutomationStart::__nm_zero();
let mut t_132: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_133: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_134: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_135: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut v_136: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_137: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_138: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_139: u8 = 0u8;
let mut t_140: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_141: Arc<String> = Arc::new(String::new());
let mut t_142: Arc<String> = Arc::new(String::new());
let mut t_143: Arc<String> = Arc::new(String::new());
let mut t_144: Arc<String> = Arc::new(String::new());
let mut t_145: Arc<String> = Arc::new(String::new());
let mut t_146: Arc<String> = Arc::new(String::new());
let mut t_147: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_148: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_149: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut t_150: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_151: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_154: Tstrata_types_AutomationStart = Tstrata_types_AutomationStart::__nm_zero();
let mut t_155: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_156: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut r_157: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_158: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_159: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_160: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_161: Arc<String> = Arc::new(String::new());
let mut t_162: Arc<String> = Arc::new(String::new());
let mut t_163: Arc<String> = Arc::new(String::new());
let mut t_164: Arc<String> = Arc::new(String::new());
let mut t_165: Arc<String> = Arc::new(String::new());
let mut t_166: Arc<String> = Arc::new(String::new());
let mut t_167: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_168: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_169: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_170: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_171: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_172: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_173: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_174: Arc<String> = Arc::new(String::new());
let mut t_175: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_176: Arc<String> = Arc::new(String::new());
let mut t_177: Arc<String> = Arc::new(String::new());
let mut t_178: Arc<String> = Arc::new(String::new());
let mut t_179: Arc<String> = Arc::new(String::new());
let mut t_180: Arc<String> = Arc::new(String::new());
let mut t_181: Arc<String> = Arc::new(String::new());
let mut t_182: Arc<String> = Arc::new(String::new());
let mut t_183: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_184: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_185: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut r_186: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_187: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_188: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_189: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_190: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_191: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_192: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_193: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_194: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_195: Arc<String> = Arc::new(String::new());
let mut t_196: Arc<String> = Arc::new(String::new());
let mut t_197: Arc<String> = Arc::new(String::new());
let mut t_198: Arc<String> = Arc::new(String::new());
let mut t_199: Arc<String> = Arc::new(String::new());
let mut t_200: Arc<String> = Arc::new(String::new());
let mut t_201: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_202: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_203: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_204: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_205: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_206: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_207: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_208: Arc<String> = Arc::new(String::new());
let mut t_209: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_210: Arc<String> = Arc::new(String::new());
let mut t_211: Arc<String> = Arc::new(String::new());
let mut t_212: Arc<String> = Arc::new(String::new());
let mut t_213: Arc<String> = Arc::new(String::new());
let mut t_214: Arc<String> = Arc::new(String::new());
let mut t_215: Arc<String> = Arc::new(String::new());
let mut t_216: Arc<String> = Arc::new(String::new());
let mut t_217: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_218: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_219: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut r_220: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_221: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_222: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_223: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_224: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_225: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_226: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut t_227: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_228: Arc<String> = Arc::new(String::new());
let mut t_229: Arc<String> = Arc::new(String::new());
let mut t_230: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_231: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_232: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut r_233: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_234: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_235: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_236: Arc<String> = Arc::new(String::new());
let mut t_237: Arc<String> = Arc::new(String::new());
let mut t_238: Arc<String> = Arc::new(String::new());
let mut t_239: Arc<String> = Arc::new(String::new());
let mut t_240: Arc<String> = Arc::new(String::new());
let mut t_241: Arc<String> = Arc::new(String::new());
let mut t_242: Arc<String> = Arc::new(String::new());
let mut t_243: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_244: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_245: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut r_246: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_247: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_248: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
x_0 = a2.f_3;
{ let __nm_s = a5.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_2 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_1 = __f0;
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
{ let __nm_s = a1.f_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd1e9084::C0 => {
r_6 = k_strata_kernel_triggers_decide_ed5e35e5_u_k13ca7381();
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_4 = __f0;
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
v_17 = __f0;
{ let __nm_s = v_17.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_9106fc70::C0 => {
t_18 = k_strata_kernel_activation_is_active_34143fdf(v_17.clone());
if (t_18) != 0 {
t_19 = k_strata_kernel_automation_automation_prin_d898dc0a(v_17.f_0.clone());
x_20 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(t_19)) };
x_21 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.f_0.clone(), x_20.clone());
t_22 = k_strata_kernel_triggers_scopes_1ea1b1f9_u(a0.clone(), x_20.clone(), x_0.clone(), a4.f_6.clone());
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cd1932ba::C0(__f0) => {
v_23 = __f0;
{ let __nm_s = v_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_552c482f::C0 => {
r_224 = k_strata_kernel_triggers_decide_ed5e35e5_u_kfc687bec();
}
__nm_Tstd_Option_552c482f::C1(__f0) => {
v_24 = __f0;
x_25 = k_strata_kernel_triggers_event_params_f9461f6b_u(a4.clone(), a3, a5.f_1);
t_26 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a0.clone())) };
x_27 = Tstrata_kernel_expr_Env { f_0: v_24.f_0.clone(), f_1: v_24.f_1.clone(), f_2: v_24.f_2.clone(), f_3: x_25.clone(), f_4: x_0.clone(), f_5: x_20.clone(), f_6: x_21.clone(), f_7: t_26 };
{ let __nm_s = a5.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
t_28 = k_strata_kernel_triggers_HOP_LIMIT_f7030fd7(0u8);
t_29 = (((a3) > (t_28)) as u8);
if (t_29) != 0 {
t_30 = k_strata_kernel_triggers_decide_ed5e35e5_u_k45cb9c3a();
t_31 = k_strata_kernel_triggers_decide_ed5e35e5_u_kc50bc4fb();
t_32 = __nm_bofu(((a3) as u128));
t_33 = __nm_bdec(t_32);
t_34 = k_strata_kernel_triggers_decide_ed5e35e5_u_ke269e1be();
t_35 = k_strata_kernel_triggers_HOP_LIMIT_f7030fd7(0u8);
t_36 = __nm_bofu(((t_35) as u128));
t_37 = __nm_bdec(t_36);
t_38 = __nm_cat(t_34, &*{t_37});
t_39 = __nm_cat(t_33, &*{t_38});
t_40 = __nm_cat(t_31, &*{t_39});
t_41 = k_strata_kernel_triggers_detail_7631d0fc(t_40);
t_42 = Tstrata_types_AutomationDecline { f_0: a5.f_0, f_1: a5.f_3, f_2: a4.f_1, f_3: a3, f_4: t_30, f_5: t_41 };
t_43 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_42)) };
t_44 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_43)) };
r_106 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_44)) };
} else {
{ let __nm_s = v_17.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
t_45 = k_strata_kernel_automation_automation_prin_d898dc0a(v_17.f_0.clone());
t_46 = k_strata_kernel_triggers_decide_ed5e35e5_u_k39c46214();
t_47 = Tstrata_types_AutomationStart { f_0: a5.f_0, f_1: v_17.f_0, f_2: a4.f_1, f_3: a3, f_4: t_45, f_5: v_17.f_6, f_6: a1.f_0, f_7: t_46, f_8: x_25 };
t_48 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C2(t_47)) };
t_49 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_48)) };
r_105 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_49)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_50 = __f0;
t_51 = k_strata_kernel_triggers_unreadable_f6205e6d_u(a0, x_20, x_21, x_0, v_50.clone(), v_24);
{ let __nm_s = t_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6ca7fa5c::C0(__f0) => {
v_52 = __f0;
{ let __nm_s = v_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_53 = k_strata_kernel_expr_eval_1a19cd7b_u(v_50.clone(), x_27.clone());
{ let __nm_s = t_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_54 = __f0;
t_55 = k_strata_kernel_types_Value_is_null_1f043704(v_54.clone());
if (t_55) != 0 {
t_56 = k_strata_kernel_triggers_decide_ed5e35e5_u_kd3112b45();
t_57 = k_strata_kernel_triggers_decide_ed5e35e5_u_k8d32c203();
t_58 = v_17.f_0.f_0;
t_59 = k_strata_kernel_triggers_decide_ed5e35e5_u_k2a4f880d();
t_60 = __nm_cat(t_58, &*{t_59});
t_61 = __nm_cat(t_57, &*{t_60});
t_62 = k_strata_kernel_triggers_detail_7631d0fc(t_61);
t_63 = Tstrata_types_AutomationDecline { f_0: a5.f_0, f_1: a5.f_3, f_2: a4.f_1, f_3: a3, f_4: t_56, f_5: t_62 };
t_64 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_63)) };
t_65 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_64)) };
r_73 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_65)) };
} else {
t_66 = k_strata_kernel_automation_automation_prin_d898dc0a(v_17.f_0.clone());
t_67 = k_strata_kernel_json_types_Value_9f8198f0(v_54);
t_68 = k_strata_kernel_canon_hash_of_d98d0076(t_67);
t_69 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_68)) };
t_70 = Tstrata_types_AutomationStart { f_0: a5.f_0, f_1: v_17.f_0, f_2: a4.f_1, f_3: a3, f_4: t_66, f_5: v_17.f_6, f_6: a1.f_0, f_7: t_69, f_8: x_25 };
t_71 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C2(t_70)) };
t_72 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_71)) };
r_73 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_72)) };
}
r_89 = r_73;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_74 = __f0;
t_75 = k_strata_kernel_expr_missing_d44c9965_u(v_50, x_27);
{ let __nm_s = t_75;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
t_76 = k_strata_kernel_triggers_decide_ed5e35e5_u_kd3112b45();
t_77 = k_strata_kernel_triggers_decide_ed5e35e5_u_k8d32c203();
t_78 = v_17.f_0.f_0;
t_79 = k_strata_kernel_triggers_decide_ed5e35e5_u_k51681094();
t_80 = __nm_cat(t_78, &*{t_79});
t_81 = __nm_cat(t_77, &*{t_80});
t_82 = k_strata_kernel_triggers_detail_7631d0fc(t_81);
t_83 = Tstrata_types_AutomationDecline { f_0: a5.f_0, f_1: a5.f_3, f_2: a4.f_1, f_3: a3, f_4: t_76, f_5: t_82 };
t_84 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_83)) };
t_85 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_84)) };
r_88 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_85)) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_86 = __f0;
t_87 = k_strata_kernel_rules_insufficient_f1fa08ec(v_86);
r_88 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(t_87)) };
}
_ => {
__nm_trap();
}
}
}
r_89 = r_88;
}
_ => {
__nm_trap();
}
}
}
r_102 = r_89;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_90 = __f0;
t_91 = k_strata_kernel_triggers_decide_ed5e35e5_u_kd3112b45();
t_92 = k_strata_kernel_triggers_decide_ed5e35e5_u_k8d32c203();
t_93 = v_17.f_0.f_0;
t_94 = k_strata_kernel_triggers_decide_ed5e35e5_u_ke6777880();
t_95 = __nm_cat(t_94, &*{v_90});
t_96 = __nm_cat(t_93, &*{t_95});
t_97 = __nm_cat(t_92, &*{t_96});
t_98 = k_strata_kernel_triggers_detail_7631d0fc(t_97);
t_99 = Tstrata_types_AutomationDecline { f_0: a5.f_0, f_1: a5.f_3, f_2: a4.f_1, f_3: a3, f_4: t_91, f_5: t_98 };
t_100 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_99)) };
t_101 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_100)) };
r_102 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_101)) };
}
_ => {
__nm_trap();
}
}
}
r_104 = r_102;
}
__nm_Tstrata_types_Result_6ca7fa5c::C1(__f0) => {
v_103 = __f0;
r_104 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(v_103)) };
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
r_223 = r_106;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_107 = __f0;
t_108 = k_strata_kernel_triggers_unreadable_f6205e6d_u(a0.clone(), x_20.clone(), x_21.clone(), x_0.clone(), v_107.clone(), v_24.clone());
{ let __nm_s = t_108;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6ca7fa5c::C0(__f0) => {
v_109 = __f0;
{ let __nm_s = v_109;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_110 = k_strata_kernel_expr_holds_7b3c8b1f_u(v_107.clone(), x_27.clone());
{ let __nm_s = t_110;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_111 = __f0;
if (v_111) != 0 {
t_112 = k_strata_kernel_triggers_HOP_LIMIT_f7030fd7(0u8);
t_113 = (((a3) > (t_112)) as u8);
if (t_113) != 0 {
t_114 = k_strata_kernel_triggers_decide_ed5e35e5_u_k45cb9c3a();
t_115 = k_strata_kernel_triggers_decide_ed5e35e5_u_kc50bc4fb();
t_116 = __nm_bofu(((a3) as u128));
t_117 = __nm_bdec(t_116);
t_118 = k_strata_kernel_triggers_decide_ed5e35e5_u_ke269e1be();
t_119 = k_strata_kernel_triggers_HOP_LIMIT_f7030fd7(0u8);
t_120 = __nm_bofu(((t_119) as u128));
t_121 = __nm_bdec(t_120);
t_122 = __nm_cat(t_118, &*{t_121});
t_123 = __nm_cat(t_117, &*{t_122});
t_124 = __nm_cat(t_115, &*{t_123});
t_125 = k_strata_kernel_triggers_detail_7631d0fc(t_124);
t_126 = Tstrata_types_AutomationDecline { f_0: a5.f_0, f_1: a5.f_3, f_2: a4.f_1, f_3: a3, f_4: t_114, f_5: t_125 };
t_127 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_126)) };
t_128 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_127)) };
r_190 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_128)) };
} else {
{ let __nm_s = v_17.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
t_129 = k_strata_kernel_automation_automation_prin_d898dc0a(v_17.f_0.clone());
t_130 = k_strata_kernel_triggers_decide_ed5e35e5_u_k39c46214();
t_131 = Tstrata_types_AutomationStart { f_0: a5.f_0, f_1: v_17.f_0, f_2: a4.f_1, f_3: a3, f_4: t_129, f_5: v_17.f_6, f_6: a1.f_0, f_7: t_130, f_8: x_25 };
t_132 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C2(t_131)) };
t_133 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_132)) };
r_189 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_133)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_134 = __f0;
t_135 = k_strata_kernel_triggers_unreadable_f6205e6d_u(a0, x_20, x_21, x_0, v_134.clone(), v_24);
{ let __nm_s = t_135;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6ca7fa5c::C0(__f0) => {
v_136 = __f0;
{ let __nm_s = v_136;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_137 = k_strata_kernel_expr_eval_1a19cd7b_u(v_134.clone(), x_27.clone());
{ let __nm_s = t_137;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_138 = __f0;
t_139 = k_strata_kernel_types_Value_is_null_1f043704(v_138.clone());
if (t_139) != 0 {
t_140 = k_strata_kernel_triggers_decide_ed5e35e5_u_kd3112b45();
t_141 = k_strata_kernel_triggers_decide_ed5e35e5_u_k8d32c203();
t_142 = v_17.f_0.f_0;
t_143 = k_strata_kernel_triggers_decide_ed5e35e5_u_k2a4f880d();
t_144 = __nm_cat(t_142, &*{t_143});
t_145 = __nm_cat(t_141, &*{t_144});
t_146 = k_strata_kernel_triggers_detail_7631d0fc(t_145);
t_147 = Tstrata_types_AutomationDecline { f_0: a5.f_0, f_1: a5.f_3, f_2: a4.f_1, f_3: a3, f_4: t_140, f_5: t_146 };
t_148 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_147)) };
t_149 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_148)) };
r_157 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_149)) };
} else {
t_150 = k_strata_kernel_automation_automation_prin_d898dc0a(v_17.f_0.clone());
t_151 = k_strata_kernel_json_types_Value_9f8198f0(v_138);
t_152 = k_strata_kernel_canon_hash_of_d98d0076(t_151);
t_153 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_152)) };
t_154 = Tstrata_types_AutomationStart { f_0: a5.f_0, f_1: v_17.f_0, f_2: a4.f_1, f_3: a3, f_4: t_150, f_5: v_17.f_6, f_6: a1.f_0, f_7: t_153, f_8: x_25 };
t_155 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C2(t_154)) };
t_156 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_155)) };
r_157 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_156)) };
}
r_173 = r_157;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_158 = __f0;
t_159 = k_strata_kernel_expr_missing_d44c9965_u(v_134, x_27);
{ let __nm_s = t_159;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
t_160 = k_strata_kernel_triggers_decide_ed5e35e5_u_kd3112b45();
t_161 = k_strata_kernel_triggers_decide_ed5e35e5_u_k8d32c203();
t_162 = v_17.f_0.f_0;
t_163 = k_strata_kernel_triggers_decide_ed5e35e5_u_k51681094();
t_164 = __nm_cat(t_162, &*{t_163});
t_165 = __nm_cat(t_161, &*{t_164});
t_166 = k_strata_kernel_triggers_detail_7631d0fc(t_165);
t_167 = Tstrata_types_AutomationDecline { f_0: a5.f_0, f_1: a5.f_3, f_2: a4.f_1, f_3: a3, f_4: t_160, f_5: t_166 };
t_168 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_167)) };
t_169 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_168)) };
r_172 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_169)) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_170 = __f0;
t_171 = k_strata_kernel_rules_insufficient_f1fa08ec(v_170);
r_172 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(t_171)) };
}
_ => {
__nm_trap();
}
}
}
r_173 = r_172;
}
_ => {
__nm_trap();
}
}
}
r_186 = r_173;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_174 = __f0;
t_175 = k_strata_kernel_triggers_decide_ed5e35e5_u_kd3112b45();
t_176 = k_strata_kernel_triggers_decide_ed5e35e5_u_k8d32c203();
t_177 = v_17.f_0.f_0;
t_178 = k_strata_kernel_triggers_decide_ed5e35e5_u_ke6777880();
t_179 = __nm_cat(t_178, &*{v_174});
t_180 = __nm_cat(t_177, &*{t_179});
t_181 = __nm_cat(t_176, &*{t_180});
t_182 = k_strata_kernel_triggers_detail_7631d0fc(t_181);
t_183 = Tstrata_types_AutomationDecline { f_0: a5.f_0, f_1: a5.f_3, f_2: a4.f_1, f_3: a3, f_4: t_175, f_5: t_182 };
t_184 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_183)) };
t_185 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_184)) };
r_186 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_185)) };
}
_ => {
__nm_trap();
}
}
}
r_188 = r_186;
}
__nm_Tstrata_types_Result_6ca7fa5c::C1(__f0) => {
v_187 = __f0;
r_188 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(v_187)) };
}
_ => {
__nm_trap();
}
}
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
r_191 = r_190;
} else {
r_191 = k_strata_kernel_triggers_decide_ed5e35e5_u_kfc687bec();
}
r_207 = r_191;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_192 = __f0;
t_193 = k_strata_kernel_expr_missing_d44c9965_u(v_107, x_27);
{ let __nm_s = t_193;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
t_194 = k_strata_kernel_triggers_decide_ed5e35e5_u_kd3112b45();
t_195 = k_strata_kernel_triggers_decide_ed5e35e5_u_k7cd45827();
t_196 = a5.f_0.f_0.clone();
t_197 = k_strata_kernel_triggers_decide_ed5e35e5_u_k51681094();
t_198 = __nm_cat(t_196, &*{t_197});
t_199 = __nm_cat(t_195, &*{t_198});
t_200 = k_strata_kernel_triggers_detail_7631d0fc(t_199);
t_201 = Tstrata_types_AutomationDecline { f_0: a5.f_0, f_1: a5.f_3, f_2: a4.f_1, f_3: a3, f_4: t_194, f_5: t_200 };
t_202 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_201)) };
t_203 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_202)) };
r_206 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_203)) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_204 = __f0;
t_205 = k_strata_kernel_rules_insufficient_f1fa08ec(v_204);
r_206 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(t_205)) };
}
_ => {
__nm_trap();
}
}
}
r_207 = r_206;
}
_ => {
__nm_trap();
}
}
}
r_220 = r_207;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_208 = __f0;
t_209 = k_strata_kernel_triggers_decide_ed5e35e5_u_kd3112b45();
t_210 = k_strata_kernel_triggers_decide_ed5e35e5_u_k7cd45827();
t_211 = a5.f_0.f_0.clone();
t_212 = k_strata_kernel_triggers_decide_ed5e35e5_u_ke6777880();
t_213 = __nm_cat(t_212, &*{v_208});
t_214 = __nm_cat(t_211, &*{t_213});
t_215 = __nm_cat(t_210, &*{t_214});
t_216 = k_strata_kernel_triggers_detail_7631d0fc(t_215);
t_217 = Tstrata_types_AutomationDecline { f_0: a5.f_0, f_1: a5.f_3, f_2: a4.f_1, f_3: a3, f_4: t_209, f_5: t_216 };
t_218 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_217)) };
t_219 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_218)) };
r_220 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_219)) };
}
_ => {
__nm_trap();
}
}
}
r_222 = r_220;
}
__nm_Tstrata_types_Result_6ca7fa5c::C1(__f0) => {
v_221 = __f0;
r_222 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(v_221)) };
}
_ => {
__nm_trap();
}
}
}
r_223 = r_222;
}
_ => {
__nm_trap();
}
}
}
r_224 = r_223;
}
_ => {
__nm_trap();
}
}
}
r_226 = r_224;
}
__nm_Tstrata_types_Result_cd1932ba::C1(__f0) => {
v_225 = __f0;
r_226 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(v_225)) };
}
_ => {
__nm_trap();
}
}
}
r_233 = r_226;
} else {
t_227 = k_strata_kernel_triggers_decide_ed5e35e5_u_k294afc9f();
t_228 = k_strata_kernel_activation_inactive_detail_6fd0121a(v_17);
t_229 = k_strata_kernel_triggers_detail_7631d0fc(t_228);
t_230 = Tstrata_types_AutomationDecline { f_0: a5.f_0, f_1: a5.f_3, f_2: a4.f_1, f_3: a3, f_4: t_227, f_5: t_229 };
t_231 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_230)) };
t_232 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_231)) };
r_233 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_232)) };
}
r_246 = r_233;
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
v_234 = __f0.clone();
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
}
_ => {
__nm_trap();
}
}
}
r_247 = r_246;
}
_ => {
__nm_trap();
}
}
}
r_248 = r_247;
}
return r_248;
}

fn k_strata_kernel_triggers_decide_ed5e35e5_u_k080c7cd4__nm_init() -> Arc<String> {
return Arc::new(String::from("automation "));
}

pub fn k_strata_kernel_triggers_decide_ed5e35e5_u_k080c7cd4() -> Arc<String> { __nm_konst(9526817490968007915u64, "k_strata_kernel_triggers_decide_ed5e35e5_u_k080c7cd4", k_strata_kernel_triggers_decide_ed5e35e5_u_k080c7cd4__nm_init) }

fn k_strata_kernel_triggers_decide_ed5e35e5_u_k13ca7381__nm_init() -> Tstd_Option_83b42bd5 {
return Tstd_Option_83b42bd5 { v: Arc::new(__nm_Tstd_Option_83b42bd5::C0) };
}

pub fn k_strata_kernel_triggers_decide_ed5e35e5_u_k13ca7381() -> Tstd_Option_83b42bd5 { __nm_konst(12104608071362591451u64, "k_strata_kernel_triggers_decide_ed5e35e5_u_k13ca7381", k_strata_kernel_triggers_decide_ed5e35e5_u_k13ca7381__nm_init) }

fn k_strata_kernel_triggers_decide_ed5e35e5_u_k277b47ac__nm_init() -> Tstrata_types_AutomationExceptionReason {
return Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C2) };
}

pub fn k_strata_kernel_triggers_decide_ed5e35e5_u_k277b47ac() -> Tstrata_types_AutomationExceptionReason { __nm_konst(1168345077564706715u64, "k_strata_kernel_triggers_decide_ed5e35e5_u_k277b47ac", k_strata_kernel_triggers_decide_ed5e35e5_u_k277b47ac__nm_init) }

fn k_strata_kernel_triggers_decide_ed5e35e5_u_k294afc9f__nm_init() -> Tstrata_types_AutomationExceptionReason {
return Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C3) };
}

pub fn k_strata_kernel_triggers_decide_ed5e35e5_u_k294afc9f() -> Tstrata_types_AutomationExceptionReason { __nm_konst(8446385955182198811u64, "k_strata_kernel_triggers_decide_ed5e35e5_u_k294afc9f", k_strata_kernel_triggers_decide_ed5e35e5_u_k294afc9f__nm_init) }

fn k_strata_kernel_triggers_decide_ed5e35e5_u_k2a4f880d__nm_init() -> Arc<String> {
return Arc::new(String::from(" is null"));
}

pub fn k_strata_kernel_triggers_decide_ed5e35e5_u_k2a4f880d() -> Arc<String> { __nm_konst(5504732044255352532u64, "k_strata_kernel_triggers_decide_ed5e35e5_u_k2a4f880d", k_strata_kernel_triggers_decide_ed5e35e5_u_k2a4f880d__nm_init) }

fn k_strata_kernel_triggers_decide_ed5e35e5_u_k39c46214__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_triggers_decide_ed5e35e5_u_k39c46214() -> Tstd_Option_ac72a09a { __nm_konst(17674392144162628141u64, "k_strata_kernel_triggers_decide_ed5e35e5_u_k39c46214", k_strata_kernel_triggers_decide_ed5e35e5_u_k39c46214__nm_init) }

fn k_strata_kernel_triggers_decide_ed5e35e5_u_k45cb9c3a__nm_init() -> Tstrata_types_AutomationExceptionReason {
return Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C0) };
}

pub fn k_strata_kernel_triggers_decide_ed5e35e5_u_k45cb9c3a() -> Tstrata_types_AutomationExceptionReason { __nm_konst(11698635717024888815u64, "k_strata_kernel_triggers_decide_ed5e35e5_u_k45cb9c3a", k_strata_kernel_triggers_decide_ed5e35e5_u_k45cb9c3a__nm_init) }

fn k_strata_kernel_triggers_decide_ed5e35e5_u_k49eda3af__nm_init() -> Arc<String> {
return Arc::new(String::from(" is suspended: its definer may not confer role "));
}

pub fn k_strata_kernel_triggers_decide_ed5e35e5_u_k49eda3af() -> Arc<String> { __nm_konst(15693677499835290606u64, "k_strata_kernel_triggers_decide_ed5e35e5_u_k49eda3af", k_strata_kernel_triggers_decide_ed5e35e5_u_k49eda3af__nm_init) }

fn k_strata_kernel_triggers_decide_ed5e35e5_u_k51681094__nm_init() -> Arc<String> {
return Arc::new(String::from(" cannot be evaluated"));
}

pub fn k_strata_kernel_triggers_decide_ed5e35e5_u_k51681094() -> Arc<String> { __nm_konst(1519697777278876610u64, "k_strata_kernel_triggers_decide_ed5e35e5_u_k51681094", k_strata_kernel_triggers_decide_ed5e35e5_u_k51681094__nm_init) }

fn k_strata_kernel_triggers_decide_ed5e35e5_u_k7cd45827__nm_init() -> Arc<String> {
return Arc::new(String::from("the condition of trigger "));
}

pub fn k_strata_kernel_triggers_decide_ed5e35e5_u_k7cd45827() -> Arc<String> { __nm_konst(16350670920132344158u64, "k_strata_kernel_triggers_decide_ed5e35e5_u_k7cd45827", k_strata_kernel_triggers_decide_ed5e35e5_u_k7cd45827__nm_init) }

fn k_strata_kernel_triggers_decide_ed5e35e5_u_k8d32c203__nm_init() -> Arc<String> {
return Arc::new(String::from("the run key of automation "));
}

pub fn k_strata_kernel_triggers_decide_ed5e35e5_u_k8d32c203() -> Arc<String> { __nm_konst(15786452692696343936u64, "k_strata_kernel_triggers_decide_ed5e35e5_u_k8d32c203", k_strata_kernel_triggers_decide_ed5e35e5_u_k8d32c203__nm_init) }

fn k_strata_kernel_triggers_decide_ed5e35e5_u_ka44f2cec__nm_init() -> Tstrata_types_AutomationExceptionReason {
return Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C4) };
}

pub fn k_strata_kernel_triggers_decide_ed5e35e5_u_ka44f2cec() -> Tstrata_types_AutomationExceptionReason { __nm_konst(9874835534479543455u64, "k_strata_kernel_triggers_decide_ed5e35e5_u_ka44f2cec", k_strata_kernel_triggers_decide_ed5e35e5_u_ka44f2cec__nm_init) }

fn k_strata_kernel_triggers_decide_ed5e35e5_u_ka4f259b7__nm_init() -> Arc<String> {
return Arc::new(String::from(" does not exist"));
}

pub fn k_strata_kernel_triggers_decide_ed5e35e5_u_ka4f259b7() -> Arc<String> { __nm_konst(1764194012331146817u64, "k_strata_kernel_triggers_decide_ed5e35e5_u_ka4f259b7", k_strata_kernel_triggers_decide_ed5e35e5_u_ka4f259b7__nm_init) }

fn k_strata_kernel_triggers_decide_ed5e35e5_u_kc50bc4fb__nm_init() -> Arc<String> {
return Arc::new(String::from("hop "));
}

pub fn k_strata_kernel_triggers_decide_ed5e35e5_u_kc50bc4fb() -> Arc<String> { __nm_konst(16114941398114604570u64, "k_strata_kernel_triggers_decide_ed5e35e5_u_kc50bc4fb", k_strata_kernel_triggers_decide_ed5e35e5_u_kc50bc4fb__nm_init) }

fn k_strata_kernel_triggers_decide_ed5e35e5_u_kd3112b45__nm_init() -> Tstrata_types_AutomationExceptionReason {
return Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C6) };
}

pub fn k_strata_kernel_triggers_decide_ed5e35e5_u_kd3112b45() -> Tstrata_types_AutomationExceptionReason { __nm_konst(10816512748135224188u64, "k_strata_kernel_triggers_decide_ed5e35e5_u_kd3112b45", k_strata_kernel_triggers_decide_ed5e35e5_u_kd3112b45__nm_init) }

fn k_strata_kernel_triggers_decide_ed5e35e5_u_ke269e1be__nm_init() -> Arc<String> {
return Arc::new(String::from(" is past the hop limit of "));
}

pub fn k_strata_kernel_triggers_decide_ed5e35e5_u_ke269e1be() -> Arc<String> { __nm_konst(1273062028051714011u64, "k_strata_kernel_triggers_decide_ed5e35e5_u_ke269e1be", k_strata_kernel_triggers_decide_ed5e35e5_u_ke269e1be__nm_init) }

fn k_strata_kernel_triggers_decide_ed5e35e5_u_ke6777880__nm_init() -> Arc<String> {
return Arc::new(String::from(" "));
}

pub fn k_strata_kernel_triggers_decide_ed5e35e5_u_ke6777880() -> Arc<String> { __nm_konst(5060476527637433744u64, "k_strata_kernel_triggers_decide_ed5e35e5_u_ke6777880", k_strata_kernel_triggers_decide_ed5e35e5_u_ke6777880__nm_init) }

fn k_strata_kernel_triggers_decide_ed5e35e5_u_kfc687bec__nm_init() -> Tstrata_types_Result_435492ef {
let mut t_0: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
t_0 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C0) };
return Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_0)) };
}

pub fn k_strata_kernel_triggers_decide_ed5e35e5_u_kfc687bec() -> Tstrata_types_Result_435492ef { __nm_konst(11548881946370073388u64, "k_strata_kernel_triggers_decide_ed5e35e5_u_kfc687bec", k_strata_kernel_triggers_decide_ed5e35e5_u_kfc687bec__nm_init) }

pub fn k_strata_kernel_triggers_detail_7631d0fc(mut a0: Arc<String>) -> Arc<String> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut r_4: Arc<String> = Arc::new(String::new());
t_0 = __nm_bofu(((__nm_slen(&*{a0.clone()})) as u128));
t_1 = k_strata_kernel_triggers_MAX_DETAIL_7898f893(0u8);
t_2 = __nm_ble(t_0, t_1);
if (t_2) != 0 {
r_4 = a0;
} else {
t_3 = k_strata_kernel_triggers_MAX_DETAIL_7898f893(0u8);
r_4 = k_std_str_prefix_chars_8554a0ae_u(a0, t_3);
}
return r_4;
}

pub fn k_strata_kernel_triggers_event_params_f9461f6b_u(mut a0: Tstrata_types_DomainEvent, mut a1: u32, mut a2: Tstrata_types_TriggerEvent) -> Tstd_Map_7ba94ddd {
let mut v_0: Arc<String> = Arc::new(String::new());
let mut x_1: i64 = 0i64;
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_5: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: u8 = 0u8;
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut r_12: i64 = 0i64;
let mut t_13: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_14: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_17: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: i64 = 0i64;
let mut t_20: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_21: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_22: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_23: u64 = 0u64;
let mut x_24: i64 = 0i64;
let mut t_25: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_26: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_27: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_28: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: u8 = 0u8;
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut r_35: i64 = 0i64;
let mut t_36: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_37: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_40: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: i64 = 0i64;
let mut t_43: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_44: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_45: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut x_46: i64 = 0i64;
let mut t_47: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_48: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_49: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_50: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Big = Big::default();
let mut t_53: Big = Big::default();
let mut t_54: u8 = 0u8;
let mut t_55: Big = Big::default();
let mut t_56: Big = Big::default();
let mut r_57: i64 = 0i64;
let mut t_58: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_59: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_62: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: i64 = 0i64;
let mut t_65: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_66: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_67: i64 = 0i64;
let mut t_68: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_69: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_70: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_71: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Big = Big::default();
let mut t_74: Big = Big::default();
let mut t_75: u8 = 0u8;
let mut t_76: Big = Big::default();
let mut t_77: Big = Big::default();
let mut r_78: i64 = 0i64;
let mut t_79: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_80: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_83: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: i64 = 0i64;
let mut t_86: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_87: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_88: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_89: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut x_90: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_91: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut x_92: i64 = 0i64;
let mut t_93: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_94: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_95: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_96: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Big = Big::default();
let mut t_99: Big = Big::default();
let mut t_100: u8 = 0u8;
let mut t_101: Big = Big::default();
let mut t_102: Big = Big::default();
let mut r_103: i64 = 0i64;
let mut t_104: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_105: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_106: Arc<String> = Arc::new(String::new());
let mut t_107: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_108: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: i64 = 0i64;
let mut t_111: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_112: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_113: Arc<String> = Arc::new(String::new());
let mut v_114: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_115: Big = Big::default();
let mut t_116: Big = Big::default();
let mut t_117: u8 = 0u8;
let mut t_118: Big = Big::default();
let mut t_119: Big = Big::default();
let mut t_120: Arc<String> = Arc::new(String::new());
let mut r_121: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_122: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_123: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_124: Big = Big::default();
let mut t_125: Big = Big::default();
let mut t_126: u8 = 0u8;
let mut t_127: Big = Big::default();
let mut t_128: Big = Big::default();
let mut t_129: Arc<String> = Arc::new(String::new());
let mut r_130: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_131: Arc<String> = Arc::new(String::new());
let mut r_132: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_133: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_134: Big = Big::default();
let mut t_135: Big = Big::default();
let mut t_136: u8 = 0u8;
let mut t_137: Big = Big::default();
let mut t_138: Big = Big::default();
let mut t_139: Arc<String> = Arc::new(String::new());
let mut r_140: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_141: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_142: Big = Big::default();
let mut t_143: Big = Big::default();
let mut t_144: u8 = 0u8;
let mut t_145: Big = Big::default();
let mut t_146: Big = Big::default();
let mut t_147: Arc<String> = Arc::new(String::new());
let mut r_148: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_149: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_150: Big = Big::default();
let mut t_151: Big = Big::default();
let mut t_152: u8 = 0u8;
let mut t_153: Big = Big::default();
let mut t_154: Big = Big::default();
let mut t_155: Arc<String> = Arc::new(String::new());
let mut r_156: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_157: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_158: Big = Big::default();
let mut t_159: Big = Big::default();
let mut t_160: u8 = 0u8;
let mut t_161: Big = Big::default();
let mut t_162: Big = Big::default();
let mut t_163: Arc<String> = Arc::new(String::new());
let mut r_164: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_165: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_166: Big = Big::default();
let mut t_167: Big = Big::default();
let mut t_168: u8 = 0u8;
let mut t_169: Big = Big::default();
let mut t_170: Big = Big::default();
let mut t_171: Arc<String> = Arc::new(String::new());
let mut r_172: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_173: Tstrata_types_ScheduleId = Tstrata_types_ScheduleId::__nm_zero();
let mut t_174: Big = Big::default();
let mut t_175: Big = Big::default();
let mut t_176: u8 = 0u8;
let mut t_177: Big = Big::default();
let mut t_178: Big = Big::default();
let mut t_179: Arc<String> = Arc::new(String::new());
let mut r_180: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_181: Arc<String> = Arc::new(String::new());
let mut t_182: Big = Big::default();
let mut t_183: Big = Big::default();
let mut t_184: u8 = 0u8;
let mut t_185: Big = Big::default();
let mut t_186: Big = Big::default();
let mut t_187: Arc<String> = Arc::new(String::new());
let mut r_188: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_189: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut t_190: Big = Big::default();
let mut t_191: Big = Big::default();
let mut t_192: u8 = 0u8;
let mut t_193: Big = Big::default();
let mut t_194: Big = Big::default();
let mut t_195: Arc<String> = Arc::new(String::new());
let mut r_196: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_197: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_198: Arc<String> = Arc::new(String::new());
let mut r_199: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_200: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_201: i64 = 0i64;
let mut t_202: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_203: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_204: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_205: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_206: Arc<String> = Arc::new(String::new());
let mut t_207: Big = Big::default();
let mut t_208: Big = Big::default();
let mut t_209: u8 = 0u8;
let mut t_210: Big = Big::default();
let mut t_211: Big = Big::default();
let mut r_212: i64 = 0i64;
let mut t_213: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_214: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_215: Arc<String> = Arc::new(String::new());
let mut t_216: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_217: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_218: Arc<String> = Arc::new(String::new());
let mut t_219: i64 = 0i64;
let mut t_220: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_221: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_222: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_223: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut x_224: i64 = 0i64;
let mut t_225: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_226: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_227: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_228: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_229: Arc<String> = Arc::new(String::new());
let mut t_230: Big = Big::default();
let mut t_231: Big = Big::default();
let mut t_232: u8 = 0u8;
let mut t_233: Big = Big::default();
let mut t_234: Big = Big::default();
let mut r_235: i64 = 0i64;
let mut t_236: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_237: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_238: Arc<String> = Arc::new(String::new());
let mut t_239: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_240: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_241: Arc<String> = Arc::new(String::new());
let mut t_242: i64 = 0i64;
let mut t_243: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_244: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_245: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_246: Arc<String> = Arc::new(String::new());
let mut x_247: i64 = 0i64;
let mut t_248: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_249: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_250: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_251: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_252: Arc<String> = Arc::new(String::new());
let mut t_253: Big = Big::default();
let mut t_254: Big = Big::default();
let mut t_255: u8 = 0u8;
let mut t_256: Big = Big::default();
let mut t_257: Big = Big::default();
let mut r_258: i64 = 0i64;
let mut t_259: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_260: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_261: Arc<String> = Arc::new(String::new());
let mut t_262: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_263: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_264: Arc<String> = Arc::new(String::new());
let mut t_265: i64 = 0i64;
let mut t_266: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_267: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_268: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_269: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_270: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_271: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_272: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_273: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_274: u64 = 0u64;
let mut v_275: Arc<String> = Arc::new(String::new());
let mut t_276: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_277: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_278: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_279: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_280: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_281: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_282: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut x_283: i64 = 0i64;
let mut t_284: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_285: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_286: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_287: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_288: Arc<String> = Arc::new(String::new());
let mut t_289: Big = Big::default();
let mut t_290: Big = Big::default();
let mut t_291: u8 = 0u8;
let mut t_292: Big = Big::default();
let mut t_293: Big = Big::default();
let mut r_294: i64 = 0i64;
let mut t_295: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_296: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_297: Arc<String> = Arc::new(String::new());
let mut t_298: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_299: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_300: Arc<String> = Arc::new(String::new());
let mut t_301: i64 = 0i64;
let mut t_302: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_303: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_304: Arc<String> = Arc::new(String::new());
let mut v_305: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_306: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_307: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_308: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_309: Arc<String> = Arc::new(String::new());
let mut t_310: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_311: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_312: Arc<String> = Arc::new(String::new());
let mut t_313: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_314: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_315: Arc<String> = Arc::new(String::new());
let mut t_316: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_317: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_318: Arc<String> = Arc::new(String::new());
let mut t_319: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_320: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_321: Arc<String> = Arc::new(String::new());
let mut t_322: Big = Big::default();
let mut t_323: Big = Big::default();
let mut t_324: u8 = 0u8;
let mut t_325: Big = Big::default();
let mut t_326: Big = Big::default();
let mut r_327: i64 = 0i64;
let mut t_328: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_329: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_330: Arc<String> = Arc::new(String::new());
let mut t_331: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_332: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
{ let __nm_s = a0.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_EventBody::C0(__f0) => {
v_0 = __f0;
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
t_10 = __nm_bofu(((a0.f_1) as u128));
if (((__nm_blt(t_10.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_10.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_12 = ((__nm_btos(t_10)) as i64);
} else {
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
}
__nm_Tstrata_types_EventBody::C1(__f0, __f1, __f2) => {
v_21 = __f0;
v_22 = __f1;
v_23 = __f2;
x_24 = a0.f_3.f_0;
t_25 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_26 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_27 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_28 = k_std_map_empty_a5915e25();
t_29 = k_strata_kernel_triggers_event_params_f9461f6b_u_kc9276acd();
t_30 = __nm_bofu(((a0.f_1.clone()) as u128));
t_31 = Big::S(9223372036854775807i64);
t_32 = __nm_ble(t_30, t_31);
if (t_32) != 0 {
t_33 = __nm_bofu(((a0.f_1) as u128));
if (((__nm_blt(t_33.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_33.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_35 = ((__nm_btos(t_33)) as i64);
} else {
t_34 = Big::S(9223372036854775807i64);
if (((__nm_blt(t_34.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_34.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_35 = ((__nm_btos(t_34)) as i64);
}
t_36 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(r_35)) };
t_37 = k_std_map_insert_6f72ce72_u(t_27, t_28, t_29, t_36);
t_38 = k_strata_kernel_triggers_event_params_f9461f6b_u_kdd049404();
t_39 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(x_24)) };
t_40 = k_std_map_insert_6f72ce72_u(t_26, t_37, t_38, t_39);
t_41 = k_strata_kernel_triggers_event_params_f9461f6b_u_k210057b4();
t_42 = ((a1) as i64);
t_43 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_42)) };
r_332 = k_std_map_insert_6f72ce72_u(t_25, t_40, t_41, t_43);
}
__nm_Tstrata_types_EventBody::C2(__f0, __f1) => {
v_44 = __f0;
v_45 = __f1;
x_46 = a0.f_3.f_0;
t_47 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_48 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_49 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_50 = k_std_map_empty_a5915e25();
t_51 = k_strata_kernel_triggers_event_params_f9461f6b_u_kc9276acd();
t_52 = __nm_bofu(((a0.f_1.clone()) as u128));
t_53 = Big::S(9223372036854775807i64);
t_54 = __nm_ble(t_52, t_53);
if (t_54) != 0 {
t_55 = __nm_bofu(((a0.f_1) as u128));
if (((__nm_blt(t_55.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_55.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_57 = ((__nm_btos(t_55)) as i64);
} else {
t_56 = Big::S(9223372036854775807i64);
if (((__nm_blt(t_56.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_56.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_57 = ((__nm_btos(t_56)) as i64);
}
t_58 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(r_57)) };
t_59 = k_std_map_insert_6f72ce72_u(t_49, t_50, t_51, t_58);
t_60 = k_strata_kernel_triggers_event_params_f9461f6b_u_kdd049404();
t_61 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(x_46)) };
t_62 = k_std_map_insert_6f72ce72_u(t_48, t_59, t_60, t_61);
t_63 = k_strata_kernel_triggers_event_params_f9461f6b_u_k210057b4();
t_64 = ((a1) as i64);
t_65 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_64)) };
r_332 = k_std_map_insert_6f72ce72_u(t_47, t_62, t_63, t_65);
}
__nm_Tstrata_types_EventBody::C3(__f0) => {
v_66 = __f0;
x_67 = a0.f_3.f_0;
t_68 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_69 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_70 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_71 = k_std_map_empty_a5915e25();
t_72 = k_strata_kernel_triggers_event_params_f9461f6b_u_kc9276acd();
t_73 = __nm_bofu(((a0.f_1.clone()) as u128));
t_74 = Big::S(9223372036854775807i64);
t_75 = __nm_ble(t_73, t_74);
if (t_75) != 0 {
t_76 = __nm_bofu(((a0.f_1) as u128));
if (((__nm_blt(t_76.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_76.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_78 = ((__nm_btos(t_76)) as i64);
} else {
t_77 = Big::S(9223372036854775807i64);
if (((__nm_blt(t_77.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_77.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_78 = ((__nm_btos(t_77)) as i64);
}
t_79 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(r_78)) };
t_80 = k_std_map_insert_6f72ce72_u(t_70, t_71, t_72, t_79);
t_81 = k_strata_kernel_triggers_event_params_f9461f6b_u_kdd049404();
t_82 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(x_67)) };
t_83 = k_std_map_insert_6f72ce72_u(t_69, t_80, t_81, t_82);
t_84 = k_strata_kernel_triggers_event_params_f9461f6b_u_k210057b4();
t_85 = ((a1) as i64);
t_86 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_85)) };
r_332 = k_std_map_insert_6f72ce72_u(t_68, t_83, t_84, t_86);
}
__nm_Tstrata_types_EventBody::C4(__f0, __f1, __f2) => {
v_87 = __f0;
v_88 = __f1;
v_89 = __f2;
x_90 = k_strata_kernel_triggers_fired_9a6bb4af(v_89);
t_91 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_92 = a0.f_3.f_0;
t_93 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_94 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_95 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_96 = k_std_map_empty_a5915e25();
t_97 = k_strata_kernel_triggers_event_params_f9461f6b_u_kc9276acd();
t_98 = __nm_bofu(((a0.f_1.clone()) as u128));
t_99 = Big::S(9223372036854775807i64);
t_100 = __nm_ble(t_98, t_99);
if (t_100) != 0 {
t_101 = __nm_bofu(((a0.f_1) as u128));
if (((__nm_blt(t_101.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_101.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_103 = ((__nm_btos(t_101)) as i64);
} else {
t_102 = Big::S(9223372036854775807i64);
if (((__nm_blt(t_102.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_102.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_103 = ((__nm_btos(t_102)) as i64);
}
t_104 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(r_103)) };
t_105 = k_std_map_insert_6f72ce72_u(t_95, t_96, t_97, t_104);
t_106 = k_strata_kernel_triggers_event_params_f9461f6b_u_kdd049404();
t_107 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(x_92)) };
t_108 = k_std_map_insert_6f72ce72_u(t_94, t_105, t_106, t_107);
t_109 = k_strata_kernel_triggers_event_params_f9461f6b_u_k210057b4();
t_110 = ((a1) as i64);
t_111 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_110)) };
t_112 = k_std_map_insert_6f72ce72_u(t_93, t_108, t_109, t_111);
t_113 = k_strata_kernel_triggers_event_params_f9461f6b_u_kf6072e7a();
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TriggerEvent::C0(__f0) => {
v_114 = __f0;
t_115 = __nm_bofu((((x_90.len() as u64)) as u128));
t_116 = Big::S(0i64);
t_117 = __nm_beq(t_115, t_116);
if (t_117) != 0 {
r_121 = k_strata_kernel_triggers_event_params_f9461f6b_u_ke7bb112d();
} else {
t_118 = Big::S(0i64);
t_119 = __nm_bofu((((x_90.len() as u64)) as u128));
if (((__nm_blt(t_118.clone(), Big::S(0i64))) | (__nm_ble(t_119, t_118.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_120 = {x_90}[__nm_ix(((__nm_btos(t_118)) as u64))].clone();
r_121 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_120)) };
}
r_197 = r_121;
}
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
v_122 = __f0;
v_123 = __f1;
{ let __nm_s = v_123;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_124 = __nm_bofu((((x_90.len() as u64)) as u128));
t_125 = Big::S(0i64);
t_126 = __nm_beq(t_124, t_125);
if (t_126) != 0 {
r_130 = k_strata_kernel_triggers_event_params_f9461f6b_u_ke7bb112d();
} else {
t_127 = Big::S(0i64);
t_128 = __nm_bofu((((x_90.len() as u64)) as u128));
if (((__nm_blt(t_127.clone(), Big::S(0i64))) | (__nm_ble(t_128, t_127.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_129 = {x_90}[__nm_ix(((__nm_btos(t_127)) as u64))].clone();
r_130 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_129)) };
}
r_132 = r_130;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_131 = __f0;
r_132 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_131)) };
}
_ => {
__nm_trap();
}
}
}
r_197 = r_132;
}
__nm_Tstrata_types_TriggerEvent::C2(__f0) => {
v_133 = __f0;
t_134 = __nm_bofu((((x_90.len() as u64)) as u128));
t_135 = Big::S(0i64);
t_136 = __nm_beq(t_134, t_135);
if (t_136) != 0 {
r_140 = k_strata_kernel_triggers_event_params_f9461f6b_u_ke7bb112d();
} else {
t_137 = Big::S(0i64);
t_138 = __nm_bofu((((x_90.len() as u64)) as u128));
if (((__nm_blt(t_137.clone(), Big::S(0i64))) | (__nm_ble(t_138, t_137.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_139 = {x_90}[__nm_ix(((__nm_btos(t_137)) as u64))].clone();
r_140 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_139)) };
}
r_197 = r_140;
}
__nm_Tstrata_types_TriggerEvent::C3(__f0) => {
v_141 = __f0;
t_142 = __nm_bofu((((x_90.len() as u64)) as u128));
t_143 = Big::S(0i64);
t_144 = __nm_beq(t_142, t_143);
if (t_144) != 0 {
r_148 = k_strata_kernel_triggers_event_params_f9461f6b_u_ke7bb112d();
} else {
t_145 = Big::S(0i64);
t_146 = __nm_bofu((((x_90.len() as u64)) as u128));
if (((__nm_blt(t_145.clone(), Big::S(0i64))) | (__nm_ble(t_146, t_145.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_147 = {x_90}[__nm_ix(((__nm_btos(t_145)) as u64))].clone();
r_148 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_147)) };
}
r_197 = r_148;
}
__nm_Tstrata_types_TriggerEvent::C4(__f0) => {
v_149 = __f0;
t_150 = __nm_bofu((((x_90.len() as u64)) as u128));
t_151 = Big::S(0i64);
t_152 = __nm_beq(t_150, t_151);
if (t_152) != 0 {
r_156 = k_strata_kernel_triggers_event_params_f9461f6b_u_ke7bb112d();
} else {
t_153 = Big::S(0i64);
t_154 = __nm_bofu((((x_90.len() as u64)) as u128));
if (((__nm_blt(t_153.clone(), Big::S(0i64))) | (__nm_ble(t_154, t_153.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_155 = {x_90}[__nm_ix(((__nm_btos(t_153)) as u64))].clone();
r_156 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_155)) };
}
r_197 = r_156;
}
__nm_Tstrata_types_TriggerEvent::C5(__f0) => {
v_157 = __f0;
t_158 = __nm_bofu((((x_90.len() as u64)) as u128));
t_159 = Big::S(0i64);
t_160 = __nm_beq(t_158, t_159);
if (t_160) != 0 {
r_164 = k_strata_kernel_triggers_event_params_f9461f6b_u_ke7bb112d();
} else {
t_161 = Big::S(0i64);
t_162 = __nm_bofu((((x_90.len() as u64)) as u128));
if (((__nm_blt(t_161.clone(), Big::S(0i64))) | (__nm_ble(t_162, t_161.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_163 = {x_90}[__nm_ix(((__nm_btos(t_161)) as u64))].clone();
r_164 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_163)) };
}
r_197 = r_164;
}
__nm_Tstrata_types_TriggerEvent::C6(__f0) => {
v_165 = __f0;
t_166 = __nm_bofu((((x_90.len() as u64)) as u128));
t_167 = Big::S(0i64);
t_168 = __nm_beq(t_166, t_167);
if (t_168) != 0 {
r_172 = k_strata_kernel_triggers_event_params_f9461f6b_u_ke7bb112d();
} else {
t_169 = Big::S(0i64);
t_170 = __nm_bofu((((x_90.len() as u64)) as u128));
if (((__nm_blt(t_169.clone(), Big::S(0i64))) | (__nm_ble(t_170, t_169.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_171 = {x_90}[__nm_ix(((__nm_btos(t_169)) as u64))].clone();
r_172 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_171)) };
}
r_197 = r_172;
}
__nm_Tstrata_types_TriggerEvent::C7(__f0) => {
v_173 = __f0;
t_174 = __nm_bofu((((x_90.len() as u64)) as u128));
t_175 = Big::S(0i64);
t_176 = __nm_beq(t_174, t_175);
if (t_176) != 0 {
r_180 = k_strata_kernel_triggers_event_params_f9461f6b_u_ke7bb112d();
} else {
t_177 = Big::S(0i64);
t_178 = __nm_bofu((((x_90.len() as u64)) as u128));
if (((__nm_blt(t_177.clone(), Big::S(0i64))) | (__nm_ble(t_178, t_177.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_179 = {x_90}[__nm_ix(((__nm_btos(t_177)) as u64))].clone();
r_180 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_179)) };
}
r_197 = r_180;
}
__nm_Tstrata_types_TriggerEvent::C8(__f0) => {
v_181 = __f0;
t_182 = __nm_bofu((((x_90.len() as u64)) as u128));
t_183 = Big::S(0i64);
t_184 = __nm_beq(t_182, t_183);
if (t_184) != 0 {
r_188 = k_strata_kernel_triggers_event_params_f9461f6b_u_ke7bb112d();
} else {
t_185 = Big::S(0i64);
t_186 = __nm_bofu((((x_90.len() as u64)) as u128));
if (((__nm_blt(t_185.clone(), Big::S(0i64))) | (__nm_ble(t_186, t_185.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_187 = {x_90}[__nm_ix(((__nm_btos(t_185)) as u64))].clone();
r_188 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_187)) };
}
r_197 = r_188;
}
__nm_Tstrata_types_TriggerEvent::C9(__f0) => {
v_189 = __f0;
t_190 = __nm_bofu((((x_90.len() as u64)) as u128));
t_191 = Big::S(0i64);
t_192 = __nm_beq(t_190, t_191);
if (t_192) != 0 {
r_196 = k_strata_kernel_triggers_event_params_f9461f6b_u_ke7bb112d();
} else {
t_193 = Big::S(0i64);
t_194 = __nm_bofu((((x_90.len() as u64)) as u128));
if (((__nm_blt(t_193.clone(), Big::S(0i64))) | (__nm_ble(t_194, t_193.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_195 = {x_90}[__nm_ix(((__nm_btos(t_193)) as u64))].clone();
r_196 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_195)) };
}
r_197 = r_196;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_197;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_199 = k_strata_kernel_triggers_event_params_f9461f6b_u_k82347a52();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_198 = __f0;
r_199 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_198)) };
}
_ => {
__nm_trap();
}
}
}
r_332 = k_std_map_insert_6f72ce72_u(t_91, t_112, t_113, r_199);
}
__nm_Tstrata_types_EventBody::C5(__f0) => {
v_200 = __f0;
x_201 = a0.f_3.f_0;
t_202 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_203 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_204 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_205 = k_std_map_empty_a5915e25();
t_206 = k_strata_kernel_triggers_event_params_f9461f6b_u_kc9276acd();
t_207 = __nm_bofu(((a0.f_1.clone()) as u128));
t_208 = Big::S(9223372036854775807i64);
t_209 = __nm_ble(t_207, t_208);
if (t_209) != 0 {
t_210 = __nm_bofu(((a0.f_1) as u128));
if (((__nm_blt(t_210.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_210.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_212 = ((__nm_btos(t_210)) as i64);
} else {
t_211 = Big::S(9223372036854775807i64);
if (((__nm_blt(t_211.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_211.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_212 = ((__nm_btos(t_211)) as i64);
}
t_213 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(r_212)) };
t_214 = k_std_map_insert_6f72ce72_u(t_204, t_205, t_206, t_213);
t_215 = k_strata_kernel_triggers_event_params_f9461f6b_u_kdd049404();
t_216 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(x_201)) };
t_217 = k_std_map_insert_6f72ce72_u(t_203, t_214, t_215, t_216);
t_218 = k_strata_kernel_triggers_event_params_f9461f6b_u_k210057b4();
t_219 = ((a1) as i64);
t_220 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_219)) };
r_332 = k_std_map_insert_6f72ce72_u(t_202, t_217, t_218, t_220);
}
__nm_Tstrata_types_EventBody::C6(__f0, __f1, __f2) => {
v_221 = __f0;
v_222 = __f1;
v_223 = __f2;
x_224 = a0.f_3.f_0;
t_225 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_226 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_227 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_228 = k_std_map_empty_a5915e25();
t_229 = k_strata_kernel_triggers_event_params_f9461f6b_u_kc9276acd();
t_230 = __nm_bofu(((a0.f_1.clone()) as u128));
t_231 = Big::S(9223372036854775807i64);
t_232 = __nm_ble(t_230, t_231);
if (t_232) != 0 {
t_233 = __nm_bofu(((a0.f_1) as u128));
if (((__nm_blt(t_233.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_233.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_235 = ((__nm_btos(t_233)) as i64);
} else {
t_234 = Big::S(9223372036854775807i64);
if (((__nm_blt(t_234.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_234.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_235 = ((__nm_btos(t_234)) as i64);
}
t_236 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(r_235)) };
t_237 = k_std_map_insert_6f72ce72_u(t_227, t_228, t_229, t_236);
t_238 = k_strata_kernel_triggers_event_params_f9461f6b_u_kdd049404();
t_239 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(x_224)) };
t_240 = k_std_map_insert_6f72ce72_u(t_226, t_237, t_238, t_239);
t_241 = k_strata_kernel_triggers_event_params_f9461f6b_u_k210057b4();
t_242 = ((a1) as i64);
t_243 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_242)) };
r_332 = k_std_map_insert_6f72ce72_u(t_225, t_240, t_241, t_243);
}
__nm_Tstrata_types_EventBody::C7(__f0, __f1, __f2) => {
v_244 = __f0;
v_245 = __f1;
v_246 = __f2;
x_247 = a0.f_3.f_0;
t_248 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_249 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_250 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_251 = k_std_map_empty_a5915e25();
t_252 = k_strata_kernel_triggers_event_params_f9461f6b_u_kc9276acd();
t_253 = __nm_bofu(((a0.f_1.clone()) as u128));
t_254 = Big::S(9223372036854775807i64);
t_255 = __nm_ble(t_253, t_254);
if (t_255) != 0 {
t_256 = __nm_bofu(((a0.f_1) as u128));
if (((__nm_blt(t_256.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_256.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_258 = ((__nm_btos(t_256)) as i64);
} else {
t_257 = Big::S(9223372036854775807i64);
if (((__nm_blt(t_257.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_257.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_258 = ((__nm_btos(t_257)) as i64);
}
t_259 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(r_258)) };
t_260 = k_std_map_insert_6f72ce72_u(t_250, t_251, t_252, t_259);
t_261 = k_strata_kernel_triggers_event_params_f9461f6b_u_kdd049404();
t_262 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(x_247)) };
t_263 = k_std_map_insert_6f72ce72_u(t_249, t_260, t_261, t_262);
t_264 = k_strata_kernel_triggers_event_params_f9461f6b_u_k210057b4();
t_265 = ((a1) as i64);
t_266 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_265)) };
r_332 = k_std_map_insert_6f72ce72_u(t_248, t_263, t_264, t_266);
}
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
v_267 = __f0;
v_268 = __f1;
v_269 = __f2;
v_270 = __f3;
v_271 = __f4;
v_272 = __f5;
v_273 = __f6;
v_274 = __f7;
v_275 = __f8;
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
t_292 = __nm_bofu(((a0.f_1) as u128));
if (((__nm_blt(t_292.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_292.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_294 = ((__nm_btos(t_292)) as i64);
} else {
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
v_305 = __f0;
r_307 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_305.f_0)) };
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_306 = __f0;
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
t_325 = __nm_bofu(((v_274) as u128));
if (((__nm_blt(t_325.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_325.clone())))) != 0 {
__nm_fail("strata.kernel.triggers.event_params", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_327 = ((__nm_btos(t_325)) as i64);
} else {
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
}
_ => {
__nm_trap();
}
}
}
return r_332;
}

fn k_strata_kernel_triggers_event_params_f9461f6b_u_k210057b4__nm_init() -> Arc<String> {
return Arc::new(String::from("hop"));
}

pub fn k_strata_kernel_triggers_event_params_f9461f6b_u_k210057b4() -> Arc<String> { __nm_konst(7767026840076605784u64, "k_strata_kernel_triggers_event_params_f9461f6b_u_k210057b4", k_strata_kernel_triggers_event_params_f9461f6b_u_k210057b4__nm_init) }

fn k_strata_kernel_triggers_event_params_f9461f6b_u_k3c5a27d0__nm_init() -> Arc<String> {
return Arc::new(String::from("owner"));
}

pub fn k_strata_kernel_triggers_event_params_f9461f6b_u_k3c5a27d0() -> Arc<String> { __nm_konst(6170043637755649688u64, "k_strata_kernel_triggers_event_params_f9461f6b_u_k3c5a27d0", k_strata_kernel_triggers_event_params_f9461f6b_u_k3c5a27d0__nm_init) }

fn k_strata_kernel_triggers_event_params_f9461f6b_u_k82347a52__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}

pub fn k_strata_kernel_triggers_event_params_f9461f6b_u_k82347a52() -> Tstrata_types_Value { __nm_konst(5861885862996806992u64, "k_strata_kernel_triggers_event_params_f9461f6b_u_k82347a52", k_strata_kernel_triggers_event_params_f9461f6b_u_k82347a52__nm_init) }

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

fn k_strata_kernel_triggers_event_params_f9461f6b_u_kbc71ce60__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_triggers_event_params_f9461f6b_u_kbc71ce60() -> Arc<String> { __nm_konst(6104095132197186286u64, "k_strata_kernel_triggers_event_params_f9461f6b_u_kbc71ce60", k_strata_kernel_triggers_event_params_f9461f6b_u_kbc71ce60__nm_init) }

fn k_strata_kernel_triggers_event_params_f9461f6b_u_kc61e589b__nm_init() -> Arc<String> {
return Arc::new(String::from("reason"));
}

pub fn k_strata_kernel_triggers_event_params_f9461f6b_u_kc61e589b() -> Arc<String> { __nm_konst(14242637469645322550u64, "k_strata_kernel_triggers_event_params_f9461f6b_u_kc61e589b", k_strata_kernel_triggers_event_params_f9461f6b_u_kc61e589b__nm_init) }

fn k_strata_kernel_triggers_event_params_f9461f6b_u_kc9276acd__nm_init() -> Arc<String> {
return Arc::new(String::from("seq"));
}

pub fn k_strata_kernel_triggers_event_params_f9461f6b_u_kc9276acd() -> Arc<String> { __nm_konst(18270899604863706144u64, "k_strata_kernel_triggers_event_params_f9461f6b_u_kc9276acd", k_strata_kernel_triggers_event_params_f9461f6b_u_kc9276acd__nm_init) }

fn k_strata_kernel_triggers_event_params_f9461f6b_u_kdd049404__nm_init() -> Arc<String> {
return Arc::new(String::from("at"));
}

pub fn k_strata_kernel_triggers_event_params_f9461f6b_u_kdd049404() -> Arc<String> { __nm_konst(15586921575041425257u64, "k_strata_kernel_triggers_event_params_f9461f6b_u_kdd049404", k_strata_kernel_triggers_event_params_f9461f6b_u_kdd049404__nm_init) }

fn k_strata_kernel_triggers_event_params_f9461f6b_u_ke7bb112d__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_triggers_event_params_f9461f6b_u_ke7bb112d() -> Tstd_Option_ac72a09a { __nm_konst(15394310484180026044u64, "k_strata_kernel_triggers_event_params_f9461f6b_u_ke7bb112d", k_strata_kernel_triggers_event_params_f9461f6b_u_ke7bb112d__nm_init) }

fn k_strata_kernel_triggers_event_params_f9461f6b_u_kf6072e7a__nm_init() -> Arc<String> {
return Arc::new(String::from("transition"));
}

pub fn k_strata_kernel_triggers_event_params_f9461f6b_u_kf6072e7a() -> Arc<String> { __nm_konst(4533964374152139758u64, "k_strata_kernel_triggers_event_params_f9461f6b_u_kf6072e7a", k_strata_kernel_triggers_event_params_f9461f6b_u_kf6072e7a__nm_init) }

fn k_strata_kernel_triggers_event_params_f9461f6b_u_kfba95456__nm_init() -> Arc<String> {
return Arc::new(String::from("balance"));
}

pub fn k_strata_kernel_triggers_event_params_f9461f6b_u_kfba95456() -> Arc<String> { __nm_konst(2507778877167062266u64, "k_strata_kernel_triggers_event_params_f9461f6b_u_kfba95456", k_strata_kernel_triggers_event_params_f9461f6b_u_kfba95456__nm_init) }

pub fn k_strata_kernel_triggers_fired_9a6bb4af(mut a0: Tstd_Option_ccceeea5) -> Arc<Vec<Arc<String>>> {
let mut v_0: Tstd_Map_8ccc5199 = Tstd_Map_8ccc5199::__nm_zero();
let mut r_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ccceeea5::C0 => {
r_1 = k_strata_kernel_triggers_fired_9a6bb4af_ke37d5b5d();
}
__nm_Tstd_Option_ccceeea5::C1(__f0) => {
v_0 = __f0;
r_1 = k_std_map_values_1b29e7ac(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_triggers_fired_9a6bb4af_ke37d5b5d__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_triggers_fired_9a6bb4af_ke37d5b5d() -> Arc<Vec<Arc<String>>> { __nm_konst(11946362105811638501u64, "k_strata_kernel_triggers_fired_9a6bb4af_ke37d5b5d", k_strata_kernel_triggers_fired_9a6bb4af_ke37d5b5d__nm_init) }

pub fn k_strata_kernel_triggers_hidden_162ea046_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Principal, mut a2: Tstd_Set_a4e5261e, mut a3: Tstrata_types_Timestamp, mut a4: Tstrata_types_Record, mut a5: Arc<String>) -> Tstrata_types_Result_c4a3b3f7 {
let mut t_0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_1: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: Tstrata_types_Result_41d419d2 = Tstrata_types_Result_41d419d2::__nm_zero();
let mut v_4: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_5: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut v_9: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_10: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_11: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_1 = Tstrata_types_FieldId { f_0: a5.clone() };
t_2 = k_std_map_has_2134c802_u(t_0, a4.f_6.clone(), t_1);
if (t_2) != 0 {
t_3 = k_strata_kernel_read_redact_690b229f_u(a0, a1, a2, a3, a4);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_41d419d2::C0(__f0) => {
v_4 = __f0;
t_5 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_6 = Tstrata_types_FieldId { f_0: a5 };
t_7 = k_std_map_has_2134c802_u(t_5, v_4.f_6, t_6);
t_8 = ((t_7) ^ (1u8));
r_10 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(t_8)) };
}
__nm_Tstrata_types_Result_41d419d2::C1(__f0) => {
v_9 = __f0;
r_10 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(v_9)) };
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
} else {
r_11 = k_strata_kernel_triggers_hidden_162ea046_u_k697045f0();
}
return r_11;
}

fn k_strata_kernel_triggers_hidden_162ea046_u_k697045f0__nm_init() -> Tstrata_types_Result_c4a3b3f7 {
return Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}

pub fn k_strata_kernel_triggers_hidden_162ea046_u_k697045f0() -> Tstrata_types_Result_c4a3b3f7 { __nm_konst(15743467327119092338u64, "k_strata_kernel_triggers_hidden_162ea046_u_k697045f0", k_strata_kernel_triggers_hidden_162ea046_u_k697045f0__nm_init) }

pub fn k_strata_kernel_triggers_lost_authority_6bc5133e(mut a0: Tstrata_types_TenantState) -> Arc<Vec<Tstrata_kernel_triggers_LostAuthority>> {
let mut t_0: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut v_1: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_AutomationDef>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_kernel_triggers_LostAuthority>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_kernel_triggers_LostAuthority>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut v_9: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut r_10: u8 = 0u8;
let mut v_11: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_12: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_13: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_14: Tstd_Option_4cf0acc1 = Tstd_Option_4cf0acc1::__nm_zero();
let mut t_15: Tstd_Option_4cf0acc1 = Tstd_Option_4cf0acc1::__nm_zero();
let mut t_16: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_17: u64 = 0u64;
let mut t_18: u64 = 0u64;
let mut t_20: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_21: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_22: u8 = 0u8;
let mut t_23: Tstd_Tuple2_13fcb8f8 = Tstd_Tuple2_13fcb8f8::__nm_zero();
let mut r_24: Tstd_Option_4cf0acc1 = Tstd_Option_4cf0acc1::__nm_zero();
let mut v_25: Tstd_Tuple2_13fcb8f8 = Tstd_Tuple2_13fcb8f8::__nm_zero();
let mut r_26: Tstd_Option_4cf0acc1 = Tstd_Option_4cf0acc1::__nm_zero();
let mut x_27: Tstd_Option_4cf0acc1 = Tstd_Option_4cf0acc1::__nm_zero();
let mut v_28: Tstd_Tuple2_13fcb8f8 = Tstd_Tuple2_13fcb8f8::__nm_zero();
let mut t_29: Tstrata_kernel_triggers_LostAuthority = Tstrata_kernel_triggers_LostAuthority::__nm_zero();
let mut r_30: Arc<Vec<Tstrata_kernel_triggers_LostAuthority>> = Arc::new(Vec::new());
let mut r_31: Arc<Vec<Tstrata_kernel_triggers_LostAuthority>> = Arc::new(Vec::new());
let mut r_32: Arc<Vec<Tstrata_kernel_triggers_LostAuthority>> = Arc::new(Vec::new());
let mut r_33: Arc<Vec<Tstrata_kernel_triggers_LostAuthority>> = Arc::new(Vec::new());
t_0 = a0.f_5.f_11.clone();
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd1e9084::C0 => {
r_33 = k_strata_kernel_triggers_lost_authority_6bc5133e_k807b7baf();
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_1 = __f0;
t_2 = k_std_map_values_e7ba4442(v_1);
t_3 = k_strata_kernel_triggers_lost_authority_6bc5133e_k807b7baf();
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.triggers.lost_authority");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
{ let __nm_s = t_5.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9106fc70::C0 => {
r_10 = 0u8;
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
v_9 = __f0;
r_10 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_10) != 0 {
r_32 = t_4;
} else {
{ let __nm_s = t_5.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_31 = t_4;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_11 = __f0;
t_12 = t_5.f_2.f_0;
t_13 = k_std_set_elements_7ed4fff1(t_12);
t_14 = k_strata_kernel_triggers_lost_authority_6bc5133e_ka32a51c6();
t_15 = t_14;
t_17 = 0u64;
t_18 = (t_13.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.triggers.lost_authority");
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
t_16 = t_13[__nm_ix(t_17)].clone();
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4cf0acc1::C0 => {
t_20 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(v_11.clone())) };
t_21 = k_strata_kernel_rules_may_confer_3bddaea8_u(a0.clone(), t_20, t_16.clone());
t_22 = ((t_21.f_1) ^ (1u8));
if (t_22) != 0 {
t_23 = Tstd_Tuple2_13fcb8f8 { f_0: t_16, f_1: t_21.f_2 };
r_24 = Tstd_Option_4cf0acc1 { v: Arc::new(__nm_Tstd_Option_4cf0acc1::C1(t_23)) };
} else {
r_24 = k_strata_kernel_triggers_lost_authority_6bc5133e_ka32a51c6();
}
r_26 = r_24;
}
__nm_Tstd_Option_4cf0acc1::C1(__f0) => {
v_25 = __f0;
r_26 = Tstd_Option_4cf0acc1 { v: Arc::new(__nm_Tstd_Option_4cf0acc1::C1(v_25)) };
}
_ => {
__nm_trap();
}
}
}
t_15 = r_26;
t_17 = (t_17).wrapping_add(1u64);
}
x_27 = t_15;
{ let __nm_s = x_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4cf0acc1::C0 => {
r_30 = t_4;
}
__nm_Tstd_Option_4cf0acc1::C1(__f0) => {
v_28 = __f0;
t_29 = Tstrata_kernel_triggers_LostAuthority { f_0: t_5.f_0, f_1: v_11, f_2: v_28.f_0, f_3: v_28.f_1 };
r_30 = { let mut __t = t_4; let __v = t_29; __nm_push("strata.kernel.triggers.lost_authority", &mut __t, __v); __t };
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
r_32 = r_31;
}
t_4 = r_32;
t_6 = (t_6).wrapping_add(1u64);
}
r_33 = t_4;
}
_ => {
__nm_trap();
}
}
}
return r_33;
}

fn k_strata_kernel_triggers_lost_authority_6bc5133e_k807b7baf__nm_init() -> Arc<Vec<Tstrata_kernel_triggers_LostAuthority>> {
return Arc::new(Vec::<Tstrata_kernel_triggers_LostAuthority>::new());
}

pub fn k_strata_kernel_triggers_lost_authority_6bc5133e_k807b7baf() -> Arc<Vec<Tstrata_kernel_triggers_LostAuthority>> { __nm_konst(9239199070710310104u64, "k_strata_kernel_triggers_lost_authority_6bc5133e_k807b7baf", k_strata_kernel_triggers_lost_authority_6bc5133e_k807b7baf__nm_init) }

fn k_strata_kernel_triggers_lost_authority_6bc5133e_ka32a51c6__nm_init() -> Tstd_Option_4cf0acc1 {
return Tstd_Option_4cf0acc1 { v: Arc::new(__nm_Tstd_Option_4cf0acc1::C0) };
}

pub fn k_strata_kernel_triggers_lost_authority_6bc5133e_ka32a51c6() -> Tstd_Option_4cf0acc1 { __nm_konst(8653820232351087510u64, "k_strata_kernel_triggers_lost_authority_6bc5133e_ka32a51c6", k_strata_kernel_triggers_lost_authority_6bc5133e_ka32a51c6__nm_init) }

pub fn k_strata_kernel_triggers_matches_32fba31e_u(mut a0: Tstrata_types_TriggerEvent, mut a1: Tstrata_types_EventBody) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut v_2: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_4: u64 = 0u64;
let mut v_5: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_6: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_7: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_8: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_9: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_10: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut v_11: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_12: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_13: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_14: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_15: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_16: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_17: Arc<String> = Arc::new(String::new());
let mut v_18: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_19: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_20: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_21: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_22: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_23: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_24: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_25: u64 = 0u64;
let mut v_26: Arc<String> = Arc::new(String::new());
let mut r_27: u8 = 0u8;
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_30: Arc<String> = Arc::new(String::new());
let mut v_31: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_32: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_33: u64 = 0u64;
let mut v_34: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_35: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_36: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_37: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_38: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_39: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut t_40: u8 = 0u8;
let mut v_41: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_45: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_46: u8 = 0u8;
let mut v_47: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_48: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_49: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_50: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_51: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_52: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_53: Arc<String> = Arc::new(String::new());
let mut v_54: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_55: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_56: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_57: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_58: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_59: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_60: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_61: u64 = 0u64;
let mut v_62: Arc<String> = Arc::new(String::new());
let mut r_63: u8 = 0u8;
let mut v_64: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_65: Arc<String> = Arc::new(String::new());
let mut v_66: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_67: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_68: u64 = 0u64;
let mut v_69: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_70: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_71: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_72: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_73: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_74: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut v_75: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_76: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_77: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_78: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_79: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_80: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_81: Arc<String> = Arc::new(String::new());
let mut v_82: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_83: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_84: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_85: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_86: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_87: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_88: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_89: u64 = 0u64;
let mut v_90: Arc<String> = Arc::new(String::new());
let mut r_91: u8 = 0u8;
let mut v_92: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_93: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_94: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_95: Arc<String> = Arc::new(String::new());
let mut v_96: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_97: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_98: u64 = 0u64;
let mut v_99: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_100: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_101: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_102: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_103: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_104: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut v_105: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_106: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_107: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_108: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_109: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_110: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_111: Arc<String> = Arc::new(String::new());
let mut v_112: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_113: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_114: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_115: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_116: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_117: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_118: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_119: u64 = 0u64;
let mut v_120: Arc<String> = Arc::new(String::new());
let mut r_121: u8 = 0u8;
let mut v_122: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_123: Tstrata_types_ScheduleId = Tstrata_types_ScheduleId::__nm_zero();
let mut v_124: Arc<String> = Arc::new(String::new());
let mut v_125: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut r_126: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TriggerEvent::C0(__f0) => {
v_0 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_EventBody::C0(__f0) => {
v_1 = __f0;
r_27 = 0u8;
}
__nm_Tstrata_types_EventBody::C1(__f0, __f1, __f2) => {
v_2 = __f0;
v_3 = __f1;
v_4 = __f2;
r_27 = 0u8;
}
__nm_Tstrata_types_EventBody::C2(__f0, __f1) => {
v_5 = __f0;
v_6 = __f1;
r_27 = 0u8;
}
__nm_Tstrata_types_EventBody::C3(__f0) => {
v_7 = __f0;
r_27 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_7.f_1, v_0);
}
__nm_Tstrata_types_EventBody::C4(__f0, __f1, __f2) => {
v_8 = __f0;
v_9 = __f1;
v_10 = __f2;
r_27 = 0u8;
}
__nm_Tstrata_types_EventBody::C5(__f0) => {
v_11 = __f0;
r_27 = 0u8;
}
__nm_Tstrata_types_EventBody::C6(__f0, __f1, __f2) => {
v_12 = __f0;
v_13 = __f1;
v_14 = __f2;
r_27 = 0u8;
}
__nm_Tstrata_types_EventBody::C7(__f0, __f1, __f2) => {
v_15 = __f0;
v_16 = __f1;
v_17 = __f2;
r_27 = 0u8;
}
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
v_18 = __f0;
v_19 = __f1;
v_20 = __f2;
v_21 = __f3;
v_22 = __f4;
v_23 = __f5;
v_24 = __f6;
v_25 = __f7;
v_26 = __f8;
r_27 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_126 = r_27;
}
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
v_28 = __f0;
v_29 = __f1;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_EventBody::C0(__f0) => {
v_30 = __f0;
r_63 = 0u8;
}
__nm_Tstrata_types_EventBody::C1(__f0, __f1, __f2) => {
v_31 = __f0;
v_32 = __f1;
v_33 = __f2;
r_63 = 0u8;
}
__nm_Tstrata_types_EventBody::C2(__f0, __f1) => {
v_34 = __f0;
v_35 = __f1;
r_63 = 0u8;
}
__nm_Tstrata_types_EventBody::C3(__f0) => {
v_36 = __f0;
r_63 = 0u8;
}
__nm_Tstrata_types_EventBody::C4(__f0, __f1, __f2) => {
v_37 = __f0;
v_38 = __f1;
v_39 = __f2;
t_40 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_38.f_1, v_28);
{ let __nm_s = v_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_46 = 1u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_41 = __f0;
t_44 = { let __c0 = v_41; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_triggers_matches_32fba31e_u_l_42(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_45 = k_strata_kernel_triggers_fired_9a6bb4af(v_39);
r_46 = k_std_array_any_2cbde623_u(t_44, t_45);
}
_ => {
__nm_trap();
}
}
}
r_63 = ((t_40) & (r_46));
}
__nm_Tstrata_types_EventBody::C5(__f0) => {
v_47 = __f0;
r_63 = 0u8;
}
__nm_Tstrata_types_EventBody::C6(__f0, __f1, __f2) => {
v_48 = __f0;
v_49 = __f1;
v_50 = __f2;
r_63 = 0u8;
}
__nm_Tstrata_types_EventBody::C7(__f0, __f1, __f2) => {
v_51 = __f0;
v_52 = __f1;
v_53 = __f2;
r_63 = 0u8;
}
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
v_54 = __f0;
v_55 = __f1;
v_56 = __f2;
v_57 = __f3;
v_58 = __f4;
v_59 = __f5;
v_60 = __f6;
v_61 = __f7;
v_62 = __f8;
r_63 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_126 = r_63;
}
__nm_Tstrata_types_TriggerEvent::C2(__f0) => {
v_64 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_EventBody::C0(__f0) => {
v_65 = __f0;
r_91 = 0u8;
}
__nm_Tstrata_types_EventBody::C1(__f0, __f1, __f2) => {
v_66 = __f0;
v_67 = __f1;
v_68 = __f2;
r_91 = 0u8;
}
__nm_Tstrata_types_EventBody::C2(__f0, __f1) => {
v_69 = __f0;
v_70 = __f1;
r_91 = 0u8;
}
__nm_Tstrata_types_EventBody::C3(__f0) => {
v_71 = __f0;
r_91 = 0u8;
}
__nm_Tstrata_types_EventBody::C4(__f0, __f1, __f2) => {
v_72 = __f0;
v_73 = __f1;
v_74 = __f2;
r_91 = 0u8;
}
__nm_Tstrata_types_EventBody::C5(__f0) => {
v_75 = __f0;
r_91 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_75.f_1, v_64);
}
__nm_Tstrata_types_EventBody::C6(__f0, __f1, __f2) => {
v_76 = __f0;
v_77 = __f1;
v_78 = __f2;
r_91 = 0u8;
}
__nm_Tstrata_types_EventBody::C7(__f0, __f1, __f2) => {
v_79 = __f0;
v_80 = __f1;
v_81 = __f2;
r_91 = 0u8;
}
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
v_82 = __f0;
v_83 = __f1;
v_84 = __f2;
v_85 = __f3;
v_86 = __f4;
v_87 = __f5;
v_88 = __f6;
v_89 = __f7;
v_90 = __f8;
r_91 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_126 = r_91;
}
__nm_Tstrata_types_TriggerEvent::C3(__f0) => {
v_92 = __f0;
r_126 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C4(__f0) => {
v_93 = __f0;
r_126 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C5(__f0) => {
v_94 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_EventBody::C0(__f0) => {
v_95 = __f0;
r_121 = 0u8;
}
__nm_Tstrata_types_EventBody::C1(__f0, __f1, __f2) => {
v_96 = __f0;
v_97 = __f1;
v_98 = __f2;
r_121 = 0u8;
}
__nm_Tstrata_types_EventBody::C2(__f0, __f1) => {
v_99 = __f0;
v_100 = __f1;
r_121 = 0u8;
}
__nm_Tstrata_types_EventBody::C3(__f0) => {
v_101 = __f0;
r_121 = 0u8;
}
__nm_Tstrata_types_EventBody::C4(__f0, __f1, __f2) => {
v_102 = __f0;
v_103 = __f1;
v_104 = __f2;
r_121 = 0u8;
}
__nm_Tstrata_types_EventBody::C5(__f0) => {
v_105 = __f0;
r_121 = 0u8;
}
__nm_Tstrata_types_EventBody::C6(__f0, __f1, __f2) => {
v_106 = __f0;
v_107 = __f1;
v_108 = __f2;
r_121 = 0u8;
}
__nm_Tstrata_types_EventBody::C7(__f0, __f1, __f2) => {
v_109 = __f0;
v_110 = __f1;
v_111 = __f2;
r_121 = 0u8;
}
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
v_112 = __f0;
v_113 = __f1;
v_114 = __f2;
v_115 = __f3;
v_116 = __f4;
v_117 = __f5;
v_118 = __f6;
v_119 = __f7;
v_120 = __f8;
r_121 = k_strata_types_LedgerUnit_eq_f08e7539_u(v_94, v_114);
}
_ => {
__nm_trap();
}
}
}
r_126 = r_121;
}
__nm_Tstrata_types_TriggerEvent::C6(__f0) => {
v_122 = __f0;
r_126 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C7(__f0) => {
v_123 = __f0;
r_126 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C8(__f0) => {
v_124 = __f0;
r_126 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C9(__f0) => {
v_125 = __f0;
r_126 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_126;
}

pub fn k_strata_kernel_triggers_matches_32fba31e_u_l_42(mut cp_43: Arc<String>, mut a0: Arc<String>) -> u8 {
return __nm_seq(&*{a0}, &*{cp_43});
}

pub fn k_strata_kernel_triggers_reads_b8809535_u(mut a0: Tstrata_types_Expr, mut a1: Arc<Vec<Tstrata_kernel_triggers_Reads>>) -> Arc<Vec<Tstrata_kernel_triggers_Reads>> {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_kernel_triggers_Reads = Tstrata_kernel_triggers_Reads::__nm_zero();
let mut v_4: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_5: Arc<String> = Arc::new(String::new());
let mut v_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_kernel_triggers_Reads = Tstrata_kernel_triggers_Reads::__nm_zero();
let mut v_8: Arc<String> = Arc::new(String::new());
let mut v_9: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_11: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
let mut t_13: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
let mut v_17: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
let mut t_19: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_20: u64 = 0u64;
let mut t_21: u64 = 0u64;
let mut v_23: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_24: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_25: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_26: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
let mut v_27: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_28: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_29: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
let mut v_30: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_32: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_33: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_35: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
let mut v_36: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_38: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_45: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_46: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
let mut t_47: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
let mut t_48: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_50: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_51: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_52: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
let mut t_53: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
let mut v_54: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_55: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_56: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_57: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
let mut v_58: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_59: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_60: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
let mut v_61: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_62: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_63: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_64: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_65: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
let mut v_66: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_67: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
let mut tcp_a0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut tcp_a1: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
'l_tail: loop {
__nm_tick("strata.kernel.triggers.reads");
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0;
r_67 = a1;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0;
v_2 = __f1;
t_3 = Tstrata_kernel_triggers_Reads { v: Arc::new(__nm_Tstrata_kernel_triggers_Reads::C0(v_1, v_2)) };
r_67 = { let mut __t = a1; let __v = t_3; __nm_push("strata.kernel.triggers.reads", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_4 = __f0;
v_5 = __f1;
v_6 = __f2;
t_7 = Tstrata_kernel_triggers_Reads { v: Arc::new(__nm_Tstrata_kernel_triggers_Reads::C1(v_4, v_5, v_6)) };
r_67 = { let mut __t = a1; let __v = t_7; __nm_push("strata.kernel.triggers.reads", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_8 = __f0;
r_67 = a1;
}
__nm_Tstrata_types_Expr::C4 => {
r_67 = a1;
}
__nm_Tstrata_types_Expr::C5 => {
r_67 = a1;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_9 = __f0;
r_67 = a1;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_10 = __f0;
tcp_a0 = v_10;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_11 = __f0;
t_12 = a1;
t_14 = 0u64;
t_15 = (v_11.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.triggers.reads");
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = v_11[__nm_ix(t_14)].clone();
t_12 = k_strata_kernel_triggers_reads_b8809535_u(t_13, t_12);
t_14 = (t_14).wrapping_add(1u64);
}
r_67 = t_12;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_17 = __f0;
t_18 = a1;
t_20 = 0u64;
t_21 = (v_17.len() as u64);
'l_L_22: loop {
__nm_tick("strata.kernel.triggers.reads");
if ((((t_20) >= (t_21)) as u8)) != 0 {
break 'l_L_22;
} else {
}
t_19 = v_17[__nm_ix(t_20)].clone();
t_18 = k_strata_kernel_triggers_reads_b8809535_u(t_19, t_18);
t_20 = (t_20).wrapping_add(1u64);
}
r_67 = t_18;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_23 = __f0;
v_24 = __f1;
v_25 = __f2;
t_26 = k_strata_kernel_triggers_reads_b8809535_u(v_24, a1);
tcp_a0 = v_25;
tcp_a1 = t_26;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_27 = __f0;
v_28 = __f1;
t_29 = k_strata_kernel_triggers_reads_b8809535_u(v_27, a1);
tcp_a0 = v_28;
tcp_a1 = t_29;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_30 = __f0;
tcp_a0 = v_30;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_31 = __f0;
tcp_a0 = v_31;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_32 = __f0;
tcp_a0 = v_32;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_33 = __f0;
v_34 = __f1;
t_35 = k_strata_kernel_triggers_reads_b8809535_u(v_33, a1);
tcp_a0 = v_34;
tcp_a1 = t_35;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_36 = __f0;
v_37 = __f1;
t_38 = k_strata_kernel_triggers_reads_b8809535_u(v_36, a1);
tcp_a0 = v_37;
tcp_a1 = t_38;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_39 = __f0;
tcp_a0 = v_39;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_40 = __f0;
tcp_a0 = v_40;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_41 = __f0;
tcp_a0 = v_41;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_42 = __f0;
v_43 = __f1;
v_44 = __f2;
v_45 = __f3;
t_46 = k_strata_kernel_triggers_reads_b8809535_u(v_42, a1);
t_47 = k_strata_kernel_triggers_reads_b8809535_u(v_43, t_46);
t_48 = k_strata_kernel_triggers_reads_b8809535_u(v_44, t_47);
tcp_a0 = v_45;
tcp_a1 = t_48;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_49 = __f0;
v_50 = __f1;
v_51 = __f2;
t_52 = k_strata_kernel_triggers_reads_b8809535_u(v_49, a1);
t_53 = k_strata_kernel_triggers_reads_b8809535_u(v_50, t_52);
tcp_a0 = v_51;
tcp_a1 = t_53;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_54 = __f0;
v_55 = __f1;
v_56 = __f2;
t_57 = k_strata_kernel_triggers_reads_b8809535_u(v_55, a1);
tcp_a0 = v_56;
tcp_a1 = t_57;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_58 = __f0;
v_59 = __f1;
t_60 = k_strata_kernel_triggers_reads_b8809535_u(v_58, a1);
tcp_a0 = v_59;
tcp_a1 = t_60;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_61 = __f0;
v_62 = __f1;
tcp_a0 = v_62;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_63 = __f0;
v_64 = __f1;
t_65 = k_strata_kernel_triggers_reads_b8809535_u(v_63, a1);
tcp_a0 = v_64;
tcp_a1 = t_65;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_66 = __f0;
tcp_a0 = v_66;
tcp_a1 = a1;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
return r_67;
}
}

pub fn k_strata_kernel_triggers_scopes_1ea1b1f9_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Timestamp, mut a3: Tstrata_types_EventBody) -> Tstrata_types_Result_cd1932ba {
let mut v_0: Arc<String> = Arc::new(String::new());
let mut v_1: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_3: u64 = 0u64;
let mut v_4: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_5: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_6: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_7: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_8: u8 = 0u8;
let mut t_9: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_10: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_11: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_12: Tstrata_kernel_triggers_Scopes = Tstrata_kernel_triggers_Scopes::__nm_zero();
let mut r_13: Tstd_Option_552c482f = Tstd_Option_552c482f::__nm_zero();
let mut v_14: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_15: Tstrata_types_Result_cd1932ba = Tstrata_types_Result_cd1932ba::__nm_zero();
let mut v_16: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_17: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_18: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut t_19: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_20: u8 = 0u8;
let mut t_21: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_22: u8 = 0u8;
let mut t_23: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut r_24: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_25: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_26: Tstrata_kernel_triggers_Scopes = Tstrata_kernel_triggers_Scopes::__nm_zero();
let mut t_27: Tstd_Option_552c482f = Tstd_Option_552c482f::__nm_zero();
let mut v_28: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_29: Tstrata_types_Result_cd1932ba = Tstrata_types_Result_cd1932ba::__nm_zero();
let mut r_30: Tstrata_types_Result_cd1932ba = Tstrata_types_Result_cd1932ba::__nm_zero();
let mut v_31: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_32: Tstrata_types_Result_cd1932ba = Tstrata_types_Result_cd1932ba::__nm_zero();
let mut v_33: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_34: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_35: u8 = 0u8;
let mut t_36: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_37: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_38: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_39: Tstrata_kernel_triggers_Scopes = Tstrata_kernel_triggers_Scopes::__nm_zero();
let mut r_40: Tstd_Option_552c482f = Tstd_Option_552c482f::__nm_zero();
let mut v_41: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_42: Tstrata_types_Result_cd1932ba = Tstrata_types_Result_cd1932ba::__nm_zero();
let mut v_43: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_44: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_45: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_46: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_47: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_48: Arc<String> = Arc::new(String::new());
let mut v_49: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_50: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_51: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_52: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_53: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_54: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_55: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_56: u64 = 0u64;
let mut v_57: Arc<String> = Arc::new(String::new());
let mut r_58: Tstrata_types_Result_cd1932ba = Tstrata_types_Result_cd1932ba::__nm_zero();
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_EventBody::C0(__f0) => {
v_0 = __f0;
r_58 = k_strata_kernel_triggers_scopes_1ea1b1f9_u_k7a5e0dac();
}
__nm_Tstrata_types_EventBody::C1(__f0, __f1, __f2) => {
v_1 = __f0;
v_2 = __f1;
v_3 = __f2;
r_58 = k_strata_kernel_triggers_scopes_1ea1b1f9_u_k7a5e0dac();
}
__nm_Tstrata_types_EventBody::C2(__f0, __f1) => {
v_4 = __f0;
v_5 = __f1;
r_58 = k_strata_kernel_triggers_scopes_1ea1b1f9_u_k7a5e0dac();
}
__nm_Tstrata_types_EventBody::C3(__f0) => {
v_6 = __f0;
t_7 = k_strata_kernel_read_visible_in_a16c2a52_u(a0, a1, v_6.clone(), a2);
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_8 = __f0;
if (v_8) != 0 {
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
v_16 = __f0;
v_17 = __f1;
v_18 = __f2;
t_19 = k_strata_kernel_read_visible_in_a16c2a52_u(a0.clone(), a1.clone(), v_17.clone(), a2.clone());
{ let __nm_s = t_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_20 = __f0;
if (v_20) != 0 {
t_21 = k_strata_kernel_read_visible_in_a16c2a52_u(a0, a1, v_16.clone(), a2);
{ let __nm_s = t_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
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
v_33 = __f0;
t_34 = k_strata_kernel_read_visible_in_a16c2a52_u(a0, a1, v_33.clone(), a2);
{ let __nm_s = t_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_35 = __f0;
if (v_35) != 0 {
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
__nm_Tstrata_types_EventBody::C6(__f0, __f1, __f2) => {
v_43 = __f0;
v_44 = __f1;
v_45 = __f2;
r_58 = k_strata_kernel_triggers_scopes_1ea1b1f9_u_k7a5e0dac();
}
__nm_Tstrata_types_EventBody::C7(__f0, __f1, __f2) => {
v_46 = __f0;
v_47 = __f1;
v_48 = __f2;
r_58 = k_strata_kernel_triggers_scopes_1ea1b1f9_u_k7a5e0dac();
}
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
v_49 = __f0;
v_50 = __f1;
v_51 = __f2;
v_52 = __f3;
v_53 = __f4;
v_54 = __f5;
v_55 = __f6;
v_56 = __f7;
v_57 = __f8;
r_58 = k_strata_kernel_triggers_scopes_1ea1b1f9_u_ke7f62800();
}
_ => {
__nm_trap();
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
let mut t_0: Tstd_Option_552c482f = Tstd_Option_552c482f::__nm_zero();
t_0 = Tstd_Option_552c482f { v: Arc::new(__nm_Tstd_Option_552c482f::C0) };
return Tstrata_types_Result_cd1932ba { v: Arc::new(__nm_Tstrata_types_Result_cd1932ba::C0(t_0)) };
}

pub fn k_strata_kernel_triggers_scopes_1ea1b1f9_u_k7a5e0dac() -> Tstrata_types_Result_cd1932ba { __nm_konst(7444178983172499470u64, "k_strata_kernel_triggers_scopes_1ea1b1f9_u_k7a5e0dac", k_strata_kernel_triggers_scopes_1ea1b1f9_u_k7a5e0dac__nm_init) }

fn k_strata_kernel_triggers_scopes_1ea1b1f9_u_kb5056358__nm_init() -> Tstd_Option_552c482f {
return Tstd_Option_552c482f { v: Arc::new(__nm_Tstd_Option_552c482f::C0) };
}

pub fn k_strata_kernel_triggers_scopes_1ea1b1f9_u_kb5056358() -> Tstd_Option_552c482f { __nm_konst(10780842820639685046u64, "k_strata_kernel_triggers_scopes_1ea1b1f9_u_kb5056358", k_strata_kernel_triggers_scopes_1ea1b1f9_u_kb5056358__nm_init) }

fn k_strata_kernel_triggers_scopes_1ea1b1f9_u_ke7f62800__nm_init() -> Tstrata_types_Result_cd1932ba {
let mut t_0: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_1: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_2: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_3: Tstrata_kernel_triggers_Scopes = Tstrata_kernel_triggers_Scopes::__nm_zero();
let mut t_4: Tstd_Option_552c482f = Tstd_Option_552c482f::__nm_zero();
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_1 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_2 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_3 = Tstrata_kernel_triggers_Scopes { f_0: t_0, f_1: t_1, f_2: t_2 };
t_4 = Tstd_Option_552c482f { v: Arc::new(__nm_Tstd_Option_552c482f::C1(t_3)) };
return Tstrata_types_Result_cd1932ba { v: Arc::new(__nm_Tstrata_types_Result_cd1932ba::C0(t_4)) };
}

pub fn k_strata_kernel_triggers_scopes_1ea1b1f9_u_ke7f62800() -> Tstrata_types_Result_cd1932ba { __nm_konst(11339724438636795673u64, "k_strata_kernel_triggers_scopes_1ea1b1f9_u_ke7f62800", k_strata_kernel_triggers_scopes_1ea1b1f9_u_ke7f62800__nm_init) }

pub fn k_strata_kernel_triggers_suspend_lost_c4a241bb_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_TransitionResult) -> Tstd_Tuple2_5bad734d {
let mut x_0: Arc<Vec<Tstrata_kernel_triggers_LostAuthority>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_5: Tstrata_kernel_triggers_LostAuthority = Tstrata_kernel_triggers_LostAuthority::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut v_9: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_10: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_11: Tstd_Option_83b42bd5 = Tstd_Option_83b42bd5::__nm_zero();
let mut v_12: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_13: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_14: Tstd_Option_9106fc70 = Tstd_Option_9106fc70::__nm_zero();
let mut t_15: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut r_16: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut r_17: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut x_18: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_19: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_20: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_21: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_22: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_23: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_24: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_25: Tstrata_kernel_triggers_LostAuthority = Tstrata_kernel_triggers_LostAuthority::__nm_zero();
let mut t_26: u64 = 0u64;
let mut t_27: u64 = 0u64;
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_45: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_46: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_47: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_48: Tstrata_kernel_triggers_LostAuthority = Tstrata_kernel_triggers_LostAuthority::__nm_zero();
let mut t_49: u64 = 0u64;
let mut t_50: u64 = 0u64;
let mut t_52: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_53: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut r_54: Tstd_Tuple2_5bad734d = Tstd_Tuple2_5bad734d::__nm_zero();
x_0 = k_strata_kernel_triggers_lost_authority_6bc5133e(a0.clone());
t_1 = __nm_bofu((((x_0.len() as u64)) as u128));
t_2 = Big::S(0i64);
t_3 = __nm_beq(t_1, t_2);
if (t_3) != 0 {
r_54 = Tstd_Tuple2_5bad734d { f_0: a0, f_1: a2 };
} else {
t_4 = a0.f_5;
t_6 = 0u64;
t_7 = (x_0.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.triggers.suspend_lost");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = x_0[__nm_ix(t_6)].clone();
{ let __nm_s = t_4.f_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd1e9084::C0 => {
r_17 = k_strata_kernel_triggers_suspend_lost_c4a241bb_u_k41bd61d6();
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_9 = __f0;
t_10 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_11 = k_std_map_get_6bbdd595_u(t_10, v_9.clone(), t_5.f_0.clone());
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_83b42bd5::C0 => {
r_16 = v_9;
}
__nm_Tstd_Option_83b42bd5::C1(__f0) => {
v_12 = __f0;
t_13 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_14 = Tstd_Option_9106fc70 { v: Arc::new(__nm_Tstd_Option_9106fc70::C1(t_5.f_2)) };
t_15 = Tstrata_types_AutomationDef { f_0: v_12.f_0, f_1: v_12.f_1, f_2: v_12.f_2, f_3: v_12.f_3, f_4: v_12.f_4, f_5: v_12.f_5, f_6: v_12.f_6, f_7: v_12.f_7, f_8: t_14, f_9: v_12.f_9 };
r_16 = k_std_map_insert_7e1520b1_u(t_13, v_9, t_5.f_0, t_15);
}
_ => {
__nm_trap();
}
}
}
r_17 = Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C1(r_16)) };
}
_ => {
__nm_trap();
}
}
}
t_4 = Tstrata_types_TenantSchema { f_0: t_4.f_0, f_1: t_4.f_1, f_2: t_4.f_2, f_3: t_4.f_3, f_4: t_4.f_4, f_5: t_4.f_5, f_6: t_4.f_6, f_7: t_4.f_7, f_8: t_4.f_8, f_9: t_4.f_9, f_10: t_4.f_10, f_11: r_17, f_12: t_4.f_12, f_13: t_4.f_13, f_14: t_4.f_14, f_15: t_4.f_15, f_16: t_4.f_16, f_17: t_4.f_17, f_18: t_4.f_18, f_19: t_4.f_19, f_20: t_4.f_20, f_21: t_4.f_21, f_22: t_4.f_22, f_23: t_4.f_23, f_24: t_4.f_24 };
t_6 = (t_6).wrapping_add(1u64);
}
x_18 = t_4;
t_19 = Tstrata_types_TenantState { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: x_18.clone(), f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10 };
t_20 = a2.f_0.f_5.clone();
t_21 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(x_18)) };
t_22 = { let mut __t = t_20; let __v = t_21; __nm_push("strata.kernel.triggers.suspend_lost", &mut __t, __v); __t };
t_23 = Tstrata_types_StateDelta { f_5: t_22, ..a2.f_0 };
t_24 = a2.f_3;
t_26 = 0u64;
t_27 = (x_0.len() as u64);
'l_L_28: loop {
__nm_tick("strata.kernel.triggers.suspend_lost");
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
t_25 = x_0[__nm_ix(t_26)].clone();
t_29 = k_strata_kernel_triggers_suspend_lost_c4a241bb_u_kaf822d3d();
t_30 = t_25.f_0.f_0;
t_31 = k_strata_kernel_triggers_suspend_lost_c4a241bb_u_k041d7c9c();
t_32 = __nm_cat(t_30, &*{t_31});
t_33 = __nm_cat(t_29, &*{t_32});
t_34 = k_strata_kernel_triggers_suspend_lost_c4a241bb_u_kd2c75e28();
t_35 = t_25.f_1.f_0;
t_36 = k_strata_kernel_triggers_suspend_lost_c4a241bb_u_ka2faddb4();
t_37 = t_25.f_2.f_0;
t_38 = k_strata_kernel_triggers_suspend_lost_c4a241bb_u_k8715b275();
t_39 = __nm_cat(t_38, &*{t_25.f_3});
t_40 = __nm_cat(t_37, &*{t_39});
t_41 = __nm_cat(t_36, &*{t_40});
t_42 = __nm_cat(t_35, &*{t_41});
t_43 = __nm_cat(t_34, &*{t_42});
t_44 = Tstrata_types_Check { f_0: t_33, f_1: 1u8, f_2: t_43 };
{ let __v = t_44; __nm_push("strata.kernel.triggers.suspend_lost", &mut t_24, __v); }
t_26 = (t_26).wrapping_add(1u64);
}
t_45 = Tstrata_types_TransitionResult { f_0: t_23, f_1: a2.f_1, f_2: a2.f_2, f_3: t_24, f_4: a2.f_4 };
t_46 = k_strata_kernel_triggers_suspend_lost_c4a241bb_u_k6e67ce41();
t_47 = t_46;
t_49 = 0u64;
t_50 = (x_0.len() as u64);
'l_L_51: loop {
__nm_tick("strata.kernel.triggers.suspend_lost");
if ((((t_49) >= (t_50)) as u8)) != 0 {
break 'l_L_51;
} else {
}
t_48 = x_0[__nm_ix(t_49)].clone();
t_52 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C6(t_48.f_0, t_48.f_1, t_48.f_2)) };
{ let __v = t_52; __nm_push("strata.kernel.triggers.suspend_lost", &mut t_47, __v); }
t_49 = (t_49).wrapping_add(1u64);
}
t_53 = k_strata_kernel_triggers_append_events_7113587c_u(t_45, a1, t_47);
r_54 = Tstd_Tuple2_5bad734d { f_0: t_19, f_1: t_53 };
}
return r_54;
}

fn k_strata_kernel_triggers_suspend_lost_c4a241bb_u_k041d7c9c__nm_init() -> Arc<String> {
return Arc::new(String::from(":suspended"));
}

pub fn k_strata_kernel_triggers_suspend_lost_c4a241bb_u_k041d7c9c() -> Arc<String> { __nm_konst(16228802292787387294u64, "k_strata_kernel_triggers_suspend_lost_c4a241bb_u_k041d7c9c", k_strata_kernel_triggers_suspend_lost_c4a241bb_u_k041d7c9c__nm_init) }

fn k_strata_kernel_triggers_suspend_lost_c4a241bb_u_k41bd61d6__nm_init() -> Tstd_Option_cd1e9084 {
return Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) };
}

pub fn k_strata_kernel_triggers_suspend_lost_c4a241bb_u_k41bd61d6() -> Tstd_Option_cd1e9084 { __nm_konst(188634009567942287u64, "k_strata_kernel_triggers_suspend_lost_c4a241bb_u_k41bd61d6", k_strata_kernel_triggers_suspend_lost_c4a241bb_u_k41bd61d6__nm_init) }

fn k_strata_kernel_triggers_suspend_lost_c4a241bb_u_k6e67ce41__nm_init() -> Arc<Vec<Tstrata_types_EventBody>> {
return Arc::new(Vec::<Tstrata_types_EventBody>::new());
}

pub fn k_strata_kernel_triggers_suspend_lost_c4a241bb_u_k6e67ce41() -> Arc<Vec<Tstrata_types_EventBody>> { __nm_konst(10780433460410136212u64, "k_strata_kernel_triggers_suspend_lost_c4a241bb_u_k6e67ce41", k_strata_kernel_triggers_suspend_lost_c4a241bb_u_k6e67ce41__nm_init) }

fn k_strata_kernel_triggers_suspend_lost_c4a241bb_u_k8715b275__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_triggers_suspend_lost_c4a241bb_u_k8715b275() -> Arc<String> { __nm_konst(17985541590019369869u64, "k_strata_kernel_triggers_suspend_lost_c4a241bb_u_k8715b275", k_strata_kernel_triggers_suspend_lost_c4a241bb_u_k8715b275__nm_init) }

fn k_strata_kernel_triggers_suspend_lost_c4a241bb_u_ka2faddb4__nm_init() -> Arc<String> {
return Arc::new(String::from(" may no longer confer role "));
}

pub fn k_strata_kernel_triggers_suspend_lost_c4a241bb_u_ka2faddb4() -> Arc<String> { __nm_konst(14645231158370150477u64, "k_strata_kernel_triggers_suspend_lost_c4a241bb_u_ka2faddb4", k_strata_kernel_triggers_suspend_lost_c4a241bb_u_ka2faddb4__nm_init) }

fn k_strata_kernel_triggers_suspend_lost_c4a241bb_u_kaf822d3d__nm_init() -> Arc<String> {
return Arc::new(String::from("automation:"));
}

pub fn k_strata_kernel_triggers_suspend_lost_c4a241bb_u_kaf822d3d() -> Arc<String> { __nm_konst(3217870249400475235u64, "k_strata_kernel_triggers_suspend_lost_c4a241bb_u_kaf822d3d", k_strata_kernel_triggers_suspend_lost_c4a241bb_u_kaf822d3d__nm_init) }

fn k_strata_kernel_triggers_suspend_lost_c4a241bb_u_kd2c75e28__nm_init() -> Arc<String> {
return Arc::new(String::from("definer "));
}

pub fn k_strata_kernel_triggers_suspend_lost_c4a241bb_u_kd2c75e28() -> Arc<String> { __nm_konst(9204259346029863711u64, "k_strata_kernel_triggers_suspend_lost_c4a241bb_u_kd2c75e28", k_strata_kernel_triggers_suspend_lost_c4a241bb_u_kd2c75e28__nm_init) }

pub fn k_strata_kernel_triggers_unreadable_f6205e6d_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Principal, mut a2: Tstd_Set_a4e5261e, mut a3: Tstrata_types_Timestamp, mut a4: Tstrata_types_Expr, mut a5: Tstrata_kernel_triggers_Scopes) -> Tstrata_types_Result_6ca7fa5c {
let mut t_0: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_kernel_triggers_Reads>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut t_3: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut t_4: Tstrata_kernel_triggers_Reads = Tstrata_kernel_triggers_Reads::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut v_8: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_9: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_10: Arc<String> = Arc::new(String::new());
let mut r_11: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_12: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_13: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_14: u8 = 0u8;
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_24: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut v_25: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_26: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut r_27: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut v_28: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_29: Arc<String> = Arc::new(String::new());
let mut v_30: Arc<String> = Arc::new(String::new());
let mut r_31: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_32: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_33: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_34: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_35: u8 = 0u8;
let mut v_36: i64 = 0i64;
let mut v_37: Arc<String> = Arc::new(String::new());
let mut v_38: i64 = 0i64;
let mut v_39: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_40: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_41: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_42: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_43: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_44: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_45: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_46: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_47: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_48: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_49: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_50: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_51: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_52: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_53: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_54: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_55: u8 = 0u8;
let mut t_56: u8 = 0u8;
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Big = Big::default();
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_74: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_75: u8 = 0u8;
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_85: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut v_86: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_87: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut r_88: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut v_89: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_90: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut r_91: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut v_92: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_93: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut r_94: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut r_95: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut v_96: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_97: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut r_98: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut r_99: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut v_100: Arc<String> = Arc::new(String::new());
let mut t_101: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_102: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
let mut v_103: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_104: Tstrata_types_Result_6ca7fa5c = Tstrata_types_Result_6ca7fa5c::__nm_zero();
t_0 = k_strata_kernel_triggers_unreadable_f6205e6d_u_k809def98();
t_1 = k_strata_kernel_triggers_reads_b8809535_u(a4, t_0);
t_2 = k_strata_kernel_triggers_unreadable_f6205e6d_u_k8cbb251a();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.triggers.unreadable");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6ca7fa5c::C0(__f0) => {
v_8 = __f0;
{ let __nm_s = v_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_triggers_Reads::C0(__f0, __f1) => {
v_9 = __f0;
v_10 = __f1;
{ let __nm_s = v_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Scope::C0 => {
r_11 = a5.f_0.clone();
}
__nm_Tstrata_types_Scope::C1 => {
r_11 = a5.f_1.clone();
}
__nm_Tstrata_types_Scope::C2 => {
r_11 = a5.f_2.clone();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_27 = k_strata_kernel_triggers_unreadable_f6205e6d_u_k8cbb251a();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_12 = __f0;
t_13 = k_strata_kernel_triggers_hidden_162ea046_u(a0.clone(), a1.clone(), a2.clone(), a3.clone(), v_12.clone(), v_10.clone());
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_14 = __f0;
if (v_14) != 0 {
t_15 = k_strata_kernel_triggers_unreadable_f6205e6d_u_kaa3e87f7();
t_16 = v_12.f_1.f_0;
t_17 = k_strata_kernel_triggers_unreadable_f6205e6d_u_k4312223e();
t_18 = k_strata_kernel_triggers_unreadable_f6205e6d_u_kf59942bf();
t_19 = __nm_cat(v_10, &*{t_18});
t_20 = __nm_cat(t_17, &*{t_19});
t_21 = __nm_cat(t_16, &*{t_20});
t_22 = __nm_cat(t_15, &*{t_21});
t_23 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_22)) };
r_24 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C0(t_23)) };
} else {
r_24 = k_strata_kernel_triggers_unreadable_f6205e6d_u_k8cbb251a();
}
r_26 = r_24;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_25 = __f0;
r_26 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C1(v_25)) };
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
r_99 = r_27;
}
__nm_Tstrata_kernel_triggers_Reads::C1(__f0, __f1, __f2) => {
v_28 = __f0;
v_29 = __f1;
v_30 = __f2;
{ let __nm_s = v_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Scope::C0 => {
r_31 = a5.f_0.clone();
}
__nm_Tstrata_types_Scope::C1 => {
r_31 = a5.f_1.clone();
}
__nm_Tstrata_types_Scope::C2 => {
r_31 = a5.f_2.clone();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_98 = k_strata_kernel_triggers_unreadable_f6205e6d_u_k8cbb251a();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_32 = __f0;
t_33 = Tstrata_types_FieldId { f_0: v_29.clone() };
t_34 = k_strata_kernel_state_Record_get_4ef205d7_u(v_32.clone(), t_33);
{ let __nm_s = t_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_97 = k_strata_kernel_triggers_unreadable_f6205e6d_u_k8cbb251a();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_35 = __f0;
r_97 = k_strata_kernel_triggers_unreadable_f6205e6d_u_k8cbb251a();
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_36 = __f0;
r_97 = k_strata_kernel_triggers_unreadable_f6205e6d_u_k8cbb251a();
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_37 = __f0;
r_97 = k_strata_kernel_triggers_unreadable_f6205e6d_u_k8cbb251a();
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_38 = __f0;
r_97 = k_strata_kernel_triggers_unreadable_f6205e6d_u_k8cbb251a();
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_39 = __f0;
x_40 = v_32.f_1;
t_41 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_42 = a0.f_0.f_5.clone();
t_43 = k_std_map_get_72d7be2b_u(t_41, t_42.f_1, x_40.clone());
{ let __nm_s = t_43;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_47 = k_strata_kernel_triggers_unreadable_f6205e6d_u_kf7171a11();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_44 = __f0;
t_45 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_46 = Tstrata_types_FieldId { f_0: v_29.clone() };
r_47 = k_std_map_get_57f6cd71_u(t_45, v_44.f_2, t_46);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_49 = k_strata_kernel_triggers_unreadable_f6205e6d_u_k971b247b();
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_48 = __f0;
r_49 = k_strata_kernel_types_FieldType_ref_target_01044950(v_48.f_2);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_49;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_95 = k_strata_kernel_triggers_unreadable_f6205e6d_u_k8cbb251a();
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_50 = __f0;
if (v_50.f_2) != 0 {
r_94 = k_strata_kernel_triggers_unreadable_f6205e6d_u_k8cbb251a();
} else {
t_51 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a0.clone(), v_50.f_0.clone(), v_39.clone());
{ let __nm_s = t_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_52 = __f0;
{ let __nm_s = v_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_91 = k_strata_kernel_triggers_unreadable_f6205e6d_u_k8cbb251a();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_53 = __f0;
t_54 = k_strata_kernel_read_visible_in_a16c2a52_u(a0.clone(), a1.clone(), v_53.clone(), a3.clone());
{ let __nm_s = t_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_55 = __f0;
t_56 = ((v_55) ^ (1u8));
if (t_56) != 0 {
t_57 = k_strata_kernel_triggers_unreadable_f6205e6d_u_k0ad33313();
t_58 = k_strata_kernel_triggers_unreadable_f6205e6d_u_k4312223e();
t_59 = k_strata_kernel_triggers_unreadable_f6205e6d_u_k720d3543();
t_60 = v_50.f_0.f_0;
t_61 = k_strata_kernel_triggers_unreadable_f6205e6d_u_kfe5a5997();
t_62 = __nm_bofu(((v_39.f_0) as u128));
t_63 = __nm_bdec(t_62);
t_64 = k_strata_kernel_triggers_unreadable_f6205e6d_u_kf59942bf();
t_65 = __nm_cat(t_63, &*{t_64});
t_66 = __nm_cat(t_61, &*{t_65});
t_67 = __nm_cat(t_60, &*{t_66});
t_68 = __nm_cat(t_59, &*{t_67});
t_69 = __nm_cat(v_29, &*{t_68});
t_70 = __nm_cat(t_58, &*{t_69});
t_71 = __nm_cat(x_40.f_0, &*{t_70});
t_72 = __nm_cat(t_57, &*{t_71});
t_73 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_72)) };
r_88 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C0(t_73)) };
} else {
t_74 = k_strata_kernel_triggers_hidden_162ea046_u(a0.clone(), a1.clone(), a2.clone(), a3.clone(), v_53, v_30.clone());
{ let __nm_s = t_74;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_75 = __f0;
if (v_75) != 0 {
t_76 = k_strata_kernel_triggers_unreadable_f6205e6d_u_kaa3e87f7();
t_77 = v_50.f_0.f_0;
t_78 = k_strata_kernel_triggers_unreadable_f6205e6d_u_k4312223e();
t_79 = k_strata_kernel_triggers_unreadable_f6205e6d_u_kf59942bf();
t_80 = __nm_cat(v_30, &*{t_79});
t_81 = __nm_cat(t_78, &*{t_80});
t_82 = __nm_cat(t_77, &*{t_81});
t_83 = __nm_cat(t_76, &*{t_82});
t_84 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_83)) };
r_85 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C0(t_84)) };
} else {
r_85 = k_strata_kernel_triggers_unreadable_f6205e6d_u_k8cbb251a();
}
r_87 = r_85;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_86 = __f0;
r_87 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C1(v_86)) };
}
_ => {
__nm_trap();
}
}
}
r_88 = r_87;
}
r_90 = r_88;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_89 = __f0;
r_90 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C1(v_89)) };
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
r_93 = r_91;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_92 = __f0;
r_93 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C1(v_92)) };
}
_ => {
__nm_trap();
}
}
}
r_94 = r_93;
}
r_95 = r_94;
}
_ => {
__nm_trap();
}
}
}
r_97 = r_95;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_96 = __f0;
r_97 = k_strata_kernel_triggers_unreadable_f6205e6d_u_k8cbb251a();
}
_ => {
__nm_trap();
}
}
}
r_98 = r_97;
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
r_102 = r_99;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_100 = __f0;
t_101 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_100)) };
r_102 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C0(t_101)) };
}
_ => {
__nm_trap();
}
}
}
r_104 = r_102;
}
__nm_Tstrata_types_Result_6ca7fa5c::C1(__f0) => {
v_103 = __f0;
r_104 = Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C1(v_103)) };
}
_ => {
__nm_trap();
}
}
}
t_3 = r_104;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

fn k_strata_kernel_triggers_unreadable_f6205e6d_u_k0ad33313__nm_init() -> Arc<String> {
return Arc::new(String::from("follows "));
}

pub fn k_strata_kernel_triggers_unreadable_f6205e6d_u_k0ad33313() -> Arc<String> { __nm_konst(819045902910826338u64, "k_strata_kernel_triggers_unreadable_f6205e6d_u_k0ad33313", k_strata_kernel_triggers_unreadable_f6205e6d_u_k0ad33313__nm_init) }

fn k_strata_kernel_triggers_unreadable_f6205e6d_u_k4312223e__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_triggers_unreadable_f6205e6d_u_k4312223e() -> Arc<String> { __nm_konst(14609588018697531976u64, "k_strata_kernel_triggers_unreadable_f6205e6d_u_k4312223e", k_strata_kernel_triggers_unreadable_f6205e6d_u_k4312223e__nm_init) }

fn k_strata_kernel_triggers_unreadable_f6205e6d_u_k720d3543__nm_init() -> Arc<String> {
return Arc::new(String::from(" to "));
}

pub fn k_strata_kernel_triggers_unreadable_f6205e6d_u_k720d3543() -> Arc<String> { __nm_konst(5205843143406592759u64, "k_strata_kernel_triggers_unreadable_f6205e6d_u_k720d3543", k_strata_kernel_triggers_unreadable_f6205e6d_u_k720d3543__nm_init) }

fn k_strata_kernel_triggers_unreadable_f6205e6d_u_k809def98__nm_init() -> Arc<Vec<Tstrata_kernel_triggers_Reads>> {
return Arc::new(Vec::<Tstrata_kernel_triggers_Reads>::new());
}

pub fn k_strata_kernel_triggers_unreadable_f6205e6d_u_k809def98() -> Arc<Vec<Tstrata_kernel_triggers_Reads>> { __nm_konst(4063274403925442005u64, "k_strata_kernel_triggers_unreadable_f6205e6d_u_k809def98", k_strata_kernel_triggers_unreadable_f6205e6d_u_k809def98__nm_init) }

fn k_strata_kernel_triggers_unreadable_f6205e6d_u_k8cbb251a__nm_init() -> Tstrata_types_Result_6ca7fa5c {
let mut t_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
return Tstrata_types_Result_6ca7fa5c { v: Arc::new(__nm_Tstrata_types_Result_6ca7fa5c::C0(t_0)) };
}

pub fn k_strata_kernel_triggers_unreadable_f6205e6d_u_k8cbb251a() -> Tstrata_types_Result_6ca7fa5c { __nm_konst(17823108811353424741u64, "k_strata_kernel_triggers_unreadable_f6205e6d_u_k8cbb251a", k_strata_kernel_triggers_unreadable_f6205e6d_u_k8cbb251a__nm_init) }

fn k_strata_kernel_triggers_unreadable_f6205e6d_u_k971b247b__nm_init() -> Tstd_Option_7c596d00 {
return Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C0) };
}

pub fn k_strata_kernel_triggers_unreadable_f6205e6d_u_k971b247b() -> Tstd_Option_7c596d00 { __nm_konst(13282269949649803371u64, "k_strata_kernel_triggers_unreadable_f6205e6d_u_k971b247b", k_strata_kernel_triggers_unreadable_f6205e6d_u_k971b247b__nm_init) }

fn k_strata_kernel_triggers_unreadable_f6205e6d_u_kaa3e87f7__nm_init() -> Arc<String> {
return Arc::new(String::from("reads "));
}

pub fn k_strata_kernel_triggers_unreadable_f6205e6d_u_kaa3e87f7() -> Arc<String> { __nm_konst(7625631168753179094u64, "k_strata_kernel_triggers_unreadable_f6205e6d_u_kaa3e87f7", k_strata_kernel_triggers_unreadable_f6205e6d_u_kaa3e87f7__nm_init) }

fn k_strata_kernel_triggers_unreadable_f6205e6d_u_kf59942bf__nm_init() -> Arc<String> {
return Arc::new(String::from(", which the automation may not read"));
}

pub fn k_strata_kernel_triggers_unreadable_f6205e6d_u_kf59942bf() -> Arc<String> { __nm_konst(14118320358562159252u64, "k_strata_kernel_triggers_unreadable_f6205e6d_u_kf59942bf", k_strata_kernel_triggers_unreadable_f6205e6d_u_kf59942bf__nm_init) }

fn k_strata_kernel_triggers_unreadable_f6205e6d_u_kf7171a11__nm_init() -> Tstd_Option_0e9265c3 {
return Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}

pub fn k_strata_kernel_triggers_unreadable_f6205e6d_u_kf7171a11() -> Tstd_Option_0e9265c3 { __nm_konst(17524855619748784246u64, "k_strata_kernel_triggers_unreadable_f6205e6d_u_kf7171a11", k_strata_kernel_triggers_unreadable_f6205e6d_u_kf7171a11__nm_init) }

fn k_strata_kernel_triggers_unreadable_f6205e6d_u_kfe5a5997__nm_init() -> Arc<String> {
return Arc::new(String::from(" "));
}

pub fn k_strata_kernel_triggers_unreadable_f6205e6d_u_kfe5a5997() -> Arc<String> { __nm_konst(4869365701649725573u64, "k_strata_kernel_triggers_unreadable_f6205e6d_u_kfe5a5997", k_strata_kernel_triggers_unreadable_f6205e6d_u_kfe5a5997__nm_init) }

