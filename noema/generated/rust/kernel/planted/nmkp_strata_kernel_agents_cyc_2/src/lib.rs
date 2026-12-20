#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char_cyc::*;
use nmkp_std_cmp::*;
use nmkp_std_crypto::*;
use nmkp_std_eq::*;
use nmkp_std_f64::*;
use nmkp_std_int::*;
use nmkp_std_json::*;
use nmkp_std_set::*;
use nmkp_std_utf8::*;
use nmkp_strata_kernel_agents_cyc_1::*;
use nmkp_strata_kernel_approvals::*;
use nmkp_strata_kernel_automation::*;
use nmkp_strata_kernel_canon::*;
use nmkp_strata_kernel_capabilities::*;
use nmkp_strata_kernel_debug_cyc_1::*;
use nmkp_strata_kernel_debug_cyc_2::*;
use nmkp_strata_kernel_intent::*;
use nmkp_strata_kernel_json::*;
use nmkp_strata_kernel_limits::*;
use nmkp_strata_kernel_model::*;
use nmkp_strata_kernel_products::*;
use nmkp_strata_kernel_query_plan::*;
use nmkp_strata_kernel_segments::*;
use nmkp_strata_kernel_state::*;
use nmkp_strata_kernel_types::*;
use nmkp_strata_kernel_ui::*;
use nmkp_strata_types_1::*;
use nmkp_strata_types_2::*;
use nmkp_strata_types_3::*;

#[derive(Clone)]
pub struct Tstd_Map_b4bd2290 {
pub f_0: Arc<Vec<Tstd_Tuple2_b38f3760>>,
}

impl Tstd_Map_b4bd2290 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_b4bd2290 { f_0: Arc::new(Vec::new()) } }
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
pub enum __nm_Tstd_Option_4c40ffcd {
C0,
C1(Tstrata_kernel_dependencies_Reads),
}
#[derive(Clone)]
pub struct Tstd_Option_4c40ffcd { pub v: Arc<__nm_Tstd_Option_4c40ffcd> }

impl Tstd_Option_4c40ffcd {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_4c40ffcd { v: Arc::new(__nm_Tstd_Option_4c40ffcd::C0) } }
}

#[derive(Clone)]
pub struct Tstd_Set_af8caed9 {
pub f_0: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>,
}

impl Tstd_Set_af8caed9 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Set_af8caed9 { f_0: Arc::new(Vec::new()) } }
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
pub struct Tstd_Tuple2_4313eb96 {
pub f_0: Tstrata_types_RoleId,
pub f_1: Tstrata_kernel_rules_RolePower,
}

impl Tstd_Tuple2_4313eb96 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_4313eb96 { f_0: Tstrata_types_RoleId { f_0: Arc::new(String::new()) }, f_1: Tstrata_kernel_rules_RolePower { v: Arc::new(__nm_Tstrata_kernel_rules_RolePower::C0(Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(Arc::new(String::new()))) })) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_5af82ece {
pub f_0: Tstrata_types_Result_af8d8444,
pub f_1: Tstrata_types_TenantSchema,
}

impl Tstd_Tuple2_5af82ece {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_5af82ece { f_0: Tstrata_types_Result_af8d8444 { v: Arc::new(__nm_Tstrata_types_Result_af8d8444::C0(Arc::new(Vec::new()))) }, f_1: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } } } }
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
pub struct Tstd_Tuple2_b38f3760 {
pub f_0: Tstrata_kernel_dependencies_DependentId,
pub f_1: Tstrata_kernel_dependencies_Reads,
}

impl Tstd_Tuple2_b38f3760 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_b38f3760 { f_0: Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(Tstrata_types_QueryId { f_0: Arc::new(String::new()) })) }, f_1: Tstrata_kernel_dependencies_Reads { f_0: Tstd_Set_ea0251ef { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Set_bdc8c710 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Set_af8caed9 { f_0: Arc::new(Vec::new()) } } } }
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
pub struct Tstd_Tuple3_9a256b7d {
pub f_0: Tstrata_kernel_dependencies_DependentId,
pub f_1: u8,
pub f_2: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>,
}

impl Tstd_Tuple3_9a256b7d {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple3_9a256b7d { f_0: Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(Tstrata_types_QueryId { f_0: Arc::new(String::new()) })) }, f_1: 0u8, f_2: Arc::new(Vec::new()) } }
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
pub struct Tstrata_kernel_dependencies_DependencyGraph {
pub f_0: Tstd_Map_b4bd2290,
}

impl Tstrata_kernel_dependencies_DependencyGraph {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_dependencies_DependencyGraph { f_0: Tstd_Map_b4bd2290 { f_0: Arc::new(Vec::new()) } } }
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
pub struct Tstrata_kernel_dependencies_Reads {
pub f_0: Tstd_Set_ea0251ef,
pub f_1: Tstd_Set_bdc8c710,
pub f_2: Tstd_Set_af8caed9,
}

impl Tstrata_kernel_dependencies_Reads {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_dependencies_Reads { f_0: Tstd_Set_ea0251ef { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Set_bdc8c710 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Set_af8caed9 { f_0: Arc::new(Vec::new()) } } }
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
pub enum __nm_Tstrata_types_Result_af8d8444 {
C0(Arc<Vec<Tstrata_kernel_dependencies_DependentId>>),
C1(Arc<String>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_af8d8444 { pub v: Arc<__nm_Tstrata_types_Result_af8d8444> }

impl Tstrata_types_Result_af8d8444 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_af8d8444 { v: Arc::new(__nm_Tstrata_types_Result_af8d8444::C0(Arc::new(Vec::new()))) } }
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

pub fn k_std_array_bsearch_e8d11e15_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_b38f3760) -> Tstrata_kernel_dependencies_DependentId>, mut a2: Arc<Vec<Tstd_Tuple2_b38f3760>>, mut a3: Tstrata_kernel_dependencies_DependentId) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_e5d2a040_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_eee6da52_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId>, mut a2: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>, mut a3: Tstrata_kernel_dependencies_DependentId) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_0eec188a_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_go_0eec188a_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId>, mut a2: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>, mut a3: Tstrata_kernel_dependencies_DependentId, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_8: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Tstrata_kernel_dependencies_DependentId { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId>);
let mut tcp_a2: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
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

pub fn k_std_array_bsearch_go_e5d2a040_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_b38f3760) -> Tstrata_kernel_dependencies_DependentId>, mut a2: Arc<Vec<Tstd_Tuple2_b38f3760>>, mut a3: Tstrata_kernel_dependencies_DependentId, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_b38f3760 = Tstd_Tuple2_b38f3760::__nm_zero();
let mut t_8: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_b38f3760) -> Tstrata_kernel_dependencies_DependentId> = (Arc::new(|_p0: Tstd_Tuple2_b38f3760| -> Tstrata_kernel_dependencies_DependentId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_b38f3760) -> Tstrata_kernel_dependencies_DependentId>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_b38f3760>> = Arc::new(Vec::new());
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

pub fn k_std_array_concat_91950606_u(mut a0: Arc<Vec<Tstd_Tuple2_b38f3760>>, mut a1: Arc<Vec<Tstd_Tuple2_b38f3760>>) -> Arc<Vec<Tstd_Tuple2_b38f3760>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_b38f3760>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_b38f3760 = Tstd_Tuple2_b38f3760::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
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

pub fn k_std_array_concat_ad94fd56_u(mut a0: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>, mut a1: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>) -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> {
let mut t_0: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_1: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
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

pub fn k_std_array_filter_c2822460_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>, mut a1: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>) -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> {
let mut t_0: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_2: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut r_7: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
t_0 = k_std_array_filter_c2822460_u_kf1806c9b();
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

fn k_std_array_filter_c2822460_u_kf1806c9b__nm_init() -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> {
return Arc::new(Vec::<Tstrata_kernel_dependencies_DependentId>::new());
}

pub fn k_std_array_filter_c2822460_u_kf1806c9b() -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> { __nm_konst(15732337394937953570u64, "k_std_array_filter_c2822460_u_kf1806c9b", k_std_array_filter_c2822460_u_kf1806c9b__nm_init) }

pub fn k_std_array_insert_at_1ccbc98a_u(mut a0: Arc<Vec<Tstd_Tuple2_b38f3760>>, mut a1: Big, mut a2: Tstd_Tuple2_b38f3760) -> Arc<Vec<Tstd_Tuple2_b38f3760>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_b38f3760>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_b38f3760>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_b38f3760>> = Arc::new(Vec::new());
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
return k_std_array_concat_91950606_u(t_3, t_7);
}

pub fn k_std_array_insert_at_39ed1940_u(mut a0: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>, mut a1: Big, mut a2: Tstrata_kernel_dependencies_DependentId) -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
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
return k_std_array_concat_ad94fd56_u(t_3, t_7);
}

pub fn k_std_fst_c149a84f(mut a0: Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId {
return a0.f_0;
}

pub fn k_std_fst_d6543679(mut a0: Tstd_Tuple2_b38f3760) -> Tstrata_kernel_dependencies_DependentId {
return a0.f_0;
}

fn k_std_map_empty_cf5e5422__nm_init() -> Tstd_Map_b4bd2290 {
return k_std_map_empty_cf5e5422_kd398fb9c();
}

pub fn k_std_map_empty_cf5e5422() -> Tstd_Map_b4bd2290 { __nm_konst(15532780946981699981u64, "k_std_map_empty_cf5e5422", k_std_map_empty_cf5e5422__nm_init) }

fn k_std_map_empty_cf5e5422_kd398fb9c__nm_init() -> Tstd_Map_b4bd2290 {
let mut t_0: Arc<Vec<Tstd_Tuple2_b38f3760>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_b38f3760>::new());
return Tstd_Map_b4bd2290 { f_0: t_0 };
}

pub fn k_std_map_empty_cf5e5422_kd398fb9c() -> Tstd_Map_b4bd2290 { __nm_konst(5475461491207783088u64, "k_std_map_empty_cf5e5422_kd398fb9c", k_std_map_empty_cf5e5422_kd398fb9c__nm_init) }

pub fn k_std_map_entries_1e9d8282(mut a0: Tstd_Map_b4bd2290) -> Arc<Vec<Tstd_Tuple2_b38f3760>> {
return a0.f_0;
}

pub fn k_std_map_entries_ea108baa(mut a0: Tstd_Map_3fb0a56e) -> Arc<Vec<Tstd_Tuple2_295394a8>> {
return a0.f_0;
}

pub fn k_std_map_get_38f59e90_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_b4bd2290, mut a2: Tstrata_kernel_dependencies_DependentId) -> Tstd_Option_4c40ffcd {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_b38f3760>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_b38f3760 = Tstd_Tuple2_b38f3760::__nm_zero();
let mut r_6: Tstd_Option_4c40ffcd = Tstd_Option_4c40ffcd::__nm_zero();
x_0 = k_std_map_search_eeaf3ef7_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_1e9d8282(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = {t_3}[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
r_6 = Tstd_Option_4c40ffcd { v: Arc::new(__nm_Tstd_Option_4c40ffcd::C1(t_5.f_1)) };
} else {
r_6 = k_std_map_get_38f59e90_u_k51f32020();
}
return r_6;
}

fn k_std_map_get_38f59e90_u_k51f32020__nm_init() -> Tstd_Option_4c40ffcd {
return Tstd_Option_4c40ffcd { v: Arc::new(__nm_Tstd_Option_4c40ffcd::C0) };
}

pub fn k_std_map_get_38f59e90_u_k51f32020() -> Tstd_Option_4c40ffcd { __nm_konst(297852887767845916u64, "k_std_map_get_38f59e90_u_k51f32020", k_std_map_get_38f59e90_u_k51f32020__nm_init) }

pub fn k_std_map_has_0415908f_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_3fb0a56e, mut a2: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = k_std_map_search_da43d36e_u(a0, a1, a2);
return __nm_ble(t_0, t_1);
}

pub fn k_std_map_insert_f647b98f_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_b4bd2290, mut a2: Tstrata_kernel_dependencies_DependentId, mut a3: Tstrata_kernel_dependencies_Reads) -> Tstd_Map_b4bd2290 {
let mut x_0: Arc<Vec<Tstd_Tuple2_b38f3760>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_b38f3760 = Tstd_Tuple2_b38f3760::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_b38f3760 = Tstd_Tuple2_b38f3760::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_b38f3760>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_1e9d8282(a1.clone());
x_1 = k_std_map_search_eeaf3ef7_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_b38f3760 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_b38f3760 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_1ccbc98a_u(x_0, t_8, t_9);
}
return Tstd_Map_b4bd2290 { f_0: r_10 };
}

pub fn k_std_map_search_da43d36e_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_3fb0a56e, mut a2: Tstrata_kernel_dependencies_DependentId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId> = (Arc::new(|_p0: Tstd_Tuple2_295394a8| -> Tstrata_kernel_dependencies_DependentId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId>);
let mut t_1: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_295394a8| -> Tstrata_kernel_dependencies_DependentId { k_std_fst_c149a84f(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId>) };
t_1 = k_std_map_entries_ea108baa(a1);
return k_std_array_bsearch_c132e0b8_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_eeaf3ef7_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_b4bd2290, mut a2: Tstrata_kernel_dependencies_DependentId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_b38f3760) -> Tstrata_kernel_dependencies_DependentId> = (Arc::new(|_p0: Tstd_Tuple2_b38f3760| -> Tstrata_kernel_dependencies_DependentId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_b38f3760) -> Tstrata_kernel_dependencies_DependentId>);
let mut t_1: Arc<Vec<Tstd_Tuple2_b38f3760>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_b38f3760| -> Tstrata_kernel_dependencies_DependentId { k_std_fst_d6543679(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_b38f3760) -> Tstrata_kernel_dependencies_DependentId>) };
t_1 = k_std_map_entries_1e9d8282(a1);
return k_std_array_bsearch_e8d11e15_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_size_4fa37540(mut a0: Tstd_Map_3fb0a56e) -> Big {
let mut t_0: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
t_0 = k_std_map_entries_ea108baa(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_std_set_elements_1e0e2f82(mut a0: Tstd_Set_af8caed9) -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> {
return a0.f_0;
}

fn k_std_set_empty_d71be67b__nm_init() -> Tstd_Set_af8caed9 {
return k_std_set_empty_d71be67b_ka7f95086();
}

pub fn k_std_set_empty_d71be67b() -> Tstd_Set_af8caed9 { __nm_konst(8808762856648805522u64, "k_std_set_empty_d71be67b", k_std_set_empty_d71be67b__nm_init) }

fn k_std_set_empty_d71be67b_ka7f95086__nm_init() -> Tstd_Set_af8caed9 {
let mut t_0: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_kernel_dependencies_DependentId>::new());
return Tstd_Set_af8caed9 { f_0: t_0 };
}

pub fn k_std_set_empty_d71be67b_ka7f95086() -> Tstd_Set_af8caed9 { __nm_konst(9467688166531060119u64, "k_std_set_empty_d71be67b_ka7f95086", k_std_set_empty_d71be67b_ka7f95086__nm_init) }

pub fn k_std_set_has_e18df56a_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Set_af8caed9, mut a2: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_0: Big = Big::default();
let mut t_2: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Tstrata_kernel_dependencies_DependentId { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId>);
let mut t_3: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
t_0 = Big::S(0i64);
t_2 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Tstrata_kernel_dependencies_DependentId { k_std_set_has_e18df56a_u_l_1(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId>) };
t_3 = k_std_set_elements_1e0e2f82(a1);
t_4 = k_std_array_bsearch_eee6da52_u(a0, t_2, t_3, a2);
return __nm_ble(t_0, t_4);
}

pub fn k_std_set_has_e18df56a_u_l_1(mut a0: Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId {
return a0;
}

pub fn k_std_set_insert_a9d5ad60_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Set_af8caed9, mut a2: Tstrata_kernel_dependencies_DependentId) -> Tstd_Set_af8caed9 {
let mut t_1: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Tstrata_kernel_dependencies_DependentId { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId>);
let mut t_2: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut x_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut r_11: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
t_1 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Tstrata_kernel_dependencies_DependentId { k_std_set_insert_a9d5ad60_u_l_0(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId>) };
t_2 = k_std_set_elements_1e0e2f82(a1.clone());
x_3 = k_std_array_bsearch_eee6da52_u(a0, t_1, t_2, a2.clone());
t_4 = Big::S(0i64);
t_5 = __nm_ble(t_4, x_3.clone());
if (t_5) != 0 {
r_11 = a1;
} else {
t_6 = k_std_set_elements_1e0e2f82(a1);
t_7 = __nm_bneg(x_3);
t_8 = Big::S(1i64);
t_9 = __nm_bsub(t_7, t_8);
t_10 = k_std_array_insert_at_39ed1940_u(t_6, t_9, a2);
r_11 = Tstd_Set_af8caed9 { f_0: t_10 };
}
return r_11;
}

pub fn k_std_set_insert_a9d5ad60_u_l_0(mut a0: Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId {
return a0;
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

pub fn k_std_set_size_103f45ab(mut a0: Tstd_Set_af8caed9) -> Big {
let mut t_0: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
t_0 = k_std_set_elements_1e0e2f82(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_strata_kernel_definitions_LEDGER_POST_63c785e9(mut a0: u8) -> Arc<String> {
return k_strata_kernel_definitions_LEDGER_POST_63c785e9_k36a4bafc();
}

fn k_strata_kernel_definitions_LEDGER_POST_63c785e9_k36a4bafc__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger-post"));
}

pub fn k_strata_kernel_definitions_LEDGER_POST_63c785e9_k36a4bafc() -> Arc<String> { __nm_konst(5329639941731607694u64, "k_strata_kernel_definitions_LEDGER_POST_63c785e9_k36a4bafc", k_strata_kernel_definitions_LEDGER_POST_63c785e9_k36a4bafc__nm_init) }

pub fn k_strata_kernel_definitions_all_steps_a0492d2e(mut a0: Arc<Vec<Tstrata_types_TenantOperationStep>>) -> Arc<Vec<Tstrata_types_TenantOperationStep>> {
let mut t_0: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_7: Arc<String> = Arc::new(String::new());
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_10: Arc<String> = Arc::new(String::new());
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_13: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_14: Arc<String> = Arc::new(String::new());
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_17: Arc<String> = Arc::new(String::new());
let mut v_18: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_19: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_20: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_21: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_22: Arc<String> = Arc::new(String::new());
let mut v_23: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_24: Arc<String> = Arc::new(String::new());
let mut v_25: Arc<String> = Arc::new(String::new());
let mut v_26: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_27: Arc<String> = Arc::new(String::new());
let mut v_28: Arc<String> = Arc::new(String::new());
let mut v_29: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_30: Arc<String> = Arc::new(String::new());
let mut v_31: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_32: Arc<String> = Arc::new(String::new());
let mut v_33: Arc<String> = Arc::new(String::new());
let mut v_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_35: Arc<String> = Arc::new(String::new());
let mut v_36: Arc<String> = Arc::new(String::new());
let mut v_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_39: Arc<String> = Arc::new(String::new());
let mut v_40: Arc<String> = Arc::new(String::new());
let mut v_41: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_42: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_43: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_44: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_45: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_46: Arc<String> = Arc::new(String::new());
let mut v_47: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_48: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_50: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.definitions.all_steps");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
t_6 = { let mut __t = t_1; let __v = t_2.clone(); __nm_push("strata.kernel.definitions.all_steps", &mut __t, __v); __t };
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_7 = __f0;
v_8 = __f1;
v_9 = __f2;
r_50 = k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664();
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_10 = __f0;
v_11 = __f1;
v_12 = __f2;
v_13 = __f3;
r_50 = k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664();
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_14 = __f0;
v_15 = __f1;
v_16 = __f2;
r_50 = k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664();
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_17 = __f0;
v_18 = __f1;
v_19 = __f2;
v_20 = __f3;
v_21 = __f4;
v_22 = __f5;
v_23 = __f6;
r_50 = k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664();
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_24 = __f0;
v_25 = __f1;
v_26 = __f2;
v_27 = __f3;
r_50 = k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664();
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_28 = __f0;
v_29 = __f1;
v_30 = __f2;
v_31 = __f3;
r_50 = k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664();
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_32 = __f0;
v_33 = __f1;
v_34 = __f2;
v_35 = __f3;
r_50 = k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664();
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_36 = __f0;
v_37 = __f1;
v_38 = __f2;
v_39 = __f3;
r_50 = k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664();
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_40 = __f0;
v_41 = __f1;
v_42 = __f2;
v_43 = __f3;
t_44 = k_strata_kernel_definitions_all_steps_a0492d2e(v_42);
t_45 = k_strata_kernel_definitions_all_steps_a0492d2e(v_43);
r_50 = k_std_array_concat_3be11c0c_u(t_44, t_45);
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_46 = __f0;
v_47 = __f1;
v_48 = __f2;
v_49 = __f3;
r_50 = k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664();
}
_ => {
__nm_trap();
}
}
}
t_1 = k_std_array_concat_3be11c0c_u(t_6, r_50);
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664__nm_init() -> Arc<Vec<Tstrata_types_TenantOperationStep>> {
return Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
}

pub fn k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664() -> Arc<Vec<Tstrata_types_TenantOperationStep>> { __nm_konst(17796435727545739645u64, "k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664", k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664__nm_init) }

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

pub fn k_strata_kernel_definitions_uniques_78652d1e(mut a0: Tstrata_types_ObjectTypeDef) -> Arc<Vec<Tstrata_types_UniqueDef>> {
let mut v_0: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut r_1: Arc<Vec<Tstrata_types_UniqueDef>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c9be13ba::C0 => {
r_1 = k_strata_kernel_definitions_uniques_78652d1e_ke96d4c5b();
}
__nm_Tstd_Option_c9be13ba::C1(__f0) => {
v_0 = __f0;
r_1 = k_std_map_values_1c697a39(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_definitions_uniques_78652d1e_ke96d4c5b__nm_init() -> Arc<Vec<Tstrata_types_UniqueDef>> {
return Arc::new(Vec::<Tstrata_types_UniqueDef>::new());
}

pub fn k_strata_kernel_definitions_uniques_78652d1e_ke96d4c5b() -> Arc<Vec<Tstrata_types_UniqueDef>> { __nm_konst(1983791465892162417u64, "k_strata_kernel_definitions_uniques_78652d1e_ke96d4c5b", k_strata_kernel_definitions_uniques_78652d1e_ke96d4c5b__nm_init) }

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

pub fn k_strata_kernel_dependencies_DependencyGra_2f45dfad(mut a0: Tstrata_types_TenantSchema) -> Tstrata_kernel_dependencies_DependencyGraph {
let mut t_0: Arc<Vec<Tstrata_types_ObjectTypeDef>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_2: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_3: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_8: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_9: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut v_10: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_11: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_12: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_13: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_14: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_15: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut x_16: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_17: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_18: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut x_19: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_20: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_21: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_22: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_23: u64 = 0u64;
let mut t_24: u64 = 0u64;
let mut r_26: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut x_27: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_28: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut r_29: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut x_30: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_31: Big = Big::default();
let mut t_32: Big = Big::default();
let mut t_33: u8 = 0u8;
let mut t_34: Arc<Vec<Tstrata_types_UniqueDef>> = Arc::new(Vec::new());
let mut t_35: Arc<Vec<Tstrata_types_ConstraintDef>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_37: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_38: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_39: u64 = 0u64;
let mut t_40: u64 = 0u64;
let mut t_42: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_43: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_44: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_45: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_46: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_47: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_48: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_49: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_50: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_51: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut v_52: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_53: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_54: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_55: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_56: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_57: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_58: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_59: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_60: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_61: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_62: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_63: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_64: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_65: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_66: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_67: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_68: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_69: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_70: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_71: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_72: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut v_73: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_74: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_75: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_76: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_77: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_78: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_79: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_80: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_81: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_82: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_83: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_84: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut v_85: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_86: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_87: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_88: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_89: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_90: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_91: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_92: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_93: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_94: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_95: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_96: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_97: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_98: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_99: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_100: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_101: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_102: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_103: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_104: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_105: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_106: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_107: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_108: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_109: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_110: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_111: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_112: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_113: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_114: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_115: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_116: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_117: u64 = 0u64;
let mut t_118: u64 = 0u64;
let mut t_120: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_121: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_122: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_123: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_124: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_125: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_126: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_127: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_128: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_129: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_130: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_131: u64 = 0u64;
let mut t_132: u64 = 0u64;
let mut t_134: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_135: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_136: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_137: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_138: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_139: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_140: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_141: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_142: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_143: u64 = 0u64;
let mut t_144: u64 = 0u64;
let mut t_146: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_147: Arc<Vec<Tstrata_types_UniqueDef>> = Arc::new(Vec::new());
let mut t_148: Arc<Vec<Tstrata_types_ConstraintDef>> = Arc::new(Vec::new());
let mut t_149: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_150: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_151: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_152: u64 = 0u64;
let mut t_153: u64 = 0u64;
let mut t_155: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_156: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_157: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_158: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_159: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_160: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_161: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_162: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_163: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_164: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut v_165: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_166: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_167: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_168: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_169: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_170: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_171: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_172: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_173: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_174: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_175: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_176: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_177: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_178: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_179: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_180: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_181: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_182: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_183: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_184: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_185: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut v_186: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_187: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_188: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_189: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_190: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_191: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_192: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_193: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_194: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_195: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_196: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_197: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut v_198: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_199: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_200: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_201: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_202: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_203: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_204: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_205: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_206: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_207: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_208: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_209: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_210: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_211: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_212: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_213: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_214: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_215: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_216: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_217: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_218: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_219: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_220: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_221: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_222: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_223: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_224: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_225: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_226: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_227: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_228: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_229: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_230: u64 = 0u64;
let mut t_231: u64 = 0u64;
let mut t_233: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_234: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_235: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_236: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_237: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_238: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_239: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_240: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_241: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_242: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_243: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_244: u64 = 0u64;
let mut t_245: u64 = 0u64;
let mut t_247: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_248: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_249: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_250: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_251: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_252: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_253: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_254: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_255: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_256: u64 = 0u64;
let mut t_257: u64 = 0u64;
let mut t_259: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_260: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_261: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut x_262: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_263: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_264: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_265: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_266: u64 = 0u64;
let mut t_267: u64 = 0u64;
let mut t_269: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_270: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut v_271: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_272: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_273: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_274: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_275: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut x_276: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_277: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_278: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_279: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_280: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_281: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_282: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_283: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_284: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_285: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_286: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_287: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_288: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut v_289: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut t_290: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_291: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_292: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut r_293: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut x_294: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_295: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut t_296: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_297: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_298: u64 = 0u64;
let mut t_299: u64 = 0u64;
let mut t_301: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_302: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_303: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_304: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_305: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_306: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_307: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut x_308: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_309: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_310: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_311: u64 = 0u64;
let mut t_312: u64 = 0u64;
let mut v_314: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_315: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_316: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut x_317: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_318: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_319: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_320: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_321: u64 = 0u64;
let mut t_322: u64 = 0u64;
let mut t_324: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_325: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut x_326: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_327: Arc<Vec<Tstrata_types_QueryDef>> = Arc::new(Vec::new());
let mut t_328: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_329: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_330: u64 = 0u64;
let mut t_331: u64 = 0u64;
let mut t_333: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_334: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_335: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_336: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_337: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_338: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut x_339: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_340: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_341: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_342: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut x_343: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_344: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_345: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_346: u64 = 0u64;
let mut t_347: u64 = 0u64;
let mut x_349: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_350: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_351: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_352: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_353: u64 = 0u64;
let mut t_354: u64 = 0u64;
let mut v_356: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_357: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut x_358: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_359: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_360: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut x_361: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_362: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_363: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_364: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut x_365: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_366: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_367: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_368: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_369: u64 = 0u64;
let mut t_370: u64 = 0u64;
let mut r_372: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut x_373: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_374: Arc<Vec<Tstrata_types_ViewDef>> = Arc::new(Vec::new());
let mut t_375: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_376: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_377: u64 = 0u64;
let mut t_378: u64 = 0u64;
let mut t_380: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_381: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_382: Arc<Vec<Tstrata_types_ViewSection>> = Arc::new(Vec::new());
let mut t_383: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_384: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_385: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_386: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_387: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_388: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut t_389: u64 = 0u64;
let mut t_390: u64 = 0u64;
let mut t_392: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_393: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_394: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut x_395: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_396: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_397: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_398: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_399: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_400: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_401: u64 = 0u64;
let mut t_402: u64 = 0u64;
let mut x_404: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_405: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_406: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_407: u64 = 0u64;
let mut t_408: u64 = 0u64;
let mut r_410: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut x_411: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut v_412: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut t_413: Arc<Vec<Tstrata_types_TriggerDef>> = Arc::new(Vec::new());
let mut t_414: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_415: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_416: u64 = 0u64;
let mut t_417: u64 = 0u64;
let mut t_419: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_420: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_421: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_422: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_423: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_424: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_425: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_426: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_427: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut x_428: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_429: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_430: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_431: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_432: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_433: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_434: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_435: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_436: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_437: Tstrata_types_ScheduleId = Tstrata_types_ScheduleId::__nm_zero();
let mut v_438: Arc<String> = Arc::new(String::new());
let mut v_439: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut r_440: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut x_441: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_442: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_443: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_444: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_445: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_446: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_447: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_448: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_449: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_450: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_451: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_452: Tstrata_types_ScheduleId = Tstrata_types_ScheduleId::__nm_zero();
let mut v_453: Arc<String> = Arc::new(String::new());
let mut v_454: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut r_455: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_456: Arc<String> = Arc::new(String::new());
let mut t_457: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut t_458: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_459: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_460: u64 = 0u64;
let mut t_461: u64 = 0u64;
let mut t_463: u8 = 0u8;
let mut t_466: Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8> = (Arc::new(|_p0: Tstrata_types_WorkflowTransition| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8>);
let mut t_467: u8 = 0u8;
let mut t_468: u8 = 0u8;
let mut t_469: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_470: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_471: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut r_472: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_473: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut x_474: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_475: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_476: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_477: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_478: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_479: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut x_480: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut v_481: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_482: Arc<Vec<Tstrata_types_AutomationDef>> = Arc::new(Vec::new());
let mut t_483: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut t_484: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_485: u64 = 0u64;
let mut t_486: u64 = 0u64;
let mut t_488: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_489: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_490: Arc<Vec<Tstrata_types_AutomationStepDef>> = Arc::new(Vec::new());
let mut t_491: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_492: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_493: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_494: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_495: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_496: Tstrata_types_AutomationStepDef = Tstrata_types_AutomationStepDef::__nm_zero();
let mut t_497: u64 = 0u64;
let mut t_498: u64 = 0u64;
let mut v_500: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_501: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut x_502: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_503: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_504: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_505: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_506: u64 = 0u64;
let mut t_507: u64 = 0u64;
let mut t_509: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_510: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_511: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_512: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_513: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut x_514: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_515: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut x_516: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_517: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_518: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_519: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_520: u64 = 0u64;
let mut t_521: u64 = 0u64;
let mut t_523: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_524: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_525: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_526: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_527: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_528: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_529: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_530: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_531: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_532: Arc<String> = Arc::new(String::new());
let mut v_533: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_534: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_535: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_536: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_537: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_538: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_539: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_540: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_541: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_542: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_543: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_544: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_545: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_546: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_547: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_548: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_549: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_550: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut v_551: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_552: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_553: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_554: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_555: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_556: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_557: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_558: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_559: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_560: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_561: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_562: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_563: u32 = 0u32;
let mut v_564: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_565: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_566: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_567: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_568: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_569: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_570: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_571: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut v_572: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_573: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut r_574: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_575: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
let mut x_576: Tstd_Map_b4bd2290 = Tstd_Map_b4bd2290::__nm_zero();
t_0 = k_std_map_values_0e7cc881(a0.f_1.clone());
t_1 = k_std_map_empty_cf5e5422();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_3.f_6.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_7 = k_std_set_empty_a40026b3();
t_8 = k_std_set_empty_3e935d9a();
t_9 = k_std_set_empty_d71be67b();
r_15 = Tstrata_kernel_dependencies_Reads { f_0: t_7, f_1: t_8, f_2: t_9 };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_10 = __f0.clone();
t_11 = k_std_set_empty_a40026b3();
t_12 = k_std_set_empty_3e935d9a();
t_13 = k_std_set_empty_d71be67b();
t_14 = Tstrata_kernel_dependencies_Reads { f_0: t_11, f_1: t_12, f_2: t_13 };
r_15 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(t_14, t_3.f_0.clone(), v_10);
}
_ => {
__nm_trap();
}
}
}
x_16 = r_15;
{ let __nm_s = t_3.f_7.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_18 = x_16;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_17 = __f0.clone();
r_18 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(x_16, t_3.f_0.clone(), v_17);
}
_ => {
__nm_trap();
}
}
}
x_19 = r_18;
{ let __nm_s = t_3.f_9.clone();
match &*__nm_s.v {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_26 = x_19;
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_20 = __f0.clone();
t_21 = x_19;
t_23 = 0u64;
t_24 = (v_20.len() as u64);
'l_L_25: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_23) >= (t_24)) as u8)) != 0 {
break 'l_L_25;
} else {
}
t_22 = v_20[__nm_ix(t_23)].clone();
t_21 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(t_21, t_3.f_0.clone(), t_22);
t_23 = (t_23).wrapping_add(1u64);
}
r_26 = t_21;
}
_ => {
__nm_trap();
}
}
}
x_27 = r_26;
{ let __nm_s = t_3.f_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e79a6ca2::C0 => {
r_29 = x_27;
}
__nm_Tstd_Option_e79a6ca2::C1(__f0) => {
v_28 = __f0.clone();
r_29 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(x_27, t_3.f_0.clone(), v_28.f_0);
}
_ => {
__nm_trap();
}
}
}
x_30 = r_29;
t_31 = k_std_set_size_5167944a(x_30.f_1.clone());
t_32 = Big::S(0i64);
t_33 = __nm_beq(t_31, t_32);
if (t_33) != 0 {
t_34 = k_strata_kernel_definitions_uniques_78652d1e(t_3.clone());
t_35 = k_std_map_values_8ee93d36(t_3.f_3);
t_36 = k_std_map_values_e3472a93(t_3.f_2);
t_37 = t_2;
t_39 = 0u64;
t_40 = (t_36.len() as u64);
'l_L_41: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_39) >= (t_40)) as u8)) != 0 {
break 'l_L_41;
} else {
}
t_38 = t_36[__nm_ix(t_39)].clone();
{ let __nm_s = t_38.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
{ let __nm_s = t_38.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
t_42 = k_strata_kernel_types_FieldType_ref_target_01044950(t_38.f_2);
{ let __nm_s = t_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_51 = t_37;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_43 = __f0;
t_44 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_45 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C10(t_3.f_0.clone(), t_38.f_0)) };
t_46 = k_std_set_empty_a40026b3();
t_47 = k_std_set_empty_3e935d9a();
t_48 = k_std_set_empty_d71be67b();
t_49 = Tstrata_kernel_dependencies_Reads { f_0: t_46, f_1: t_47, f_2: t_48 };
t_50 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_49, v_43.f_0);
r_51 = k_std_map_insert_f647b98f_u(t_44, t_37, t_45, t_50);
}
_ => {
__nm_trap();
}
}
}
r_72 = r_51;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_52 = __f0;
t_53 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_54 = k_strata_kernel_types_FieldType_ref_target_01044950(t_38.f_2);
{ let __nm_s = t_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_63 = t_37;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_55 = __f0;
t_56 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_57 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C10(t_3.f_0.clone(), t_38.f_0.clone())) };
t_58 = k_std_set_empty_a40026b3();
t_59 = k_std_set_empty_3e935d9a();
t_60 = k_std_set_empty_d71be67b();
t_61 = Tstrata_kernel_dependencies_Reads { f_0: t_58, f_1: t_59, f_2: t_60 };
t_62 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_61, v_55.f_0);
r_63 = k_std_map_insert_f647b98f_u(t_56, t_37, t_57, t_62);
}
_ => {
__nm_trap();
}
}
}
t_64 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C8(t_3.f_0.clone(), t_38.f_0)) };
t_65 = k_std_set_empty_a40026b3();
t_66 = k_std_set_empty_3e935d9a();
t_67 = k_std_set_empty_d71be67b();
t_68 = Tstrata_kernel_dependencies_Reads { f_0: t_65, f_1: t_66, f_2: t_67 };
t_69 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_68, t_3.f_0.clone());
t_70 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_3.f_0.clone())) };
t_71 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_69, a0.clone(), t_70, v_52);
r_72 = k_std_map_insert_f647b98f_u(t_53, r_63, t_64, t_71);
}
_ => {
__nm_trap();
}
}
}
r_114 = r_72;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_73 = __f0;
t_74 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
{ let __nm_s = t_38.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
t_75 = k_strata_kernel_types_FieldType_ref_target_01044950(t_38.f_2);
{ let __nm_s = t_75;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_84 = t_37;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_76 = __f0;
t_77 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_78 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C10(t_3.f_0.clone(), t_38.f_0.clone())) };
t_79 = k_std_set_empty_a40026b3();
t_80 = k_std_set_empty_3e935d9a();
t_81 = k_std_set_empty_d71be67b();
t_82 = Tstrata_kernel_dependencies_Reads { f_0: t_79, f_1: t_80, f_2: t_81 };
t_83 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_82, v_76.f_0);
r_84 = k_std_map_insert_f647b98f_u(t_77, t_37, t_78, t_83);
}
_ => {
__nm_trap();
}
}
}
r_105 = r_84;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_85 = __f0;
t_86 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_87 = k_strata_kernel_types_FieldType_ref_target_01044950(t_38.f_2);
{ let __nm_s = t_87;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_96 = t_37;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_88 = __f0;
t_89 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_90 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C10(t_3.f_0.clone(), t_38.f_0.clone())) };
t_91 = k_std_set_empty_a40026b3();
t_92 = k_std_set_empty_3e935d9a();
t_93 = k_std_set_empty_d71be67b();
t_94 = Tstrata_kernel_dependencies_Reads { f_0: t_91, f_1: t_92, f_2: t_93 };
t_95 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_94, v_88.f_0);
r_96 = k_std_map_insert_f647b98f_u(t_89, t_37, t_90, t_95);
}
_ => {
__nm_trap();
}
}
}
t_97 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C8(t_3.f_0.clone(), t_38.f_0.clone())) };
t_98 = k_std_set_empty_a40026b3();
t_99 = k_std_set_empty_3e935d9a();
t_100 = k_std_set_empty_d71be67b();
t_101 = Tstrata_kernel_dependencies_Reads { f_0: t_98, f_1: t_99, f_2: t_100 };
t_102 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_101, t_3.f_0.clone());
t_103 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_3.f_0.clone())) };
t_104 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_102, a0.clone(), t_103, v_85);
r_105 = k_std_map_insert_f647b98f_u(t_86, r_96, t_97, t_104);
}
_ => {
__nm_trap();
}
}
}
t_106 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C9(t_3.f_0.clone(), t_38.f_0)) };
t_107 = k_std_set_empty_a40026b3();
t_108 = k_std_set_empty_3e935d9a();
t_109 = k_std_set_empty_d71be67b();
t_110 = Tstrata_kernel_dependencies_Reads { f_0: t_107, f_1: t_108, f_2: t_109 };
t_111 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_110, t_3.f_0.clone());
t_112 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_3.f_0.clone())) };
t_113 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_111, a0.clone(), t_112, v_73);
r_114 = k_std_map_insert_f647b98f_u(t_74, r_105, t_106, t_113);
}
_ => {
__nm_trap();
}
}
}
t_37 = r_114;
t_39 = (t_39).wrapping_add(1u64);
}
t_115 = t_37;
t_117 = 0u64;
t_118 = (t_35.len() as u64);
'l_L_119: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_117) >= (t_118)) as u8)) != 0 {
break 'l_L_119;
} else {
}
t_116 = t_35[__nm_ix(t_117)].clone();
t_120 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_121 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C6(t_3.f_0.clone(), t_116.f_0)) };
t_122 = k_std_set_empty_a40026b3();
t_123 = k_std_set_empty_3e935d9a();
t_124 = k_std_set_empty_d71be67b();
t_125 = Tstrata_kernel_dependencies_Reads { f_0: t_122, f_1: t_123, f_2: t_124 };
t_126 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_125, t_3.f_0.clone());
t_127 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_3.f_0.clone())) };
t_128 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_126, a0.clone(), t_127, t_116.f_1);
t_115 = k_std_map_insert_f647b98f_u(t_120, t_115, t_121, t_128);
t_117 = (t_117).wrapping_add(1u64);
}
t_129 = t_115;
t_131 = 0u64;
t_132 = (t_34.len() as u64);
'l_L_133: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_131) >= (t_132)) as u8)) != 0 {
break 'l_L_133;
} else {
}
t_130 = t_34[__nm_ix(t_131)].clone();
t_134 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_135 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C7(t_3.f_0.clone(), t_130.f_0)) };
t_136 = k_std_set_empty_a40026b3();
t_137 = k_std_set_empty_3e935d9a();
t_138 = k_std_set_empty_d71be67b();
t_139 = Tstrata_kernel_dependencies_Reads { f_0: t_136, f_1: t_137, f_2: t_138 };
t_140 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_139, t_3.f_0.clone());
t_141 = t_140;
t_143 = 0u64;
t_144 = (t_130.f_1.len() as u64);
'l_L_145: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_143) >= (t_144)) as u8)) != 0 {
break 'l_L_145;
} else {
}
t_142 = t_130.f_1[__nm_ix(t_143)].clone();
t_141 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(t_141, t_3.f_0.clone(), t_142);
t_143 = (t_143).wrapping_add(1u64);
}
t_129 = k_std_map_insert_f647b98f_u(t_134, t_129, t_135, t_141);
t_131 = (t_131).wrapping_add(1u64);
}
r_261 = t_129;
} else {
t_146 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_147 = k_strata_kernel_definitions_uniques_78652d1e(t_3.clone());
t_148 = k_std_map_values_8ee93d36(t_3.f_3);
t_149 = k_std_map_values_e3472a93(t_3.f_2);
t_150 = t_2;
t_152 = 0u64;
t_153 = (t_149.len() as u64);
'l_L_154: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_152) >= (t_153)) as u8)) != 0 {
break 'l_L_154;
} else {
}
t_151 = t_149[__nm_ix(t_152)].clone();
{ let __nm_s = t_151.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
{ let __nm_s = t_151.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
t_155 = k_strata_kernel_types_FieldType_ref_target_01044950(t_151.f_2);
{ let __nm_s = t_155;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_164 = t_150;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_156 = __f0;
t_157 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_158 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C10(t_3.f_0.clone(), t_151.f_0)) };
t_159 = k_std_set_empty_a40026b3();
t_160 = k_std_set_empty_3e935d9a();
t_161 = k_std_set_empty_d71be67b();
t_162 = Tstrata_kernel_dependencies_Reads { f_0: t_159, f_1: t_160, f_2: t_161 };
t_163 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_162, v_156.f_0);
r_164 = k_std_map_insert_f647b98f_u(t_157, t_150, t_158, t_163);
}
_ => {
__nm_trap();
}
}
}
r_185 = r_164;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_165 = __f0;
t_166 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_167 = k_strata_kernel_types_FieldType_ref_target_01044950(t_151.f_2);
{ let __nm_s = t_167;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_176 = t_150;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_168 = __f0;
t_169 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_170 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C10(t_3.f_0.clone(), t_151.f_0.clone())) };
t_171 = k_std_set_empty_a40026b3();
t_172 = k_std_set_empty_3e935d9a();
t_173 = k_std_set_empty_d71be67b();
t_174 = Tstrata_kernel_dependencies_Reads { f_0: t_171, f_1: t_172, f_2: t_173 };
t_175 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_174, v_168.f_0);
r_176 = k_std_map_insert_f647b98f_u(t_169, t_150, t_170, t_175);
}
_ => {
__nm_trap();
}
}
}
t_177 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C8(t_3.f_0.clone(), t_151.f_0)) };
t_178 = k_std_set_empty_a40026b3();
t_179 = k_std_set_empty_3e935d9a();
t_180 = k_std_set_empty_d71be67b();
t_181 = Tstrata_kernel_dependencies_Reads { f_0: t_178, f_1: t_179, f_2: t_180 };
t_182 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_181, t_3.f_0.clone());
t_183 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_3.f_0.clone())) };
t_184 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_182, a0.clone(), t_183, v_165);
r_185 = k_std_map_insert_f647b98f_u(t_166, r_176, t_177, t_184);
}
_ => {
__nm_trap();
}
}
}
r_227 = r_185;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_186 = __f0;
t_187 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
{ let __nm_s = t_151.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
t_188 = k_strata_kernel_types_FieldType_ref_target_01044950(t_151.f_2);
{ let __nm_s = t_188;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_197 = t_150;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_189 = __f0;
t_190 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_191 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C10(t_3.f_0.clone(), t_151.f_0.clone())) };
t_192 = k_std_set_empty_a40026b3();
t_193 = k_std_set_empty_3e935d9a();
t_194 = k_std_set_empty_d71be67b();
t_195 = Tstrata_kernel_dependencies_Reads { f_0: t_192, f_1: t_193, f_2: t_194 };
t_196 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_195, v_189.f_0);
r_197 = k_std_map_insert_f647b98f_u(t_190, t_150, t_191, t_196);
}
_ => {
__nm_trap();
}
}
}
r_218 = r_197;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_198 = __f0;
t_199 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_200 = k_strata_kernel_types_FieldType_ref_target_01044950(t_151.f_2);
{ let __nm_s = t_200;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_209 = t_150;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_201 = __f0;
t_202 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_203 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C10(t_3.f_0.clone(), t_151.f_0.clone())) };
t_204 = k_std_set_empty_a40026b3();
t_205 = k_std_set_empty_3e935d9a();
t_206 = k_std_set_empty_d71be67b();
t_207 = Tstrata_kernel_dependencies_Reads { f_0: t_204, f_1: t_205, f_2: t_206 };
t_208 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_207, v_201.f_0);
r_209 = k_std_map_insert_f647b98f_u(t_202, t_150, t_203, t_208);
}
_ => {
__nm_trap();
}
}
}
t_210 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C8(t_3.f_0.clone(), t_151.f_0.clone())) };
t_211 = k_std_set_empty_a40026b3();
t_212 = k_std_set_empty_3e935d9a();
t_213 = k_std_set_empty_d71be67b();
t_214 = Tstrata_kernel_dependencies_Reads { f_0: t_211, f_1: t_212, f_2: t_213 };
t_215 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_214, t_3.f_0.clone());
t_216 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_3.f_0.clone())) };
t_217 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_215, a0.clone(), t_216, v_198);
r_218 = k_std_map_insert_f647b98f_u(t_199, r_209, t_210, t_217);
}
_ => {
__nm_trap();
}
}
}
t_219 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C9(t_3.f_0.clone(), t_151.f_0)) };
t_220 = k_std_set_empty_a40026b3();
t_221 = k_std_set_empty_3e935d9a();
t_222 = k_std_set_empty_d71be67b();
t_223 = Tstrata_kernel_dependencies_Reads { f_0: t_220, f_1: t_221, f_2: t_222 };
t_224 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_223, t_3.f_0.clone());
t_225 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_3.f_0.clone())) };
t_226 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_224, a0.clone(), t_225, v_186);
r_227 = k_std_map_insert_f647b98f_u(t_187, r_218, t_219, t_226);
}
_ => {
__nm_trap();
}
}
}
t_150 = r_227;
t_152 = (t_152).wrapping_add(1u64);
}
t_228 = t_150;
t_230 = 0u64;
t_231 = (t_148.len() as u64);
'l_L_232: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_230) >= (t_231)) as u8)) != 0 {
break 'l_L_232;
} else {
}
t_229 = t_148[__nm_ix(t_230)].clone();
t_233 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_234 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C6(t_3.f_0.clone(), t_229.f_0)) };
t_235 = k_std_set_empty_a40026b3();
t_236 = k_std_set_empty_3e935d9a();
t_237 = k_std_set_empty_d71be67b();
t_238 = Tstrata_kernel_dependencies_Reads { f_0: t_235, f_1: t_236, f_2: t_237 };
t_239 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_238, t_3.f_0.clone());
t_240 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_3.f_0.clone())) };
t_241 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_239, a0.clone(), t_240, t_229.f_1);
t_228 = k_std_map_insert_f647b98f_u(t_233, t_228, t_234, t_241);
t_230 = (t_230).wrapping_add(1u64);
}
t_242 = t_228;
t_244 = 0u64;
t_245 = (t_147.len() as u64);
'l_L_246: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_244) >= (t_245)) as u8)) != 0 {
break 'l_L_246;
} else {
}
t_243 = t_147[__nm_ix(t_244)].clone();
t_247 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_248 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C7(t_3.f_0.clone(), t_243.f_0)) };
t_249 = k_std_set_empty_a40026b3();
t_250 = k_std_set_empty_3e935d9a();
t_251 = k_std_set_empty_d71be67b();
t_252 = Tstrata_kernel_dependencies_Reads { f_0: t_249, f_1: t_250, f_2: t_251 };
t_253 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_252, t_3.f_0.clone());
t_254 = t_253;
t_256 = 0u64;
t_257 = (t_243.f_1.len() as u64);
'l_L_258: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_256) >= (t_257)) as u8)) != 0 {
break 'l_L_258;
} else {
}
t_255 = t_243.f_1[__nm_ix(t_256)].clone();
t_254 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(t_254, t_3.f_0.clone(), t_255);
t_256 = (t_256).wrapping_add(1u64);
}
t_242 = k_std_map_insert_f647b98f_u(t_247, t_242, t_248, t_254);
t_244 = (t_244).wrapping_add(1u64);
}
t_259 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C11(t_3.f_0.clone())) };
t_260 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(x_30, t_3.f_0);
r_261 = k_std_map_insert_f647b98f_u(t_146, t_242, t_259, t_260);
}
t_2 = r_261;
t_4 = (t_4).wrapping_add(1u64);
}
x_262 = t_2;
t_263 = k_std_map_values_8f64977d(a0.f_6.clone());
t_264 = x_262;
t_266 = 0u64;
t_267 = (t_263.len() as u64);
'l_L_268: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_266) >= (t_267)) as u8)) != 0 {
break 'l_L_268;
} else {
}
t_265 = t_263[__nm_ix(t_266)].clone();
t_269 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_270 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C1(t_265.f_0)) };
{ let __nm_s = t_265.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_271 = __f0;
t_272 = k_std_set_empty_a40026b3();
t_273 = k_std_set_empty_3e935d9a();
t_274 = k_std_set_empty_d71be67b();
t_275 = Tstrata_kernel_dependencies_Reads { f_0: t_272, f_1: t_273, f_2: t_274 };
x_276 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_275, v_271.clone());
{ let __nm_s = t_265.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_279 = x_276;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_277 = __f0;
t_278 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_271)) };
r_279 = k_strata_kernel_dependencies_Reads_expr_98896675_u(x_276, a0.clone(), t_278, v_277);
}
_ => {
__nm_trap();
}
}
}
r_293 = r_279;
}
__nm_Tstrata_types_Resource::C1 => {
t_280 = k_std_set_empty_a40026b3();
t_281 = k_std_set_empty_3e935d9a();
t_282 = k_std_set_empty_d71be67b();
r_293 = Tstrata_kernel_dependencies_Reads { f_0: t_280, f_1: t_281, f_2: t_282 };
}
__nm_Tstrata_types_Resource::C2 => {
t_283 = k_std_set_empty_a40026b3();
t_284 = k_std_set_empty_3e935d9a();
t_285 = k_std_set_empty_d71be67b();
r_293 = Tstrata_kernel_dependencies_Reads { f_0: t_283, f_1: t_284, f_2: t_285 };
}
__nm_Tstrata_types_Resource::C3 => {
t_286 = k_std_set_empty_a40026b3();
t_287 = k_std_set_empty_3e935d9a();
t_288 = k_std_set_empty_d71be67b();
r_293 = Tstrata_kernel_dependencies_Reads { f_0: t_286, f_1: t_287, f_2: t_288 };
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_289 = __f0;
t_290 = k_std_set_empty_a40026b3();
t_291 = k_std_set_empty_3e935d9a();
t_292 = k_std_set_empty_d71be67b();
r_293 = Tstrata_kernel_dependencies_Reads { f_0: t_290, f_1: t_291, f_2: t_292 };
}
_ => {
__nm_trap();
}
}
}
t_264 = k_std_map_insert_f647b98f_u(t_269, t_264, t_270, r_293);
t_266 = (t_266).wrapping_add(1u64);
}
x_294 = t_264;
t_295 = k_std_map_values_c92b1204(a0.f_7.clone());
t_296 = x_294;
t_298 = 0u64;
t_299 = (t_295.len() as u64);
'l_L_300: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_298) >= (t_299)) as u8)) != 0 {
break 'l_L_300;
} else {
}
t_297 = t_295[__nm_ix(t_298)].clone();
t_301 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_302 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C2(t_297.f_0)) };
t_303 = k_std_set_empty_a40026b3();
t_304 = k_std_set_empty_3e935d9a();
t_305 = k_std_set_empty_d71be67b();
t_306 = Tstrata_kernel_dependencies_Reads { f_0: t_303, f_1: t_304, f_2: t_305 };
t_307 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_306, t_297.f_1.clone());
x_308 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(t_307, t_297.f_1.clone(), t_297.f_2);
t_309 = x_308;
t_311 = 0u64;
t_312 = (t_297.f_4.len() as u64);
'l_L_313: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_311) >= (t_312)) as u8)) != 0 {
break 'l_L_313;
} else {
}
t_310 = t_297.f_4[__nm_ix(t_311)].clone();
{ let __nm_s = t_310.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_316 = t_309;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_314 = __f0;
t_315 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_297.f_1.clone())) };
r_316 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_309, a0.clone(), t_315, v_314);
}
_ => {
__nm_trap();
}
}
}
x_317 = r_316;
t_318 = k_std_map_entries_72a575c4(t_310.f_4);
t_319 = x_317;
t_321 = 0u64;
t_322 = (t_318.len() as u64);
'l_L_323: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_321) >= (t_322)) as u8)) != 0 {
break 'l_L_323;
} else {
}
t_320 = t_318[__nm_ix(t_321)].clone();
t_324 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(t_319, t_297.f_1.clone(), t_320.f_0);
t_325 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_297.f_1.clone())) };
t_319 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_324, a0.clone(), t_325, t_320.f_1);
t_321 = (t_321).wrapping_add(1u64);
}
t_309 = t_319;
t_311 = (t_311).wrapping_add(1u64);
}
t_296 = k_std_map_insert_f647b98f_u(t_301, t_296, t_302, t_309);
t_298 = (t_298).wrapping_add(1u64);
}
x_326 = t_296;
t_327 = k_std_map_values_2725ca6a(a0.f_8.clone());
t_328 = x_326;
t_330 = 0u64;
t_331 = (t_327.len() as u64);
'l_L_332: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_330) >= (t_331)) as u8)) != 0 {
break 'l_L_332;
} else {
}
t_329 = t_327[__nm_ix(t_330)].clone();
t_333 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_334 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(t_329.f_0)) };
t_335 = k_std_set_empty_a40026b3();
t_336 = k_std_set_empty_3e935d9a();
t_337 = k_std_set_empty_d71be67b();
t_338 = Tstrata_kernel_dependencies_Reads { f_0: t_335, f_1: t_336, f_2: t_337 };
x_339 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_338, t_329.f_1.clone());
{ let __nm_s = t_329.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_342 = x_339;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_340 = __f0;
t_341 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_329.f_1.clone())) };
r_342 = k_strata_kernel_dependencies_Reads_expr_98896675_u(x_339, a0.clone(), t_341, v_340);
}
_ => {
__nm_trap();
}
}
}
x_343 = r_342;
t_344 = x_343;
t_346 = 0u64;
t_347 = (t_329.f_4.len() as u64);
'l_L_348: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_346) >= (t_347)) as u8)) != 0 {
break 'l_L_348;
} else {
}
t_345 = t_329.f_4[__nm_ix(t_346)].clone();
t_344 = k_strata_kernel_dependencies_Reads_cell_1bac5a42_u(t_344, t_329.f_1.clone(), t_345.f_0);
t_346 = (t_346).wrapping_add(1u64);
}
x_349 = t_344;
{ let __nm_s = t_329.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b7a94a80::C0 => {
r_364 = x_349;
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
v_350 = __f0;
t_351 = x_349;
t_353 = 0u64;
t_354 = (v_350.len() as u64);
'l_L_355: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_353) >= (t_354)) as u8)) != 0 {
break 'l_L_355;
} else {
}
t_352 = v_350[__nm_ix(t_353)].clone();
{ let __nm_s = t_352.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_357 = t_351;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_356 = __f0;
r_357 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(t_351, t_329.f_1.clone(), v_356);
}
_ => {
__nm_trap();
}
}
}
x_358 = r_357;
{ let __nm_s = t_352.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_360 = x_358;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_359 = __f0;
r_360 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(x_358, t_329.f_1.clone(), v_359);
}
_ => {
__nm_trap();
}
}
}
x_361 = r_360;
{ let __nm_s = t_352.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_363 = x_361;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_362 = __f0;
r_363 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(x_361, t_329.f_1.clone(), v_362);
}
_ => {
__nm_trap();
}
}
}
t_351 = r_363;
t_353 = (t_353).wrapping_add(1u64);
}
r_364 = t_351;
}
_ => {
__nm_trap();
}
}
}
x_365 = r_364;
{ let __nm_s = t_329.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_372 = x_365;
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_366 = __f0;
t_367 = x_365;
t_369 = 0u64;
t_370 = (v_366.len() as u64);
'l_L_371: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_369) >= (t_370)) as u8)) != 0 {
break 'l_L_371;
} else {
}
t_368 = v_366[__nm_ix(t_369)].clone();
t_367 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(t_367, t_329.f_1.clone(), t_368);
t_369 = (t_369).wrapping_add(1u64);
}
r_372 = t_367;
}
_ => {
__nm_trap();
}
}
}
t_328 = k_std_map_insert_f647b98f_u(t_333, t_328, t_334, r_372);
t_330 = (t_330).wrapping_add(1u64);
}
x_373 = t_328;
t_374 = k_std_map_values_24f5f66b(a0.f_9.clone());
t_375 = x_373;
t_377 = 0u64;
t_378 = (t_374.len() as u64);
'l_L_379: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_377) >= (t_378)) as u8)) != 0 {
break 'l_L_379;
} else {
}
t_376 = t_374[__nm_ix(t_377)].clone();
t_380 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_381 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C5(t_376.f_0)) };
t_382 = k_std_map_values_20b7eab2(t_376.f_3);
t_383 = k_std_set_empty_a40026b3();
t_384 = k_std_set_empty_3e935d9a();
t_385 = k_std_set_empty_d71be67b();
t_386 = Tstrata_kernel_dependencies_Reads { f_0: t_383, f_1: t_384, f_2: t_385 };
t_387 = t_386;
t_389 = 0u64;
t_390 = (t_382.len() as u64);
'l_L_391: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_389) >= (t_390)) as u8)) != 0 {
break 'l_L_391;
} else {
}
t_388 = t_382[__nm_ix(t_389)].clone();
t_392 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_393 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(t_388.f_0.clone())) };
t_394 = k_std_set_insert_a9d5ad60_u(t_392, t_387.f_2, t_393);
x_395 = Tstrata_kernel_dependencies_Reads { f_0: t_387.f_0, f_1: t_387.f_1, f_2: t_394 };
t_396 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_397 = k_std_map_get_44a7418e_u(t_396, a0.f_8.clone(), t_388.f_0);
{ let __nm_s = t_397;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_410 = x_395;
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_398 = __f0;
t_399 = x_395;
t_401 = 0u64;
t_402 = (t_388.f_2.len() as u64);
'l_L_403: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_401) >= (t_402)) as u8)) != 0 {
break 'l_L_403;
} else {
}
t_400 = t_388.f_2[__nm_ix(t_401)].clone();
t_399 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(t_399, v_398.f_1.clone(), t_400);
t_401 = (t_401).wrapping_add(1u64);
}
x_404 = t_399;
t_405 = x_404;
t_407 = 0u64;
t_408 = (t_388.f_3.len() as u64);
'l_L_409: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_407) >= (t_408)) as u8)) != 0 {
break 'l_L_409;
} else {
}
t_406 = t_388.f_3[__nm_ix(t_407)].clone();
t_405 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(t_405, v_398.f_1.clone(), t_406);
t_407 = (t_407).wrapping_add(1u64);
}
r_410 = t_405;
}
_ => {
__nm_trap();
}
}
}
t_387 = r_410;
t_389 = (t_389).wrapping_add(1u64);
}
t_375 = k_std_map_insert_f647b98f_u(t_380, t_375, t_381, t_387);
t_377 = (t_377).wrapping_add(1u64);
}
x_411 = t_375;
{ let __nm_s = a0.f_10.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_479 = x_411;
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
v_412 = __f0.clone();
t_413 = k_std_map_values_bef05adb(v_412);
t_414 = x_411;
t_416 = 0u64;
t_417 = (t_413.len() as u64);
'l_L_418: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_416) >= (t_417)) as u8)) != 0 {
break 'l_L_418;
} else {
}
t_415 = t_413[__nm_ix(t_416)].clone();
t_419 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_420 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C3(t_415.f_0)) };
t_421 = k_std_set_empty_a40026b3();
t_422 = k_std_set_empty_3e935d9a();
t_423 = k_std_set_empty_d71be67b();
t_424 = Tstrata_kernel_dependencies_Reads { f_0: t_421, f_1: t_422, f_2: t_423 };
t_425 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_426 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C4(t_415.f_3)) };
t_427 = k_std_set_insert_a9d5ad60_u(t_425, t_424.f_2, t_426);
x_428 = Tstrata_kernel_dependencies_Reads { f_0: t_424.f_0, f_1: t_424.f_1, f_2: t_427 };
{ let __nm_s = t_415.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_TriggerEvent::C0(__f0) => {
v_429 = __f0.clone();
r_440 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_429)) };
}
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
v_430 = __f0.clone();
v_431 = __f1.clone();
r_440 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_430)) };
}
__nm_Tstrata_types_TriggerEvent::C2(__f0) => {
v_432 = __f0.clone();
r_440 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_432)) };
}
__nm_Tstrata_types_TriggerEvent::C3(__f0) => {
v_433 = __f0.clone();
r_440 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_kb433da64();
}
__nm_Tstrata_types_TriggerEvent::C4(__f0) => {
v_434 = __f0.clone();
r_440 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_kb433da64();
}
__nm_Tstrata_types_TriggerEvent::C5(__f0) => {
v_435 = __f0.clone();
r_440 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_kb433da64();
}
__nm_Tstrata_types_TriggerEvent::C6(__f0) => {
v_436 = __f0.clone();
r_440 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_kb433da64();
}
__nm_Tstrata_types_TriggerEvent::C7(__f0) => {
v_437 = __f0.clone();
r_440 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_kb433da64();
}
__nm_Tstrata_types_TriggerEvent::C8(__f0) => {
v_438 = __f0.clone();
r_440 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_kb433da64();
}
__nm_Tstrata_types_TriggerEvent::C9(__f0) => {
v_439 = __f0.clone();
r_440 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_kb433da64();
}
_ => {
__nm_trap();
}
}
}
x_441 = r_440;
{ let __nm_s = x_441;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_478 = x_428;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_442 = __f0;
x_443 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(x_428, v_442.clone());
{ let __nm_s = t_415.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TriggerEvent::C0(__f0) => {
v_444 = __f0;
r_455 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_k815046cf();
}
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
v_445 = __f0;
v_446 = __f1;
r_455 = v_446;
}
__nm_Tstrata_types_TriggerEvent::C2(__f0) => {
v_447 = __f0;
r_455 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_k815046cf();
}
__nm_Tstrata_types_TriggerEvent::C3(__f0) => {
v_448 = __f0;
r_455 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_k815046cf();
}
__nm_Tstrata_types_TriggerEvent::C4(__f0) => {
v_449 = __f0;
r_455 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_k815046cf();
}
__nm_Tstrata_types_TriggerEvent::C5(__f0) => {
v_450 = __f0;
r_455 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_k815046cf();
}
__nm_Tstrata_types_TriggerEvent::C6(__f0) => {
v_451 = __f0;
r_455 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_k815046cf();
}
__nm_Tstrata_types_TriggerEvent::C7(__f0) => {
v_452 = __f0;
r_455 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_k815046cf();
}
__nm_Tstrata_types_TriggerEvent::C8(__f0) => {
v_453 = __f0;
r_455 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_k815046cf();
}
__nm_Tstrata_types_TriggerEvent::C9(__f0) => {
v_454 = __f0;
r_455 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_k815046cf();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_455;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_473 = x_443;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_456 = __f0;
t_457 = k_std_map_values_c92b1204(a0.f_7.clone());
t_458 = x_443;
t_460 = 0u64;
t_461 = (t_457.len() as u64);
'l_L_462: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_460) >= (t_461)) as u8)) != 0 {
break 'l_L_462;
} else {
}
t_459 = t_457[__nm_ix(t_460)].clone();
t_463 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_459.f_1, v_442.clone());
t_466 = { let __c0 = v_456.clone(); (Arc::new(move |_a0: Tstrata_types_WorkflowTransition| -> u8 { k_strata_kernel_dependencies_DependencyGra_2f45dfad_l_464(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8>) };
t_467 = k_std_array_any_72c0b847_u(t_466, t_459.f_4);
t_468 = ((t_463) & (t_467));
if (t_468) != 0 {
t_469 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_470 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C2(t_459.f_0)) };
t_471 = k_std_set_insert_a9d5ad60_u(t_469, t_458.f_2, t_470);
r_472 = Tstrata_kernel_dependencies_Reads { f_0: t_458.f_0, f_1: t_458.f_1, f_2: t_471 };
} else {
r_472 = t_458;
}
t_458 = r_472;
t_460 = (t_460).wrapping_add(1u64);
}
r_473 = t_458;
}
_ => {
__nm_trap();
}
}
}
x_474 = r_473;
{ let __nm_s = t_415.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_477 = x_474;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_475 = __f0;
t_476 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_442)) };
r_477 = k_strata_kernel_dependencies_Reads_expr_98896675_u(x_474, a0.clone(), t_476, v_475);
}
_ => {
__nm_trap();
}
}
}
r_478 = r_477;
}
_ => {
__nm_trap();
}
}
}
t_414 = k_std_map_insert_f647b98f_u(t_419, t_414, t_420, r_478);
t_416 = (t_416).wrapping_add(1u64);
}
r_479 = t_414;
}
_ => {
__nm_trap();
}
}
}
x_480 = r_479;
{ let __nm_s = a0.f_11.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_575 = x_480;
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_481 = __f0.clone();
t_482 = k_std_map_values_e7ba4442(v_481);
t_483 = x_480;
t_485 = 0u64;
t_486 = (t_482.len() as u64);
'l_L_487: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_485) >= (t_486)) as u8)) != 0 {
break 'l_L_487;
} else {
}
t_484 = t_482[__nm_ix(t_485)].clone();
t_488 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_489 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C4(t_484.f_0)) };
t_490 = k_std_map_values_f9310c84(t_484.f_5);
t_491 = k_std_set_empty_a40026b3();
t_492 = k_std_set_empty_3e935d9a();
t_493 = k_std_set_empty_d71be67b();
t_494 = Tstrata_kernel_dependencies_Reads { f_0: t_491, f_1: t_492, f_2: t_493 };
t_495 = t_494;
t_497 = 0u64;
t_498 = (t_490.len() as u64);
'l_L_499: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_497) >= (t_498)) as u8)) != 0 {
break 'l_L_499;
} else {
}
t_496 = t_490[__nm_ix(t_497)].clone();
{ let __nm_s = t_496.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_500 = __f0;
v_501 = __f1;
x_502 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_495, v_500.clone());
t_503 = k_std_map_entries_72a575c4(v_501);
t_504 = x_502;
t_506 = 0u64;
t_507 = (t_503.len() as u64);
'l_L_508: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_506) >= (t_507)) as u8)) != 0 {
break 'l_L_508;
} else {
}
t_505 = t_503[__nm_ix(t_506)].clone();
t_509 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(t_504, v_500.clone(), t_505.f_0);
t_510 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_kb433da64();
t_504 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_509, a0.clone(), t_510, t_505.f_1);
t_506 = (t_506).wrapping_add(1u64);
}
r_574 = t_504;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_511 = __f0;
v_512 = __f1;
v_513 = __f2;
x_514 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_495, v_511.clone());
t_515 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_kb433da64();
x_516 = k_strata_kernel_dependencies_Reads_expr_98896675_u(x_514, a0.clone(), t_515, v_512);
t_517 = k_std_map_entries_72a575c4(v_513);
t_518 = x_516;
t_520 = 0u64;
t_521 = (t_517.len() as u64);
'l_L_522: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
if ((((t_520) >= (t_521)) as u8)) != 0 {
break 'l_L_522;
} else {
}
t_519 = t_517[__nm_ix(t_520)].clone();
t_523 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(t_518, v_511.clone(), t_519.f_0);
t_524 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_kb433da64();
t_518 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_523, a0.clone(), t_524, t_519.f_1);
t_520 = (t_520).wrapping_add(1u64);
}
r_574 = t_518;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_525 = __f0;
v_526 = __f1;
x_527 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_495, v_525);
t_528 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_kb433da64();
r_574 = k_strata_kernel_dependencies_Reads_expr_98896675_u(x_527, a0.clone(), t_528, v_526);
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_529 = __f0;
v_530 = __f1;
v_531 = __f2;
v_532 = __f3;
r_574 = t_495;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_533 = __f0;
v_534 = __f1;
v_535 = __f2;
v_536 = __f3;
v_537 = __f4;
r_574 = t_495;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_538 = __f0;
v_539 = __f1;
v_540 = __f2;
v_541 = __f3;
r_574 = t_495;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_542 = __f0;
v_543 = __f1;
v_544 = __f2;
v_545 = __f3;
v_546 = __f4;
v_547 = __f5;
v_548 = __f6;
r_574 = t_495;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_549 = __f0;
v_550 = __f1;
r_574 = t_495;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_551 = __f0;
r_574 = t_495;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_552 = __f0;
r_574 = t_495;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_553 = __f0;
v_554 = __f1;
v_555 = __f2;
v_556 = __f3;
v_557 = __f4;
{ let __nm_s = v_554;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_561 = t_495;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_558 = __f0;
t_559 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_495, v_558.clone());
t_560 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_558)) };
r_561 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_559, a0.clone(), t_560, v_553);
}
_ => {
__nm_trap();
}
}
}
r_574 = r_561;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_562 = __f0;
v_563 = __f1;
v_564 = __f2;
r_574 = t_495;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_565 = __f0;
v_566 = __f1;
v_567 = __f2;
v_568 = __f3;
t_569 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_570 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C1(v_565)) };
t_571 = k_std_set_insert_a9d5ad60_u(t_569, t_495.f_2, t_570);
r_574 = Tstrata_kernel_dependencies_Reads { f_0: t_495.f_0, f_1: t_495.f_1, f_2: t_571 };
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_574 = t_495;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_572 = __f0;
v_573 = __f1;
r_574 = t_495;
}
_ => {
__nm_trap();
}
}
}
t_495 = r_574;
t_497 = (t_497).wrapping_add(1u64);
}
t_483 = k_std_map_insert_f647b98f_u(t_488, t_483, t_489, t_495);
t_485 = (t_485).wrapping_add(1u64);
}
r_575 = t_483;
}
_ => {
__nm_trap();
}
}
}
x_576 = r_575;
return Tstrata_kernel_dependencies_DependencyGraph { f_0: x_576 };
}

fn k_strata_kernel_dependencies_DependencyGra_2f45dfad_k815046cf__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_dependencies_DependencyGra_2f45dfad_k815046cf() -> Tstd_Option_ac72a09a { __nm_konst(8090756376498751859u64, "k_strata_kernel_dependencies_DependencyGra_2f45dfad_k815046cf", k_strata_kernel_dependencies_DependencyGra_2f45dfad_k815046cf__nm_init) }

fn k_strata_kernel_dependencies_DependencyGra_2f45dfad_kb433da64__nm_init() -> Tstd_Option_e247e6e2 {
return Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}

pub fn k_strata_kernel_dependencies_DependencyGra_2f45dfad_kb433da64() -> Tstd_Option_e247e6e2 { __nm_konst(10734851910894546588u64, "k_strata_kernel_dependencies_DependencyGra_2f45dfad_kb433da64", k_strata_kernel_dependencies_DependencyGra_2f45dfad_kb433da64__nm_init) }

pub fn k_strata_kernel_dependencies_DependencyGra_2f45dfad_l_464(mut cp_465: Arc<String>, mut a0: Tstrata_types_WorkflowTransition) -> u8 {
return k_std_eq_str_3d2bf7a2_u(a0.f_0, cp_465);
}

pub fn k_strata_kernel_dependencies_DependentId_c_aa439cae(mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Tstd_Ordering { k_strata_kernel_dependencies_DependentId_c_aa439cae_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>) };
}

fn k_strata_kernel_dependencies_DependentId_c_aa439cae_k33d99e45__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}

pub fn k_strata_kernel_dependencies_DependentId_c_aa439cae_k33d99e45() -> Tstd_Ordering { __nm_konst(7201119084989011962u64, "k_strata_kernel_dependencies_DependentId_c_aa439cae_k33d99e45", k_strata_kernel_dependencies_DependentId_c_aa439cae_k33d99e45__nm_init) }

fn k_strata_kernel_dependencies_DependentId_c_aa439cae_k36eb9a5a__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}

pub fn k_strata_kernel_dependencies_DependentId_c_aa439cae_k36eb9a5a() -> Tstd_Ordering { __nm_konst(11033532700755197986u64, "k_strata_kernel_dependencies_DependentId_c_aa439cae_k36eb9a5a", k_strata_kernel_dependencies_DependentId_c_aa439cae_k36eb9a5a__nm_init) }

fn k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc__nm_init() -> Tstd_Ordering {
return Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}

pub fn k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc() -> Tstd_Ordering { __nm_konst(1231295284330320031u64, "k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc", k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc__nm_init) }

pub fn k_strata_kernel_dependencies_DependentId_c_aa439cae_l_0(mut cp_1: Tstrata_kernel_dependencies_DependentId, mut a0: Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering {
let mut v_2: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_3: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_4: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_5: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_6: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_7: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_19: Big = Big::default();
let mut x_20: Big = Big::default();
let mut v_21: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_22: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_23: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_24: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_25: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_26: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_27: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_28: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_30: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_31: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_32: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_33: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_34: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_36: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_38: Big = Big::default();
let mut x_39: Big = Big::default();
let mut t_40: u8 = 0u8;
let mut t_41: u8 = 0u8;
let mut v_42: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_43: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_44: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_45: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_46: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_47: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_48: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_49: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_50: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_51: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_52: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_53: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_54: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_55: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_56: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_57: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_58: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_59: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_60: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_61: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_62: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_63: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_64: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_65: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_66: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_67: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_68: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_69: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_70: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_71: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_72: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_73: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_74: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_75: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_76: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_77: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_79: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_81: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_83: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_84: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_85: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_86: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_87: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_88: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_89: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_90: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_91: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_92: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_93: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_94: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_95: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_96: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_97: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_98: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_99: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_100: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_101: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_102: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_103: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_104: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_105: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_106: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_107: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_108: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_109: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_110: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_111: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_112: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_113: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_114: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_115: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_116: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_117: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_118: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_119: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_120: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_121: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_122: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_123: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_124: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_125: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_126: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_127: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_128: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_129: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_130: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_131: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_132: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_133: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_134: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_135: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_136: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_137: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_138: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_139: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_140: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_141: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_142: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_143: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_144: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_145: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_146: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_147: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_148: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_149: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_150: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_151: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_152: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_153: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_154: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_155: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_156: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_157: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_158: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_159: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_160: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_161: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_162: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_163: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_164: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_165: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_166: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_167: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_168: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_169: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_170: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_171: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_172: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_173: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_174: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_175: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_176: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_177: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_178: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_179: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_180: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_181: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_182: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_183: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_184: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_185: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_186: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_187: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_188: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_189: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_190: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_191: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_192: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_193: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_194: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_195: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_196: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_197: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_198: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_199: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_200: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_201: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_202: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_203: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_204: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_205: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_206: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_207: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_208: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_209: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_210: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_211: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_212: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_213: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_214: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_215: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_216: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_217: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_218: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_219: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_220: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_221: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_222: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_223: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_224: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_225: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_226: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_227: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_228: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_229: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_230: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_231: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_232: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_233: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_234: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_235: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_236: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_237: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_238: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_239: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_240: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_241: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_242: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_243: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_244: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_245: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_246: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_247: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_248: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_249: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_250: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_251: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_252: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_253: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_254: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_255: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_256: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_257: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_258: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_259: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_260: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_261: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_262: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_263: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_264: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_265: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_266: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_267: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_268: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_269: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_270: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_271: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_272: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_273: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_274: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_275: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_276: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_277: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_278: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_279: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_280: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_281: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_282: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_283: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_284: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_285: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_286: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_287: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut v_288: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_289: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_290: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_291: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_292: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_293: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_294: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_295: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_296: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_297: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_298: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_299: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_300: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_301: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_302: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_303: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_304: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_305: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_306: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_307: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_308: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_309: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_310: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_311: Tstd_Ordering = Tstd_Ordering::__nm_zero();
{ let __nm_s = cp_1.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_2 = __f0.clone();
r_19 = Big::S(0i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_3 = __f0.clone();
r_19 = Big::S(1i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_4 = __f0.clone();
r_19 = Big::S(2i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_5 = __f0.clone();
r_19 = Big::S(3i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_6 = __f0.clone();
r_19 = Big::S(4i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_7 = __f0.clone();
r_19 = Big::S(5i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
r_19 = Big::S(6i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
r_19 = Big::S(7i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
r_19 = Big::S(8i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
r_19 = Big::S(9i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
r_19 = Big::S(10i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_18 = __f0.clone();
r_19 = Big::S(11i64);
}
_ => {
__nm_trap();
}
}
}
x_20 = r_19;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_21 = __f0.clone();
r_38 = Big::S(0i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_22 = __f0.clone();
r_38 = Big::S(1i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_23 = __f0.clone();
r_38 = Big::S(2i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_24 = __f0.clone();
r_38 = Big::S(3i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_25 = __f0.clone();
r_38 = Big::S(4i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_26 = __f0.clone();
r_38 = Big::S(5i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_27 = __f0.clone();
v_28 = __f1.clone();
r_38 = Big::S(6i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
r_38 = Big::S(7i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_31 = __f0.clone();
v_32 = __f1.clone();
r_38 = Big::S(8i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
r_38 = Big::S(9i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
r_38 = Big::S(10i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_37 = __f0.clone();
r_38 = Big::S(11i64);
}
_ => {
__nm_trap();
}
}
}
x_39 = r_38;
t_40 = __nm_blt(x_20.clone(), x_39.clone());
if (t_40) != 0 {
r_311 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k36eb9a5a();
} else {
t_41 = __nm_blt(x_39, x_20);
if (t_41) != 0 {
r_310 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k33d99e45();
} else {
{ let __nm_s = cp_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_42 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_43 = __f0;
t_44 = k_strata_types_QueryId_cmp_af888ddf_u(v_42, v_43);
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_45 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k36eb9a5a();
}
__nm_Tstd_Ordering::C1 => {
r_45 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstd_Ordering::C2 => {
r_45 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k33d99e45();
}
_ => {
__nm_trap();
}
}
}
r_62 = r_45;
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_46 = __f0;
r_62 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_47 = __f0;
r_62 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_48 = __f0;
r_62 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_49 = __f0;
r_62 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_50 = __f0;
r_62 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_51 = __f0;
v_52 = __f1;
r_62 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_53 = __f0;
v_54 = __f1;
r_62 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_55 = __f0;
v_56 = __f1;
r_62 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_57 = __f0;
v_58 = __f1;
r_62 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_59 = __f0;
v_60 = __f1;
r_62 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_61 = __f0;
r_62 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
_ => {
__nm_trap();
}
}
}
r_309 = r_62;
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_63 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_64 = __f0;
r_83 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_65 = __f0;
t_66 = k_strata_types_PolicyId_cmp_5090e73e_u(v_63, v_65);
{ let __nm_s = t_66;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_67 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k36eb9a5a();
}
__nm_Tstd_Ordering::C1 => {
r_67 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstd_Ordering::C2 => {
r_67 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k33d99e45();
}
_ => {
__nm_trap();
}
}
}
r_83 = r_67;
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_68 = __f0;
r_83 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_69 = __f0;
r_83 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_70 = __f0;
r_83 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_71 = __f0;
r_83 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_72 = __f0;
v_73 = __f1;
r_83 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_74 = __f0;
v_75 = __f1;
r_83 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_76 = __f0;
v_77 = __f1;
r_83 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_78 = __f0;
v_79 = __f1;
r_83 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_80 = __f0;
v_81 = __f1;
r_83 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_82 = __f0;
r_83 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
_ => {
__nm_trap();
}
}
}
r_309 = r_83;
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_84 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_85 = __f0;
r_104 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_86 = __f0;
r_104 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_87 = __f0;
t_88 = k_strata_types_WorkflowId_cmp_c259c6a7_u(v_84, v_87);
{ let __nm_s = t_88;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_89 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k36eb9a5a();
}
__nm_Tstd_Ordering::C1 => {
r_89 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstd_Ordering::C2 => {
r_89 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k33d99e45();
}
_ => {
__nm_trap();
}
}
}
r_104 = r_89;
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_90 = __f0;
r_104 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_91 = __f0;
r_104 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_92 = __f0;
r_104 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_93 = __f0;
v_94 = __f1;
r_104 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_95 = __f0;
v_96 = __f1;
r_104 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_97 = __f0;
v_98 = __f1;
r_104 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_99 = __f0;
v_100 = __f1;
r_104 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_101 = __f0;
v_102 = __f1;
r_104 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_103 = __f0;
r_104 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
_ => {
__nm_trap();
}
}
}
r_309 = r_104;
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_105 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_106 = __f0;
r_125 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_107 = __f0;
r_125 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_108 = __f0;
r_125 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_109 = __f0;
t_110 = k_strata_types_TriggerId_cmp_3c6b0246_u(v_105, v_109);
{ let __nm_s = t_110;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_111 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k36eb9a5a();
}
__nm_Tstd_Ordering::C1 => {
r_111 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstd_Ordering::C2 => {
r_111 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k33d99e45();
}
_ => {
__nm_trap();
}
}
}
r_125 = r_111;
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_112 = __f0;
r_125 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_113 = __f0;
r_125 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_114 = __f0;
v_115 = __f1;
r_125 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_116 = __f0;
v_117 = __f1;
r_125 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_118 = __f0;
v_119 = __f1;
r_125 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_120 = __f0;
v_121 = __f1;
r_125 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_122 = __f0;
v_123 = __f1;
r_125 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_124 = __f0;
r_125 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
_ => {
__nm_trap();
}
}
}
r_309 = r_125;
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_126 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_127 = __f0;
r_146 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_128 = __f0;
r_146 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_129 = __f0;
r_146 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_130 = __f0;
r_146 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_131 = __f0;
t_132 = k_strata_types_WorkflowId_cmp_c259c6a7_u(v_126, v_131);
{ let __nm_s = t_132;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_133 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k36eb9a5a();
}
__nm_Tstd_Ordering::C1 => {
r_133 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstd_Ordering::C2 => {
r_133 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k33d99e45();
}
_ => {
__nm_trap();
}
}
}
r_146 = r_133;
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_134 = __f0;
r_146 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_135 = __f0;
v_136 = __f1;
r_146 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_137 = __f0;
v_138 = __f1;
r_146 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_139 = __f0;
v_140 = __f1;
r_146 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_141 = __f0;
v_142 = __f1;
r_146 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_143 = __f0;
v_144 = __f1;
r_146 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_145 = __f0;
r_146 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
_ => {
__nm_trap();
}
}
}
r_309 = r_146;
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_147 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_148 = __f0;
r_167 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_149 = __f0;
r_167 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_150 = __f0;
r_167 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_151 = __f0;
r_167 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_152 = __f0;
r_167 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_153 = __f0;
t_154 = k_strata_types_ViewId_cmp_1ee8baad_u(v_147, v_153);
{ let __nm_s = t_154;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_155 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k36eb9a5a();
}
__nm_Tstd_Ordering::C1 => {
r_155 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstd_Ordering::C2 => {
r_155 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k33d99e45();
}
_ => {
__nm_trap();
}
}
}
r_167 = r_155;
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_156 = __f0;
v_157 = __f1;
r_167 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_158 = __f0;
v_159 = __f1;
r_167 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_160 = __f0;
v_161 = __f1;
r_167 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_162 = __f0;
v_163 = __f1;
r_167 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_164 = __f0;
v_165 = __f1;
r_167 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_166 = __f0;
r_167 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
_ => {
__nm_trap();
}
}
}
r_309 = r_167;
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_168 = __f0;
v_169 = __f1;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_170 = __f0;
r_191 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_171 = __f0;
r_191 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_172 = __f0;
r_191 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_173 = __f0;
r_191 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_174 = __f0;
r_191 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_175 = __f0;
r_191 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_176 = __f0;
v_177 = __f1;
t_178 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(v_168, v_176);
{ let __nm_s = t_178;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_181 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k36eb9a5a();
}
__nm_Tstd_Ordering::C1 => {
t_179 = k_strata_types_ConstraintId_cmp_19766963_u(v_169, v_177);
{ let __nm_s = t_179;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_180 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k36eb9a5a();
}
__nm_Tstd_Ordering::C1 => {
r_180 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstd_Ordering::C2 => {
r_180 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k33d99e45();
}
_ => {
__nm_trap();
}
}
}
r_181 = r_180;
}
__nm_Tstd_Ordering::C2 => {
r_181 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k33d99e45();
}
_ => {
__nm_trap();
}
}
}
r_191 = r_181;
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_182 = __f0;
v_183 = __f1;
r_191 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_184 = __f0;
v_185 = __f1;
r_191 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_186 = __f0;
v_187 = __f1;
r_191 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_188 = __f0;
v_189 = __f1;
r_191 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_190 = __f0;
r_191 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
_ => {
__nm_trap();
}
}
}
r_309 = r_191;
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_192 = __f0;
v_193 = __f1;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_194 = __f0;
r_215 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_195 = __f0;
r_215 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_196 = __f0;
r_215 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_197 = __f0;
r_215 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_198 = __f0;
r_215 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_199 = __f0;
r_215 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_200 = __f0;
v_201 = __f1;
r_215 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_202 = __f0;
v_203 = __f1;
t_204 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(v_192, v_202);
{ let __nm_s = t_204;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_207 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k36eb9a5a();
}
__nm_Tstd_Ordering::C1 => {
t_205 = k_strata_types_ConstraintId_cmp_19766963_u(v_193, v_203);
{ let __nm_s = t_205;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_206 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k36eb9a5a();
}
__nm_Tstd_Ordering::C1 => {
r_206 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstd_Ordering::C2 => {
r_206 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k33d99e45();
}
_ => {
__nm_trap();
}
}
}
r_207 = r_206;
}
__nm_Tstd_Ordering::C2 => {
r_207 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k33d99e45();
}
_ => {
__nm_trap();
}
}
}
r_215 = r_207;
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_208 = __f0;
v_209 = __f1;
r_215 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_210 = __f0;
v_211 = __f1;
r_215 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_212 = __f0;
v_213 = __f1;
r_215 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_214 = __f0;
r_215 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
_ => {
__nm_trap();
}
}
}
r_309 = r_215;
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_216 = __f0;
v_217 = __f1;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_218 = __f0;
r_239 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_219 = __f0;
r_239 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_220 = __f0;
r_239 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_221 = __f0;
r_239 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_222 = __f0;
r_239 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_223 = __f0;
r_239 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_224 = __f0;
v_225 = __f1;
r_239 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_226 = __f0;
v_227 = __f1;
r_239 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_228 = __f0;
v_229 = __f1;
t_230 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(v_216, v_228);
{ let __nm_s = t_230;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_233 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k36eb9a5a();
}
__nm_Tstd_Ordering::C1 => {
t_231 = k_strata_types_FieldId_cmp_4d61d8d6_u(v_217, v_229);
{ let __nm_s = t_231;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_232 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k36eb9a5a();
}
__nm_Tstd_Ordering::C1 => {
r_232 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstd_Ordering::C2 => {
r_232 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k33d99e45();
}
_ => {
__nm_trap();
}
}
}
r_233 = r_232;
}
__nm_Tstd_Ordering::C2 => {
r_233 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k33d99e45();
}
_ => {
__nm_trap();
}
}
}
r_239 = r_233;
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_234 = __f0;
v_235 = __f1;
r_239 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_236 = __f0;
v_237 = __f1;
r_239 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_238 = __f0;
r_239 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
_ => {
__nm_trap();
}
}
}
r_309 = r_239;
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_240 = __f0;
v_241 = __f1;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_242 = __f0;
r_263 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_243 = __f0;
r_263 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_244 = __f0;
r_263 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_245 = __f0;
r_263 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_246 = __f0;
r_263 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_247 = __f0;
r_263 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_248 = __f0;
v_249 = __f1;
r_263 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_250 = __f0;
v_251 = __f1;
r_263 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_252 = __f0;
v_253 = __f1;
r_263 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_254 = __f0;
v_255 = __f1;
t_256 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(v_240, v_254);
{ let __nm_s = t_256;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_259 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k36eb9a5a();
}
__nm_Tstd_Ordering::C1 => {
t_257 = k_strata_types_FieldId_cmp_4d61d8d6_u(v_241, v_255);
{ let __nm_s = t_257;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_258 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k36eb9a5a();
}
__nm_Tstd_Ordering::C1 => {
r_258 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstd_Ordering::C2 => {
r_258 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k33d99e45();
}
_ => {
__nm_trap();
}
}
}
r_259 = r_258;
}
__nm_Tstd_Ordering::C2 => {
r_259 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k33d99e45();
}
_ => {
__nm_trap();
}
}
}
r_263 = r_259;
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_260 = __f0;
v_261 = __f1;
r_263 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_262 = __f0;
r_263 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
_ => {
__nm_trap();
}
}
}
r_309 = r_263;
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_264 = __f0;
v_265 = __f1;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_266 = __f0;
r_287 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_267 = __f0;
r_287 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_268 = __f0;
r_287 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_269 = __f0;
r_287 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_270 = __f0;
r_287 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_271 = __f0;
r_287 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_272 = __f0;
v_273 = __f1;
r_287 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_274 = __f0;
v_275 = __f1;
r_287 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_276 = __f0;
v_277 = __f1;
r_287 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_278 = __f0;
v_279 = __f1;
r_287 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_280 = __f0;
v_281 = __f1;
t_282 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(v_264, v_280);
{ let __nm_s = t_282;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_285 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k36eb9a5a();
}
__nm_Tstd_Ordering::C1 => {
t_283 = k_strata_types_FieldId_cmp_4d61d8d6_u(v_265, v_281);
{ let __nm_s = t_283;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_284 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k36eb9a5a();
}
__nm_Tstd_Ordering::C1 => {
r_284 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstd_Ordering::C2 => {
r_284 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k33d99e45();
}
_ => {
__nm_trap();
}
}
}
r_285 = r_284;
}
__nm_Tstd_Ordering::C2 => {
r_285 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k33d99e45();
}
_ => {
__nm_trap();
}
}
}
r_287 = r_285;
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_286 = __f0;
r_287 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
_ => {
__nm_trap();
}
}
}
r_309 = r_287;
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_288 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_289 = __f0;
r_308 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_290 = __f0;
r_308 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_291 = __f0;
r_308 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_292 = __f0;
r_308 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_293 = __f0;
r_308 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_294 = __f0;
r_308 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_295 = __f0;
v_296 = __f1;
r_308 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_297 = __f0;
v_298 = __f1;
r_308 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_299 = __f0;
v_300 = __f1;
r_308 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_301 = __f0;
v_302 = __f1;
r_308 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_303 = __f0;
v_304 = __f1;
r_308 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_305 = __f0;
t_306 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(v_288, v_305);
{ let __nm_s = t_306;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_307 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k36eb9a5a();
}
__nm_Tstd_Ordering::C1 => {
r_307 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
__nm_Tstd_Ordering::C2 => {
r_307 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k33d99e45();
}
_ => {
__nm_trap();
}
}
}
r_308 = r_307;
}
_ => {
__nm_trap();
}
}
}
r_309 = r_308;
}
_ => {
__nm_trap();
}
}
}
r_310 = r_309;
}
r_311 = r_310;
}
return r_311;
}

pub fn k_strata_kernel_dependencies_DependentId_d_e324a192(mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<String> {
let mut v_0: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut v_2: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut v_4: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_5: Arc<String> = Arc::new(String::new());
let mut v_6: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_7: Arc<String> = Arc::new(String::new());
let mut v_8: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut v_10: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_11: Arc<String> = Arc::new(String::new());
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut v_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_19: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut v_24: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_25: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut v_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_31: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut v_36: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_37: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut v_42: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_43: Arc<String> = Arc::new(String::new());
let mut r_44: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_dependencies_DependentId_d_e324a192_kd04930e9();
r_44 = __nm_cat(t_1, &*{v_0.f_0});
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
v_2 = __f0;
t_3 = k_strata_kernel_dependencies_DependentId_d_e324a192_k8a94046c();
r_44 = __nm_cat(t_3, &*{v_2.f_0});
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
v_4 = __f0;
t_5 = k_strata_kernel_dependencies_DependentId_d_e324a192_k8514d127();
r_44 = __nm_cat(t_5, &*{v_4.f_0});
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
v_6 = __f0;
t_7 = k_strata_kernel_dependencies_DependentId_d_e324a192_k1b7fb47c();
r_44 = __nm_cat(t_7, &*{v_6.f_0});
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
v_8 = __f0;
t_9 = k_strata_kernel_dependencies_DependentId_d_e324a192_ke475ddab();
r_44 = __nm_cat(t_9, &*{v_8.f_0});
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
v_10 = __f0;
t_11 = k_strata_kernel_dependencies_DependentId_d_e324a192_kaf560375();
r_44 = __nm_cat(t_11, &*{v_10.f_0});
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
v_12 = __f0;
v_13 = __f1;
t_14 = k_strata_kernel_dependencies_DependentId_d_e324a192_kac92de06();
t_15 = __nm_cat(t_14, &*{v_12.f_0});
t_16 = k_strata_kernel_dependencies_DependentId_d_e324a192_kefad5d81();
t_17 = __nm_cat(t_15, &*{t_16});
r_44 = __nm_cat(t_17, &*{v_13.f_0});
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
v_18 = __f0;
v_19 = __f1;
t_20 = k_strata_kernel_dependencies_DependentId_d_e324a192_k62281e75();
t_21 = __nm_cat(t_20, &*{v_18.f_0});
t_22 = k_strata_kernel_dependencies_DependentId_d_e324a192_kefad5d81();
t_23 = __nm_cat(t_21, &*{t_22});
r_44 = __nm_cat(t_23, &*{v_19.f_0});
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
v_24 = __f0;
v_25 = __f1;
t_26 = k_strata_kernel_dependencies_DependentId_d_e324a192_k8e839da2();
t_27 = __nm_cat(t_26, &*{v_24.f_0});
t_28 = k_strata_kernel_dependencies_DependentId_d_e324a192_kefad5d81();
t_29 = __nm_cat(t_27, &*{t_28});
r_44 = __nm_cat(t_29, &*{v_25.f_0});
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
v_30 = __f0;
v_31 = __f1;
t_32 = k_strata_kernel_dependencies_DependentId_d_e324a192_k4a453418();
t_33 = __nm_cat(t_32, &*{v_30.f_0});
t_34 = k_strata_kernel_dependencies_DependentId_d_e324a192_kefad5d81();
t_35 = __nm_cat(t_33, &*{t_34});
r_44 = __nm_cat(t_35, &*{v_31.f_0});
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
v_36 = __f0;
v_37 = __f1;
t_38 = k_strata_kernel_dependencies_DependentId_d_e324a192_kc041d75a();
t_39 = __nm_cat(t_38, &*{v_36.f_0});
t_40 = k_strata_kernel_dependencies_DependentId_d_e324a192_kefad5d81();
t_41 = __nm_cat(t_39, &*{t_40});
r_44 = __nm_cat(t_41, &*{v_37.f_0});
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
v_42 = __f0;
t_43 = k_strata_kernel_dependencies_DependentId_d_e324a192_k9239f65c();
r_44 = __nm_cat(t_43, &*{v_42.f_0});
}
_ => {
__nm_trap();
}
}
}
return r_44;
}

fn k_strata_kernel_dependencies_DependentId_d_e324a192_k1b7fb47c__nm_init() -> Arc<String> {
return Arc::new(String::from("trigger "));
}

pub fn k_strata_kernel_dependencies_DependentId_d_e324a192_k1b7fb47c() -> Arc<String> { __nm_konst(664210981686724818u64, "k_strata_kernel_dependencies_DependentId_d_e324a192_k1b7fb47c", k_strata_kernel_dependencies_DependentId_d_e324a192_k1b7fb47c__nm_init) }

fn k_strata_kernel_dependencies_DependentId_d_e324a192_k4a453418__nm_init() -> Arc<String> {
return Arc::new(String::from("computed field "));
}

pub fn k_strata_kernel_dependencies_DependentId_d_e324a192_k4a453418() -> Arc<String> { __nm_konst(13473432998945422546u64, "k_strata_kernel_dependencies_DependentId_d_e324a192_k4a453418", k_strata_kernel_dependencies_DependentId_d_e324a192_k4a453418__nm_init) }

fn k_strata_kernel_dependencies_DependentId_d_e324a192_k62281e75__nm_init() -> Arc<String> {
return Arc::new(String::from("unique constraint "));
}

pub fn k_strata_kernel_dependencies_DependentId_d_e324a192_k62281e75() -> Arc<String> { __nm_konst(9026498423682007296u64, "k_strata_kernel_dependencies_DependentId_d_e324a192_k62281e75", k_strata_kernel_dependencies_DependentId_d_e324a192_k62281e75__nm_init) }

fn k_strata_kernel_dependencies_DependentId_d_e324a192_k8514d127__nm_init() -> Arc<String> {
return Arc::new(String::from("workflow "));
}

pub fn k_strata_kernel_dependencies_DependentId_d_e324a192_k8514d127() -> Arc<String> { __nm_konst(2908813464828225069u64, "k_strata_kernel_dependencies_DependentId_d_e324a192_k8514d127", k_strata_kernel_dependencies_DependentId_d_e324a192_k8514d127__nm_init) }

fn k_strata_kernel_dependencies_DependentId_d_e324a192_k8a94046c__nm_init() -> Arc<String> {
return Arc::new(String::from("policy "));
}

pub fn k_strata_kernel_dependencies_DependentId_d_e324a192_k8a94046c() -> Arc<String> { __nm_konst(10570295294132179312u64, "k_strata_kernel_dependencies_DependentId_d_e324a192_k8a94046c", k_strata_kernel_dependencies_DependentId_d_e324a192_k8a94046c__nm_init) }

fn k_strata_kernel_dependencies_DependentId_d_e324a192_k8e839da2__nm_init() -> Arc<String> {
return Arc::new(String::from("read rule of "));
}

pub fn k_strata_kernel_dependencies_DependentId_d_e324a192_k8e839da2() -> Arc<String> { __nm_konst(13378818618696840604u64, "k_strata_kernel_dependencies_DependentId_d_e324a192_k8e839da2", k_strata_kernel_dependencies_DependentId_d_e324a192_k8e839da2__nm_init) }

fn k_strata_kernel_dependencies_DependentId_d_e324a192_k9239f65c__nm_init() -> Arc<String> {
return Arc::new(String::from("settings of "));
}

pub fn k_strata_kernel_dependencies_DependentId_d_e324a192_k9239f65c() -> Arc<String> { __nm_konst(8325724978607254886u64, "k_strata_kernel_dependencies_DependentId_d_e324a192_k9239f65c", k_strata_kernel_dependencies_DependentId_d_e324a192_k9239f65c__nm_init) }

fn k_strata_kernel_dependencies_DependentId_d_e324a192_kac92de06__nm_init() -> Arc<String> {
return Arc::new(String::from("constraint "));
}

pub fn k_strata_kernel_dependencies_DependentId_d_e324a192_kac92de06() -> Arc<String> { __nm_konst(18271093411419646785u64, "k_strata_kernel_dependencies_DependentId_d_e324a192_kac92de06", k_strata_kernel_dependencies_DependentId_d_e324a192_kac92de06__nm_init) }

fn k_strata_kernel_dependencies_DependentId_d_e324a192_kaf560375__nm_init() -> Arc<String> {
return Arc::new(String::from("view "));
}

pub fn k_strata_kernel_dependencies_DependentId_d_e324a192_kaf560375() -> Arc<String> { __nm_konst(2031381951868821516u64, "k_strata_kernel_dependencies_DependentId_d_e324a192_kaf560375", k_strata_kernel_dependencies_DependentId_d_e324a192_kaf560375__nm_init) }

fn k_strata_kernel_dependencies_DependentId_d_e324a192_kc041d75a__nm_init() -> Arc<String> {
return Arc::new(String::from("reference "));
}

pub fn k_strata_kernel_dependencies_DependentId_d_e324a192_kc041d75a() -> Arc<String> { __nm_konst(8178336834121225057u64, "k_strata_kernel_dependencies_DependentId_d_e324a192_kc041d75a", k_strata_kernel_dependencies_DependentId_d_e324a192_kc041d75a__nm_init) }

fn k_strata_kernel_dependencies_DependentId_d_e324a192_kd04930e9__nm_init() -> Arc<String> {
return Arc::new(String::from("query "));
}

pub fn k_strata_kernel_dependencies_DependentId_d_e324a192_kd04930e9() -> Arc<String> { __nm_konst(6365408935414413581u64, "k_strata_kernel_dependencies_DependentId_d_e324a192_kd04930e9", k_strata_kernel_dependencies_DependentId_d_e324a192_kd04930e9__nm_init) }

fn k_strata_kernel_dependencies_DependentId_d_e324a192_ke475ddab__nm_init() -> Arc<String> {
return Arc::new(String::from("automation "));
}

pub fn k_strata_kernel_dependencies_DependentId_d_e324a192_ke475ddab() -> Arc<String> { __nm_konst(3771402277413139763u64, "k_strata_kernel_dependencies_DependentId_d_e324a192_ke475ddab", k_strata_kernel_dependencies_DependentId_d_e324a192_ke475ddab__nm_init) }

fn k_strata_kernel_dependencies_DependentId_d_e324a192_kefad5d81__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_dependencies_DependentId_d_e324a192_kefad5d81() -> Arc<String> { __nm_konst(618173942748609176u64, "k_strata_kernel_dependencies_DependentId_d_e324a192_kefad5d81", k_strata_kernel_dependencies_DependentId_d_e324a192_kefad5d81__nm_init) }

pub fn k_strata_kernel_dependencies_Reads_cell_1bac5a42_u(mut a0: Tstrata_kernel_dependencies_Reads, mut a1: Tstrata_types_ObjectTypeId, mut a2: Arc<String>) -> Tstrata_kernel_dependencies_Reads {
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
let mut t_17: u8 = 0u8;
let mut t_18: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_19: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_20: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_21: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_22: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_23: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_24: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut r_25: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_26: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_27: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_28: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
t_0 = k_std_str_char_len_96e96389(a2.clone());
t_1 = Big::S(1i64);
t_2 = __nm_blt(t_0, t_1);
if (t_2) != 0 {
r_28 = Tstrata_kernel_dependencies_Reads { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2 };
} else {
t_3 = Big::S(64i64);
t_4 = k_std_str_char_len_96e96389(a2.clone());
t_5 = __nm_blt(t_3, t_4);
if (t_5) != 0 {
r_27 = Tstrata_kernel_dependencies_Reads { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2 };
} else {
t_6 = Big::S(0i64);
t_7 = k_std_str_char_at_1cb2f1fd_u(a2.clone(), t_6);
t_8 = k_std_char_is_ascii_lower_bf9a6c9e(t_7);
if (t_8) != 0 {
t_16 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_dependencies_Reads_cell_1bac5a42_u_l_9(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
t_17 = k_std_str_all_chars_2cab6ee1_u(a2.clone(), t_16);
if (t_17) != 0 {
t_18 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_19 = k_std_Tuple2_cmp_04ec56b6(t_18);
t_20 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_21 = (&*(t_19))(t_20);
t_22 = Tstrata_types_FieldId { f_0: a2 };
t_23 = Tstd_Tuple2_8f02d251 { f_0: a1, f_1: t_22 };
t_24 = k_std_set_insert_cf303724_u(t_21, a0.f_1, t_23);
r_25 = Tstrata_kernel_dependencies_Reads { f_0: a0.f_0, f_1: t_24, f_2: a0.f_2 };
} else {
r_25 = Tstrata_kernel_dependencies_Reads { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2 };
}
r_26 = r_25;
} else {
r_26 = Tstrata_kernel_dependencies_Reads { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2 };
}
r_27 = r_26;
}
r_28 = r_27;
}
return r_28;
}

pub fn k_strata_kernel_dependencies_Reads_cell_1bac5a42_u_l_9(mut a0: u32) -> u8 {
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

pub fn k_strata_kernel_dependencies_Reads_expr_98896675_u(mut a0: Tstrata_kernel_dependencies_Reads, mut a1: Tstrata_types_TenantSchema, mut a2: Tstd_Option_e247e6e2, mut a3: Tstrata_types_Expr) -> Tstrata_kernel_dependencies_Reads {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut r_7: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_8: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_9: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_10: Arc<String> = Arc::new(String::new());
let mut v_11: Arc<String> = Arc::new(String::new());
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_13: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_20: Big = Big::default();
let mut t_21: u32 = 0u32;
let mut t_22: u8 = 0u8;
let mut t_30: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_31: u8 = 0u8;
let mut r_32: u8 = 0u8;
let mut r_33: u8 = 0u8;
let mut t_34: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_35: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_36: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_37: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_38: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_39: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_40: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_41: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_42: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut r_43: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_44: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_45: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_46: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut x_47: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_48: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_49: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut x_50: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_51: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut r_52: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_53: Arc<String> = Arc::new(String::new());
let mut v_54: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_55: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_56: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_57: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_58: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_59: u64 = 0u64;
let mut t_60: u64 = 0u64;
let mut v_62: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_63: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_64: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_65: u64 = 0u64;
let mut t_66: u64 = 0u64;
let mut v_68: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_69: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_70: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_71: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_72: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_73: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_74: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_75: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_76: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_77: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_78: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_79: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_80: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_81: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_82: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_83: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_84: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_85: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_86: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_87: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_88: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_89: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_90: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_91: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_92: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_93: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_94: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_95: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_96: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_97: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_98: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_99: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_100: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_101: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_102: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_103: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_104: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_105: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_106: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_107: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_108: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_109: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_110: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut v_111: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_112: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut tcp_a0: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut tcp_a1: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut tcp_a2: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut tcp_a3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.dependencies.Reads.expr");
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0;
r_112 = a0;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0;
v_2 = __f1;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_8 = a0;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_3 = __f0;
t_4 = k_strata_kernel_dependencies_Reads_expr_98896675_u_k812aa1e6();
t_5 = k_std_str_starts_with_27c40306_u(v_2.clone(), t_4);
t_6 = ((t_5) ^ (1u8));
if (t_6) != 0 {
r_7 = k_strata_kernel_dependencies_Reads_cell_1bac5a42_u(a0, v_3, v_2);
} else {
r_7 = a0;
}
r_8 = r_7;
}
_ => {
__nm_trap();
}
}
}
r_112 = r_8;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_9 = __f0;
v_10 = __f1;
v_11 = __f2;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_52 = a0;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_12 = __f0;
x_13 = k_strata_kernel_dependencies_Reads_cell_1bac5a42_u(a0, v_12.clone(), v_10.clone());
t_14 = k_std_str_char_len_96e96389(v_10.clone());
t_15 = Big::S(1i64);
t_16 = __nm_blt(t_14, t_15);
if (t_16) != 0 {
r_33 = 0u8;
} else {
t_17 = Big::S(64i64);
t_18 = k_std_str_char_len_96e96389(v_10.clone());
t_19 = __nm_blt(t_17, t_18);
if (t_19) != 0 {
r_32 = 0u8;
} else {
t_20 = Big::S(0i64);
t_21 = k_std_str_char_at_1cb2f1fd_u(v_10.clone(), t_20);
t_22 = k_std_char_is_ascii_lower_bf9a6c9e(t_21);
if (t_22) != 0 {
t_30 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_dependencies_Reads_expr_98896675_u_l_23(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_31 = k_std_str_all_chars_2cab6ee1_u(v_10.clone(), t_30);
} else {
r_31 = 0u8;
}
r_32 = r_31;
}
r_33 = r_32;
}
if (r_33) != 0 {
t_34 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_35 = k_std_map_get_72d7be2b_u(t_34, a1.f_1, v_12);
{ let __nm_s = t_35;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_45 = k_strata_kernel_dependencies_Reads_expr_98896675_u_k1151dad5();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_36 = __f0;
t_37 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_38 = Tstrata_types_FieldId { f_0: v_10 };
t_39 = k_std_map_get_57f6cd71_u(t_37, v_36.f_2, t_38);
{ let __nm_s = t_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_44 = k_strata_kernel_dependencies_Reads_expr_98896675_u_k1151dad5();
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_40 = __f0;
t_41 = k_strata_kernel_types_FieldType_ref_target_01044950(v_40.f_2);
{ let __nm_s = t_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_43 = k_strata_kernel_dependencies_Reads_expr_98896675_u_k1151dad5();
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_42 = __f0;
r_43 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_42.f_0)) };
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
r_45 = r_44;
}
_ => {
__nm_trap();
}
}
}
r_46 = r_45;
} else {
r_46 = k_strata_kernel_dependencies_Reads_expr_98896675_u_k1151dad5();
}
x_47 = r_46;
{ let __nm_s = x_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_51 = x_13;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_48 = __f0;
x_49 = k_strata_kernel_dependencies_Reads_cell_1bac5a42_u(x_13, v_48.clone(), v_11);
x_50 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(x_49, v_48);
r_51 = x_50;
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
r_112 = r_52;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_53 = __f0;
r_112 = a0;
}
__nm_Tstrata_types_Expr::C4 => {
r_112 = a0;
}
__nm_Tstrata_types_Expr::C5 => {
r_112 = a0;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_54 = __f0;
r_112 = a0;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_55 = __f0;
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_55;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_56 = __f0;
t_57 = a0;
t_59 = 0u64;
t_60 = (v_56.len() as u64);
'l_L_61: loop {
__nm_tick("strata.kernel.dependencies.Reads.expr");
if ((((t_59) >= (t_60)) as u8)) != 0 {
break 'l_L_61;
} else {
}
t_58 = v_56[__nm_ix(t_59)].clone();
t_57 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_57, a1.clone(), a2.clone(), t_58);
t_59 = (t_59).wrapping_add(1u64);
}
r_112 = t_57;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_62 = __f0;
t_63 = a0;
t_65 = 0u64;
t_66 = (v_62.len() as u64);
'l_L_67: loop {
__nm_tick("strata.kernel.dependencies.Reads.expr");
if ((((t_65) >= (t_66)) as u8)) != 0 {
break 'l_L_67;
} else {
}
t_64 = v_62[__nm_ix(t_65)].clone();
t_63 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_63, a1.clone(), a2.clone(), t_64);
t_65 = (t_65).wrapping_add(1u64);
}
r_112 = t_63;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_68 = __f0;
v_69 = __f1;
v_70 = __f2;
t_71 = k_strata_kernel_dependencies_Reads_expr_98896675_u(a0, a1.clone(), a2.clone(), v_69);
tcp_a0 = t_71;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_70;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_72 = __f0;
v_73 = __f1;
t_74 = k_strata_kernel_dependencies_Reads_expr_98896675_u(a0, a1.clone(), a2.clone(), v_72);
tcp_a0 = t_74;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_73;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_75 = __f0;
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_75;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_76 = __f0;
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_76;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_77 = __f0;
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_77;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_78 = __f0;
v_79 = __f1;
t_80 = k_strata_kernel_dependencies_Reads_expr_98896675_u(a0, a1.clone(), a2.clone(), v_78);
tcp_a0 = t_80;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_79;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_81 = __f0;
v_82 = __f1;
t_83 = k_strata_kernel_dependencies_Reads_expr_98896675_u(a0, a1.clone(), a2.clone(), v_81);
tcp_a0 = t_83;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_82;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_84 = __f0;
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_84;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_85 = __f0;
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_85;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_86 = __f0;
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_86;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_87 = __f0;
v_88 = __f1;
v_89 = __f2;
v_90 = __f3;
t_91 = k_strata_kernel_dependencies_Reads_expr_98896675_u(a0, a1.clone(), a2.clone(), v_87);
t_92 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_91, a1.clone(), a2.clone(), v_88);
t_93 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_92, a1.clone(), a2.clone(), v_89);
tcp_a0 = t_93;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_90;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_94 = __f0;
v_95 = __f1;
v_96 = __f2;
t_97 = k_strata_kernel_dependencies_Reads_expr_98896675_u(a0, a1.clone(), a2.clone(), v_94);
t_98 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_97, a1.clone(), a2.clone(), v_95);
tcp_a0 = t_98;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_96;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_99 = __f0;
v_100 = __f1;
v_101 = __f2;
t_102 = k_strata_kernel_dependencies_Reads_expr_98896675_u(a0, a1.clone(), a2.clone(), v_100);
tcp_a0 = t_102;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_101;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_103 = __f0;
v_104 = __f1;
t_105 = k_strata_kernel_dependencies_Reads_expr_98896675_u(a0, a1.clone(), a2.clone(), v_103);
tcp_a0 = t_105;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_104;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_106 = __f0;
v_107 = __f1;
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_107;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_108 = __f0;
v_109 = __f1;
t_110 = k_strata_kernel_dependencies_Reads_expr_98896675_u(a0, a1.clone(), a2.clone(), v_108);
tcp_a0 = t_110;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_109;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_111 = __f0;
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_111;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
return r_112;
}
}

fn k_strata_kernel_dependencies_Reads_expr_98896675_u_k1151dad5__nm_init() -> Tstd_Option_e247e6e2 {
return Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}

pub fn k_strata_kernel_dependencies_Reads_expr_98896675_u_k1151dad5() -> Tstd_Option_e247e6e2 { __nm_konst(17857559178091877013u64, "k_strata_kernel_dependencies_Reads_expr_98896675_u_k1151dad5", k_strata_kernel_dependencies_Reads_expr_98896675_u_k1151dad5__nm_init) }

fn k_strata_kernel_dependencies_Reads_expr_98896675_u_k812aa1e6__nm_init() -> Arc<String> {
return Arc::new(String::from("$"));
}

pub fn k_strata_kernel_dependencies_Reads_expr_98896675_u_k812aa1e6() -> Arc<String> { __nm_konst(11990538980269734209u64, "k_strata_kernel_dependencies_Reads_expr_98896675_u_k812aa1e6", k_strata_kernel_dependencies_Reads_expr_98896675_u_k812aa1e6__nm_init) }

pub fn k_strata_kernel_dependencies_Reads_expr_98896675_u_l_23(mut a0: u32) -> u8 {
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut r_28: u8 = 0u8;
let mut r_29: u8 = 0u8;
t_24 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_24) != 0 {
r_29 = 1u8;
} else {
t_25 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_25) != 0 {
r_28 = 1u8;
} else {
t_26 = k_std_char_code_b1b749bb(a0);
t_27 = Big::S(95i64);
r_28 = __nm_beq(t_26, t_27);
}
r_29 = r_28;
}
return r_29;
}

pub fn k_strata_kernel_dependencies_Reads_field_dd2d210e_u(mut a0: Tstrata_kernel_dependencies_Reads, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_FieldId) -> Tstrata_kernel_dependencies_Reads {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_2: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_3: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_4: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_5: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_Tuple2_cmp_04ec56b6(t_0);
t_2 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_3 = (&*(t_1))(t_2);
t_4 = Tstd_Tuple2_8f02d251 { f_0: a1, f_1: a2 };
t_5 = k_std_set_insert_cf303724_u(t_3, a0.f_1, t_4);
return Tstrata_kernel_dependencies_Reads { f_0: a0.f_0, f_1: t_5, f_2: a0.f_2 };
}

pub fn k_strata_kernel_dependencies_Reads_object_41c520bc_u(mut a0: Tstrata_kernel_dependencies_Reads, mut a1: Tstrata_types_ObjectTypeId) -> Tstrata_kernel_dependencies_Reads {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_set_insert_05310601_u(t_0, a0.f_0, a1);
return Tstrata_kernel_dependencies_Reads { f_0: t_1, f_1: a0.f_1, f_2: a0.f_2 };
}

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
let mut t_3: Arc<Vec<Tstd_Tuple3_9a256b7d>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple3_9a256b7d>> = Arc::new(Vec::new());
let mut t_5: Tstd_Tuple2_b38f3760 = Tstd_Tuple2_b38f3760::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_12: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_13: Tstd_Option_4c40ffcd = Tstd_Option_4c40ffcd::__nm_zero();
let mut v_14: Tstrata_kernel_dependencies_Reads = Tstrata_kernel_dependencies_Reads::__nm_zero();
let mut t_21: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>);
let mut t_22: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_23: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_24: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_25: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_26: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_27: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_28: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_29: u8 = 0u8;
let mut t_33: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>);
let mut t_34: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_35: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_36: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_37: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_38: u8 = 0u8;
let mut t_39: u8 = 0u8;
let mut t_40: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_41: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_42: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_43: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_44: Tstd_Tuple3_9a256b7d = Tstd_Tuple3_9a256b7d::__nm_zero();
let mut r_45: Arc<Vec<Tstd_Tuple3_9a256b7d>> = Arc::new(Vec::new());
let mut r_46: Arc<Vec<Tstd_Tuple3_9a256b7d>> = Arc::new(Vec::new());
let mut x_47: Arc<Vec<Tstd_Tuple3_9a256b7d>> = Arc::new(Vec::new());
let mut t_48: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_49: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_50: Tstd_Tuple3_9a256b7d = Tstd_Tuple3_9a256b7d::__nm_zero();
let mut t_51: u64 = 0u64;
let mut t_52: u64 = 0u64;
let mut t_54: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut r_55: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut x_56: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
x_0 = a1.f_0;
x_1 = a2.f_0;
t_2 = k_std_map_entries_1e9d8282(x_0);
t_3 = k_strata_kernel_dependencies_impact_betwee_82a95028_u_k481940c8();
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
r_45 = t_4;
}
__nm_Tstd_Option_4c40ffcd::C1(__f0) => {
v_14 = __f0;
t_21 = { let __c0 = a0.f_0.clone(); (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> u8 { k_strata_kernel_dependencies_impact_betwee_82a95028_u_l_15(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>) };
t_22 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_23 = k_std_Tuple2_cmp_04ec56b6(t_22);
t_24 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_25 = (&*(t_23))(t_24);
t_26 = t_5.f_1.f_1.clone();
t_27 = k_std_set_inter_84826825_u(t_25, t_26, v_14.f_1);
t_28 = k_std_set_elements_e635f88a(t_27);
t_29 = k_std_array_any_d95f9cce_u(t_21, t_28);
t_33 = { let __c0 = a0.f_1.clone(); (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> u8 { k_strata_kernel_dependencies_impact_betwee_82a95028_u_l_30(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>) };
t_34 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_35 = t_5.f_1.f_0.clone();
t_36 = k_std_set_inter_dbadedf4_u(t_34, t_35, v_14.f_0);
t_37 = k_std_set_elements_f0e6db89(t_36);
t_38 = k_std_array_any_77ece951_u(t_33, t_37);
t_39 = ((t_29) | (t_38));
t_40 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_41 = t_5.f_1.f_2;
t_42 = k_std_set_inter_0cc153b5_u(t_40, t_41, v_14.f_2);
t_43 = k_std_set_elements_1e0e2f82(t_42);
t_44 = Tstd_Tuple3_9a256b7d { f_0: t_5.f_0, f_1: t_39, f_2: t_43 };
r_45 = { let mut __t = t_4; let __v = t_44; __nm_push("strata.kernel.dependencies.impact_between", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_46 = r_45;
} else {
r_46 = t_4;
}
t_4 = r_46;
t_6 = (t_6).wrapping_add(1u64);
}
x_47 = t_4;
t_48 = k_std_set_empty_d71be67b();
t_49 = t_48;
t_51 = 0u64;
t_52 = (x_47.len() as u64);
'l_L_53: loop {
__nm_tick("strata.kernel.dependencies.impact_between");
if ((((t_51) >= (t_52)) as u8)) != 0 {
break 'l_L_53;
} else {
}
t_50 = x_47[__nm_ix(t_51)].clone();
if (t_50.f_1) != 0 {
t_54 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
r_55 = k_std_set_insert_a9d5ad60_u(t_54, t_49, t_50.f_0);
} else {
r_55 = t_49;
}
t_49 = r_55;
t_51 = (t_51).wrapping_add(1u64);
}
x_56 = t_49;
return k_strata_kernel_dependencies_impact_betwee_bfa09acc_u(x_47, a0.f_2, x_56);
}

fn k_strata_kernel_dependencies_impact_betwee_82a95028_u_k481940c8__nm_init() -> Arc<Vec<Tstd_Tuple3_9a256b7d>> {
return Arc::new(Vec::<Tstd_Tuple3_9a256b7d>::new());
}

pub fn k_strata_kernel_dependencies_impact_betwee_82a95028_u_k481940c8() -> Arc<Vec<Tstd_Tuple3_9a256b7d>> { __nm_konst(5476429824163942084u64, "k_strata_kernel_dependencies_impact_betwee_82a95028_u_k481940c8", k_strata_kernel_dependencies_impact_betwee_82a95028_u_k481940c8__nm_init) }

pub fn k_strata_kernel_dependencies_impact_betwee_82a95028_u_l_15(mut cp_20: Tstd_Set_bdc8c710, mut a0: Tstd_Tuple2_8f02d251) -> u8 {
let mut t_16: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_17: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_18: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_19: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
t_16 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_17 = k_std_Tuple2_cmp_04ec56b6(t_16);
t_18 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_19 = (&*(t_17))(t_18);
return k_std_set_has_fc4c0a4e_u(t_19, cp_20, a0);
}

pub fn k_strata_kernel_dependencies_impact_betwee_82a95028_u_l_30(mut cp_32: Tstd_Set_ea0251ef, mut a0: Tstrata_types_ObjectTypeId) -> u8 {
let mut t_31: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
t_31 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
return k_std_set_has_8a7a6b7d_u(t_31, cp_32, a0);
}

pub fn k_strata_kernel_dependencies_impact_betwee_bfa09acc_u(mut a0: Arc<Vec<Tstd_Tuple3_9a256b7d>>, mut a1: Tstd_Set_af8caed9, mut a2: Tstd_Set_af8caed9) -> Tstd_Set_af8caed9 {
let mut t_0: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_1: Tstd_Tuple3_9a256b7d = Tstd_Tuple3_9a256b7d::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut t_5: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_6: u8 = 0u8;
let mut t_14: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>);
let mut t_15: u8 = 0u8;
let mut t_16: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut r_17: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut r_18: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut x_19: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: u8 = 0u8;
let mut r_23: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut tcp_a0: Arc<Vec<Tstd_Tuple3_9a256b7d>> = Arc::new(Vec::new());
let mut tcp_a1: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut tcp_a2: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.dependencies.impact_between/loop0");
t_0 = a2.clone();
t_2 = 0u64;
t_3 = (a0.len() as u64);
'l_L_4: loop {
__nm_tick("strata.kernel.dependencies.impact_between/loop0");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a0[__nm_ix(t_2)].clone();
t_5 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_6 = k_std_set_has_e18df56a_u(t_5, t_0.clone(), t_1.f_0.clone());
if (t_6) != 0 {
r_18 = t_0;
} else {
t_14 = { let __c0 = t_0.clone(); let __c1 = a1.clone(); (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> u8 { k_strata_kernel_dependencies_impact_betwee_bfa09acc_u_l_7(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>) };
t_15 = k_std_array_any_5533c468_u(t_14, t_1.f_2);
if (t_15) != 0 {
t_16 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
r_17 = k_std_set_insert_a9d5ad60_u(t_16, t_0, t_1.f_0);
} else {
r_17 = t_0;
}
r_18 = r_17;
}
t_0 = r_18;
t_2 = (t_2).wrapping_add(1u64);
}
x_19 = t_0;
t_20 = k_std_set_size_103f45ab(a2);
t_21 = k_std_set_size_103f45ab(x_19.clone());
t_22 = __nm_blt(t_20, t_21);
if (t_22) != 0 {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = x_19;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
} else {
r_23 = x_19;
}
return r_23;
}
}

pub fn k_strata_kernel_dependencies_impact_betwee_bfa09acc_u_l_7(mut cp_9: Tstd_Set_af8caed9, mut cp_12: Tstd_Set_af8caed9, mut a0: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_8: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_10: u8 = 0u8;
let mut t_11: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_13: u8 = 0u8;
t_8 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_10 = k_std_set_has_e18df56a_u(t_8, cp_9, a0.clone());
t_11 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_13 = k_std_set_has_e18df56a_u(t_11, cp_12, a0);
return ((t_10) | (t_13));
}

pub fn k_strata_kernel_dependencies_impact_d8f7b008_u(mut a0: Tstrata_types_SchemaChange, mut a1: Tstrata_types_TenantSchema) -> Tstd_Set_af8caed9 {
let mut x_0: Tstrata_kernel_dependencies_DependencyGraph = Tstrata_kernel_dependencies_DependencyGraph::__nm_zero();
let mut t_1: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
x_0 = k_strata_kernel_dependencies_DependencyGra_2f45dfad(a1.clone());
t_1 = k_strata_kernel_dependencies_footprint_f71459f1_u(a0, a1);
return k_strata_kernel_dependencies_impact_betwee_82a95028_u(t_1, x_0.clone(), x_0.clone());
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

pub fn k_strata_kernel_ledger_same_limit_6a2fc594_u(mut a0: Tstrata_types_LedgerLimit, mut a1: Tstrata_types_LedgerUnit, mut a2: Tstd_Option_fa0a2375, mut a3: Arc<String>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8>> = (Arc::new(|_p0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8>>);
let mut t_2: u8 = 0u8;
let mut v_3: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut r_4: u8 = 0u8;
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
t_0 = k_strata_types_LedgerUnit_eq_f08e7539_u(a0.f_0, a1);
t_1 = { (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8> { k_strata_types_LedgerOwner_eq_b29c5b6e(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8>>) };
t_2 = k_std_Option_eq_d797406e_u(t_1, a0.f_1, a2.clone());
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_4 = 1u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_3 = __f0;
r_4 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_5 = k_strata_kernel_ledger_scope_text_dc8db58d(a0.f_6);
t_6 = __nm_seq(&*{t_5}, &*{a3});
t_7 = ((r_4) | (t_6));
t_8 = ((t_2) & (t_7));
return ((t_0) & (t_8));
}

pub fn k_strata_kernel_ledger_scope_text_dc8db58d(mut a0: Tstd_Option_19a690c6) -> Arc<String> {
let mut v_0: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_1: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_19a690c6::C0 => {
r_1 = k_strata_kernel_ledger_scope_text_dc8db58d_k2978d2f3();
}
__nm_Tstd_Option_19a690c6::C1(__f0) => {
v_0 = __f0;
r_1 = v_0.f_0;
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_ledger_scope_text_dc8db58d_k2978d2f3__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_ledger_scope_text_dc8db58d_k2978d2f3() -> Arc<String> { __nm_konst(5805321802052988745u64, "k_strata_kernel_ledger_scope_text_dc8db58d_k2978d2f3", k_strata_kernel_ledger_scope_text_dc8db58d_k2978d2f3__nm_init) }

pub fn k_strata_kernel_ledger_scope_value_6b18bec3(mut a0: Arc<String>) -> Tstrata_types_LedgerScope {
return Tstrata_types_LedgerScope { f_0: a0 };
}

pub fn k_strata_kernel_object_meta_object_e137fa90_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId) -> Tstrata_types_Result_e536e12a {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut v_4: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut r_5: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_72d7be2b_u(t_0, a0.f_1, a1.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_2 = k_strata_kernel_object_meta_object_e137fa90_u_kc717b55e();
t_3 = __nm_cat(t_2, &*{a1.f_0});
r_5 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_3)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_4 = __f0;
r_5 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C0(v_4)) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_kernel_object_meta_object_e137fa90_u_kc717b55e__nm_init() -> Arc<String> {
return Arc::new(String::from("no object type "));
}

pub fn k_strata_kernel_object_meta_object_e137fa90_u_kc717b55e() -> Arc<String> { __nm_konst(7833793001710232779u64, "k_strata_kernel_object_meta_object_e137fa90_u_kc717b55e", k_strata_kernel_object_meta_object_e137fa90_u_kc717b55e__nm_init) }

pub fn k_strata_kernel_object_meta_object_put_948b4a5b_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_ObjectTypeDef) -> Tstrata_types_TenantSchema {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_map_insert_45005843_u(t_0, a0.f_1, a1, a2);
return Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: t_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
}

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

pub fn k_strata_kernel_schema_TenantSchema_set_ro_2ac51eba_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_RoleId, mut a2: Arc<Vec<Tstrata_types_Permission>>) -> Tstrata_types_TenantSchema {
let mut v_0: Tstd_Map_31574068 = Tstd_Map_31574068::__nm_zero();
let mut r_1: Tstd_Map_31574068 = Tstd_Map_31574068::__nm_zero();
let mut x_2: Tstd_Map_31574068 = Tstd_Map_31574068::__nm_zero();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_7: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut r_8: Tstd_Map_31574068 = Tstd_Map_31574068::__nm_zero();
let mut x_9: Tstd_Map_31574068 = Tstd_Map_31574068::__nm_zero();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: u8 = 0u8;
let mut r_13: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut x_14: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
{ let __nm_s = a0.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d6ed177d::C0 => {
r_1 = k_std_map_empty_91e5b045();
}
__nm_Tstd_Option_d6ed177d::C1(__f0) => {
v_0 = __f0;
r_1 = v_0;
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
t_3 = __nm_bofu((((a2.len() as u64)) as u128));
t_4 = Big::S(0i64);
t_5 = __nm_beq(t_3, t_4);
if (t_5) != 0 {
t_6 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
r_8 = k_std_map_remove_d64c36e7_u(t_6, x_2, a1);
} else {
t_7 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
r_8 = k_std_map_insert_3e5051a7_u(t_7, x_2, a1, a2);
}
x_9 = r_8;
t_10 = k_std_map_size_b371c417(x_9.clone());
t_11 = Big::S(0i64);
t_12 = __nm_beq(t_10, t_11);
if (t_12) != 0 {
r_13 = k_strata_kernel_schema_TenantSchema_set_ro_2ac51eba_u_kcb067b75();
} else {
r_13 = Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C1(x_9)) };
}
x_14 = r_13;
return Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: x_14, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
}

fn k_strata_kernel_schema_TenantSchema_set_ro_2ac51eba_u_kcb067b75__nm_init() -> Tstd_Option_d6ed177d {
return Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) };
}

pub fn k_strata_kernel_schema_TenantSchema_set_ro_2ac51eba_u_kcb067b75() -> Tstd_Option_d6ed177d { __nm_konst(11425166249316679216u64, "k_strata_kernel_schema_TenantSchema_set_ro_2ac51eba_u_kcb067b75", k_strata_kernel_schema_TenantSchema_set_ro_2ac51eba_u_kcb067b75__nm_init) }

fn k_strata_kernel_settings_apply_define_dee309ea_u_kcdef628e__nm_init() -> Arc<String> {
return Arc::new(String::from("define setting "));
}

pub fn k_strata_kernel_settings_apply_define_dee309ea_u_kcdef628e() -> Arc<String> { __nm_konst(13006533473630838524u64, "k_strata_kernel_settings_apply_define_dee309ea_u_kcdef628e", k_strata_kernel_settings_apply_define_dee309ea_u_kcdef628e__nm_init) }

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

fn k_strata_kernel_transition_apply_change_fec3a354_u_k079bc81b__nm_init() -> Arc<String> {
return Arc::new(String::from("retype field "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k079bc81b() -> Arc<String> { __nm_konst(15778955837556273001u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k079bc81b", k_strata_kernel_transition_apply_change_fec3a354_u_k079bc81b__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k09285e52__nm_init() -> Tstd_Option_83b42bd5 {
return Tstd_Option_83b42bd5 { v: Arc::new(__nm_Tstd_Option_83b42bd5::C0) };
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k09285e52() -> Tstd_Option_83b42bd5 { __nm_konst(14045425572398237958u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k09285e52", k_strata_kernel_transition_apply_change_fec3a354_u_k09285e52__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k0a651fc5__nm_init() -> Arc<String> {
return Arc::new(String::from("remove query "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k0a651fc5() -> Arc<String> { __nm_konst(13667437537485261476u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k0a651fc5", k_strata_kernel_transition_apply_change_fec3a354_u_k0a651fc5__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k172f885a__nm_init() -> Arc<String> {
return Arc::new(String::from(" to "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k172f885a() -> Arc<String> { __nm_konst(8027442896364284463u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k172f885a", k_strata_kernel_transition_apply_change_fec3a354_u_k172f885a__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k1960cb11__nm_init() -> Arc<String> {
return Arc::new(String::from("no trigger "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k1960cb11() -> Arc<String> { __nm_konst(10587383246155501047u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k1960cb11", k_strata_kernel_transition_apply_change_fec3a354_u_k1960cb11__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k19689f41__nm_init() -> Arc<String> {
return Arc::new(String::from(" along "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k19689f41() -> Arc<String> { __nm_konst(5582334576177042874u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k19689f41", k_strata_kernel_transition_apply_change_fec3a354_u_k19689f41__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k1998519f__nm_init() -> Tstd_Option_eb5e3c8e {
return Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) };
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k1998519f() -> Tstd_Option_eb5e3c8e { __nm_konst(7786168966237674590u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k1998519f", k_strata_kernel_transition_apply_change_fec3a354_u_k1998519f__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k19c9f4e3__nm_init() -> Tstd_Option_ebc7eed1 {
return Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) };
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k19c9f4e3() -> Tstd_Option_ebc7eed1 { __nm_konst(4333390233001936894u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k19c9f4e3", k_strata_kernel_transition_apply_change_fec3a354_u_k19c9f4e3__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k1a0fddae__nm_init() -> Arc<String> {
return Arc::new(String::from("define workflow "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k1a0fddae() -> Arc<String> { __nm_konst(5223780544236245199u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k1a0fddae", k_strata_kernel_transition_apply_change_fec3a354_u_k1a0fddae__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k21e123a7__nm_init() -> Arc<String> {
return Arc::new(String::from("define role "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k21e123a7() -> Arc<String> { __nm_konst(11919563675738659760u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k21e123a7", k_strata_kernel_transition_apply_change_fec3a354_u_k21e123a7__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k23f48499__nm_init() -> Arc<String> {
return Arc::new(String::from("no policy "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k23f48499() -> Arc<String> { __nm_konst(11434159985296018454u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k23f48499", k_strata_kernel_transition_apply_change_fec3a354_u_k23f48499__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k27271835__nm_init() -> Arc<String> {
return Arc::new(String::from("no workflow "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k27271835() -> Arc<String> { __nm_konst(16179385483922022084u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k27271835", k_strata_kernel_transition_apply_change_fec3a354_u_k27271835__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k31dbc251__nm_init() -> Arc<String> {
return Arc::new(String::from("no automation "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k31dbc251() -> Arc<String> { __nm_konst(479200518912614476u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k31dbc251", k_strata_kernel_transition_apply_change_fec3a354_u_k31dbc251__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k3fafd70c__nm_init() -> Arc<String> {
return Arc::new(String::from("no constraint "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k3fafd70c() -> Arc<String> { __nm_konst(381972559151786894u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k3fafd70c", k_strata_kernel_transition_apply_change_fec3a354_u_k3fafd70c__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k46316b2b__nm_init() -> Tstd_Option_256324a5 {
return Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) };
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k46316b2b() -> Tstd_Option_256324a5 { __nm_konst(17629010377015631295u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k46316b2b", k_strata_kernel_transition_apply_change_fec3a354_u_k46316b2b__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k4b916586__nm_init() -> Tstd_Option_28e54c83 {
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k4b916586() -> Tstd_Option_28e54c83 { __nm_konst(15818242326690128474u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k4b916586", k_strata_kernel_transition_apply_change_fec3a354_u_k4b916586__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k4d211043__nm_init() -> Arc<String> {
return Arc::new(String::from("no view "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k4d211043() -> Arc<String> { __nm_konst(892697081214007610u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k4d211043", k_strata_kernel_transition_apply_change_fec3a354_u_k4d211043__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k4e4fe4a5__nm_init() -> Arc<Vec<Tstrata_types_TriggerDef>> {
return Arc::new(Vec::<Tstrata_types_TriggerDef>::new());
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k4e4fe4a5() -> Arc<Vec<Tstrata_types_TriggerDef>> { __nm_konst(15931117827495146145u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k4e4fe4a5", k_strata_kernel_transition_apply_change_fec3a354_u_k4e4fe4a5__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k555bae5a__nm_init() -> Arc<String> {
return Arc::new(String::from("no query "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k555bae5a() -> Arc<String> { __nm_konst(15786952680046729740u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k555bae5a", k_strata_kernel_transition_apply_change_fec3a354_u_k555bae5a__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k58d6aa9e__nm_init() -> Arc<String> {
return Arc::new(String::from("remove workflow "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k58d6aa9e() -> Arc<String> { __nm_konst(1593475495759924650u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k58d6aa9e", k_strata_kernel_transition_apply_change_fec3a354_u_k58d6aa9e__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k5a8b0308__nm_init() -> Arc<String> {
return Arc::new(String::from("no operation "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k5a8b0308() -> Arc<String> { __nm_konst(16913593054908274816u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k5a8b0308", k_strata_kernel_transition_apply_change_fec3a354_u_k5a8b0308__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k5a9f77b2__nm_init() -> Tstd_Option_113152d7 {
return Tstd_Option_113152d7 { v: Arc::new(__nm_Tstd_Option_113152d7::C0) };
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k5a9f77b2() -> Tstd_Option_113152d7 { __nm_konst(18131668753946521777u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k5a9f77b2", k_strata_kernel_transition_apply_change_fec3a354_u_k5a9f77b2__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k5d570ab3__nm_init() -> Tstd_Option_6ec737ea {
return Tstd_Option_6ec737ea { v: Arc::new(__nm_Tstd_Option_6ec737ea::C0) };
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k5d570ab3() -> Tstd_Option_6ec737ea { __nm_konst(1214320374208566217u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k5d570ab3", k_strata_kernel_transition_apply_change_fec3a354_u_k5d570ab3__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k6305a851__nm_init() -> Arc<String> {
return Arc::new(String::from("define field "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k6305a851() -> Arc<String> { __nm_konst(7328622939344371404u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k6305a851", k_strata_kernel_transition_apply_change_fec3a354_u_k6305a851__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k64c7498d__nm_init() -> Arc<String> {
return Arc::new(String::from("no field "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k64c7498d() -> Arc<String> { __nm_konst(11110879622043989248u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k64c7498d", k_strata_kernel_transition_apply_change_fec3a354_u_k64c7498d__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k663697c2__nm_init() -> Arc<String> {
return Arc::new(String::from("redefine field "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k663697c2() -> Arc<String> { __nm_konst(4806342243152185879u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k663697c2", k_strata_kernel_transition_apply_change_fec3a354_u_k663697c2__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k6f17132d__nm_init() -> Arc<String> {
return Arc::new(String::from("define relationship "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k6f17132d() -> Arc<String> { __nm_konst(2377088482518621143u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k6f17132d", k_strata_kernel_transition_apply_change_fec3a354_u_k6f17132d__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k71d78321__nm_init() -> Arc<String> {
return Arc::new(String::from("remove policy "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k71d78321() -> Arc<String> { __nm_konst(14166307551412845629u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k71d78321", k_strata_kernel_transition_apply_change_fec3a354_u_k71d78321__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k74c61092__nm_init() -> Arc<String> {
return Arc::new(String::from("remove constraint "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k74c61092() -> Arc<String> { __nm_konst(17527874079954460141u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k74c61092", k_strata_kernel_transition_apply_change_fec3a354_u_k74c61092__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k751cca09__nm_init() -> Arc<String> {
return Arc::new(String::from("automation "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k751cca09() -> Arc<String> { __nm_konst(12014277593037276018u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k751cca09", k_strata_kernel_transition_apply_change_fec3a354_u_k751cca09__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k763cd6ba__nm_init() -> Arc<String> {
return Arc::new(String::from("remove field "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k763cd6ba() -> Arc<String> { __nm_konst(7971340870278685596u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k763cd6ba", k_strata_kernel_transition_apply_change_fec3a354_u_k763cd6ba__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k7b1d74d2__nm_init() -> Arc<String> {
return Arc::new(String::from("no unique constraint "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k7b1d74d2() -> Arc<String> { __nm_konst(10387492276403562298u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k7b1d74d2", k_strata_kernel_transition_apply_change_fec3a354_u_k7b1d74d2__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k7e0511fe__nm_init() -> Arc<String> {
return Arc::new(String::from("remove trigger "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k7e0511fe() -> Arc<String> { __nm_konst(9700446965655394015u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k7e0511fe", k_strata_kernel_transition_apply_change_fec3a354_u_k7e0511fe__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k7fe1137f__nm_init() -> Arc<String> {
return Arc::new(String::from("remove view "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k7fe1137f() -> Arc<String> { __nm_konst(10563904653328250079u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k7fe1137f", k_strata_kernel_transition_apply_change_fec3a354_u_k7fe1137f__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k828022fc__nm_init() -> Tstd_Option_e79a6ca2 {
return Tstd_Option_e79a6ca2 { v: Arc::new(__nm_Tstd_Option_e79a6ca2::C0) };
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k828022fc() -> Tstd_Option_e79a6ca2 { __nm_konst(5545637308641933179u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k828022fc", k_strata_kernel_transition_apply_change_fec3a354_u_k828022fc__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k838cd2c7__nm_init() -> Arc<String> {
return Arc::new(String::from("move field "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k838cd2c7() -> Arc<String> { __nm_konst(13737336692425792752u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k838cd2c7", k_strata_kernel_transition_apply_change_fec3a354_u_k838cd2c7__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k8c41b6b5__nm_init() -> Tstd_Option_c9be13ba {
return Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C0) };
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k8c41b6b5() -> Tstd_Option_c9be13ba { __nm_konst(18277211580210233079u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k8c41b6b5", k_strata_kernel_transition_apply_change_fec3a354_u_k8c41b6b5__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k8fe50b5f__nm_init() -> Tstd_Option_e247e6e2 {
return Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k8fe50b5f() -> Tstd_Option_e247e6e2 { __nm_konst(13904454038938685408u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k8fe50b5f", k_strata_kernel_transition_apply_change_fec3a354_u_k8fe50b5f__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k910969a8__nm_init() -> Arc<String> {
return Arc::new(String::from("remove operation "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k910969a8() -> Arc<String> { __nm_konst(1605939236293033284u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k910969a8", k_strata_kernel_transition_apply_change_fec3a354_u_k910969a8__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k936fecce__nm_init() -> Arc<String> {
return Arc::new(String::from("define query "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k936fecce() -> Arc<String> { __nm_konst(2987682903684287913u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k936fecce", k_strata_kernel_transition_apply_change_fec3a354_u_k936fecce__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k97420665__nm_init() -> Tstd_Option_a1c65d1b {
return Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) };
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k97420665() -> Tstd_Option_a1c65d1b { __nm_konst(17528441217595807779u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k97420665", k_strata_kernel_transition_apply_change_fec3a354_u_k97420665__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k97e29877__nm_init() -> Arc<String> {
return Arc::new(String::from(" is named by trigger "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k97e29877() -> Arc<String> { __nm_konst(5824453464491515554u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k97e29877", k_strata_kernel_transition_apply_change_fec3a354_u_k97e29877__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k9941fdc0__nm_init() -> Arc<String> {
return Arc::new(String::from(" -> "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k9941fdc0() -> Arc<String> { __nm_konst(5891162666673507149u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k9941fdc0", k_strata_kernel_transition_apply_change_fec3a354_u_k9941fdc0__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k99d71f3e__nm_init() -> Arc<String> {
return Arc::new(String::from("define object "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k99d71f3e() -> Arc<String> { __nm_konst(10758273124091786707u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k99d71f3e", k_strata_kernel_transition_apply_change_fec3a354_u_k99d71f3e__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k9b212e16__nm_init() -> Tstd_Option_39bada3f {
return Tstd_Option_39bada3f { v: Arc::new(__nm_Tstd_Option_39bada3f::C0) };
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k9b212e16() -> Tstd_Option_39bada3f { __nm_konst(2521114704670469380u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k9b212e16", k_strata_kernel_transition_apply_change_fec3a354_u_k9b212e16__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_ka3850c42__nm_init() -> Tstd_Option_477ee66a {
return Tstd_Option_477ee66a { v: Arc::new(__nm_Tstd_Option_477ee66a::C0) };
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_ka3850c42() -> Tstd_Option_477ee66a { __nm_konst(5431513333359913188u64, "k_strata_kernel_transition_apply_change_fec3a354_u_ka3850c42", k_strata_kernel_transition_apply_change_fec3a354_u_ka3850c42__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_ka65b92a7__nm_init() -> Tstd_Option_cd1e9084 {
return Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) };
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_ka65b92a7() -> Tstd_Option_cd1e9084 { __nm_konst(14570097242986079870u64, "k_strata_kernel_transition_apply_change_fec3a354_u_ka65b92a7", k_strata_kernel_transition_apply_change_fec3a354_u_ka65b92a7__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_ka86825df__nm_init() -> Arc<String> {
return Arc::new(String::from("define unique constraint "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_ka86825df() -> Arc<String> { __nm_konst(7805033739886420464u64, "k_strata_kernel_transition_apply_change_fec3a354_u_ka86825df", k_strata_kernel_transition_apply_change_fec3a354_u_ka86825df__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_ka8d29f39__nm_init() -> Arc<String> {
return Arc::new(String::from("define trigger "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_ka8d29f39() -> Arc<String> { __nm_konst(2268631657832224186u64, "k_strata_kernel_transition_apply_change_fec3a354_u_ka8d29f39", k_strata_kernel_transition_apply_change_fec3a354_u_ka8d29f39__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_kaeac173b__nm_init() -> Arc<String> {
return Arc::new(String::from("remove automation "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_kaeac173b() -> Arc<String> { __nm_konst(12470100797293102720u64, "k_strata_kernel_transition_apply_change_fec3a354_u_kaeac173b", k_strata_kernel_transition_apply_change_fec3a354_u_kaeac173b__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_kbad1f2ba__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_kbad1f2ba() -> Arc<String> { __nm_konst(11776438797027091657u64, "k_strata_kernel_transition_apply_change_fec3a354_u_kbad1f2ba", k_strata_kernel_transition_apply_change_fec3a354_u_kbad1f2ba__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_kbb6ee87f__nm_init() -> Arc<String> {
return Arc::new(String::from("remove unique constraint "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_kbb6ee87f() -> Arc<String> { __nm_konst(17526093359999207690u64, "k_strata_kernel_transition_apply_change_fec3a354_u_kbb6ee87f", k_strata_kernel_transition_apply_change_fec3a354_u_kbb6ee87f__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_kbfaccbda__nm_init() -> Tstd_Option_d492c3dc {
return Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) };
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_kbfaccbda() -> Tstd_Option_d492c3dc { __nm_konst(1633316764224996609u64, "k_strata_kernel_transition_apply_change_fec3a354_u_kbfaccbda", k_strata_kernel_transition_apply_change_fec3a354_u_kbfaccbda__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_kc170b970__nm_init() -> Arc<String> {
return Arc::new(String::from("define constraint "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_kc170b970() -> Arc<String> { __nm_konst(17814100581283730594u64, "k_strata_kernel_transition_apply_change_fec3a354_u_kc170b970", k_strata_kernel_transition_apply_change_fec3a354_u_kc170b970__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_kc7bf9d14__nm_init() -> Arc<String> {
return Arc::new(String::from("define view "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_kc7bf9d14() -> Arc<String> { __nm_konst(15309258600926626180u64, "k_strata_kernel_transition_apply_change_fec3a354_u_kc7bf9d14", k_strata_kernel_transition_apply_change_fec3a354_u_kc7bf9d14__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_kcafd1819__nm_init() -> Arc<String> {
return Arc::new(String::from("define permissions of role "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_kcafd1819() -> Arc<String> { __nm_konst(12435059173331345329u64, "k_strata_kernel_transition_apply_change_fec3a354_u_kcafd1819", k_strata_kernel_transition_apply_change_fec3a354_u_kcafd1819__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_kcbc3ea33__nm_init() -> Arc<String> {
return Arc::new(String::from("rename field "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_kcbc3ea33() -> Arc<String> { __nm_konst(3300099457798634889u64, "k_strata_kernel_transition_apply_change_fec3a354_u_kcbc3ea33", k_strata_kernel_transition_apply_change_fec3a354_u_kcbc3ea33__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_kd7913e90__nm_init() -> Arc<String> {
return Arc::new(String::from(" is built in"));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_kd7913e90() -> Arc<String> { __nm_konst(14760510228284948904u64, "k_strata_kernel_transition_apply_change_fec3a354_u_kd7913e90", k_strata_kernel_transition_apply_change_fec3a354_u_kd7913e90__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_kd93cb4e1__nm_init() -> Arc<String> {
return Arc::new(String::from("define policy "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_kd93cb4e1() -> Arc<String> { __nm_konst(5425497517278050615u64, "k_strata_kernel_transition_apply_change_fec3a354_u_kd93cb4e1", k_strata_kernel_transition_apply_change_fec3a354_u_kd93cb4e1__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_ke19707ea__nm_init() -> Arc<String> {
return Arc::new(String::from("define operation "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_ke19707ea() -> Arc<String> { __nm_konst(12925434570626730591u64, "k_strata_kernel_transition_apply_change_fec3a354_u_ke19707ea", k_strata_kernel_transition_apply_change_fec3a354_u_ke19707ea__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_ke3343e98__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a reference"));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_ke3343e98() -> Arc<String> { __nm_konst(17971860623258720556u64, "k_strata_kernel_transition_apply_change_fec3a354_u_ke3343e98", k_strata_kernel_transition_apply_change_fec3a354_u_ke3343e98__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_ke8c80253__nm_init() -> Arc<String> {
return Arc::new(String::from("no role "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_ke8c80253() -> Arc<String> { __nm_konst(495533274371821058u64, "k_strata_kernel_transition_apply_change_fec3a354_u_ke8c80253", k_strata_kernel_transition_apply_change_fec3a354_u_ke8c80253__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_ked350e6e__nm_init() -> Arc<String> {
return Arc::new(String::from("define automation "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_ked350e6e() -> Arc<String> { __nm_konst(16082565340973161094u64, "k_strata_kernel_transition_apply_change_fec3a354_u_ked350e6e", k_strata_kernel_transition_apply_change_fec3a354_u_ked350e6e__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_kf5cf04d5__nm_init() -> Tstd_Option_e67dac91 {
return Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_kf5cf04d5() -> Tstd_Option_e67dac91 { __nm_konst(786855182427439440u64, "k_strata_kernel_transition_apply_change_fec3a354_u_kf5cf04d5", k_strata_kernel_transition_apply_change_fec3a354_u_kf5cf04d5__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_kfb4cd3b8__nm_init() -> Tstd_Option_3723395b {
return Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) };
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_kfb4cd3b8() -> Tstd_Option_3723395b { __nm_konst(16140525329008134576u64, "k_strata_kernel_transition_apply_change_fec3a354_u_kfb4cd3b8", k_strata_kernel_transition_apply_change_fec3a354_u_kfb4cd3b8__nm_init) }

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

