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
pub enum __nm_Tstd_Option_af2ab5ca {
C0,
C1(Tstrata_kernel_rules_Lookup),
}
#[derive(Clone)]
pub struct Tstd_Option_af2ab5ca { pub v: Arc<__nm_Tstd_Option_af2ab5ca> }

impl Tstd_Option_af2ab5ca {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_be7687be {
C0,
C1(Tstrata_kernel_expr_Row),
}
#[derive(Clone)]
pub struct Tstd_Option_be7687be { pub v: Arc<__nm_Tstd_Option_be7687be> }

impl Tstd_Option_be7687be {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C0) } }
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
pub struct Tstd_Set_af8caed9 {
pub f_0: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>,
}

impl Tstd_Set_af8caed9 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Set_af8caed9 { f_0: Arc::new(Vec::new()) } }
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
pub enum __nm_Tstrata_kernel_dependencies_DependentId {
C0(Tstrata_types_QueryId),
C1(Tstrata_types_PolicyId),
C2(Tstrata_types_WorkflowId),
C3(Tstrata_types_TriggerId),
C4(Tstrata_types_WorkflowId),
C5(Tstrata_types_ViewId),
C6(Tstrata_types_ObjectTypeId, Tstrata_types_ConstraintId),
C7(Tstrata_types_ObjectTypeId, Tstrata_types_ConstraintId),
C8(Tstrata_types_ObjectTypeId, Tstrata_types_FieldId),
C9(Tstrata_types_ObjectTypeId, Tstrata_types_FieldId),
C10(Tstrata_types_ObjectTypeId, Tstrata_types_FieldId),
C11(Tstrata_types_ObjectTypeId),
}
#[derive(Clone)]
pub struct Tstrata_kernel_dependencies_DependentId { pub v: Arc<__nm_Tstrata_kernel_dependencies_DependentId> }

impl Tstrata_kernel_dependencies_DependentId {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(Tstrata_types_QueryId { f_0: Arc::new(String::new()) })) } }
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
pub struct Tstrata_kernel_expr_Env {
pub f_0: Tstd_Option_f8e46209,
pub f_1: Tstd_Option_f8e46209,
pub f_2: Tstd_Option_f8e46209,
pub f_3: Tstd_Map_7ba94ddd,
pub f_4: Tstrata_types_Timestamp,
pub f_5: Tstrata_types_Principal,
pub f_6: Tstd_Set_a4e5261e,
pub f_7: Tstd_Option_af2ab5ca,
}

impl Tstrata_kernel_expr_Env {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_expr_Env { f_0: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_1: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_2: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_3: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_6: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_expr_Row {
pub f_0: Tstrata_types_Record,
}

impl Tstrata_kernel_expr_Row {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_expr_Row { f_0: Tstrata_types_Record { f_0: Tstrata_types_RecordId { f_0: 0u64 }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_2: 0u64, f_3: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Timestamp { f_0: 0i64 }, f_6: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_expr_Scopes {
pub f_0: Tstrata_kernel_expr_Env,
pub f_1: Tstd_Option_be7687be,
pub f_2: Tstd_Option_be7687be,
pub f_3: Tstd_Option_be7687be,
}

impl Tstrata_kernel_expr_Scopes {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_expr_Scopes { f_0: Tstrata_kernel_expr_Env { f_0: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_1: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_2: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_3: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_6: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) } }, f_1: Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C0) }, f_2: Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C0) }, f_3: Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C0) } } }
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
pub struct Tstrata_kernel_rules_Subject {
pub f_0: Tstd_Option_f8e46209,
pub f_1: Tstd_Option_f8e46209,
}

impl Tstrata_kernel_rules_Subject {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_rules_Subject { f_0: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_1: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) } } }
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

pub fn k_std_set_elements_1e0e2f82(mut a0: Tstd_Set_af8caed9) -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> {
return a0.f_0;
}

pub fn k_std_set_size_103f45ab(mut a0: Tstd_Set_af8caed9) -> Big {
let mut t_0: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
t_0 = k_std_set_elements_1e0e2f82(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_strata_kernel_agents_ADMIN_CAPABILITIES_5e73627d(mut a0: u8) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_15: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_agents_ADMIN_CAPABILITIES_5e73627d_k3af8f4f4();
t_1 = k_strata_kernel_holds_HOLDS_DEFINE_1028fd36(0u8);
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.agents.ADMIN_CAPABILITIES", &mut __t, __v); __t };
t_3 = k_strata_kernel_settings_SETTING_DEFINE_338b7429(0u8);
t_4 = { let mut __t = t_2; let __v = t_3; __nm_push("strata.kernel.agents.ADMIN_CAPABILITIES", &mut __t, __v); __t };
t_5 = k_strata_kernel_products_BUNDLE_INSTALL_83de7545(0u8);
t_6 = { let mut __t = t_4; let __v = t_5; __nm_push("strata.kernel.agents.ADMIN_CAPABILITIES", &mut __t, __v); __t };
t_7 = k_strata_kernel_definitions_AUTOMATIONS_DE_8d954601(0u8);
t_8 = { let mut __t = t_6; let __v = t_7; __nm_push("strata.kernel.agents.ADMIN_CAPABILITIES", &mut __t, __v); __t };
t_9 = k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8(0u8);
t_10 = { let mut __t = t_8; let __v = t_9; __nm_push("strata.kernel.agents.ADMIN_CAPABILITIES", &mut __t, __v); __t };
t_11 = k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c(0u8);
t_12 = { let mut __t = t_10; let __v = t_11; __nm_push("strata.kernel.agents.ADMIN_CAPABILITIES", &mut __t, __v); __t };
t_13 = k_strata_kernel_approvals_WORKFLOW_APPROVE_20350363(0u8);
t_14 = { let mut __t = t_12; let __v = t_13; __nm_push("strata.kernel.agents.ADMIN_CAPABILITIES", &mut __t, __v); __t };
t_15 = k_strata_kernel_agents_AGENT_APPROVE_16b40a8b(0u8);
return { let mut __t = t_14; let __v = t_15; __nm_push("strata.kernel.agents.ADMIN_CAPABILITIES", &mut __t, __v); __t };
}

fn k_strata_kernel_agents_ADMIN_CAPABILITIES_5e73627d_k3af8f4f4__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_agents_ADMIN_CAPABILITIES_5e73627d_k3af8f4f4() -> Arc<Vec<Arc<String>>> { __nm_konst(6027451208701783645u64, "k_strata_kernel_agents_ADMIN_CAPABILITIES_5e73627d_k3af8f4f4", k_strata_kernel_agents_ADMIN_CAPABILITIES_5e73627d_k3af8f4f4__nm_init) }

pub fn k_strata_kernel_agents_AGENT_APPROVE_16b40a8b(mut a0: u8) -> Arc<String> {
return k_strata_kernel_agents_AGENT_APPROVE_16b40a8b_kd59079d7();
}

fn k_strata_kernel_agents_AGENT_APPROVE_16b40a8b_kd59079d7__nm_init() -> Arc<String> {
return Arc::new(String::from("agent-approve"));
}

pub fn k_strata_kernel_agents_AGENT_APPROVE_16b40a8b_kd59079d7() -> Arc<String> { __nm_konst(14377487970727300898u64, "k_strata_kernel_agents_AGENT_APPROVE_16b40a8b_kd59079d7", k_strata_kernel_agents_AGENT_APPROVE_16b40a8b_kd59079d7__nm_init) }

pub fn k_strata_kernel_agents_AGENT_PREFIX_3d92b43c(mut a0: u8) -> Arc<String> {
return k_strata_kernel_agents_AGENT_PREFIX_3d92b43c_k9b6f8455();
}

fn k_strata_kernel_agents_AGENT_PREFIX_3d92b43c_k9b6f8455__nm_init() -> Arc<String> {
return Arc::new(String::from("agent:"));
}

pub fn k_strata_kernel_agents_AGENT_PREFIX_3d92b43c_k9b6f8455() -> Arc<String> { __nm_konst(10430985045002641959u64, "k_strata_kernel_agents_AGENT_PREFIX_3d92b43c_k9b6f8455", k_strata_kernel_agents_AGENT_PREFIX_3d92b43c_k9b6f8455__nm_init) }

pub fn k_strata_kernel_agents_admin_powers_9aa32daf_u(mut a0: Tstd_Map_b4c7e4e8, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_PrincipalId) -> Tstd_Set_284063f7 {
let mut x_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_3: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_4: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_7: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut r_9: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_10: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_11: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_15: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_16: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_17: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: u64 = 0u64;
let mut t_20: u64 = 0u64;
let mut t_24: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_25: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_26: u8 = 0u8;
let mut t_27: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut r_30: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_31: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_32: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_33: u64 = 0u64;
let mut t_34: u64 = 0u64;
let mut t_36: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_37: u8 = 0u8;
let mut t_38: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_39: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_40: u8 = 0u8;
let mut t_41: u8 = 0u8;
let mut v_42: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_43: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_46: Arc<String> = Arc::new(String::new());
let mut v_47: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_48: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_49: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
x_0 = k_strata_kernel_agents_roles_held_72ca4d00_u(a0, a1.clone(), a2);
t_1 = k_std_map_values_8f64977d(a1.f_6.clone());
t_2 = k_std_set_elements_7ed4fff1(x_0.clone());
t_3 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_4 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_5 = k_std_set_has_4580e789_u(t_3, x_0.clone(), t_4);
if (t_5) != 0 {
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_7 = k_std_set_empty_f00da84b();
t_8 = k_strata_kernel_agents_admin_powers_9aa32daf_u_k8d892fe1();
r_9 = k_std_set_insert_9d1a40e7_u(t_6, t_7, t_8);
} else {
r_9 = k_std_set_empty_f00da84b();
}
t_10 = r_9;
t_12 = 0u64;
t_13 = (t_2.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.agents.admin_powers");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_2[__nm_ix(t_12)].clone();
t_15 = k_strata_kernel_rules_role_capabilities_72752e36_u(a1.clone(), t_11);
t_16 = k_std_set_elements_d9bfcab4(t_15);
t_17 = t_10;
t_19 = 0u64;
t_20 = (t_16.len() as u64);
'l_L_21: loop {
__nm_tick("strata.kernel.agents.admin_powers");
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
t_18 = t_16[__nm_ix(t_19)].clone();
t_24 = { let __c0 = t_18.clone(); (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_agents_admin_powers_9aa32daf_u_l_22(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_25 = k_strata_kernel_agents_ADMIN_CAPABILITIES_5e73627d(0u8);
t_26 = k_std_array_any_2cbde623_u(t_24, t_25);
if (t_26) != 0 {
t_27 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_28 = k_strata_kernel_agents_admin_powers_9aa32daf_u_k0f1bff1b();
t_29 = __nm_cat(t_28, &*{t_18});
r_30 = k_std_set_insert_9d1a40e7_u(t_27, t_17, t_29);
} else {
r_30 = t_17;
}
t_17 = r_30;
t_19 = (t_19).wrapping_add(1u64);
}
t_10 = t_17;
t_12 = (t_12).wrapping_add(1u64);
}
t_31 = t_10;
t_33 = 0u64;
t_34 = (t_1.len() as u64);
'l_L_35: loop {
__nm_tick("strata.kernel.agents.admin_powers");
if ((((t_33) >= (t_34)) as u8)) != 0 {
break 'l_L_35;
} else {
}
t_32 = t_1[__nm_ix(t_33)].clone();
t_36 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_37 = k_std_set_has_4580e789_u(t_36, x_0.clone(), t_32.f_1);
t_38 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_39 = k_strata_kernel_agents_admin_powers_9aa32daf_u_k713f25f5();
t_40 = k_std_set_has_996aac9e_u(t_38, t_32.f_3, t_39);
t_41 = ((t_37) & (t_40));
if (t_41) != 0 {
{ let __nm_s = t_32.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_42 = __f0;
r_48 = t_31;
}
__nm_Tstrata_types_Resource::C1 => {
r_48 = t_31;
}
__nm_Tstrata_types_Resource::C2 => {
t_43 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_44 = k_strata_kernel_agents_admin_powers_9aa32daf_u_k9dc6733e();
r_48 = k_std_set_insert_9d1a40e7_u(t_43, t_31, t_44);
}
__nm_Tstrata_types_Resource::C3 => {
t_45 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_46 = k_strata_kernel_agents_admin_powers_9aa32daf_u_k6992cd98();
r_48 = k_std_set_insert_9d1a40e7_u(t_45, t_31, t_46);
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_47 = __f0;
r_48 = t_31;
}
_ => {
__nm_trap();
}
}
}
r_49 = r_48;
} else {
r_49 = t_31;
}
t_31 = r_49;
t_33 = (t_33).wrapping_add(1u64);
}
return t_31;
}

fn k_strata_kernel_agents_admin_powers_9aa32daf_u_k0f1bff1b__nm_init() -> Arc<String> {
return Arc::new(String::from("capability "));
}

pub fn k_strata_kernel_agents_admin_powers_9aa32daf_u_k0f1bff1b() -> Arc<String> { __nm_konst(10393615774847714526u64, "k_strata_kernel_agents_admin_powers_9aa32daf_u_k0f1bff1b", k_strata_kernel_agents_admin_powers_9aa32daf_u_k0f1bff1b__nm_init) }

fn k_strata_kernel_agents_admin_powers_9aa32daf_u_k6992cd98__nm_init() -> Arc<String> {
return Arc::new(String::from("manage members"));
}

pub fn k_strata_kernel_agents_admin_powers_9aa32daf_u_k6992cd98() -> Arc<String> { __nm_konst(2425940670241885892u64, "k_strata_kernel_agents_admin_powers_9aa32daf_u_k6992cd98", k_strata_kernel_agents_admin_powers_9aa32daf_u_k6992cd98__nm_init) }

fn k_strata_kernel_agents_admin_powers_9aa32daf_u_k713f25f5__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C4) };
}

pub fn k_strata_kernel_agents_admin_powers_9aa32daf_u_k713f25f5() -> Tstrata_types_Action { __nm_konst(9778014194588104905u64, "k_strata_kernel_agents_admin_powers_9aa32daf_u_k713f25f5", k_strata_kernel_agents_admin_powers_9aa32daf_u_k713f25f5__nm_init) }

fn k_strata_kernel_agents_admin_powers_9aa32daf_u_k8d892fe1__nm_init() -> Arc<String> {
return Arc::new(String::from("the owner role"));
}

pub fn k_strata_kernel_agents_admin_powers_9aa32daf_u_k8d892fe1() -> Arc<String> { __nm_konst(6974745352344074507u64, "k_strata_kernel_agents_admin_powers_9aa32daf_u_k8d892fe1", k_strata_kernel_agents_admin_powers_9aa32daf_u_k8d892fe1__nm_init) }

fn k_strata_kernel_agents_admin_powers_9aa32daf_u_k9dc6733e__nm_init() -> Arc<String> {
return Arc::new(String::from("manage the schema"));
}

pub fn k_strata_kernel_agents_admin_powers_9aa32daf_u_k9dc6733e() -> Arc<String> { __nm_konst(4001595606990266993u64, "k_strata_kernel_agents_admin_powers_9aa32daf_u_k9dc6733e", k_strata_kernel_agents_admin_powers_9aa32daf_u_k9dc6733e__nm_init) }

pub fn k_strata_kernel_agents_admin_powers_9aa32daf_u_l_22(mut cp_23: Arc<String>, mut a0: Arc<String>) -> u8 {
return __nm_seq(&*{a0}, &*{cp_23});
}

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

pub fn k_strata_kernel_agents_may_invoke_d72525f1_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_TenantOperationDef) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_4: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_5: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_6: Big = Big::default();
let mut t_7: u8 = 0u8;
t_0 = a2.f_3.f_0.clone();
t_1 = Big::S(0i64);
t_2 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_3 = a2.f_3.f_1;
t_4 = k_strata_kernel_rules_roles_of_b70b3808_u(a0, a1);
t_5 = k_std_set_inter_a80d9909_u(t_2, t_3, t_4);
t_6 = k_std_set_size_906a4d9b(t_5);
t_7 = __nm_blt(t_1, t_6);
return ((t_0) | (t_7));
}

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

pub fn k_strata_kernel_agents_roles_held_72ca4d00_u(mut a0: Tstd_Map_b4c7e4e8, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_PrincipalId) -> Tstd_Set_a4e5261e {
let mut x_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_2: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_3: Tstrata_types_ScopedRole = Tstrata_types_ScopedRole::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
x_0 = k_strata_kernel_rules_assigned_roles_a8e09eeb_u(a0, a1.clone(), a2.clone());
t_1 = k_strata_kernel_scoped_of_8d431571_u(a1, a2);
t_2 = x_0;
t_4 = 0u64;
t_5 = (t_1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.agents.roles_held");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_1[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_2 = k_std_set_insert_d807bca6_u(t_7, t_2, t_3.f_1);
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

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

pub fn k_strata_kernel_definitions_AUTOMATIONS_DE_8d954601(mut a0: u8) -> Arc<String> {
return k_strata_kernel_definitions_AUTOMATIONS_DE_8d954601_k3c8c8b7a();
}

fn k_strata_kernel_definitions_AUTOMATIONS_DE_8d954601_k3c8c8b7a__nm_init() -> Arc<String> {
return Arc::new(String::from("automations-define"));
}

pub fn k_strata_kernel_definitions_AUTOMATIONS_DE_8d954601_k3c8c8b7a() -> Arc<String> { __nm_konst(16981122184715316551u64, "k_strata_kernel_definitions_AUTOMATIONS_DE_8d954601_k3c8c8b7a", k_strata_kernel_definitions_AUTOMATIONS_DE_8d954601_k3c8c8b7a__nm_init) }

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

pub fn k_strata_kernel_evolution_PinBook_is_pinne_251ff849_u(mut a0: Tstrata_kernel_evolution_PinBook, mut a1: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
t_0 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
return k_std_map_has_0415908f_u(t_0, a0.f_1, a1);
}

pub fn k_strata_kernel_expr_Row_as_record_9b9f3838(mut a0: Tstrata_kernel_expr_Row) -> Tstrata_kernel_model_core_tenant_rule_language_Record {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Value> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Value { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Value>);
let mut t_1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_fb6d630f> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Result_fb6d630f { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_fb6d630f>);
t_0 = k_strata_kernel_expr_Row_system_attribute_fa5c2375(a0.clone());
t_1 = k_strata_kernel_expr_Row_field_0a6d7961(a0);
return Tstrata_kernel_model_core_tenant_rule_language_Record { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_expr_Row_field_0a6d7961(mut a0: Tstrata_kernel_expr_Row) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_fb6d630f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_fb6d630f { k_strata_kernel_expr_Row_field_0a6d7961_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_fb6d630f>) };
}

pub fn k_strata_kernel_expr_Row_field_0a6d7961_l_0(mut cp_1: Tstrata_kernel_expr_Row, mut a0: Arc<String>) -> Tstrata_types_Result_fb6d630f {
let mut t_2: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_3: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_4: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_5: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_6: Arc<String> = Arc::new(String::new());
let mut r_7: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
t_2 = k_strata_kernel_model_FieldId_new_e8fb91f0(a0);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_3 = __f0;
t_4 = k_strata_kernel_state_Record_get_4ef205d7_u(cp_1.f_0, v_3);
r_7 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(t_4)) };
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_5 = __f0;
t_6 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_5);
r_7 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_6)) };
}
_ => {
__nm_trap();
}
}
}
return r_7;
}

pub fn k_strata_kernel_expr_Row_system_attribute_fa5c2375(mut a0: Tstrata_kernel_expr_Row) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Value> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Value { k_strata_kernel_expr_Row_system_attribute_fa5c2375_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Value>) };
}

fn k_strata_kernel_expr_Row_system_attribute_fa5c2375_k152bcd1a__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}

pub fn k_strata_kernel_expr_Row_system_attribute_fa5c2375_k152bcd1a() -> Tstrata_types_Value { __nm_konst(14067585412285934540u64, "k_strata_kernel_expr_Row_system_attribute_fa5c2375_k152bcd1a", k_strata_kernel_expr_Row_system_attribute_fa5c2375_k152bcd1a__nm_init) }

pub fn k_strata_kernel_expr_Row_system_attribute_fa5c2375_l_0(mut cp_1: Tstrata_kernel_expr_Row, mut a0: Arc<String>) -> Tstrata_types_Value {
let mut t_2: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_4: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_2 = k_strata_kernel_expr_system_attribute_0b598687_u(cp_1.f_0, a0);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_4 = k_strata_kernel_expr_Row_system_attribute_fa5c2375_k152bcd1a();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_3 = __f0;
r_4 = v_3;
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_expr_Scopes_ancestor_of_72f7317d(mut a0: Tstrata_kernel_expr_Scopes) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>> { k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>>) };
}

fn k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_kd0413992__nm_init() -> Arc<String> {
return Arc::new(String::from(" cannot be walked here"));
}

pub fn k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_kd0413992() -> Arc<String> { __nm_konst(1331468101207102120u64, "k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_kd0413992", k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_kd0413992__nm_init) }

pub fn k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_0(mut cp_24: Tstrata_kernel_expr_Scopes, mut a0: Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>> {
return { let __c0 = cp_24; let __c1 = a0; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>> { k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>) };
}

pub fn k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_1(mut cp_22: Tstrata_kernel_expr_Scopes, mut cp_23: Arc<String>, mut a0: Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>> {
return { let __c0 = cp_22; let __c1 = a0; let __c2 = cp_23; (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d> { k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>) };
}

pub fn k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_2(mut cp_19: Tstrata_kernel_expr_Scopes, mut cp_20: Arc<String>, mut cp_21: Arc<String>, mut a0: Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d> {
return { let __c0 = cp_19; let __c1 = cp_20; let __c2 = cp_21; let __c3 = a0; (Arc::new(move |_a0: Tstrata_types_RecordId| -> Tstrata_types_Result_f9bc265d { k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>) };
}

pub fn k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_3(mut cp_4: Tstrata_kernel_expr_Scopes, mut cp_6: Arc<String>, mut cp_11: Arc<String>, mut cp_12: Tstrata_types_RecordId, mut a0: Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d {
let mut t_5: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_10: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_13: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_14: u8 = 0u8;
let mut v_15: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_16: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_17: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut r_18: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
t_5 = cp_4.f_0.f_7;
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_af2ab5ca::C0 => {
t_7 = k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_kd0413992();
t_8 = __nm_cat(cp_6, &*{t_7});
t_9 = Tstrata_types_EvalError { f_0: t_8 };
r_18 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C1(t_9)) };
}
__nm_Tstd_Option_af2ab5ca::C1(__f0) => {
v_10 = __f0;
t_13 = k_strata_kernel_expr_ancestor_walk_40ecc9ea_u(v_10, cp_11, cp_6, cp_12, a0);
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_14 = __f0;
r_17 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C0(v_14)) };
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_15 = __f0;
t_16 = Tstrata_types_EvalError { f_0: v_15.f_1 };
r_17 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C1(t_16)) };
}
_ => {
__nm_trap();
}
}
}
r_18 = r_17;
}
_ => {
__nm_trap();
}
}
}
return r_18;
}

pub fn k_strata_kernel_expr_Scopes_as_env_0b7f4305(mut a0: Tstrata_kernel_expr_Scopes) -> Tstrata_kernel_model_core_tenant_rule_language_Env {
let mut t_0: Arc<dyn Fn(Tstrata_types_Scope) -> Tstd_Option_59b01493> = (Arc::new(|_p0: Tstrata_types_Scope| -> Tstd_Option_59b01493 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Scope) -> Tstd_Option_59b01493>);
let mut t_1: Arc<dyn Fn(Tstrata_types_Scope) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>> = (Arc::new(|_p0: Tstrata_types_Scope| -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Scope) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>>);
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>>);
let mut t_3: Arc<dyn Fn(Arc<String>) -> Tstd_Option_c822ccc5> = (Arc::new(|_p0: Arc<String>| -> Tstd_Option_c822ccc5 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstd_Option_c822ccc5>);
let mut t_6: Arc<dyn Fn(u8) -> i64> = (Arc::new(|_p0: u8| -> i64 { __nm_trap() }) as Arc<dyn Fn(u8) -> i64>);
let mut t_9: Arc<dyn Fn(u8) -> Tstd_Option_ac72a09a> = (Arc::new(|_p0: u8| -> Tstd_Option_ac72a09a { __nm_trap() }) as Arc<dyn Fn(u8) -> Tstd_Option_ac72a09a>);
let mut t_10: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
t_0 = k_strata_kernel_expr_Scopes_record_df66cd70(a0.clone());
t_1 = k_strata_kernel_expr_Scopes_follow_1bc7a87a(a0.clone());
t_2 = k_strata_kernel_expr_Scopes_ancestor_of_72f7317d(a0.clone());
t_3 = k_strata_kernel_expr_Scopes_param_16061c00(a0.clone());
t_6 = { let __c0 = a0.clone(); (Arc::new(move |_a0: u8| -> i64 { k_strata_kernel_expr_Scopes_as_env_0b7f4305_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(u8) -> i64>) };
t_9 = { let __c0 = a0.clone(); (Arc::new(move |_a0: u8| -> Tstd_Option_ac72a09a { k_strata_kernel_expr_Scopes_as_env_0b7f4305_l_7(__c0.clone(), _a0) }) as Arc<dyn Fn(u8) -> Tstd_Option_ac72a09a>) };
t_10 = k_strata_kernel_expr_Scopes_has_role_138fd85a(a0);
return Tstrata_kernel_model_core_tenant_rule_language_Env { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: t_6, f_5: t_9, f_6: t_10 };
}

pub fn k_strata_kernel_expr_Scopes_as_env_0b7f4305_l_4(mut cp_5: Tstrata_kernel_expr_Scopes, mut a0: u8) -> i64 {
return k_strata_kernel_expr_Scopes_now_642f2c56(cp_5);
}

pub fn k_strata_kernel_expr_Scopes_as_env_0b7f4305_l_7(mut cp_8: Tstrata_kernel_expr_Scopes, mut a0: u8) -> Tstd_Option_ac72a09a {
return k_strata_kernel_expr_Scopes_principal_cc21cfb7(cp_8);
}

pub fn k_strata_kernel_expr_Scopes_follow_1bc7a87a(mut a0: Tstrata_kernel_expr_Scopes) -> Arc<dyn Fn(Tstrata_types_Scope) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Scope| -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>> { k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Scope) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>>) };
}

fn k_strata_kernel_expr_Scopes_follow_1bc7a87a_k36c85186__nm_init() -> Arc<String> {
return Arc::new(String::from(" cannot be followed here"));
}

pub fn k_strata_kernel_expr_Scopes_follow_1bc7a87a_k36c85186() -> Arc<String> { __nm_konst(12307010837824854654u64, "k_strata_kernel_expr_Scopes_follow_1bc7a87a_k36c85186", k_strata_kernel_expr_Scopes_follow_1bc7a87a_k36c85186__nm_init) }

fn k_strata_kernel_expr_Scopes_follow_1bc7a87a_k978b03cd__nm_init() -> Tstrata_types_Result_7ece02a5 {
let mut t_0: Tstd_Option_59b01493 = Tstd_Option_59b01493::__nm_zero();
t_0 = Tstd_Option_59b01493 { v: Arc::new(__nm_Tstd_Option_59b01493::C0) };
return Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C0(t_0)) };
}

pub fn k_strata_kernel_expr_Scopes_follow_1bc7a87a_k978b03cd() -> Tstrata_types_Result_7ece02a5 { __nm_konst(188173514512969014u64, "k_strata_kernel_expr_Scopes_follow_1bc7a87a_k978b03cd", k_strata_kernel_expr_Scopes_follow_1bc7a87a_k978b03cd__nm_init) }

fn k_strata_kernel_expr_Scopes_follow_1bc7a87a_k9cd724e4__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a reference"));
}

pub fn k_strata_kernel_expr_Scopes_follow_1bc7a87a_k9cd724e4() -> Arc<String> { __nm_konst(16699944411748061038u64, "k_strata_kernel_expr_Scopes_follow_1bc7a87a_k9cd724e4", k_strata_kernel_expr_Scopes_follow_1bc7a87a_k9cd724e4__nm_init) }

pub fn k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_0(mut cp_59: Tstrata_kernel_expr_Scopes, mut a0: Tstrata_types_Scope) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>> {
return { let __c0 = cp_59; let __c1 = a0; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5> { k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>) };
}

pub fn k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_1(mut cp_57: Tstrata_kernel_expr_Scopes, mut cp_58: Tstrata_types_Scope, mut a0: Arc<String>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5> {
return { let __c0 = cp_57; let __c1 = a0; let __c2 = cp_58; (Arc::new(move |_a0: Tstrata_types_RecordId| -> Tstrata_types_Result_7ece02a5 { k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>) };
}

pub fn k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_2(mut cp_3: Tstrata_kernel_expr_Scopes, mut cp_5: Arc<String>, mut cp_10: Tstrata_types_Scope, mut a0: Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5 {
let mut t_4: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_9: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_11: Tstd_Option_be7687be = Tstd_Option_be7687be::__nm_zero();
let mut v_12: Tstrata_kernel_expr_Row = Tstrata_kernel_expr_Row::__nm_zero();
let mut t_13: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_14: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_15: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_16: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_18: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_22: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_23: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_24: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_28: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_29: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_33: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_37: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_38: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_39: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_40: Tstrata_kernel_expr_Row = Tstrata_kernel_expr_Row::__nm_zero();
let mut t_41: Tstrata_kernel_model_core_tenant_rule_language_Record = Tstrata_kernel_model_core_tenant_rule_language_Record::__nm_zero();
let mut t_42: Tstd_Option_59b01493 = Tstd_Option_59b01493::__nm_zero();
let mut r_43: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
let mut v_44: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_45: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_46: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
let mut r_47: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
let mut r_48: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
let mut r_49: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
let mut r_50: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
let mut v_51: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_54: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
let mut r_55: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
let mut r_56: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
t_4 = cp_3.f_0.f_7.clone();
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_af2ab5ca::C0 => {
t_6 = k_strata_kernel_expr_Scopes_follow_1bc7a87a_k36c85186();
t_7 = __nm_cat(cp_5, &*{t_6});
t_8 = Tstrata_types_EvalError { f_0: t_7 };
r_56 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_8)) };
}
__nm_Tstd_Option_af2ab5ca::C1(__f0) => {
v_9 = __f0;
t_11 = k_strata_kernel_expr_Scopes_row_7bb2817f_u(cp_3, cp_10);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_be7687be::C0 => {
r_55 = k_strata_kernel_expr_Scopes_follow_1bc7a87a_k978b03cd();
}
__nm_Tstd_Option_be7687be::C1(__f0) => {
v_12 = __f0;
t_13 = k_strata_kernel_model_FieldId_new_e8fb91f0(cp_5.clone());
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_14 = __f0;
t_15 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_16 = v_9.f_0.f_5.clone();
t_17 = v_12.f_0.f_1;
t_18 = k_std_map_get_72d7be2b_u(t_15, t_16.f_1, t_17);
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_19 = k_strata_kernel_expr_Scopes_follow_1bc7a87a_k9cd724e4();
t_20 = __nm_cat(cp_5, &*{t_19});
t_21 = Tstrata_types_EvalError { f_0: t_20 };
r_50 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_21)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_22 = __f0;
t_23 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_24 = k_std_map_get_57f6cd71_u(t_23, v_22.f_2, v_14);
{ let __nm_s = t_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_25 = k_strata_kernel_expr_Scopes_follow_1bc7a87a_k9cd724e4();
t_26 = __nm_cat(cp_5, &*{t_25});
t_27 = Tstrata_types_EvalError { f_0: t_26 };
r_49 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_27)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_28 = __f0;
t_29 = k_strata_kernel_types_FieldType_ref_target_01044950(v_28.f_2);
{ let __nm_s = t_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
t_30 = k_strata_kernel_expr_Scopes_follow_1bc7a87a_k9cd724e4();
t_31 = __nm_cat(cp_5, &*{t_30});
t_32 = Tstrata_types_EvalError { f_0: t_31 };
r_48 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_32)) };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_33 = __f0;
if (v_33.f_2) != 0 {
t_34 = k_strata_kernel_expr_Scopes_follow_1bc7a87a_k9cd724e4();
t_35 = __nm_cat(cp_5, &*{t_34});
t_36 = Tstrata_types_EvalError { f_0: t_35 };
r_47 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_36)) };
} else {
t_37 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(v_9, v_33.f_0, a0);
{ let __nm_s = t_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_38 = __f0;
{ let __nm_s = v_38;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_43 = k_strata_kernel_expr_Scopes_follow_1bc7a87a_k978b03cd();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_39 = __f0;
t_40 = Tstrata_kernel_expr_Row { f_0: v_39 };
t_41 = k_strata_kernel_expr_Row_as_record_9b9f3838(t_40);
t_42 = Tstd_Option_59b01493 { v: Arc::new(__nm_Tstd_Option_59b01493::C1(t_41)) };
r_43 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C0(t_42)) };
}
_ => {
__nm_trap();
}
}
}
r_46 = r_43;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_44 = __f0;
t_45 = Tstrata_types_EvalError { f_0: v_44.f_1 };
r_46 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_45)) };
}
_ => {
__nm_trap();
}
}
}
r_47 = r_46;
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
_ => {
__nm_trap();
}
}
}
r_54 = r_50;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_51 = __f0;
t_52 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_51);
t_53 = Tstrata_types_EvalError { f_0: t_52 };
r_54 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_53)) };
}
_ => {
__nm_trap();
}
}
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
_ => {
__nm_trap();
}
}
}
return r_56;
}

pub fn k_strata_kernel_expr_Scopes_has_role_138fd85a(mut a0: Tstrata_kernel_expr_Scopes) -> Arc<dyn Fn(Arc<String>) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_expr_Scopes_has_role_138fd85a_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
}

pub fn k_strata_kernel_expr_Scopes_has_role_138fd85a_l_0(mut cp_1: Tstrata_kernel_expr_Scopes, mut a0: Arc<String>) -> u8 {
let mut t_4: Arc<dyn Fn(Tstrata_types_RoleId) -> u8> = (Arc::new(|_p0: Tstrata_types_RoleId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>);
let mut t_5: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
t_4 = { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_RoleId| -> u8 { k_strata_kernel_expr_Scopes_has_role_138fd85a_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>) };
t_5 = cp_1.f_0.f_6;
t_6 = k_std_set_elements_7ed4fff1(t_5);
return k_std_array_any_223d1bcd_u(t_4, t_6);
}

pub fn k_strata_kernel_expr_Scopes_has_role_138fd85a_l_2(mut cp_3: Arc<String>, mut a0: Tstrata_types_RoleId) -> u8 {
return __nm_seq(&*{a0.f_0}, &*{cp_3});
}

pub fn k_strata_kernel_expr_Scopes_new_c5fc776a(mut a0: Tstrata_kernel_expr_Env) -> Tstrata_kernel_expr_Scopes {
let mut v_0: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_1: Tstrata_kernel_expr_Row = Tstrata_kernel_expr_Row::__nm_zero();
let mut r_2: Tstd_Option_be7687be = Tstd_Option_be7687be::__nm_zero();
let mut v_3: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_4: Tstrata_kernel_expr_Row = Tstrata_kernel_expr_Row::__nm_zero();
let mut r_5: Tstd_Option_be7687be = Tstd_Option_be7687be::__nm_zero();
let mut v_6: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_7: Tstrata_kernel_expr_Row = Tstrata_kernel_expr_Row::__nm_zero();
let mut r_8: Tstd_Option_be7687be = Tstd_Option_be7687be::__nm_zero();
{ let __nm_s = a0.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_2 = k_strata_kernel_expr_Scopes_new_c5fc776a_kd4b6dc41();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_0 = __f0.clone();
t_1 = Tstrata_kernel_expr_Row { f_0: v_0 };
r_2 = Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C1(t_1)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_5 = k_strata_kernel_expr_Scopes_new_c5fc776a_kd4b6dc41();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_3 = __f0.clone();
t_4 = Tstrata_kernel_expr_Row { f_0: v_3 };
r_5 = Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C1(t_4)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a0.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_8 = k_strata_kernel_expr_Scopes_new_c5fc776a_kd4b6dc41();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_6 = __f0.clone();
t_7 = Tstrata_kernel_expr_Row { f_0: v_6 };
r_8 = Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C1(t_7)) };
}
_ => {
__nm_trap();
}
}
}
return Tstrata_kernel_expr_Scopes { f_0: a0, f_1: r_2, f_2: r_5, f_3: r_8 };
}

fn k_strata_kernel_expr_Scopes_new_c5fc776a_kd4b6dc41__nm_init() -> Tstd_Option_be7687be {
return Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C0) };
}

pub fn k_strata_kernel_expr_Scopes_new_c5fc776a_kd4b6dc41() -> Tstd_Option_be7687be { __nm_konst(11962176372399938116u64, "k_strata_kernel_expr_Scopes_new_c5fc776a_kd4b6dc41", k_strata_kernel_expr_Scopes_new_c5fc776a_kd4b6dc41__nm_init) }

pub fn k_strata_kernel_expr_Scopes_now_642f2c56(mut a0: Tstrata_kernel_expr_Scopes) -> i64 {
let mut t_0: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
t_0 = a0.f_0.f_4;
return t_0.f_0;
}

pub fn k_strata_kernel_expr_Scopes_param_16061c00(mut a0: Tstrata_kernel_expr_Scopes) -> Arc<dyn Fn(Arc<String>) -> Tstd_Option_c822ccc5> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Option_c822ccc5 { k_strata_kernel_expr_Scopes_param_16061c00_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Option_c822ccc5>) };
}

pub fn k_strata_kernel_expr_Scopes_param_16061c00_l_0(mut cp_1: Tstrata_kernel_expr_Scopes, mut a0: Arc<String>) -> Tstd_Option_c822ccc5 {
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_3 = cp_1.f_0.f_3;
return k_std_map_get_ede6dc89_u(t_2, t_3, a0);
}

pub fn k_strata_kernel_expr_Scopes_principal_cc21cfb7(mut a0: Tstrata_kernel_expr_Scopes) -> Tstd_Option_ac72a09a {
let mut t_0: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut v_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = a0.f_0.f_5;
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_2 = k_strata_kernel_expr_Scopes_principal_cc21cfb7_k5759a4ea();
}
__nm_Tstrata_types_Principal::C1 => {
r_2 = k_strata_kernel_expr_Scopes_principal_cc21cfb7_k5759a4ea();
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_1 = __f0;
r_2 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_1.f_0)) };
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

fn k_strata_kernel_expr_Scopes_principal_cc21cfb7_k5759a4ea__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_expr_Scopes_principal_cc21cfb7_k5759a4ea() -> Tstd_Option_ac72a09a { __nm_konst(3632774773206555445u64, "k_strata_kernel_expr_Scopes_principal_cc21cfb7_k5759a4ea", k_strata_kernel_expr_Scopes_principal_cc21cfb7_k5759a4ea__nm_init) }

pub fn k_strata_kernel_expr_Scopes_record_df66cd70(mut a0: Tstrata_kernel_expr_Scopes) -> Arc<dyn Fn(Tstrata_types_Scope) -> Tstd_Option_59b01493> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Scope| -> Tstd_Option_59b01493 { k_strata_kernel_expr_Scopes_record_df66cd70_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Scope) -> Tstd_Option_59b01493>) };
}

fn k_strata_kernel_expr_Scopes_record_df66cd70_k2d84e310__nm_init() -> Tstd_Option_59b01493 {
return Tstd_Option_59b01493 { v: Arc::new(__nm_Tstd_Option_59b01493::C0) };
}

pub fn k_strata_kernel_expr_Scopes_record_df66cd70_k2d84e310() -> Tstd_Option_59b01493 { __nm_konst(14736143856808714767u64, "k_strata_kernel_expr_Scopes_record_df66cd70_k2d84e310", k_strata_kernel_expr_Scopes_record_df66cd70_k2d84e310__nm_init) }

pub fn k_strata_kernel_expr_Scopes_record_df66cd70_l_0(mut cp_1: Tstrata_kernel_expr_Scopes, mut a0: Tstrata_types_Scope) -> Tstd_Option_59b01493 {
let mut t_2: Tstd_Option_be7687be = Tstd_Option_be7687be::__nm_zero();
let mut v_3: Tstrata_kernel_expr_Row = Tstrata_kernel_expr_Row::__nm_zero();
let mut t_4: Tstrata_kernel_model_core_tenant_rule_language_Record = Tstrata_kernel_model_core_tenant_rule_language_Record::__nm_zero();
let mut r_5: Tstd_Option_59b01493 = Tstd_Option_59b01493::__nm_zero();
t_2 = k_strata_kernel_expr_Scopes_row_7bb2817f_u(cp_1, a0);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_be7687be::C0 => {
r_5 = k_strata_kernel_expr_Scopes_record_df66cd70_k2d84e310();
}
__nm_Tstd_Option_be7687be::C1(__f0) => {
v_3 = __f0;
t_4 = k_strata_kernel_expr_Row_as_record_9b9f3838(v_3);
r_5 = Tstd_Option_59b01493 { v: Arc::new(__nm_Tstd_Option_59b01493::C1(t_4)) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_kernel_expr_Scopes_row_7bb2817f_u(mut a0: Tstrata_kernel_expr_Scopes, mut a1: Tstrata_types_Scope) -> Tstd_Option_be7687be {
let mut r_0: Tstd_Option_be7687be = Tstd_Option_be7687be::__nm_zero();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Scope::C0 => {
r_0 = a0.f_1;
}
__nm_Tstrata_types_Scope::C1 => {
r_0 = a0.f_2;
}
__nm_Tstrata_types_Scope::C2 => {
r_0 = a0.f_3;
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_expr_ancestor_missing_da576869_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_types_Expr, mut a2: Tstrata_types_Expr, mut a3: Tstrata_types_Expr, mut a4: Tstrata_kernel_expr_Env, mut a5: Tstrata_kernel_rules_Lookup) -> Tstd_Option_d7d56b19 {
let mut t_0: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_2: u8 = 0u8;
let mut v_3: i64 = 0i64;
let mut v_4: Arc<String> = Arc::new(String::new());
let mut v_5: i64 = 0i64;
let mut v_6: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_7: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_8: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_9: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_10: u8 = 0u8;
let mut v_11: i64 = 0i64;
let mut v_12: Arc<String> = Arc::new(String::new());
let mut v_13: i64 = 0i64;
let mut v_14: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_15: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_16: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_17: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_18: u8 = 0u8;
let mut v_19: i64 = 0i64;
let mut v_20: Arc<String> = Arc::new(String::new());
let mut t_21: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_22: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_23: u8 = 0u8;
let mut v_24: i64 = 0i64;
let mut v_25: Arc<String> = Arc::new(String::new());
let mut t_26: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_27: u8 = 0u8;
let mut v_28: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_29: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_30: i64 = 0i64;
let mut v_31: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_32: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_33: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_34: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_35: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_36: i64 = 0i64;
let mut v_37: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_38: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_39: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_40: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_41: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_42: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_43: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_44: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_45: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_46: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_47: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_48: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_49: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
t_0 = k_strata_kernel_expr_eval_1a19cd7b_u(a0, a4.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_1 = __f0;
{ let __nm_s = v_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_47 = k_strata_kernel_expr_ancestor_missing_da576869_u_k744c4913();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_2 = __f0;
r_47 = k_strata_kernel_expr_ancestor_missing_da576869_u_k744c4913();
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_3 = __f0;
r_47 = k_strata_kernel_expr_ancestor_missing_da576869_u_k744c4913();
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_4 = __f0;
r_47 = k_strata_kernel_expr_ancestor_missing_da576869_u_k744c4913();
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_5 = __f0;
r_47 = k_strata_kernel_expr_ancestor_missing_da576869_u_k744c4913();
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_6 = __f0;
x_7 = v_6;
t_8 = k_strata_kernel_expr_eval_1a19cd7b_u(a1, a4.clone());
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_9 = __f0;
{ let __nm_s = v_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_43 = k_strata_kernel_expr_ancestor_missing_da576869_u_k744c4913();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_10 = __f0;
r_43 = k_strata_kernel_expr_ancestor_missing_da576869_u_k744c4913();
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_11 = __f0;
r_43 = k_strata_kernel_expr_ancestor_missing_da576869_u_k744c4913();
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_12 = __f0;
r_43 = k_strata_kernel_expr_ancestor_missing_da576869_u_k744c4913();
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_13 = __f0;
r_43 = k_strata_kernel_expr_ancestor_missing_da576869_u_k744c4913();
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_14 = __f0;
x_15 = v_14;
t_16 = k_strata_kernel_expr_eval_1a19cd7b_u(a2, a4.clone());
{ let __nm_s = t_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_17 = __f0;
{ let __nm_s = v_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_39 = k_strata_kernel_expr_ancestor_missing_da576869_u_k744c4913();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_18 = __f0;
r_39 = k_strata_kernel_expr_ancestor_missing_da576869_u_k744c4913();
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_19 = __f0;
r_39 = k_strata_kernel_expr_ancestor_missing_da576869_u_k744c4913();
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_20 = __f0;
t_21 = k_strata_kernel_expr_eval_1a19cd7b_u(a3, a4);
{ let __nm_s = t_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_22 = __f0;
{ let __nm_s = v_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_33 = k_strata_kernel_expr_ancestor_missing_da576869_u_k744c4913();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_23 = __f0;
r_33 = k_strata_kernel_expr_ancestor_missing_da576869_u_k744c4913();
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_24 = __f0;
r_33 = k_strata_kernel_expr_ancestor_missing_da576869_u_k744c4913();
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_25 = __f0;
t_26 = k_strata_kernel_expr_ancestor_walk_40ecc9ea_u(a5, v_20, v_25, x_7, x_15);
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_27 = __f0;
r_29 = k_strata_kernel_expr_ancestor_missing_da576869_u_k744c4913();
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_28 = __f0;
r_29 = v_28.f_3;
}
_ => {
__nm_trap();
}
}
}
r_33 = r_29;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_30 = __f0;
r_33 = k_strata_kernel_expr_ancestor_missing_da576869_u_k744c4913();
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_31 = __f0;
r_33 = k_strata_kernel_expr_ancestor_missing_da576869_u_k744c4913();
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_32 = __f0;
r_33 = k_strata_kernel_expr_ancestor_missing_da576869_u_k744c4913();
}
_ => {
__nm_trap();
}
}
}
r_35 = r_33;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_34 = __f0;
r_35 = k_strata_kernel_expr_ancestor_missing_da576869_u_k744c4913();
}
_ => {
__nm_trap();
}
}
}
r_39 = r_35;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_36 = __f0;
r_39 = k_strata_kernel_expr_ancestor_missing_da576869_u_k744c4913();
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_37 = __f0;
r_39 = k_strata_kernel_expr_ancestor_missing_da576869_u_k744c4913();
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_38 = __f0;
r_39 = k_strata_kernel_expr_ancestor_missing_da576869_u_k744c4913();
}
_ => {
__nm_trap();
}
}
}
r_41 = r_39;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_40 = __f0;
r_41 = k_strata_kernel_expr_ancestor_missing_da576869_u_k744c4913();
}
_ => {
__nm_trap();
}
}
}
r_43 = r_41;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_42 = __f0;
r_43 = k_strata_kernel_expr_ancestor_missing_da576869_u_k744c4913();
}
_ => {
__nm_trap();
}
}
}
r_45 = r_43;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_44 = __f0;
r_45 = k_strata_kernel_expr_ancestor_missing_da576869_u_k744c4913();
}
_ => {
__nm_trap();
}
}
}
r_47 = r_45;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_46 = __f0;
r_47 = k_strata_kernel_expr_ancestor_missing_da576869_u_k744c4913();
}
_ => {
__nm_trap();
}
}
}
r_49 = r_47;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_48 = __f0;
r_49 = k_strata_kernel_expr_ancestor_missing_da576869_u_k744c4913();
}
_ => {
__nm_trap();
}
}
}
return r_49;
}

fn k_strata_kernel_expr_ancestor_missing_da576869_u_k744c4913__nm_init() -> Tstd_Option_d7d56b19 {
return Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}

pub fn k_strata_kernel_expr_ancestor_missing_da576869_u_k744c4913() -> Tstd_Option_d7d56b19 { __nm_konst(14255952240482116720u64, "k_strata_kernel_expr_ancestor_missing_da576869_u_k744c4913", k_strata_kernel_expr_ancestor_missing_da576869_u_k744c4913__nm_init) }

pub fn k_strata_kernel_expr_ancestor_walk_40ecc9ea_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Arc<String>, mut a2: Arc<String>, mut a3: Tstrata_types_RecordId, mut a4: Tstrata_types_RecordId) -> Tstrata_types_Result_c4a3b3f7 {
let mut t_0: Tstrata_types_Result_7a93bc8b = Tstrata_types_Result_7a93bc8b::__nm_zero();
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_2: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_3: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_4: Tstd_Set_bfa29576 = Tstd_Set_bfa29576::__nm_zero();
let mut v_5: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_6: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_9: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_10: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_11: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_14: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
t_0 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(a1);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
v_1 = __f0;
t_2 = k_strata_kernel_model_FieldId_new_e8fb91f0(a2);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_3 = __f0;
t_4 = k_std_set_empty_dda9c184();
r_9 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u(v_3, v_1, a3, a0, t_4, a4, 0u32);
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_5 = __f0;
t_6 = k_strata_kernel_expr_ancestor_walk_40ecc9ea_u_ka3a8c2fe();
t_7 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_5);
t_8 = k_strata_kernel_intent_DomainError_new_996df661_u(t_6, t_7);
r_9 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_8)) };
}
_ => {
__nm_trap();
}
}
}
r_14 = r_9;
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
v_10 = __f0;
t_11 = k_strata_kernel_expr_ancestor_walk_40ecc9ea_u_ka3a8c2fe();
t_12 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_10);
t_13 = k_strata_kernel_intent_DomainError_new_996df661_u(t_11, t_12);
r_14 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_13)) };
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

fn k_strata_kernel_expr_ancestor_walk_40ecc9ea_u_ka3a8c2fe__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_expr_ancestor_walk_40ecc9ea_u_ka3a8c2fe() -> Tstrata_types_ErrorKind { __nm_konst(2766412561181440440u64, "k_strata_kernel_expr_ancestor_walk_40ecc9ea_u_ka3a8c2fe", k_strata_kernel_expr_ancestor_walk_40ecc9ea_u_ka3a8c2fe__nm_init) }

pub fn k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u(mut a0: Tstrata_types_FieldId, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_RecordId, mut a3: Tstrata_kernel_rules_Lookup, mut a4: Tstd_Set_bfa29576, mut a5: Tstrata_types_RecordId, mut a6: u32) -> Tstrata_types_Result_c4a3b3f7 {
let mut t_0: u8 = 0u8;
let mut t_1: u32 = 0u32;
let mut t_2: u8 = 0u8;
let mut t_3: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: u32 = 0u32;
let mut t_6: Big = Big::default();
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_12: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_13: u8 = 0u8;
let mut t_14: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_20: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut x_21: Tstd_Set_bfa29576 = Tstd_Set_bfa29576::__nm_zero();
let mut t_22: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_23: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_24: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_25: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_26: u8 = 0u8;
let mut t_27: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_37: i64 = 0i64;
let mut t_38: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_48: Arc<String> = Arc::new(String::new());
let mut t_49: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_59: i64 = 0i64;
let mut t_60: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_70: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_71: u32 = 0u32;
let mut v_72: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_73: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_83: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_84: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_85: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_86: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_87: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_88: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_89: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut tcp_a0: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut tcp_a1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut tcp_a2: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut tcp_a3: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut tcp_a4: Tstd_Set_bfa29576 = Tstd_Set_bfa29576::__nm_zero();
let mut tcp_a5: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut tcp_a6: u32 = 0u32;
'l_tail: loop {
__nm_tick("strata.kernel.expr.ancestor_walk/loop0");
t_0 = k_strata_types_RecordId_eq_5262f089_u(a5.clone(), a2.clone());
if (t_0) != 0 {
r_89 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k1a7cee56();
} else {
t_1 = k_strata_kernel_limits_MAX_ANCESTOR_HOPS_4f3bc53f(0u8);
t_2 = (((a6) == (t_1)) as u8);
if (t_2) != 0 {
t_3 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_kafa4ca37();
t_4 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k217ed449();
t_5 = k_strata_kernel_limits_MAX_ANCESTOR_HOPS_4f3bc53f(0u8);
t_6 = __nm_bofu(((t_5) as u128));
t_7 = __nm_bdec(t_6);
t_8 = __nm_cat(t_4, &*{t_7});
t_9 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k6a6895ed();
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_kernel_intent_DomainError_new_996df661_u(t_3, t_10);
r_88 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_11)) };
} else {
t_12 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_13 = k_std_set_has_4921f2be_u(t_12, a4.clone(), a5.clone());
if (t_13) != 0 {
t_14 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_kafa4ca37();
t_15 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k919e852f();
t_16 = __nm_cat(t_15, &*{a0.f_0});
t_17 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_kfd043c5f();
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = k_strata_kernel_intent_DomainError_new_996df661_u(t_14, t_18);
r_87 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_19)) };
} else {
t_20 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
x_21 = k_std_set_insert_52a42234_u(t_20, a4, a5.clone());
t_22 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a3.clone(), a1.clone(), a5);
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_23 = __f0;
{ let __nm_s = v_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_84 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k2f88d9ab();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_24 = __f0;
x_25 = k_strata_kernel_state_Record_get_4ef205d7_u(v_24, a0.clone());
{ let __nm_s = x_25.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_83 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k2f88d9ab();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_26 = __f0.clone();
t_27 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_kafa4ca37();
t_28 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_kd53d36a9();
t_29 = __nm_cat(t_28, &*{a0.f_0});
t_30 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k6ed0b517();
t_31 = __nm_cat(t_29, &*{t_30});
t_32 = k_strata_kernel_debug_types_Value_e585e563(x_25);
t_33 = __nm_cat(t_31, &*{t_32});
t_34 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_kd3f90c34();
t_35 = __nm_cat(t_33, &*{t_34});
t_36 = k_strata_kernel_intent_DomainError_new_996df661_u(t_27, t_35);
r_83 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_36)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_37 = __f0.clone();
t_38 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_kafa4ca37();
t_39 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_kd53d36a9();
t_40 = __nm_cat(t_39, &*{a0.f_0});
t_41 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k6ed0b517();
t_42 = __nm_cat(t_40, &*{t_41});
t_43 = k_strata_kernel_debug_types_Value_e585e563(x_25);
t_44 = __nm_cat(t_42, &*{t_43});
t_45 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_kd3f90c34();
t_46 = __nm_cat(t_44, &*{t_45});
t_47 = k_strata_kernel_intent_DomainError_new_996df661_u(t_38, t_46);
r_83 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_47)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_48 = __f0.clone();
t_49 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_kafa4ca37();
t_50 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_kd53d36a9();
t_51 = __nm_cat(t_50, &*{a0.f_0});
t_52 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k6ed0b517();
t_53 = __nm_cat(t_51, &*{t_52});
t_54 = k_strata_kernel_debug_types_Value_e585e563(x_25);
t_55 = __nm_cat(t_53, &*{t_54});
t_56 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_kd3f90c34();
t_57 = __nm_cat(t_55, &*{t_56});
t_58 = k_strata_kernel_intent_DomainError_new_996df661_u(t_49, t_57);
r_83 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_58)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_59 = __f0.clone();
t_60 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_kafa4ca37();
t_61 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_kd53d36a9();
t_62 = __nm_cat(t_61, &*{a0.f_0});
t_63 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k6ed0b517();
t_64 = __nm_cat(t_62, &*{t_63});
t_65 = k_strata_kernel_debug_types_Value_e585e563(x_25);
t_66 = __nm_cat(t_64, &*{t_65});
t_67 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_kd3f90c34();
t_68 = __nm_cat(t_66, &*{t_67});
t_69 = k_strata_kernel_intent_DomainError_new_996df661_u(t_60, t_68);
r_83 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_69)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_70 = __f0.clone();
t_71 = (a6).wrapping_add(1u32);
if ((((t_71) < (a6)) as u8)) != 0 {
__nm_fail("strata.kernel.expr.ancestor_walk/loop0", &*{Arc::new(String::from("u32 overflow"))});
} else {
}
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = x_21;
tcp_a5 = v_70;
tcp_a6 = t_71;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
a6 = tcp_a6;
continue 'l_tail;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_72 = __f0.clone();
t_73 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_kafa4ca37();
t_74 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_kd53d36a9();
t_75 = __nm_cat(t_74, &*{a0.f_0});
t_76 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k6ed0b517();
t_77 = __nm_cat(t_75, &*{t_76});
t_78 = k_strata_kernel_debug_types_Value_e585e563(x_25);
t_79 = __nm_cat(t_77, &*{t_78});
t_80 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_kd3f90c34();
t_81 = __nm_cat(t_79, &*{t_80});
t_82 = k_strata_kernel_intent_DomainError_new_996df661_u(t_73, t_81);
r_83 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_82)) };
}
_ => {
__nm_trap();
}
}
}
r_84 = r_83;
}
_ => {
__nm_trap();
}
}
}
r_86 = r_84;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_85 = __f0;
r_86 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(v_85)) };
}
_ => {
__nm_trap();
}
}
}
r_87 = r_86;
}
r_88 = r_87;
}
r_89 = r_88;
}
return r_89;
}
}

fn k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k1a7cee56__nm_init() -> Tstrata_types_Result_c4a3b3f7 {
return Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(1u8)) };
}

pub fn k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k1a7cee56() -> Tstrata_types_Result_c4a3b3f7 { __nm_konst(2840588596133976477u64, "k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k1a7cee56", k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k1a7cee56__nm_init) }

fn k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k217ed449__nm_init() -> Arc<String> {
return Arc::new(String::from("ancestor_of: the walk is longer than "));
}

pub fn k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k217ed449() -> Arc<String> { __nm_konst(1980010060182987509u64, "k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k217ed449", k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k217ed449__nm_init) }

fn k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k2f88d9ab__nm_init() -> Tstrata_types_Result_c4a3b3f7 {
return Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}

pub fn k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k2f88d9ab() -> Tstrata_types_Result_c4a3b3f7 { __nm_konst(3384635800092812531u64, "k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k2f88d9ab", k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k2f88d9ab__nm_init) }

fn k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k6a6895ed__nm_init() -> Arc<String> {
return Arc::new(String::from(" hops"));
}

pub fn k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k6a6895ed() -> Arc<String> { __nm_konst(7396767524127361024u64, "k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k6a6895ed", k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k6a6895ed__nm_init) }

fn k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k6ed0b517__nm_init() -> Arc<String> {
return Arc::new(String::from(" holds "));
}

pub fn k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k6ed0b517() -> Arc<String> { __nm_konst(3491769500852476012u64, "k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k6ed0b517", k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k6ed0b517__nm_init) }

fn k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k919e852f__nm_init() -> Arc<String> {
return Arc::new(String::from("ancestor_of: the references through "));
}

pub fn k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k919e852f() -> Arc<String> { __nm_konst(16172224257333427641u64, "k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k919e852f", k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_k919e852f__nm_init) }

fn k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_kafa4ca37__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_kafa4ca37() -> Tstrata_types_ErrorKind { __nm_konst(7460436914759551872u64, "k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_kafa4ca37", k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_kafa4ca37__nm_init) }

fn k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_kd3f90c34__nm_init() -> Arc<String> {
return Arc::new(String::from(", not a reference"));
}

pub fn k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_kd3f90c34() -> Arc<String> { __nm_konst(13065354245580066212u64, "k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_kd3f90c34", k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_kd3f90c34__nm_init) }

fn k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_kd53d36a9__nm_init() -> Arc<String> {
return Arc::new(String::from("ancestor_of: "));
}

pub fn k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_kd53d36a9() -> Arc<String> { __nm_konst(14202844336326417459u64, "k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_kd53d36a9", k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_kd53d36a9__nm_init) }

fn k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_kfd043c5f__nm_init() -> Arc<String> {
return Arc::new(String::from(" form a cycle"));
}

pub fn k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_kfd043c5f() -> Arc<String> { __nm_konst(12861686779696610637u64, "k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_kfd043c5f", k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u_kfd043c5f__nm_init) }

pub fn k_strata_kernel_expr_eval_1a19cd7b_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_expr_Env) -> Tstrata_types_Result_862bda5f {
let mut t_0: Tstrata_kernel_expr_Scopes = Tstrata_kernel_expr_Scopes::__nm_zero();
let mut t_1: Tstrata_kernel_model_core_tenant_rule_language_Env = Tstrata_kernel_model_core_tenant_rule_language_Env::__nm_zero();
t_0 = k_strata_kernel_expr_Scopes_new_c5fc776a(a1);
t_1 = k_strata_kernel_expr_Scopes_as_env_0b7f4305(t_0);
return k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(a0, t_1);
}

pub fn k_strata_kernel_expr_first_missing_b7eaeee1_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_expr_Env, mut a2: Tstrata_kernel_rules_Lookup) -> Tstd_Option_d7d56b19 {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_4: Arc<String> = Arc::new(String::new());
let mut v_5: Arc<String> = Arc::new(String::new());
let mut r_6: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_7: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_8: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut t_15: Big = Big::default();
let mut t_16: u32 = 0u32;
let mut t_17: u8 = 0u8;
let mut t_25: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_26: u8 = 0u8;
let mut r_27: u8 = 0u8;
let mut r_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
let mut x_30: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_31: u8 = 0u8;
let mut v_32: i64 = 0i64;
let mut v_33: Arc<String> = Arc::new(String::new());
let mut v_34: i64 = 0i64;
let mut v_35: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_36: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_37: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_38: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_39: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_40: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_41: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut r_42: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_43: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_44: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_45: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_46: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_47: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_48: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_49: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut r_50: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut r_51: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_52: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_53: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut r_54: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut r_55: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_56: Arc<String> = Arc::new(String::new());
let mut v_57: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_58: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_59: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_60: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_61: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_62: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_63: u64 = 0u64;
let mut t_64: u64 = 0u64;
let mut v_66: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_67: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_68: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_69: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_70: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_71: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_72: u64 = 0u64;
let mut t_73: u64 = 0u64;
let mut v_75: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_76: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_77: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_78: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_79: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_80: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_81: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_82: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_83: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_84: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_85: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_86: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_87: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_88: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_89: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_90: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_91: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_92: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_93: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_94: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_95: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_96: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_97: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_98: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_99: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_100: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_101: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_102: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_103: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_104: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_105: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_106: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_107: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_108: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_109: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_110: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_111: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_112: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_113: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_114: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_115: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_116: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_117: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_118: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_119: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_120: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_121: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_122: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_123: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_124: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_125: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_126: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_127: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_128: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_129: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_130: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_131: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_132: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_133: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_134: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_135: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_136: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_137: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_138: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_139: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_140: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_141: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_142: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut tcp_a0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut tcp_a1: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut tcp_a2: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.expr.first_missing");
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0;
r_142 = k_strata_kernel_expr_first_missing_b7eaeee1_u_ke799cca3();
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0;
v_2 = __f1;
r_142 = k_strata_kernel_expr_first_missing_b7eaeee1_u_ke799cca3();
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_3 = __f0;
v_4 = __f1;
v_5 = __f2;
{ let __nm_s = v_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Scope::C0 => {
r_6 = a1.f_0;
}
__nm_Tstrata_types_Scope::C1 => {
r_6 = a1.f_1;
}
__nm_Tstrata_types_Scope::C2 => {
r_6 = a1.f_2;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_55 = k_strata_kernel_expr_first_missing_b7eaeee1_u_ke799cca3();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_7 = __f0;
x_8 = Tstrata_types_FieldId { f_0: v_4.clone() };
t_9 = k_std_str_char_len_96e96389(v_4.clone());
t_10 = Big::S(1i64);
t_11 = __nm_blt(t_9, t_10);
if (t_11) != 0 {
r_28 = 0u8;
} else {
t_12 = Big::S(64i64);
t_13 = k_std_str_char_len_96e96389(v_4.clone());
t_14 = __nm_blt(t_12, t_13);
if (t_14) != 0 {
r_27 = 0u8;
} else {
t_15 = Big::S(0i64);
t_16 = k_std_str_char_at_1cb2f1fd_u(v_4.clone(), t_15);
t_17 = k_std_char_is_ascii_lower_bf9a6c9e(t_16);
if (t_17) != 0 {
t_25 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_expr_first_missing_b7eaeee1_u_l_18(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_26 = k_std_str_all_chars_2cab6ee1_u(v_4, t_25);
} else {
r_26 = 0u8;
}
r_27 = r_26;
}
r_28 = r_27;
}
t_29 = ((r_28) ^ (1u8));
if (t_29) != 0 {
r_54 = k_strata_kernel_expr_first_missing_b7eaeee1_u_ke799cca3();
} else {
x_30 = k_strata_kernel_state_Record_get_4ef205d7_u(v_7.clone(), x_8.clone());
{ let __nm_s = x_30;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_53 = k_strata_kernel_expr_first_missing_b7eaeee1_u_ke799cca3();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_31 = __f0;
r_53 = k_strata_kernel_expr_first_missing_b7eaeee1_u_ke799cca3();
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_32 = __f0;
r_53 = k_strata_kernel_expr_first_missing_b7eaeee1_u_ke799cca3();
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_33 = __f0;
r_53 = k_strata_kernel_expr_first_missing_b7eaeee1_u_ke799cca3();
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_34 = __f0;
r_53 = k_strata_kernel_expr_first_missing_b7eaeee1_u_ke799cca3();
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_35 = __f0;
x_36 = v_35;
t_37 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_38 = a2.f_0.f_5.clone();
t_39 = k_std_map_get_72d7be2b_u(t_37, t_38.f_1, v_7.f_1);
{ let __nm_s = t_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_42 = k_strata_kernel_expr_first_missing_b7eaeee1_u_ka5f46bb9();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_40 = __f0;
t_41 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_42 = k_std_map_get_57f6cd71_u(t_41, v_40.f_2, x_8);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_44 = k_strata_kernel_expr_first_missing_b7eaeee1_u_ka2ee9f63();
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_43 = __f0;
r_44 = k_strata_kernel_types_FieldType_ref_target_01044950(v_43.f_2);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_51 = k_strata_kernel_expr_first_missing_b7eaeee1_u_ke799cca3();
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_45 = __f0;
if (v_45.f_2) != 0 {
r_50 = k_strata_kernel_expr_first_missing_b7eaeee1_u_ke799cca3();
} else {
t_46 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a2, v_45.f_0, x_36);
{ let __nm_s = t_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_47 = __f0;
r_49 = k_strata_kernel_expr_first_missing_b7eaeee1_u_ke799cca3();
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_48 = __f0;
r_49 = v_48.f_3;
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
_ => {
__nm_trap();
}
}
}
r_53 = r_51;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_52 = __f0;
r_53 = k_strata_kernel_expr_first_missing_b7eaeee1_u_ke799cca3();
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
_ => {
__nm_trap();
}
}
}
r_142 = r_55;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_56 = __f0;
r_142 = k_strata_kernel_expr_first_missing_b7eaeee1_u_ke799cca3();
}
__nm_Tstrata_types_Expr::C4 => {
r_142 = k_strata_kernel_expr_first_missing_b7eaeee1_u_ke799cca3();
}
__nm_Tstrata_types_Expr::C5 => {
r_142 = k_strata_kernel_expr_first_missing_b7eaeee1_u_ke799cca3();
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_57 = __f0;
r_142 = k_strata_kernel_expr_first_missing_b7eaeee1_u_ke799cca3();
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_58 = __f0;
tcp_a0 = v_58;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_59 = __f0;
t_60 = k_strata_kernel_expr_first_missing_b7eaeee1_u_ke799cca3();
t_61 = t_60;
t_63 = 0u64;
t_64 = (v_59.len() as u64);
'l_L_65: loop {
__nm_tick("strata.kernel.expr.first_missing");
if ((((t_63) >= (t_64)) as u8)) != 0 {
break 'l_L_65;
} else {
}
t_62 = v_59[__nm_ix(t_63)].clone();
{ let __nm_s = t_61.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
r_67 = k_strata_kernel_expr_first_missing_b7eaeee1_u(t_62, a1.clone(), a2.clone());
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_66 = __f0.clone();
r_67 = t_61;
}
_ => {
__nm_trap();
}
}
}
t_61 = r_67;
t_63 = (t_63).wrapping_add(1u64);
}
r_142 = t_61;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_68 = __f0;
t_69 = k_strata_kernel_expr_first_missing_b7eaeee1_u_ke799cca3();
t_70 = t_69;
t_72 = 0u64;
t_73 = (v_68.len() as u64);
'l_L_74: loop {
__nm_tick("strata.kernel.expr.first_missing");
if ((((t_72) >= (t_73)) as u8)) != 0 {
break 'l_L_74;
} else {
}
t_71 = v_68[__nm_ix(t_72)].clone();
{ let __nm_s = t_70.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
r_76 = k_strata_kernel_expr_first_missing_b7eaeee1_u(t_71, a1.clone(), a2.clone());
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_75 = __f0.clone();
r_76 = t_70;
}
_ => {
__nm_trap();
}
}
}
t_70 = r_76;
t_72 = (t_72).wrapping_add(1u64);
}
r_142 = t_70;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_77 = __f0;
v_78 = __f1;
v_79 = __f2;
t_80 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_78, a1.clone(), a2.clone());
{ let __nm_s = t_80;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_79;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_81 = __f0;
r_82 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_81)) };
}
_ => {
__nm_trap();
}
}
}
r_142 = r_82;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_83 = __f0;
v_84 = __f1;
t_85 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_83, a1.clone(), a2.clone());
{ let __nm_s = t_85;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_84;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_86 = __f0;
r_87 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_86)) };
}
_ => {
__nm_trap();
}
}
}
r_142 = r_87;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_88 = __f0;
tcp_a0 = v_88;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_89 = __f0;
tcp_a0 = v_89;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_90 = __f0;
tcp_a0 = v_90;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_91 = __f0;
v_92 = __f1;
t_93 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_91, a1.clone(), a2.clone());
{ let __nm_s = t_93;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_92;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_94 = __f0;
r_95 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_94)) };
}
_ => {
__nm_trap();
}
}
}
r_142 = r_95;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_96 = __f0;
v_97 = __f1;
t_98 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_96, a1.clone(), a2.clone());
{ let __nm_s = t_98;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_97;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_99 = __f0;
r_100 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_99)) };
}
_ => {
__nm_trap();
}
}
}
r_142 = r_100;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_101 = __f0;
tcp_a0 = v_101;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_102 = __f0;
tcp_a0 = v_102;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_103 = __f0;
tcp_a0 = v_103;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_104 = __f0;
v_105 = __f1;
v_106 = __f2;
v_107 = __f3;
t_108 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_104.clone(), a1.clone(), a2.clone());
{ let __nm_s = t_108;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
t_109 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_105.clone(), a1.clone(), a2.clone());
{ let __nm_s = t_109;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
r_111 = k_strata_kernel_expr_ancestor_missing_da576869_u(v_104, v_105, v_106, v_107, a1, a2);
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_110 = __f0;
r_111 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_110)) };
}
_ => {
__nm_trap();
}
}
}
r_113 = r_111;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_112 = __f0;
r_113 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_112)) };
}
_ => {
__nm_trap();
}
}
}
r_142 = r_113;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_114 = __f0;
v_115 = __f1;
v_116 = __f2;
t_117 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_114, a1.clone(), a2.clone());
{ let __nm_s = t_117;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
t_118 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_115, a1.clone(), a2.clone());
{ let __nm_s = t_118;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_116;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_119 = __f0;
r_120 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_119)) };
}
_ => {
__nm_trap();
}
}
}
r_122 = r_120;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_121 = __f0;
r_122 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_121)) };
}
_ => {
__nm_trap();
}
}
}
r_142 = r_122;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_123 = __f0;
v_124 = __f1;
v_125 = __f2;
t_126 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_124, a1.clone(), a2.clone());
{ let __nm_s = t_126;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_125;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_127 = __f0;
r_128 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_127)) };
}
_ => {
__nm_trap();
}
}
}
r_142 = r_128;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_129 = __f0;
v_130 = __f1;
t_131 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_129, a1.clone(), a2.clone());
{ let __nm_s = t_131;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_130;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_132 = __f0;
r_133 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_132)) };
}
_ => {
__nm_trap();
}
}
}
r_142 = r_133;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_134 = __f0;
v_135 = __f1;
tcp_a0 = v_135;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_136 = __f0;
v_137 = __f1;
t_138 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_136, a1.clone(), a2.clone());
{ let __nm_s = t_138;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_137;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_139 = __f0;
r_140 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_139)) };
}
_ => {
__nm_trap();
}
}
}
r_142 = r_140;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_141 = __f0;
tcp_a0 = v_141;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
return r_142;
}
}

fn k_strata_kernel_expr_first_missing_b7eaeee1_u_ka2ee9f63__nm_init() -> Tstd_Option_7c596d00 {
return Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C0) };
}

pub fn k_strata_kernel_expr_first_missing_b7eaeee1_u_ka2ee9f63() -> Tstd_Option_7c596d00 { __nm_konst(17450058295198202729u64, "k_strata_kernel_expr_first_missing_b7eaeee1_u_ka2ee9f63", k_strata_kernel_expr_first_missing_b7eaeee1_u_ka2ee9f63__nm_init) }

fn k_strata_kernel_expr_first_missing_b7eaeee1_u_ka5f46bb9__nm_init() -> Tstd_Option_0e9265c3 {
return Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}

pub fn k_strata_kernel_expr_first_missing_b7eaeee1_u_ka5f46bb9() -> Tstd_Option_0e9265c3 { __nm_konst(12353452058989645419u64, "k_strata_kernel_expr_first_missing_b7eaeee1_u_ka5f46bb9", k_strata_kernel_expr_first_missing_b7eaeee1_u_ka5f46bb9__nm_init) }

fn k_strata_kernel_expr_first_missing_b7eaeee1_u_ke799cca3__nm_init() -> Tstd_Option_d7d56b19 {
return Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}

pub fn k_strata_kernel_expr_first_missing_b7eaeee1_u_ke799cca3() -> Tstd_Option_d7d56b19 { __nm_konst(2936882335908003842u64, "k_strata_kernel_expr_first_missing_b7eaeee1_u_ke799cca3", k_strata_kernel_expr_first_missing_b7eaeee1_u_ke799cca3__nm_init) }

pub fn k_strata_kernel_expr_first_missing_b7eaeee1_u_l_18(mut a0: u32) -> u8 {
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut r_23: u8 = 0u8;
let mut r_24: u8 = 0u8;
t_19 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_19) != 0 {
r_24 = 1u8;
} else {
t_20 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_20) != 0 {
r_23 = 1u8;
} else {
t_21 = k_std_char_code_b1b749bb(a0);
t_22 = Big::S(95i64);
r_23 = __nm_beq(t_21, t_22);
}
r_24 = r_23;
}
return r_24;
}

pub fn k_strata_kernel_expr_missing_d44c9965_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_expr_Env) -> Tstd_Option_d7d56b19 {
let mut v_0: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut r_1: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
{ let __nm_s = a1.f_7.clone();
match &*__nm_s.v {
__nm_Tstd_Option_af2ab5ca::C0 => {
r_1 = k_strata_kernel_expr_missing_d44c9965_u_k9a4604ee();
}
__nm_Tstd_Option_af2ab5ca::C1(__f0) => {
v_0 = __f0.clone();
r_1 = k_strata_kernel_expr_first_missing_b7eaeee1_u(a0, a1, v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_expr_missing_d44c9965_u_k9a4604ee__nm_init() -> Tstd_Option_d7d56b19 {
return Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}

pub fn k_strata_kernel_expr_missing_d44c9965_u_k9a4604ee() -> Tstd_Option_d7d56b19 { __nm_konst(16982680882927325432u64, "k_strata_kernel_expr_missing_d44c9965_u_k9a4604ee", k_strata_kernel_expr_missing_d44c9965_u_k9a4604ee__nm_init) }

pub fn k_strata_kernel_expr_system_attribute_0b598687_u(mut a0: Tstrata_types_Record, mut a1: Arc<String>) -> Tstd_Option_c822ccc5 {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut t_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: u8 = 0u8;
let mut t_5: i64 = 0i64;
let mut t_6: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: u8 = 0u8;
let mut t_9: i64 = 0i64;
let mut t_10: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: u8 = 0u8;
let mut t_13: i64 = 0i64;
let mut t_14: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: u8 = 0u8;
let mut v_17: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_18: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_19: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_20: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_21: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_22: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_23: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
t_0 = k_strata_kernel_expr_system_attribute_0b598687_u_k9aa47708();
t_1 = __nm_seq(&*{a1.clone()}, &*{t_0});
if (t_1) != 0 {
t_2 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(a0.f_0)) };
r_23 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_2)) };
} else {
t_3 = k_strata_kernel_expr_system_attribute_0b598687_u_kd7842ee9();
t_4 = __nm_seq(&*{a1.clone()}, &*{t_3});
if (t_4) != 0 {
t_5 = ((a0.f_2) as i64);
t_6 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_5)) };
r_22 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_6)) };
} else {
t_7 = k_strata_kernel_expr_system_attribute_0b598687_u_k67d19f87();
t_8 = __nm_seq(&*{a1.clone()}, &*{t_7});
if (t_8) != 0 {
t_9 = a0.f_4.f_0;
t_10 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_9)) };
r_21 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_10)) };
} else {
t_11 = k_strata_kernel_expr_system_attribute_0b598687_u_kdc66861e();
t_12 = __nm_seq(&*{a1.clone()}, &*{t_11});
if (t_12) != 0 {
t_13 = a0.f_5.f_0;
t_14 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_13)) };
r_20 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_14)) };
} else {
t_15 = k_strata_kernel_expr_system_attribute_0b598687_u_ke28399c7();
t_16 = __nm_seq(&*{a1}, &*{t_15});
if (t_16) != 0 {
{ let __nm_s = a0.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_18 = k_strata_kernel_expr_system_attribute_0b598687_u_kb7f08c05();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_17 = __f0;
r_18 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_17.f_0)) };
}
_ => {
__nm_trap();
}
}
}
r_19 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(r_18)) };
} else {
r_19 = k_strata_kernel_expr_system_attribute_0b598687_u_k01b7bfc1();
}
r_20 = r_19;
}
r_21 = r_20;
}
r_22 = r_21;
}
r_23 = r_22;
}
return r_23;
}

fn k_strata_kernel_expr_system_attribute_0b598687_u_k01b7bfc1__nm_init() -> Tstd_Option_c822ccc5 {
return Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}

pub fn k_strata_kernel_expr_system_attribute_0b598687_u_k01b7bfc1() -> Tstd_Option_c822ccc5 { __nm_konst(14172647792377912968u64, "k_strata_kernel_expr_system_attribute_0b598687_u_k01b7bfc1", k_strata_kernel_expr_system_attribute_0b598687_u_k01b7bfc1__nm_init) }

fn k_strata_kernel_expr_system_attribute_0b598687_u_k67d19f87__nm_init() -> Arc<String> {
return Arc::new(String::from("$created_at"));
}

pub fn k_strata_kernel_expr_system_attribute_0b598687_u_k67d19f87() -> Arc<String> { __nm_konst(8790973267848211384u64, "k_strata_kernel_expr_system_attribute_0b598687_u_k67d19f87", k_strata_kernel_expr_system_attribute_0b598687_u_k67d19f87__nm_init) }

fn k_strata_kernel_expr_system_attribute_0b598687_u_k9aa47708__nm_init() -> Arc<String> {
return Arc::new(String::from("$id"));
}

pub fn k_strata_kernel_expr_system_attribute_0b598687_u_k9aa47708() -> Arc<String> { __nm_konst(15702450585062520712u64, "k_strata_kernel_expr_system_attribute_0b598687_u_k9aa47708", k_strata_kernel_expr_system_attribute_0b598687_u_k9aa47708__nm_init) }

fn k_strata_kernel_expr_system_attribute_0b598687_u_kb7f08c05__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}

pub fn k_strata_kernel_expr_system_attribute_0b598687_u_kb7f08c05() -> Tstrata_types_Value { __nm_konst(9100351352193749937u64, "k_strata_kernel_expr_system_attribute_0b598687_u_kb7f08c05", k_strata_kernel_expr_system_attribute_0b598687_u_kb7f08c05__nm_init) }

fn k_strata_kernel_expr_system_attribute_0b598687_u_kd7842ee9__nm_init() -> Arc<String> {
return Arc::new(String::from("$version"));
}

pub fn k_strata_kernel_expr_system_attribute_0b598687_u_kd7842ee9() -> Arc<String> { __nm_konst(8720369826976692365u64, "k_strata_kernel_expr_system_attribute_0b598687_u_kd7842ee9", k_strata_kernel_expr_system_attribute_0b598687_u_kd7842ee9__nm_init) }

fn k_strata_kernel_expr_system_attribute_0b598687_u_kdc66861e__nm_init() -> Arc<String> {
return Arc::new(String::from("$updated_at"));
}

pub fn k_strata_kernel_expr_system_attribute_0b598687_u_kdc66861e() -> Arc<String> { __nm_konst(16708614739435892051u64, "k_strata_kernel_expr_system_attribute_0b598687_u_kdc66861e", k_strata_kernel_expr_system_attribute_0b598687_u_kdc66861e__nm_init) }

fn k_strata_kernel_expr_system_attribute_0b598687_u_ke28399c7__nm_init() -> Arc<String> {
return Arc::new(String::from("$created_by"));
}

pub fn k_strata_kernel_expr_system_attribute_0b598687_u_ke28399c7() -> Arc<String> { __nm_konst(13896111465153777224u64, "k_strata_kernel_expr_system_attribute_0b598687_u_ke28399c7", k_strata_kernel_expr_system_attribute_0b598687_u_ke28399c7__nm_init) }

pub fn k_strata_kernel_holds_DECIDED_RETENTION_MS_51b496bd(mut a0: u8) -> i64 {
return (7776000000u64 as i64);
}

pub fn k_strata_kernel_holds_HOLDS_DEFINE_1028fd36(mut a0: u8) -> Arc<String> {
return k_strata_kernel_holds_HOLDS_DEFINE_1028fd36_k22c318da();
}

fn k_strata_kernel_holds_HOLDS_DEFINE_1028fd36_k22c318da__nm_init() -> Arc<String> {
return Arc::new(String::from("holds-define"));
}

pub fn k_strata_kernel_holds_HOLDS_DEFINE_1028fd36_k22c318da() -> Arc<String> { __nm_konst(16367758162981540371u64, "k_strata_kernel_holds_HOLDS_DEFINE_1028fd36_k22c318da", k_strata_kernel_holds_HOLDS_DEFINE_1028fd36_k22c318da__nm_init) }

pub fn k_strata_kernel_holds_HOLD_LIFETIME_MS_9701f018(mut a0: u8) -> i64 {
return (604800000u64 as i64);
}

pub fn k_strata_kernel_holds_MAX_PENDING_HOLDS_9b3aa698(mut a0: u8) -> Big {
return Big::S(1000i64);
}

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

pub fn k_strata_kernel_holds_intent_of_c57e0e9d(mut a0: Tstrata_types_HeldChange) -> Tstrata_types_Intent {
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
let mut r_23: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_HeldChange::C0(__f0, __f1, __f2) => {
v_0 = __f0;
v_1 = __f1;
v_2 = __f2;
r_23 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C18(v_0, v_1, v_2)) };
}
__nm_Tstrata_types_HeldChange::C1(__f0, __f1) => {
v_3 = __f0;
v_4 = __f1;
r_23 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C2(v_3, v_4)) };
}
__nm_Tstrata_types_HeldChange::C2(__f0, __f1) => {
v_5 = __f0;
v_6 = __f1;
r_23 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C4(v_5, v_6)) };
}
__nm_Tstrata_types_HeldChange::C3(__f0, __f1) => {
v_7 = __f0;
v_8 = __f1;
r_23 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C6(v_7, v_8)) };
}
__nm_Tstrata_types_HeldChange::C4(__f0, __f1) => {
v_9 = __f0;
v_10 = __f1;
r_23 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C7(v_9, v_10)) };
}
__nm_Tstrata_types_HeldChange::C5(__f0, __f1) => {
v_11 = __f0;
v_12 = __f1;
r_23 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C8(v_11, v_12)) };
}
__nm_Tstrata_types_HeldChange::C6(__f0, __f1) => {
v_13 = __f0;
v_14 = __f1;
r_23 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C9(v_13, v_14)) };
}
__nm_Tstrata_types_HeldChange::C7(__f0, __f1, __f2) => {
v_15 = __f0;
v_16 = __f1;
v_17 = __f2;
r_23 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C10(v_15, v_16, v_17)) };
}
__nm_Tstrata_types_HeldChange::C8(__f0, __f1, __f2, __f3, __f4) => {
v_18 = __f0;
v_19 = __f1;
v_20 = __f2;
v_21 = __f3;
v_22 = __f4;
r_23 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C17(v_18, v_19, v_20, v_21, v_22)) };
}
_ => {
__nm_trap();
}
}
}
return r_23;
}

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

pub fn k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c(mut a0: u8) -> Arc<String> {
return k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c_k1c73a5e6();
}

fn k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c_k1c73a5e6__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger-configure"));
}

pub fn k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c_k1c73a5e6() -> Arc<String> { __nm_konst(14546861581064197527u64, "k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c_k1c73a5e6", k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c_k1c73a5e6__nm_init) }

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

pub fn k_strata_kernel_ledger_scope_value_6b18bec3(mut a0: Arc<String>) -> Tstrata_types_LedgerScope {
return Tstrata_types_LedgerScope { f_0: a0 };
}

pub fn k_strata_kernel_read_visible_a84b410e_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Record, mut a3: Tstrata_types_Timestamp) -> u8 {
let mut t_0: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_1: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_2: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_3: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut t_4: Tstd_Tuple2_2c640bef = Tstd_Tuple2_2c640bef::__nm_zero();
t_0 = k_strata_kernel_read_visible_a84b410e_u_kc616baa0();
t_1 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(a2.f_1.clone())) };
t_2 = k_strata_kernel_rules_Subject_stored_2b30de6e(a2);
t_3 = k_strata_kernel_read_visible_a84b410e_u_kd68a9371();
t_4 = k_strata_kernel_rules_authorize_6067ffab_u(a0.clone(), a0.f_5.clone(), a1, a3, t_0, t_1, t_2, t_3);
return t_4.f_0;
}

fn k_strata_kernel_read_visible_a84b410e_u_kc616baa0__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
}

pub fn k_strata_kernel_read_visible_a84b410e_u_kc616baa0() -> Tstrata_types_Action { __nm_konst(15150878626281045990u64, "k_strata_kernel_read_visible_a84b410e_u_kc616baa0", k_strata_kernel_read_visible_a84b410e_u_kc616baa0__nm_init) }

fn k_strata_kernel_read_visible_a84b410e_u_kd68a9371__nm_init() -> Tstd_Option_af2ab5ca {
return Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) };
}

pub fn k_strata_kernel_read_visible_a84b410e_u_kd68a9371() -> Tstd_Option_af2ab5ca { __nm_konst(10640191877907364036u64, "k_strata_kernel_read_visible_a84b410e_u_kd68a9371", k_strata_kernel_read_visible_a84b410e_u_kd68a9371__nm_init) }

pub fn k_strata_kernel_rules_Lookup_by_field_d16e860c_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_FieldId, mut a3: Tstrata_types_Value) -> Tstrata_types_Result_ead41353 {
let mut x_0: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_16: Arc<dyn Fn(Tstrata_types_Record) -> u8> = (Arc::new(|_p0: Tstrata_types_Record| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>);
let mut t_17: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_18: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut x_19: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_20: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_21: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_22: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_23: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_24: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
x_0 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(a1.clone(), a2.clone(), a3.clone())) };
t_1 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a0.f_1, x_0.clone());
if (t_1) != 0 {
t_16 = { let __c0 = a2; let __c1 = a3; (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_kernel_rules_Lookup_by_field_d16e860c_u_l_2(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
t_17 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_18 = a0.f_0.f_7;
x_19 = k_std_map_get_c0f25c9a_u(t_17, t_18, a1);
{ let __nm_s = x_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_91f6afcc::C0 => {
r_21 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u_k087bf1fe();
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_20 = __f0;
r_21 = k_std_map_values_f3310c06(v_20);
}
_ => {
__nm_trap();
}
}
}
t_22 = k_std_array_filter_7cea53a3_u(t_16, r_21);
r_24 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_22)) };
} else {
t_23 = k_strata_kernel_rules_insufficient_f1fa08ec(x_0);
r_24 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_23)) };
}
return r_24;
}

fn k_strata_kernel_rules_Lookup_by_field_d16e860c_u_k087bf1fe__nm_init() -> Arc<Vec<Tstrata_types_Record>> {
return Arc::new(Vec::<Tstrata_types_Record>::new());
}

pub fn k_strata_kernel_rules_Lookup_by_field_d16e860c_u_k087bf1fe() -> Arc<Vec<Tstrata_types_Record>> { __nm_konst(10797538550598512694u64, "k_strata_kernel_rules_Lookup_by_field_d16e860c_u_k087bf1fe", k_strata_kernel_rules_Lookup_by_field_d16e860c_u_k087bf1fe__nm_init) }

pub fn k_strata_kernel_rules_Lookup_by_field_d16e860c_u_l_12(mut cp_13: Tstrata_types_Value, mut a0: Tstrata_types_Value) -> u8 {
return k_strata_types_Value_eq_f48447d0_u(a0, cp_13);
}

pub fn k_strata_kernel_rules_Lookup_by_field_d16e860c_u_l_2(mut cp_3: Tstrata_types_FieldId, mut cp_5: Tstrata_types_Value, mut a0: Tstrata_types_Record) -> u8 {
let mut x_4: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_6: u8 = 0u8;
let mut v_7: i64 = 0i64;
let mut v_8: Arc<String> = Arc::new(String::new());
let mut v_9: i64 = 0i64;
let mut v_10: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_11: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_14: Arc<dyn Fn(Tstrata_types_Value) -> u8> = (Arc::new(|_p0: Tstrata_types_Value| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>);
let mut r_15: u8 = 0u8;
x_4 = k_strata_kernel_state_Record_get_4ef205d7_u(a0, cp_3);
{ let __nm_s = x_4.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_15 = k_strata_types_Value_eq_f48447d0_u(x_4, cp_5);
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_6 = __f0.clone();
r_15 = k_strata_types_Value_eq_f48447d0_u(x_4, cp_5);
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_7 = __f0.clone();
r_15 = k_strata_types_Value_eq_f48447d0_u(x_4, cp_5);
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_8 = __f0.clone();
r_15 = k_strata_types_Value_eq_f48447d0_u(x_4, cp_5);
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_9 = __f0.clone();
r_15 = k_strata_types_Value_eq_f48447d0_u(x_4, cp_5);
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_10 = __f0.clone();
r_15 = k_strata_types_Value_eq_f48447d0_u(x_4, cp_5);
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_11 = __f0.clone();
t_14 = { let __c0 = cp_5; (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_rules_Lookup_by_field_d16e860c_u_l_12(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
r_15 = k_std_array_any_8ead2542_u(t_14, v_11);
}
_ => {
__nm_trap();
}
}
}
return r_15;
}

pub fn k_strata_kernel_rules_Lookup_by_fields_172f92bc_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstd_Map_53439446) -> Tstrata_types_Result_ead41353 {
let mut x_0: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_9: Arc<dyn Fn(Tstrata_types_Record) -> u8> = (Arc::new(|_p0: Tstrata_types_Record| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>);
let mut t_10: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_11: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut x_12: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_13: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_14: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_16: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_17: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
x_0 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C4(a1.clone(), a2.clone())) };
t_1 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a0.f_1, x_0.clone());
if (t_1) != 0 {
t_9 = { let __c0 = a2; (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_kernel_rules_Lookup_by_fields_172f92bc_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
t_10 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_11 = a0.f_0.f_7;
x_12 = k_std_map_get_c0f25c9a_u(t_10, t_11, a1);
{ let __nm_s = x_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_91f6afcc::C0 => {
r_14 = k_strata_kernel_rules_Lookup_by_fields_172f92bc_u_k127b4361();
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_13 = __f0;
r_14 = k_std_map_values_f3310c06(v_13);
}
_ => {
__nm_trap();
}
}
}
t_15 = k_std_array_filter_7cea53a3_u(t_9, r_14);
r_17 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_15)) };
} else {
t_16 = k_strata_kernel_rules_insufficient_f1fa08ec(x_0);
r_17 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_16)) };
}
return r_17;
}

fn k_strata_kernel_rules_Lookup_by_fields_172f92bc_u_k127b4361__nm_init() -> Arc<Vec<Tstrata_types_Record>> {
return Arc::new(Vec::<Tstrata_types_Record>::new());
}

pub fn k_strata_kernel_rules_Lookup_by_fields_172f92bc_u_k127b4361() -> Arc<Vec<Tstrata_types_Record>> { __nm_konst(15252944797105914317u64, "k_strata_kernel_rules_Lookup_by_fields_172f92bc_u_k127b4361", k_strata_kernel_rules_Lookup_by_fields_172f92bc_u_k127b4361__nm_init) }

pub fn k_strata_kernel_rules_Lookup_by_fields_172f92bc_u_l_2(mut cp_7: Tstd_Map_53439446, mut a0: Tstrata_types_Record) -> u8 {
let mut t_6: Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_dbd99d95| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>);
let mut t_8: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
t_6 = { let __c0 = a0; (Arc::new(move |_a0: Tstd_Tuple2_dbd99d95| -> u8 { k_strata_kernel_rules_Lookup_by_fields_172f92bc_u_l_3(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>) };
t_8 = k_std_map_entries_53c3aff2(cp_7);
return k_std_array_all_ed145705_u(t_6, t_8);
}

pub fn k_strata_kernel_rules_Lookup_by_fields_172f92bc_u_l_3(mut cp_4: Tstrata_types_Record, mut a0: Tstd_Tuple2_dbd99d95) -> u8 {
let mut t_5: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_5 = k_strata_kernel_state_Record_get_4ef205d7_u(cp_4, a0.f_0);
return k_strata_types_Value_eq_f48447d0_u(t_5, a0.f_1);
}

pub fn k_strata_kernel_rules_Lookup_record_8d5eac75_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_RecordId) -> Tstrata_types_Result_0fb4ac60 {
let mut x_0: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_3: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_4: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
x_0 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(a1.clone(), a2.clone())) };
t_1 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(a0.f_1, x_0.clone());
if (t_1) != 0 {
t_2 = k_strata_kernel_state_TenantState_record_0f3416b9_u(a0.f_0, a1, a2);
r_4 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(t_2)) };
} else {
t_3 = k_strata_kernel_rules_insufficient_f1fa08ec(x_0);
r_4 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(t_3)) };
}
return r_4;
}

pub fn k_strata_kernel_rules_Subject_record_2546f624(mut a0: Tstrata_kernel_rules_Subject) -> Tstd_Option_f8e46209 {
let mut v_0: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_1: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
{ let __nm_s = a0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_1 = a0.f_1;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_0 = __f0;
r_1 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_0)) };
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

pub fn k_strata_kernel_rules_Subject_stored_2b30de6e(mut a0: Tstrata_types_Record) -> Tstrata_kernel_rules_Subject {
let mut t_0: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_1: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a0.clone())) };
t_1 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a0)) };
return Tstrata_kernel_rules_Subject { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_rules_Validation_fail_38a7897f_u(mut a0: Tstrata_kernel_rules_Validation, mut a1: Tstrata_types_ErrorKind, mut a2: Arc<String>, mut a3: Arc<String>) -> Tstrata_kernel_rules_Validation {
let mut t_0: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_1: Tstrata_kernel_rules_Failure = Tstrata_kernel_rules_Failure::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_kernel_rules_Failure>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_intent_Check_fail_a37ca752_u(a2, a3);
t_1 = Tstrata_kernel_rules_Failure { f_0: t_0, f_1: a1 };
t_2 = { let mut __t = a0.f_1; let __v = t_1; __nm_push("strata.kernel.rules.Validation.fail", &mut __t, __v); __t };
return Tstrata_kernel_rules_Validation { f_0: a0.f_0, f_1: t_2 };
}

pub fn k_strata_kernel_rules_Validation_pass_d5a88897_u(mut a0: Tstrata_kernel_rules_Validation, mut a1: Arc<String>, mut a2: Arc<String>) -> Tstrata_kernel_rules_Validation {
let mut t_0: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(a1, a2);
t_1 = { let mut __t = a0.f_0; let __v = t_0; __nm_push("strata.kernel.rules.Validation.pass", &mut __t, __v); __t };
return Tstrata_kernel_rules_Validation { f_0: t_1, f_1: a0.f_1 };
}

pub fn k_strata_kernel_rules_assigned_roles_a8e09eeb_u(mut a0: Tstd_Map_b4c7e4e8, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_PrincipalId) -> Tstd_Set_a4e5261e {
let mut t_0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut x_1: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
let mut v_2: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_3: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut x_4: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_TeamDef>> = Arc::new(Vec::new());
let mut t_6: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_7: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut t_11: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_12: u8 = 0u8;
let mut t_13: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut r_14: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
x_1 = k_std_map_get_30473c54_u(t_0, a0, a2.clone());
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c3522f9c::C0 => {
r_3 = k_std_set_empty_1c7e9b02();
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
v_2 = __f0;
r_3 = v_2;
}
_ => {
__nm_trap();
}
}
}
x_4 = r_3;
t_5 = k_strata_kernel_schema_TenantSchema_all_te_331d645c(a1);
t_6 = x_4;
t_8 = 0u64;
t_9 = (t_5.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.rules.assigned_roles");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = t_5[__nm_ix(t_8)].clone();
t_11 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_12 = k_std_set_has_f7dc0dff_u(t_11, t_7.f_2, a2.clone());
if (t_12) != 0 {
t_13 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
r_14 = k_std_set_union_8cc807ba_u(t_13, t_6, t_7.f_3);
} else {
r_14 = t_6;
}
t_6 = r_14;
t_8 = (t_8).wrapping_add(1u64);
}
return t_6;
}

pub fn k_strata_kernel_rules_authorize_6067ffab_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_Principal, mut a3: Tstrata_types_Timestamp, mut a4: Tstrata_types_Action, mut a5: Tstrata_types_Resource, mut a6: Tstrata_kernel_rules_Subject, mut a7: Tstd_Option_af2ab5ca) -> Tstd_Tuple2_2c640bef {
let mut t_0: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
t_0 = k_strata_kernel_rules_authorize_needing_68404312_u(a0, a1, a2, a3, a4, a5, a6, a7);
return Tstd_Tuple2_2c640bef { f_0: t_0.f_0, f_1: t_0.f_1 };
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_Principal, mut a3: Tstrata_types_Timestamp, mut a4: Tstrata_types_Action, mut a5: Tstrata_types_Resource, mut a6: Tstrata_kernel_rules_Subject, mut a7: Tstd_Option_af2ab5ca) -> Tstd_Tuple3_77dd2460 {
let mut x_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut x_5: Arc<String> = Arc::new(String::new());
let mut t_6: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_7: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut x_8: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_10: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_20: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_21: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_22: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_23: Tstd_Option_bdfa7315 = Tstd_Option_bdfa7315::__nm_zero();
let mut v_24: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut t_25: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_26: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_27: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut r_28: u8 = 0u8;
let mut v_29: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_30: u8 = 0u8;
let mut t_31: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_39: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_40: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_41: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_42: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut t_43: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut t_44: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_45: u64 = 0u64;
let mut t_46: u64 = 0u64;
let mut v_48: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut v_49: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut t_50: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_51: u8 = 0u8;
let mut t_52: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_53: u8 = 0u8;
let mut t_54: u8 = 0u8;
let mut v_55: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_57: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_58: u8 = 0u8;
let mut v_59: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_60: u8 = 0u8;
let mut t_61: u8 = 0u8;
let mut t_62: u8 = 0u8;
let mut t_63: u8 = 0u8;
let mut t_64: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_74: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_75: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_76: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut v_77: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_78: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_79: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_80: u8 = 0u8;
let mut v_81: i64 = 0i64;
let mut v_82: Arc<String> = Arc::new(String::new());
let mut v_83: i64 = 0i64;
let mut v_84: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_85: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_86: u8 = 0u8;
let mut t_87: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_88: Arc<String> = Arc::new(String::new());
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
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_101: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_102: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_103: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Arc<String> = Arc::new(String::new());
let mut t_109: u8 = 0u8;
let mut r_110: Arc<String> = Arc::new(String::new());
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Arc<String> = Arc::new(String::new());
let mut t_113: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_114: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_115: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut r_116: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut v_117: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<String> = Arc::new(String::new());
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: Arc<String> = Arc::new(String::new());
let mut t_124: Arc<String> = Arc::new(String::new());
let mut t_125: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_126: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_127: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_128: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_129: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut r_130: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut r_131: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut t_132: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut r_133: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut r_134: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut x_135: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut v_136: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_137: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_140: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8> = (Arc::new(|_p0: Tstrata_types_ScopedRole| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>);
let mut t_141: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut v_142: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_143: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut r_144: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_145: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut t_146: Tstrata_types_ScopedRole = Tstrata_types_ScopedRole::__nm_zero();
let mut t_147: u64 = 0u64;
let mut t_148: u64 = 0u64;
let mut v_150: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut v_151: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut t_152: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_153: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_154: u8 = 0u8;
let mut v_155: i64 = 0i64;
let mut v_156: Arc<String> = Arc::new(String::new());
let mut v_157: i64 = 0i64;
let mut v_158: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_159: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_160: u8 = 0u8;
let mut t_161: Tstd_Option_bdfa7315 = Tstd_Option_bdfa7315::__nm_zero();
let mut t_162: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_163: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut t_164: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut t_165: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut t_166: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_167: u64 = 0u64;
let mut t_168: u64 = 0u64;
let mut v_170: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut v_171: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut t_172: u8 = 0u8;
let mut t_173: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_174: u8 = 0u8;
let mut t_175: u8 = 0u8;
let mut v_176: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_177: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_178: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_179: u8 = 0u8;
let mut v_180: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_181: u8 = 0u8;
let mut t_182: u8 = 0u8;
let mut t_183: u8 = 0u8;
let mut t_184: u8 = 0u8;
let mut t_185: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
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
let mut t_197: Arc<String> = Arc::new(String::new());
let mut t_198: Arc<String> = Arc::new(String::new());
let mut t_199: Arc<String> = Arc::new(String::new());
let mut t_200: Arc<String> = Arc::new(String::new());
let mut t_201: Arc<String> = Arc::new(String::new());
let mut t_202: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_203: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_204: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_205: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut v_206: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_207: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_208: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_209: u8 = 0u8;
let mut v_210: i64 = 0i64;
let mut v_211: Arc<String> = Arc::new(String::new());
let mut v_212: i64 = 0i64;
let mut v_213: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_214: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_215: u8 = 0u8;
let mut t_216: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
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
let mut t_228: Arc<String> = Arc::new(String::new());
let mut t_229: Arc<String> = Arc::new(String::new());
let mut t_230: Arc<String> = Arc::new(String::new());
let mut t_231: Arc<String> = Arc::new(String::new());
let mut t_232: Arc<String> = Arc::new(String::new());
let mut t_233: Arc<String> = Arc::new(String::new());
let mut t_234: Arc<String> = Arc::new(String::new());
let mut t_235: Arc<String> = Arc::new(String::new());
let mut t_236: Arc<String> = Arc::new(String::new());
let mut t_237: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_238: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_239: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_240: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut t_241: Arc<String> = Arc::new(String::new());
let mut t_242: Arc<String> = Arc::new(String::new());
let mut t_243: Arc<String> = Arc::new(String::new());
let mut t_244: Arc<String> = Arc::new(String::new());
let mut t_245: Arc<String> = Arc::new(String::new());
let mut t_246: Arc<String> = Arc::new(String::new());
let mut t_247: Arc<String> = Arc::new(String::new());
let mut t_248: Arc<String> = Arc::new(String::new());
let mut t_249: Arc<String> = Arc::new(String::new());
let mut t_250: u8 = 0u8;
let mut r_251: Arc<String> = Arc::new(String::new());
let mut t_252: Arc<String> = Arc::new(String::new());
let mut t_253: Arc<String> = Arc::new(String::new());
let mut t_254: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_255: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_256: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut r_257: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut v_258: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_259: Arc<String> = Arc::new(String::new());
let mut t_260: Arc<String> = Arc::new(String::new());
let mut t_261: Arc<String> = Arc::new(String::new());
let mut t_262: Arc<String> = Arc::new(String::new());
let mut t_263: Arc<String> = Arc::new(String::new());
let mut t_264: Arc<String> = Arc::new(String::new());
let mut t_265: Arc<String> = Arc::new(String::new());
let mut t_266: Arc<String> = Arc::new(String::new());
let mut t_267: Arc<String> = Arc::new(String::new());
let mut t_268: Arc<String> = Arc::new(String::new());
let mut t_269: Arc<String> = Arc::new(String::new());
let mut t_270: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_271: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_272: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_273: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_274: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut r_275: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut r_276: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut t_277: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut r_278: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut r_279: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut v_280: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut t_281: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_282: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_283: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_284: u8 = 0u8;
let mut t_285: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_286: Arc<String> = Arc::new(String::new());
let mut t_287: Arc<String> = Arc::new(String::new());
let mut t_288: Arc<String> = Arc::new(String::new());
let mut t_289: Arc<String> = Arc::new(String::new());
let mut t_290: Arc<String> = Arc::new(String::new());
let mut t_291: Arc<String> = Arc::new(String::new());
let mut t_292: Arc<String> = Arc::new(String::new());
let mut t_293: Arc<String> = Arc::new(String::new());
let mut t_294: Arc<String> = Arc::new(String::new());
let mut t_295: Arc<String> = Arc::new(String::new());
let mut t_296: Arc<String> = Arc::new(String::new());
let mut t_297: Arc<String> = Arc::new(String::new());
let mut t_298: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_299: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_300: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_301: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut t_302: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_303: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut t_304: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut t_305: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut t_306: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_307: u64 = 0u64;
let mut t_308: u64 = 0u64;
let mut v_310: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut v_311: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut t_312: u8 = 0u8;
let mut t_313: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_314: u8 = 0u8;
let mut t_315: u8 = 0u8;
let mut v_316: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_317: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_318: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_319: u8 = 0u8;
let mut v_320: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_321: u8 = 0u8;
let mut t_322: u8 = 0u8;
let mut t_323: u8 = 0u8;
let mut t_324: u8 = 0u8;
let mut t_325: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_326: Arc<String> = Arc::new(String::new());
let mut t_327: Arc<String> = Arc::new(String::new());
let mut t_328: Arc<String> = Arc::new(String::new());
let mut t_329: Arc<String> = Arc::new(String::new());
let mut t_330: Arc<String> = Arc::new(String::new());
let mut t_331: Arc<String> = Arc::new(String::new());
let mut t_332: Arc<String> = Arc::new(String::new());
let mut t_333: Arc<String> = Arc::new(String::new());
let mut t_334: Arc<String> = Arc::new(String::new());
let mut t_335: Arc<String> = Arc::new(String::new());
let mut t_336: Arc<String> = Arc::new(String::new());
let mut t_337: Arc<String> = Arc::new(String::new());
let mut t_338: Arc<String> = Arc::new(String::new());
let mut t_339: Arc<String> = Arc::new(String::new());
let mut t_340: Arc<String> = Arc::new(String::new());
let mut t_341: Arc<String> = Arc::new(String::new());
let mut t_342: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_343: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_344: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_345: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut v_346: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_347: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_348: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_349: u8 = 0u8;
let mut v_350: i64 = 0i64;
let mut v_351: Arc<String> = Arc::new(String::new());
let mut v_352: i64 = 0i64;
let mut v_353: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_354: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_355: u8 = 0u8;
let mut t_356: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_357: Arc<String> = Arc::new(String::new());
let mut t_358: Arc<String> = Arc::new(String::new());
let mut t_359: Arc<String> = Arc::new(String::new());
let mut t_360: Arc<String> = Arc::new(String::new());
let mut t_361: Arc<String> = Arc::new(String::new());
let mut t_362: Arc<String> = Arc::new(String::new());
let mut t_363: Arc<String> = Arc::new(String::new());
let mut t_364: Arc<String> = Arc::new(String::new());
let mut t_365: Arc<String> = Arc::new(String::new());
let mut t_366: Arc<String> = Arc::new(String::new());
let mut t_367: Arc<String> = Arc::new(String::new());
let mut t_368: Arc<String> = Arc::new(String::new());
let mut t_369: Arc<String> = Arc::new(String::new());
let mut t_370: Arc<String> = Arc::new(String::new());
let mut t_371: Arc<String> = Arc::new(String::new());
let mut t_372: Arc<String> = Arc::new(String::new());
let mut t_373: Arc<String> = Arc::new(String::new());
let mut t_374: Arc<String> = Arc::new(String::new());
let mut t_375: Arc<String> = Arc::new(String::new());
let mut t_376: Arc<String> = Arc::new(String::new());
let mut t_377: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_378: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_379: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_380: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut t_381: Arc<String> = Arc::new(String::new());
let mut t_382: Arc<String> = Arc::new(String::new());
let mut t_383: Arc<String> = Arc::new(String::new());
let mut t_384: Arc<String> = Arc::new(String::new());
let mut t_385: Arc<String> = Arc::new(String::new());
let mut t_386: Arc<String> = Arc::new(String::new());
let mut t_387: Arc<String> = Arc::new(String::new());
let mut t_388: Arc<String> = Arc::new(String::new());
let mut t_389: Arc<String> = Arc::new(String::new());
let mut t_390: u8 = 0u8;
let mut r_391: Arc<String> = Arc::new(String::new());
let mut t_392: Arc<String> = Arc::new(String::new());
let mut t_393: Arc<String> = Arc::new(String::new());
let mut t_394: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_395: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_396: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut r_397: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut v_398: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_399: Arc<String> = Arc::new(String::new());
let mut t_400: Arc<String> = Arc::new(String::new());
let mut t_401: Arc<String> = Arc::new(String::new());
let mut t_402: Arc<String> = Arc::new(String::new());
let mut t_403: Arc<String> = Arc::new(String::new());
let mut t_404: Arc<String> = Arc::new(String::new());
let mut t_405: Arc<String> = Arc::new(String::new());
let mut t_406: Arc<String> = Arc::new(String::new());
let mut t_407: Arc<String> = Arc::new(String::new());
let mut t_408: Arc<String> = Arc::new(String::new());
let mut t_409: Arc<String> = Arc::new(String::new());
let mut t_410: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_411: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_412: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_413: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_414: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut r_415: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut r_416: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut t_417: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut r_418: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut r_419: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut r_420: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut r_421: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut t_422: Arc<String> = Arc::new(String::new());
let mut t_423: Arc<String> = Arc::new(String::new());
let mut t_424: Arc<String> = Arc::new(String::new());
let mut t_425: Arc<String> = Arc::new(String::new());
let mut t_426: Arc<String> = Arc::new(String::new());
let mut t_427: u8 = 0u8;
let mut r_428: Arc<String> = Arc::new(String::new());
let mut t_429: Arc<String> = Arc::new(String::new());
let mut t_430: Arc<String> = Arc::new(String::new());
let mut t_431: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_432: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_433: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut r_434: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut v_435: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_436: Arc<String> = Arc::new(String::new());
let mut t_437: Arc<String> = Arc::new(String::new());
let mut t_438: Arc<String> = Arc::new(String::new());
let mut t_439: Arc<String> = Arc::new(String::new());
let mut t_440: Arc<String> = Arc::new(String::new());
let mut t_441: Arc<String> = Arc::new(String::new());
let mut t_442: Arc<String> = Arc::new(String::new());
let mut t_443: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_444: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_445: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_446: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_447: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut r_448: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut r_449: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut x_450: Tstrata_types_Result_e4a67d84 = Tstrata_types_Result_e4a67d84::__nm_zero();
let mut v_451: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut v_452: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
let mut t_453: Big = Big::default();
let mut t_454: Big = Big::default();
let mut t_455: u8 = 0u8;
let mut t_456: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_457: Arc<String> = Arc::new(String::new());
let mut t_458: Arc<String> = Arc::new(String::new());
let mut t_459: Arc<String> = Arc::new(String::new());
let mut t_460: Arc<String> = Arc::new(String::new());
let mut t_461: Arc<String> = Arc::new(String::new());
let mut t_462: Arc<String> = Arc::new(String::new());
let mut t_463: Arc<String> = Arc::new(String::new());
let mut t_464: Arc<String> = Arc::new(String::new());
let mut t_465: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_466: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_467: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut r_468: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut r_469: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut r_470: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
x_0 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.clone(), a2.clone());
t_1 = k_strata_kernel_debug_types_Action_c1269c7d(a4.clone());
t_2 = k_strata_kernel_rules_authorize_needing_68404312_u_k8f2b1859();
t_3 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5.clone());
t_4 = __nm_cat(t_2, &*{t_3});
x_5 = __nm_cat(t_1, &*{t_4});
t_6 = k_strata_kernel_rules_Subject_record_2546f624(a6.clone());
t_7 = k_std_map_empty_a5915e25();
x_8 = Tstrata_kernel_expr_Env { f_0: t_6, f_1: a6.f_0, f_2: a6.f_1, f_3: t_7, f_4: a3, f_5: a2.clone(), f_6: x_0.clone(), f_7: a7 };
t_9 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_11 = k_std_set_has_4580e789_u(t_9, x_0.clone(), t_10);
if (t_11) != 0 {
t_12 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1();
t_13 = k_strata_kernel_rules_authorize_needing_68404312_u_kb1419c47();
t_14 = k_strata_kernel_debug_types_Action_c1269c7d(a4);
t_15 = k_strata_kernel_rules_authorize_needing_68404312_u_k8f2b1859();
t_16 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5);
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = __nm_cat(t_14, &*{t_17});
t_19 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_13, t_18);
t_20 = { let mut __t = t_12; let __v = t_19; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_21 = k_strata_kernel_rules_authorize_needing_68404312_u_kba399385();
r_470 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_20, f_2: t_21 };
} else {
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_22 = __f0.clone();
t_23 = k_strata_kernel_schema_ObjectAction_of_55de556e(a4.clone());
{ let __nm_s = t_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bdfa7315::C0 => {
r_28 = 0u8;
}
__nm_Tstd_Option_bdfa7315::C1(__f0) => {
v_24 = __f0;
t_25 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_26 = k_strata_kernel_rules_effective_permission_f4c239b6_u(a0, a2.clone());
t_27 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(v_22, v_24)) };
r_28 = k_std_set_has_81408bc7_u(t_25, t_26, t_27);
}
_ => {
__nm_trap();
}
}
}
r_30 = r_28;
}
__nm_Tstrata_types_Resource::C1 => {
r_30 = 0u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_30 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_30 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_29 = __f0.clone();
r_30 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_30) != 0 {
t_31 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1();
t_32 = k_strata_kernel_rules_authorize_needing_68404312_u_k2ff5df98();
t_33 = k_strata_kernel_debug_types_Action_c1269c7d(a4);
t_34 = k_strata_kernel_rules_authorize_needing_68404312_u_k8f2b1859();
t_35 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5);
t_36 = __nm_cat(t_34, &*{t_35});
t_37 = __nm_cat(t_33, &*{t_36});
t_38 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_32, t_37);
t_39 = { let mut __t = t_31; let __v = t_38; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_40 = k_strata_kernel_rules_authorize_needing_68404312_u_kba399385();
r_469 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_39, f_2: t_40 };
} else {
t_41 = k_std_map_values_8f64977d(a1.f_6.clone());
t_42 = k_strata_kernel_rules_authorize_needing_68404312_u_k3194a195();
t_43 = t_42;
t_45 = 0u64;
t_46 = (t_41.len() as u64);
'l_L_47: loop {
__nm_tick("strata.kernel.rules.authorize_needing");
if ((((t_45) >= (t_46)) as u8)) != 0 {
break 'l_L_47;
} else {
}
t_44 = t_41[__nm_ix(t_45)].clone();
{ let __nm_s = t_43;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e4a67d84::C0(__f0) => {
v_48 = __f0;
r_134 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(v_48)) };
}
__nm_Tstrata_types_Result_e4a67d84::C1(__f0) => {
v_49 = __f0;
t_50 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_51 = k_std_set_has_4580e789_u(t_50, x_0.clone(), t_44.f_1);
t_52 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_53 = k_std_set_has_996aac9e_u(t_52, t_44.f_3, a4.clone());
t_54 = k_strata_types_Resource_eq_ea274497_u(t_44.f_2.clone(), a5.clone());
{ let __nm_s = t_44.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_55 = __f0;
r_60 = 0u8;
}
__nm_Tstrata_types_Resource::C1 => {
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_56 = __f0.clone();
r_58 = 1u8;
}
__nm_Tstrata_types_Resource::C1 => {
r_58 = 0u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_58 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_58 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_57 = __f0.clone();
r_58 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_60 = r_58;
}
__nm_Tstrata_types_Resource::C2 => {
r_60 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_60 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_59 = __f0;
r_60 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_61 = ((t_54) | (r_60));
t_62 = ((t_53) & (t_61));
t_63 = ((t_51) & (t_62));
if (t_63) != 0 {
{ let __nm_s = t_44.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
t_64 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1();
t_65 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e5a1ef4();
t_66 = t_44.f_0.f_0;
t_67 = __nm_cat(t_65, &*{t_66});
t_68 = k_strata_kernel_debug_types_Action_c1269c7d(a4.clone());
t_69 = k_strata_kernel_rules_authorize_needing_68404312_u_k8f2b1859();
t_70 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5.clone());
t_71 = __nm_cat(t_69, &*{t_70});
t_72 = __nm_cat(t_68, &*{t_71});
t_73 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_67, t_72);
t_74 = { let mut __t = t_64; let __v = t_73; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_75 = k_strata_kernel_rules_authorize_needing_68404312_u_kba399385();
t_76 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_74, f_2: t_75 };
r_131 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_76)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_77 = __f0;
t_78 = k_strata_kernel_expr_eval_1a19cd7b_u(v_77.clone(), x_8.clone());
{ let __nm_s = t_78;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_79 = __f0;
{ let __nm_s = v_79.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_86 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_80 = __f0.clone();
r_86 = v_80;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_81 = __f0.clone();
r_86 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_82 = __f0.clone();
r_86 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_83 = __f0.clone();
r_86 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_84 = __f0.clone();
r_86 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_85 = __f0.clone();
r_86 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_86) != 0 {
t_87 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1();
t_88 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e5a1ef4();
t_89 = t_44.f_0.f_0;
t_90 = __nm_cat(t_88, &*{t_89});
t_91 = k_strata_kernel_debug_types_Action_c1269c7d(a4.clone());
t_92 = k_strata_kernel_rules_authorize_needing_68404312_u_k8f2b1859();
t_93 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5.clone());
t_94 = __nm_cat(t_92, &*{t_93});
t_95 = __nm_cat(t_91, &*{t_94});
t_96 = k_strata_kernel_rules_authorize_needing_68404312_u_k36634858();
t_97 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_77);
t_98 = __nm_cat(t_96, &*{t_97});
t_99 = __nm_cat(t_95, &*{t_98});
t_100 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_90, t_99);
t_101 = { let mut __t = t_87; let __v = t_100; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_102 = k_strata_kernel_rules_authorize_needing_68404312_u_kba399385();
t_103 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_101, f_2: t_102 };
r_116 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_103)) };
} else {
t_104 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e5a1ef4();
t_105 = t_44.f_0.f_0;
t_106 = __nm_cat(t_104, &*{t_105});
t_107 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_77);
t_108 = k_strata_kernel_rules_authorize_needing_68404312_u_k7ea3701d();
t_109 = k_strata_kernel_types_Value_is_null_1f043704(v_79);
if (t_109) != 0 {
r_110 = k_strata_kernel_rules_authorize_needing_68404312_u_k1dff8d12();
} else {
r_110 = k_strata_kernel_rules_authorize_needing_68404312_u_k0070bdc8();
}
t_111 = __nm_cat(t_108, &*{r_110});
t_112 = __nm_cat(t_107, &*{t_111});
t_113 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_106, t_112);
t_114 = { let mut __t = v_49.f_0; let __v = t_113; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_115 = Tstd_Tuple2_921eda06 { f_0: t_114, f_1: v_49.f_1 };
r_116 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_115)) };
}
r_130 = r_116;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_117 = __f0;
t_118 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e5a1ef4();
t_119 = t_44.f_0.f_0;
t_120 = __nm_cat(t_118, &*{t_119});
t_121 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_77.clone());
t_122 = k_strata_kernel_rules_authorize_needing_68404312_u_kdd472599();
t_123 = __nm_cat(t_122, &*{v_117.f_0});
t_124 = __nm_cat(t_121, &*{t_123});
t_125 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_120, t_124);
t_126 = { let mut __t = v_49.f_0; let __v = t_125; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
{ let __nm_s = v_49.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
r_128 = k_strata_kernel_expr_missing_d44c9965_u(v_77, x_8.clone());
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_127 = __f0;
r_128 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_127)) };
}
_ => {
__nm_trap();
}
}
}
t_129 = Tstd_Tuple2_921eda06 { f_0: t_126, f_1: r_128 };
r_130 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_129)) };
}
_ => {
__nm_trap();
}
}
}
r_131 = r_130;
}
_ => {
__nm_trap();
}
}
}
r_133 = r_131;
} else {
t_132 = Tstd_Tuple2_921eda06 { f_0: v_49.f_0, f_1: v_49.f_1 };
r_133 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_132)) };
}
r_134 = r_133;
}
_ => {
__nm_trap();
}
}
}
t_43 = r_134;
t_45 = (t_45).wrapping_add(1u64);
}
x_135 = t_43;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_144 = k_strata_kernel_rules_authorize_needing_68404312_u_k82400b0b();
}
__nm_Tstrata_types_Principal::C1 => {
r_144 = k_strata_kernel_rules_authorize_needing_68404312_u_k82400b0b();
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_136 = __f0;
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_137 = __f0.clone();
t_140 = { let __c0 = v_137; (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_rules_authorize_needing_68404312_u_l_138(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
t_141 = k_strata_kernel_scoped_of_8d431571_u(a1.clone(), v_136);
r_143 = k_std_array_filter_718768e5_u(t_140, t_141);
}
__nm_Tstrata_types_Resource::C1 => {
r_143 = k_strata_kernel_rules_authorize_needing_68404312_u_k82400b0b();
}
__nm_Tstrata_types_Resource::C2 => {
r_143 = k_strata_kernel_rules_authorize_needing_68404312_u_k82400b0b();
}
__nm_Tstrata_types_Resource::C3 => {
r_143 = k_strata_kernel_rules_authorize_needing_68404312_u_k82400b0b();
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_142 = __f0.clone();
r_143 = k_strata_kernel_rules_authorize_needing_68404312_u_k82400b0b();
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
t_145 = x_135;
t_147 = 0u64;
t_148 = (r_144.len() as u64);
'l_L_149: loop {
__nm_tick("strata.kernel.rules.authorize_needing");
if ((((t_147) >= (t_148)) as u8)) != 0 {
break 'l_L_149;
} else {
}
t_146 = r_144[__nm_ix(t_147)].clone();
{ let __nm_s = t_145;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e4a67d84::C0(__f0) => {
v_150 = __f0;
r_449 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(v_150)) };
}
__nm_Tstrata_types_Result_e4a67d84::C1(__f0) => {
v_151 = __f0;
t_152 = k_strata_kernel_expr_eval_1a19cd7b_u(t_146.f_3.clone(), x_8.clone());
{ let __nm_s = t_152;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_153 = __f0;
{ let __nm_s = v_153.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_160 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_154 = __f0.clone();
r_160 = v_154;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_155 = __f0.clone();
r_160 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_156 = __f0.clone();
r_160 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_157 = __f0.clone();
r_160 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_158 = __f0.clone();
r_160 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_159 = __f0.clone();
r_160 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_160) != 0 {
t_161 = k_strata_kernel_schema_ObjectAction_of_55de556e(a4.clone());
{ let __nm_s = t_161;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bdfa7315::C0 => {
t_162 = k_std_map_values_8f64977d(a1.f_6.clone());
t_163 = Tstd_Tuple2_921eda06 { f_0: v_151.f_0, f_1: v_151.f_1 };
t_164 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_163)) };
t_165 = t_164;
t_167 = 0u64;
t_168 = (t_162.len() as u64);
'l_L_169: loop {
__nm_tick("strata.kernel.rules.authorize_needing");
if ((((t_167) >= (t_168)) as u8)) != 0 {
break 'l_L_169;
} else {
}
t_166 = t_162[__nm_ix(t_167)].clone();
{ let __nm_s = t_165;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e4a67d84::C0(__f0) => {
v_170 = __f0;
r_279 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(v_170)) };
}
__nm_Tstrata_types_Result_e4a67d84::C1(__f0) => {
v_171 = __f0;
t_172 = k_strata_types_RoleId_eq_72a603d0_u(t_166.f_1, t_146.f_1.clone());
t_173 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_174 = k_std_set_has_996aac9e_u(t_173, t_166.f_3, a4.clone());
t_175 = k_strata_types_Resource_eq_ea274497_u(t_166.f_2.clone(), a5.clone());
{ let __nm_s = t_166.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_176 = __f0;
r_181 = 0u8;
}
__nm_Tstrata_types_Resource::C1 => {
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_177 = __f0.clone();
r_179 = 1u8;
}
__nm_Tstrata_types_Resource::C1 => {
r_179 = 0u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_179 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_179 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_178 = __f0.clone();
r_179 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_181 = r_179;
}
__nm_Tstrata_types_Resource::C2 => {
r_181 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_181 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_180 = __f0;
r_181 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_182 = ((t_175) | (r_181));
t_183 = ((t_174) & (t_182));
t_184 = ((t_172) & (t_183));
if (t_184) != 0 {
{ let __nm_s = t_166.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
t_185 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1();
t_186 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e5a1ef4();
t_187 = t_166.f_0.f_0;
t_188 = k_strata_kernel_rules_authorize_needing_68404312_u_k899bcbf3();
t_189 = t_146.f_1.f_0.clone();
t_190 = __nm_cat(t_188, &*{t_189});
t_191 = __nm_cat(t_187, &*{t_190});
t_192 = __nm_cat(t_186, &*{t_191});
t_193 = k_strata_kernel_debug_types_Action_c1269c7d(a4.clone());
t_194 = k_strata_kernel_rules_authorize_needing_68404312_u_k8f2b1859();
t_195 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5.clone());
t_196 = __nm_cat(t_194, &*{t_195});
t_197 = __nm_cat(t_193, &*{t_196});
t_198 = k_strata_kernel_rules_authorize_needing_68404312_u_k36634858();
t_199 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_146.f_3.clone());
t_200 = __nm_cat(t_198, &*{t_199});
t_201 = __nm_cat(t_197, &*{t_200});
t_202 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_192, t_201);
t_203 = { let mut __t = t_185; let __v = t_202; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_204 = k_strata_kernel_rules_authorize_needing_68404312_u_kba399385();
t_205 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_203, f_2: t_204 };
r_276 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_205)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_206 = __f0;
t_207 = k_strata_kernel_expr_eval_1a19cd7b_u(v_206.clone(), x_8.clone());
{ let __nm_s = t_207;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_208 = __f0;
{ let __nm_s = v_208.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_215 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_209 = __f0.clone();
r_215 = v_209;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_210 = __f0.clone();
r_215 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_211 = __f0.clone();
r_215 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_212 = __f0.clone();
r_215 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_213 = __f0.clone();
r_215 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_214 = __f0.clone();
r_215 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_215) != 0 {
t_216 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1();
t_217 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e5a1ef4();
t_218 = t_166.f_0.f_0;
t_219 = k_strata_kernel_rules_authorize_needing_68404312_u_k899bcbf3();
t_220 = t_146.f_1.f_0.clone();
t_221 = __nm_cat(t_219, &*{t_220});
t_222 = __nm_cat(t_218, &*{t_221});
t_223 = __nm_cat(t_217, &*{t_222});
t_224 = k_strata_kernel_debug_types_Action_c1269c7d(a4.clone());
t_225 = k_strata_kernel_rules_authorize_needing_68404312_u_k8f2b1859();
t_226 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5.clone());
t_227 = __nm_cat(t_225, &*{t_226});
t_228 = __nm_cat(t_224, &*{t_227});
t_229 = k_strata_kernel_rules_authorize_needing_68404312_u_k36634858();
t_230 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_206);
t_231 = k_strata_kernel_rules_authorize_needing_68404312_u_k0bd4ddf5();
t_232 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_146.f_3.clone());
t_233 = __nm_cat(t_231, &*{t_232});
t_234 = __nm_cat(t_230, &*{t_233});
t_235 = __nm_cat(t_229, &*{t_234});
t_236 = __nm_cat(t_228, &*{t_235});
t_237 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_223, t_236);
t_238 = { let mut __t = t_216; let __v = t_237; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_239 = k_strata_kernel_rules_authorize_needing_68404312_u_kba399385();
t_240 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_238, f_2: t_239 };
r_257 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_240)) };
} else {
t_241 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e5a1ef4();
t_242 = t_166.f_0.f_0;
t_243 = k_strata_kernel_rules_authorize_needing_68404312_u_k899bcbf3();
t_244 = t_146.f_1.f_0.clone();
t_245 = __nm_cat(t_243, &*{t_244});
t_246 = __nm_cat(t_242, &*{t_245});
t_247 = __nm_cat(t_241, &*{t_246});
t_248 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_206);
t_249 = k_strata_kernel_rules_authorize_needing_68404312_u_k7ea3701d();
t_250 = k_strata_kernel_types_Value_is_null_1f043704(v_208);
if (t_250) != 0 {
r_251 = k_strata_kernel_rules_authorize_needing_68404312_u_k1dff8d12();
} else {
r_251 = k_strata_kernel_rules_authorize_needing_68404312_u_k0070bdc8();
}
t_252 = __nm_cat(t_249, &*{r_251});
t_253 = __nm_cat(t_248, &*{t_252});
t_254 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_247, t_253);
t_255 = { let mut __t = v_171.f_0; let __v = t_254; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_256 = Tstd_Tuple2_921eda06 { f_0: t_255, f_1: v_171.f_1 };
r_257 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_256)) };
}
r_275 = r_257;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_258 = __f0;
t_259 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e5a1ef4();
t_260 = t_166.f_0.f_0;
t_261 = k_strata_kernel_rules_authorize_needing_68404312_u_k899bcbf3();
t_262 = t_146.f_1.f_0.clone();
t_263 = __nm_cat(t_261, &*{t_262});
t_264 = __nm_cat(t_260, &*{t_263});
t_265 = __nm_cat(t_259, &*{t_264});
t_266 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_206.clone());
t_267 = k_strata_kernel_rules_authorize_needing_68404312_u_kdd472599();
t_268 = __nm_cat(t_267, &*{v_258.f_0});
t_269 = __nm_cat(t_266, &*{t_268});
t_270 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_265, t_269);
t_271 = { let mut __t = v_171.f_0; let __v = t_270; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
{ let __nm_s = v_171.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
r_273 = k_strata_kernel_expr_missing_d44c9965_u(v_206, x_8.clone());
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_272 = __f0;
r_273 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_272)) };
}
_ => {
__nm_trap();
}
}
}
t_274 = Tstd_Tuple2_921eda06 { f_0: t_271, f_1: r_273 };
r_275 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_274)) };
}
_ => {
__nm_trap();
}
}
}
r_276 = r_275;
}
_ => {
__nm_trap();
}
}
}
r_278 = r_276;
} else {
t_277 = Tstd_Tuple2_921eda06 { f_0: v_171.f_0, f_1: v_171.f_1 };
r_278 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_277)) };
}
r_279 = r_278;
}
_ => {
__nm_trap();
}
}
}
t_165 = r_279;
t_167 = (t_167).wrapping_add(1u64);
}
r_421 = t_165;
}
__nm_Tstd_Option_bdfa7315::C1(__f0) => {
v_280 = __f0;
t_281 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_282 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(a1.clone(), t_146.f_1.clone());
t_283 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(t_146.f_2, v_280)) };
t_284 = k_std_set_has_81408bc7_u(t_281, t_282, t_283);
if (t_284) != 0 {
t_285 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1();
t_286 = k_strata_kernel_rules_authorize_needing_68404312_u_kda4e88df();
t_287 = t_146.f_1.f_0;
t_288 = __nm_cat(t_286, &*{t_287});
t_289 = k_strata_kernel_debug_types_Action_c1269c7d(a4.clone());
t_290 = k_strata_kernel_rules_authorize_needing_68404312_u_k8f2b1859();
t_291 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5.clone());
t_292 = __nm_cat(t_290, &*{t_291});
t_293 = __nm_cat(t_289, &*{t_292});
t_294 = k_strata_kernel_rules_authorize_needing_68404312_u_k36634858();
t_295 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_146.f_3);
t_296 = __nm_cat(t_294, &*{t_295});
t_297 = __nm_cat(t_293, &*{t_296});
t_298 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_288, t_297);
t_299 = { let mut __t = t_285; let __v = t_298; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_300 = k_strata_kernel_rules_authorize_needing_68404312_u_kba399385();
t_301 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_299, f_2: t_300 };
r_420 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_301)) };
} else {
t_302 = k_std_map_values_8f64977d(a1.f_6.clone());
t_303 = Tstd_Tuple2_921eda06 { f_0: v_151.f_0, f_1: v_151.f_1 };
t_304 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_303)) };
t_305 = t_304;
t_307 = 0u64;
t_308 = (t_302.len() as u64);
'l_L_309: loop {
__nm_tick("strata.kernel.rules.authorize_needing");
if ((((t_307) >= (t_308)) as u8)) != 0 {
break 'l_L_309;
} else {
}
t_306 = t_302[__nm_ix(t_307)].clone();
{ let __nm_s = t_305;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e4a67d84::C0(__f0) => {
v_310 = __f0;
r_419 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(v_310)) };
}
__nm_Tstrata_types_Result_e4a67d84::C1(__f0) => {
v_311 = __f0;
t_312 = k_strata_types_RoleId_eq_72a603d0_u(t_306.f_1, t_146.f_1.clone());
t_313 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_314 = k_std_set_has_996aac9e_u(t_313, t_306.f_3, a4.clone());
t_315 = k_strata_types_Resource_eq_ea274497_u(t_306.f_2.clone(), a5.clone());
{ let __nm_s = t_306.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_316 = __f0;
r_321 = 0u8;
}
__nm_Tstrata_types_Resource::C1 => {
{ let __nm_s = a5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_317 = __f0.clone();
r_319 = 1u8;
}
__nm_Tstrata_types_Resource::C1 => {
r_319 = 0u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_319 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_319 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_318 = __f0.clone();
r_319 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_321 = r_319;
}
__nm_Tstrata_types_Resource::C2 => {
r_321 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_321 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_320 = __f0;
r_321 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_322 = ((t_315) | (r_321));
t_323 = ((t_314) & (t_322));
t_324 = ((t_312) & (t_323));
if (t_324) != 0 {
{ let __nm_s = t_306.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
t_325 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1();
t_326 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e5a1ef4();
t_327 = t_306.f_0.f_0;
t_328 = k_strata_kernel_rules_authorize_needing_68404312_u_k899bcbf3();
t_329 = t_146.f_1.f_0.clone();
t_330 = __nm_cat(t_328, &*{t_329});
t_331 = __nm_cat(t_327, &*{t_330});
t_332 = __nm_cat(t_326, &*{t_331});
t_333 = k_strata_kernel_debug_types_Action_c1269c7d(a4.clone());
t_334 = k_strata_kernel_rules_authorize_needing_68404312_u_k8f2b1859();
t_335 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5.clone());
t_336 = __nm_cat(t_334, &*{t_335});
t_337 = __nm_cat(t_333, &*{t_336});
t_338 = k_strata_kernel_rules_authorize_needing_68404312_u_k36634858();
t_339 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_146.f_3.clone());
t_340 = __nm_cat(t_338, &*{t_339});
t_341 = __nm_cat(t_337, &*{t_340});
t_342 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_332, t_341);
t_343 = { let mut __t = t_325; let __v = t_342; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_344 = k_strata_kernel_rules_authorize_needing_68404312_u_kba399385();
t_345 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_343, f_2: t_344 };
r_416 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_345)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_346 = __f0;
t_347 = k_strata_kernel_expr_eval_1a19cd7b_u(v_346.clone(), x_8.clone());
{ let __nm_s = t_347;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_348 = __f0;
{ let __nm_s = v_348.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_355 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_349 = __f0.clone();
r_355 = v_349;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_350 = __f0.clone();
r_355 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_351 = __f0.clone();
r_355 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_352 = __f0.clone();
r_355 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_353 = __f0.clone();
r_355 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_354 = __f0.clone();
r_355 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_355) != 0 {
t_356 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1();
t_357 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e5a1ef4();
t_358 = t_306.f_0.f_0;
t_359 = k_strata_kernel_rules_authorize_needing_68404312_u_k899bcbf3();
t_360 = t_146.f_1.f_0.clone();
t_361 = __nm_cat(t_359, &*{t_360});
t_362 = __nm_cat(t_358, &*{t_361});
t_363 = __nm_cat(t_357, &*{t_362});
t_364 = k_strata_kernel_debug_types_Action_c1269c7d(a4.clone());
t_365 = k_strata_kernel_rules_authorize_needing_68404312_u_k8f2b1859();
t_366 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5.clone());
t_367 = __nm_cat(t_365, &*{t_366});
t_368 = __nm_cat(t_364, &*{t_367});
t_369 = k_strata_kernel_rules_authorize_needing_68404312_u_k36634858();
t_370 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_346);
t_371 = k_strata_kernel_rules_authorize_needing_68404312_u_k0bd4ddf5();
t_372 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_146.f_3.clone());
t_373 = __nm_cat(t_371, &*{t_372});
t_374 = __nm_cat(t_370, &*{t_373});
t_375 = __nm_cat(t_369, &*{t_374});
t_376 = __nm_cat(t_368, &*{t_375});
t_377 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_363, t_376);
t_378 = { let mut __t = t_356; let __v = t_377; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_379 = k_strata_kernel_rules_authorize_needing_68404312_u_kba399385();
t_380 = Tstd_Tuple3_77dd2460 { f_0: 1u8, f_1: t_378, f_2: t_379 };
r_397 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C0(t_380)) };
} else {
t_381 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e5a1ef4();
t_382 = t_306.f_0.f_0;
t_383 = k_strata_kernel_rules_authorize_needing_68404312_u_k899bcbf3();
t_384 = t_146.f_1.f_0.clone();
t_385 = __nm_cat(t_383, &*{t_384});
t_386 = __nm_cat(t_382, &*{t_385});
t_387 = __nm_cat(t_381, &*{t_386});
t_388 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_346);
t_389 = k_strata_kernel_rules_authorize_needing_68404312_u_k7ea3701d();
t_390 = k_strata_kernel_types_Value_is_null_1f043704(v_348);
if (t_390) != 0 {
r_391 = k_strata_kernel_rules_authorize_needing_68404312_u_k1dff8d12();
} else {
r_391 = k_strata_kernel_rules_authorize_needing_68404312_u_k0070bdc8();
}
t_392 = __nm_cat(t_389, &*{r_391});
t_393 = __nm_cat(t_388, &*{t_392});
t_394 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_387, t_393);
t_395 = { let mut __t = v_311.f_0; let __v = t_394; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_396 = Tstd_Tuple2_921eda06 { f_0: t_395, f_1: v_311.f_1 };
r_397 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_396)) };
}
r_415 = r_397;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_398 = __f0;
t_399 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e5a1ef4();
t_400 = t_306.f_0.f_0;
t_401 = k_strata_kernel_rules_authorize_needing_68404312_u_k899bcbf3();
t_402 = t_146.f_1.f_0.clone();
t_403 = __nm_cat(t_401, &*{t_402});
t_404 = __nm_cat(t_400, &*{t_403});
t_405 = __nm_cat(t_399, &*{t_404});
t_406 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_346.clone());
t_407 = k_strata_kernel_rules_authorize_needing_68404312_u_kdd472599();
t_408 = __nm_cat(t_407, &*{v_398.f_0});
t_409 = __nm_cat(t_406, &*{t_408});
t_410 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_405, t_409);
t_411 = { let mut __t = v_311.f_0; let __v = t_410; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
{ let __nm_s = v_311.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
r_413 = k_strata_kernel_expr_missing_d44c9965_u(v_346, x_8.clone());
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_412 = __f0;
r_413 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_412)) };
}
_ => {
__nm_trap();
}
}
}
t_414 = Tstd_Tuple2_921eda06 { f_0: t_411, f_1: r_413 };
r_415 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_414)) };
}
_ => {
__nm_trap();
}
}
}
r_416 = r_415;
}
_ => {
__nm_trap();
}
}
}
r_418 = r_416;
} else {
t_417 = Tstd_Tuple2_921eda06 { f_0: v_311.f_0, f_1: v_311.f_1 };
r_418 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_417)) };
}
r_419 = r_418;
}
_ => {
__nm_trap();
}
}
}
t_305 = r_419;
t_307 = (t_307).wrapping_add(1u64);
}
r_420 = t_305;
}
r_421 = r_420;
}
_ => {
__nm_trap();
}
}
}
r_434 = r_421;
} else {
t_422 = k_strata_kernel_rules_authorize_needing_68404312_u_k8d53cd17();
t_423 = t_146.f_1.f_0;
t_424 = __nm_cat(t_422, &*{t_423});
t_425 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_146.f_3);
t_426 = k_strata_kernel_rules_authorize_needing_68404312_u_k7ea3701d();
t_427 = k_strata_kernel_types_Value_is_null_1f043704(v_153);
if (t_427) != 0 {
r_428 = k_strata_kernel_rules_authorize_needing_68404312_u_k1dff8d12();
} else {
r_428 = k_strata_kernel_rules_authorize_needing_68404312_u_k0070bdc8();
}
t_429 = __nm_cat(t_426, &*{r_428});
t_430 = __nm_cat(t_425, &*{t_429});
t_431 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_424, t_430);
t_432 = { let mut __t = v_151.f_0; let __v = t_431; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
t_433 = Tstd_Tuple2_921eda06 { f_0: t_432, f_1: v_151.f_1 };
r_434 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_433)) };
}
r_448 = r_434;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_435 = __f0;
t_436 = k_strata_kernel_rules_authorize_needing_68404312_u_k8d53cd17();
t_437 = t_146.f_1.f_0;
t_438 = __nm_cat(t_436, &*{t_437});
t_439 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_146.f_3.clone());
t_440 = k_strata_kernel_rules_authorize_needing_68404312_u_kdd472599();
t_441 = __nm_cat(t_440, &*{v_435.f_0});
t_442 = __nm_cat(t_439, &*{t_441});
t_443 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_438, t_442);
t_444 = { let mut __t = v_151.f_0; let __v = t_443; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
{ let __nm_s = v_151.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
r_446 = k_strata_kernel_expr_missing_d44c9965_u(t_146.f_3, x_8.clone());
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_445 = __f0;
r_446 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_445)) };
}
_ => {
__nm_trap();
}
}
}
t_447 = Tstd_Tuple2_921eda06 { f_0: t_444, f_1: r_446 };
r_448 = Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_447)) };
}
_ => {
__nm_trap();
}
}
}
r_449 = r_448;
}
_ => {
__nm_trap();
}
}
}
t_145 = r_449;
t_147 = (t_147).wrapping_add(1u64);
}
x_450 = t_145;
{ let __nm_s = x_450;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e4a67d84::C0(__f0) => {
v_451 = __f0;
r_468 = v_451;
}
__nm_Tstrata_types_Result_e4a67d84::C1(__f0) => {
v_452 = __f0;
t_453 = __nm_bofu((((v_452.f_0.len() as u64)) as u128));
t_454 = Big::S(0i64);
t_455 = __nm_beq(t_453, t_454);
if (t_455) != 0 {
t_456 = k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1();
t_457 = k_strata_kernel_rules_authorize_needing_68404312_u_kdb19600b();
t_458 = k_strata_kernel_rules_authorize_needing_68404312_u_kdd99dd51();
t_459 = k_strata_kernel_debug_types_Action_c1269c7d(a4);
t_460 = k_strata_kernel_rules_authorize_needing_68404312_u_k8f2b1859();
t_461 = k_strata_kernel_debug_types_Resource_2b5dfc2e(a5);
t_462 = __nm_cat(t_460, &*{t_461});
t_463 = __nm_cat(t_459, &*{t_462});
t_464 = __nm_cat(t_458, &*{t_463});
t_465 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_457, t_464);
t_466 = { let mut __t = t_456; let __v = t_465; __nm_push("strata.kernel.rules.authorize_needing", &mut __t, __v); __t };
r_467 = Tstd_Tuple3_77dd2460 { f_0: 0u8, f_1: t_466, f_2: v_452.f_1 };
} else {
r_467 = Tstd_Tuple3_77dd2460 { f_0: 0u8, f_1: v_452.f_0, f_2: v_452.f_1 };
}
r_468 = r_467;
}
_ => {
__nm_trap();
}
}
}
r_469 = r_468;
}
r_470 = r_469;
}
return r_470;
}

fn k_strata_kernel_rules_authorize_needing_68404312_u_k0070bdc8__nm_init() -> Arc<String> {
return Arc::new(String::from("false"));
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_k0070bdc8() -> Arc<String> { __nm_konst(4145200877086342237u64, "k_strata_kernel_rules_authorize_needing_68404312_u_k0070bdc8", k_strata_kernel_rules_authorize_needing_68404312_u_k0070bdc8__nm_init) }

fn k_strata_kernel_rules_authorize_needing_68404312_u_k0bd4ddf5__nm_init() -> Arc<String> {
return Arc::new(String::from(" and "));
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_k0bd4ddf5() -> Arc<String> { __nm_konst(11156337472768265523u64, "k_strata_kernel_rules_authorize_needing_68404312_u_k0bd4ddf5", k_strata_kernel_rules_authorize_needing_68404312_u_k0bd4ddf5__nm_init) }

fn k_strata_kernel_rules_authorize_needing_68404312_u_k1dff8d12__nm_init() -> Arc<String> {
return Arc::new(String::from("null"));
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_k1dff8d12() -> Arc<String> { __nm_konst(12359101633232603823u64, "k_strata_kernel_rules_authorize_needing_68404312_u_k1dff8d12", k_strata_kernel_rules_authorize_needing_68404312_u_k1dff8d12__nm_init) }

fn k_strata_kernel_rules_authorize_needing_68404312_u_k1e5a1ef4__nm_init() -> Arc<String> {
return Arc::new(String::from("policy:"));
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_k1e5a1ef4() -> Arc<String> { __nm_konst(9722025594592190271u64, "k_strata_kernel_rules_authorize_needing_68404312_u_k1e5a1ef4", k_strata_kernel_rules_authorize_needing_68404312_u_k1e5a1ef4__nm_init) }

fn k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(8447906359761475390u64, "k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1", k_strata_kernel_rules_authorize_needing_68404312_u_k1e739fa1__nm_init) }

fn k_strata_kernel_rules_authorize_needing_68404312_u_k2ff5df98__nm_init() -> Arc<String> {
return Arc::new(String::from("permission:role"));
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_k2ff5df98() -> Arc<String> { __nm_konst(14464945206986623456u64, "k_strata_kernel_rules_authorize_needing_68404312_u_k2ff5df98", k_strata_kernel_rules_authorize_needing_68404312_u_k2ff5df98__nm_init) }

fn k_strata_kernel_rules_authorize_needing_68404312_u_k3194a195__nm_init() -> Tstrata_types_Result_e4a67d84 {
let mut t_0: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_1: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_2: Tstd_Tuple2_921eda06 = Tstd_Tuple2_921eda06::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_1 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_2 = Tstd_Tuple2_921eda06 { f_0: t_0, f_1: t_1 };
return Tstrata_types_Result_e4a67d84 { v: Arc::new(__nm_Tstrata_types_Result_e4a67d84::C1(t_2)) };
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_k3194a195() -> Tstrata_types_Result_e4a67d84 { __nm_konst(17418957381309506026u64, "k_strata_kernel_rules_authorize_needing_68404312_u_k3194a195", k_strata_kernel_rules_authorize_needing_68404312_u_k3194a195__nm_init) }

fn k_strata_kernel_rules_authorize_needing_68404312_u_k36634858__nm_init() -> Arc<String> {
return Arc::new(String::from(" where "));
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_k36634858() -> Arc<String> { __nm_konst(5991681564623886874u64, "k_strata_kernel_rules_authorize_needing_68404312_u_k36634858", k_strata_kernel_rules_authorize_needing_68404312_u_k36634858__nm_init) }

fn k_strata_kernel_rules_authorize_needing_68404312_u_k7ea3701d__nm_init() -> Arc<String> {
return Arc::new(String::from(" is "));
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_k7ea3701d() -> Arc<String> { __nm_konst(2309912958407187901u64, "k_strata_kernel_rules_authorize_needing_68404312_u_k7ea3701d", k_strata_kernel_rules_authorize_needing_68404312_u_k7ea3701d__nm_init) }

fn k_strata_kernel_rules_authorize_needing_68404312_u_k82400b0b__nm_init() -> Arc<Vec<Tstrata_types_ScopedRole>> {
return Arc::new(Vec::<Tstrata_types_ScopedRole>::new());
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_k82400b0b() -> Arc<Vec<Tstrata_types_ScopedRole>> { __nm_konst(11038445108330268015u64, "k_strata_kernel_rules_authorize_needing_68404312_u_k82400b0b", k_strata_kernel_rules_authorize_needing_68404312_u_k82400b0b__nm_init) }

fn k_strata_kernel_rules_authorize_needing_68404312_u_k899bcbf3__nm_init() -> Arc<String> {
return Arc::new(String::from(":scoped:"));
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_k899bcbf3() -> Arc<String> { __nm_konst(16320429251860205887u64, "k_strata_kernel_rules_authorize_needing_68404312_u_k899bcbf3", k_strata_kernel_rules_authorize_needing_68404312_u_k899bcbf3__nm_init) }

fn k_strata_kernel_rules_authorize_needing_68404312_u_k8d53cd17__nm_init() -> Arc<String> {
return Arc::new(String::from("scope:"));
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_k8d53cd17() -> Arc<String> { __nm_konst(10875325409773366752u64, "k_strata_kernel_rules_authorize_needing_68404312_u_k8d53cd17", k_strata_kernel_rules_authorize_needing_68404312_u_k8d53cd17__nm_init) }

fn k_strata_kernel_rules_authorize_needing_68404312_u_k8f2b1859__nm_init() -> Arc<String> {
return Arc::new(String::from(" on "));
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_k8f2b1859() -> Arc<String> { __nm_konst(4001090165363461909u64, "k_strata_kernel_rules_authorize_needing_68404312_u_k8f2b1859", k_strata_kernel_rules_authorize_needing_68404312_u_k8f2b1859__nm_init) }

fn k_strata_kernel_rules_authorize_needing_68404312_u_kb1419c47__nm_init() -> Arc<String> {
return Arc::new(String::from("policy:builtin_owner"));
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_kb1419c47() -> Arc<String> { __nm_konst(8935442599434117839u64, "k_strata_kernel_rules_authorize_needing_68404312_u_kb1419c47", k_strata_kernel_rules_authorize_needing_68404312_u_kb1419c47__nm_init) }

fn k_strata_kernel_rules_authorize_needing_68404312_u_kba399385__nm_init() -> Tstd_Option_d7d56b19 {
return Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_kba399385() -> Tstd_Option_d7d56b19 { __nm_konst(620715720161910066u64, "k_strata_kernel_rules_authorize_needing_68404312_u_kba399385", k_strata_kernel_rules_authorize_needing_68404312_u_kba399385__nm_init) }

fn k_strata_kernel_rules_authorize_needing_68404312_u_kda4e88df__nm_init() -> Arc<String> {
return Arc::new(String::from("permission:scoped:"));
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_kda4e88df() -> Arc<String> { __nm_konst(12665739548063462573u64, "k_strata_kernel_rules_authorize_needing_68404312_u_kda4e88df", k_strata_kernel_rules_authorize_needing_68404312_u_kda4e88df__nm_init) }

fn k_strata_kernel_rules_authorize_needing_68404312_u_kdb19600b__nm_init() -> Arc<String> {
return Arc::new(String::from("policy:none"));
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_kdb19600b() -> Arc<String> { __nm_konst(7272117904380682743u64, "k_strata_kernel_rules_authorize_needing_68404312_u_kdb19600b", k_strata_kernel_rules_authorize_needing_68404312_u_kdb19600b__nm_init) }

fn k_strata_kernel_rules_authorize_needing_68404312_u_kdd472599__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_kdd472599() -> Arc<String> { __nm_konst(504566632050098603u64, "k_strata_kernel_rules_authorize_needing_68404312_u_kdd472599", k_strata_kernel_rules_authorize_needing_68404312_u_kdd472599__nm_init) }

fn k_strata_kernel_rules_authorize_needing_68404312_u_kdd99dd51__nm_init() -> Arc<String> {
return Arc::new(String::from("no policy grants "));
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_kdd99dd51() -> Arc<String> { __nm_konst(9530241735457214508u64, "k_strata_kernel_rules_authorize_needing_68404312_u_kdd99dd51", k_strata_kernel_rules_authorize_needing_68404312_u_kdd99dd51__nm_init) }

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_l_138(mut cp_139: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_ScopedRole) -> u8 {
return k_strata_types_ObjectTypeId_eq_ee014195_u(a0.f_2, cp_139);
}

pub fn k_strata_kernel_rules_effective_permission_f4c239b6_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal) -> Tstd_Set_1aa56dfa {
let mut t_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_2: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_3: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_4: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_9: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
t_0 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.clone(), a1);
t_1 = k_std_set_elements_7ed4fff1(t_0);
t_2 = k_std_set_empty_8023d987();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.rules.effective_permissions");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_9 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(a0.f_5.clone(), t_4);
t_3 = k_std_set_union_b5836fc7_u(t_8, t_3, t_9);
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_kernel_rules_holds_any_eacfda35_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstd_Set_1aa56dfa) -> u8 {
let mut t_0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_2: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_3: u8 = 0u8;
let mut t_4: Big = Big::default();
let mut t_5: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_6: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_7: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_8: Big = Big::default();
let mut t_9: u8 = 0u8;
t_0 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.clone(), a1.clone());
t_2 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_3 = k_std_set_has_4580e789_u(t_0, t_1, t_2);
t_4 = Big::S(0i64);
t_5 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_rules_effective_permission_f4c239b6_u(a0, a1);
t_7 = k_std_set_inter_36593ffd_u(t_5, t_6, a2);
t_8 = k_std_set_size_39a57594(t_7);
t_9 = __nm_blt(t_4, t_8);
return ((t_3) | (t_9));
}

pub fn k_strata_kernel_rules_insufficient_f1fa08ec(mut a0: Tstrata_types_StateNeed) -> Tstrata_types_DomainError {
let mut x_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut x_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut x_4: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_5: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_8: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
x_0 = k_strata_kernel_debug_types_StateNeed_daab0f04(a0.clone());
t_1 = k_strata_kernel_rules_insufficient_f1fa08ec_k236e5818();
x_2 = __nm_cat(t_1, &*{x_0.clone()});
t_3 = k_strata_kernel_rules_insufficient_f1fa08ec_k91f12022();
x_4 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_3, x_0);
t_5 = k_strata_kernel_rules_insufficient_f1fa08ec_k687ebe90();
t_6 = k_strata_kernel_rules_insufficient_f1fa08ec_k28925ec0();
t_7 = { let mut __t = t_6; let __v = x_4; __nm_push("strata.kernel.rules.insufficient", &mut __t, __v); __t };
t_8 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(a0)) };
return Tstrata_types_DomainError { f_0: t_5, f_1: x_2, f_2: t_7, f_3: t_8 };
}

fn k_strata_kernel_rules_insufficient_f1fa08ec_k236e5818__nm_init() -> Arc<String> {
return Arc::new(String::from("the snapshot does not cover "));
}

pub fn k_strata_kernel_rules_insufficient_f1fa08ec_k236e5818() -> Arc<String> { __nm_konst(5558513628038339021u64, "k_strata_kernel_rules_insufficient_f1fa08ec_k236e5818", k_strata_kernel_rules_insufficient_f1fa08ec_k236e5818__nm_init) }

fn k_strata_kernel_rules_insufficient_f1fa08ec_k28925ec0__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_rules_insufficient_f1fa08ec_k28925ec0() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(2597513717678667290u64, "k_strata_kernel_rules_insufficient_f1fa08ec_k28925ec0", k_strata_kernel_rules_insufficient_f1fa08ec_k28925ec0__nm_init) }

fn k_strata_kernel_rules_insufficient_f1fa08ec_k687ebe90__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C20) };
}

pub fn k_strata_kernel_rules_insufficient_f1fa08ec_k687ebe90() -> Tstrata_types_ErrorKind { __nm_konst(7251607526572250002u64, "k_strata_kernel_rules_insufficient_f1fa08ec_k687ebe90", k_strata_kernel_rules_insufficient_f1fa08ec_k687ebe90__nm_init) }

fn k_strata_kernel_rules_insufficient_f1fa08ec_k91f12022__nm_init() -> Arc<String> {
return Arc::new(String::from("coverage"));
}

pub fn k_strata_kernel_rules_insufficient_f1fa08ec_k91f12022() -> Arc<String> { __nm_konst(10356109096033602842u64, "k_strata_kernel_rules_insufficient_f1fa08ec_k91f12022", k_strata_kernel_rules_insufficient_f1fa08ec_k91f12022__nm_init) }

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

pub fn k_strata_kernel_rules_missing_error_4c4b271b_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_expr_Env) -> Tstd_Option_6699705b {
let mut t_0: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_1: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_2: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_3: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
t_0 = k_strata_kernel_expr_missing_d44c9965_u(a0, a1);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
r_3 = k_strata_kernel_rules_missing_error_4c4b271b_u_k9787457f();
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_1 = __f0;
t_2 = k_strata_kernel_rules_insufficient_f1fa08ec(v_1);
r_3 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_2)) };
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

fn k_strata_kernel_rules_missing_error_4c4b271b_u_k9787457f__nm_init() -> Tstd_Option_6699705b {
return Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}

pub fn k_strata_kernel_rules_missing_error_4c4b271b_u_k9787457f() -> Tstd_Option_6699705b { __nm_konst(390999610932132876u64, "k_strata_kernel_rules_missing_error_4c4b271b_u_k9787457f", k_strata_kernel_rules_missing_error_4c4b271b_u_k9787457f__nm_init) }

pub fn k_strata_kernel_rules_role_capabilities_72752e36_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_RoleId) -> Tstd_Set_284063f7 {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_1: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut v_9: Arc<String> = Arc::new(String::new());
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut r_12: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(a0, a1);
t_2 = k_std_set_elements_900ebbb8(t_1);
t_3 = k_strata_kernel_rules_role_capabilities_72752e36_u_k07bb6011();
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.rules.role_capabilities");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Grant::C0(__f0) => {
v_9 = __f0;
r_12 = { let mut __t = t_4; let __v = v_9; __nm_push("strata.kernel.rules.role_capabilities", &mut __t, __v); __t };
}
__nm_Tstrata_types_Grant::C1(__f0, __f1) => {
v_10 = __f0;
v_11 = __f1;
r_12 = t_4;
}
_ => {
__nm_trap();
}
}
}
t_4 = r_12;
t_6 = (t_6).wrapping_add(1u64);
}
return k_std_set_of_array_7ceb5b19_u(t_0, t_4);
}

fn k_strata_kernel_rules_role_capabilities_72752e36_u_k07bb6011__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_rules_role_capabilities_72752e36_u_k07bb6011() -> Arc<Vec<Arc<String>>> { __nm_konst(4626918967660780979u64, "k_strata_kernel_rules_role_capabilities_72752e36_u_k07bb6011", k_strata_kernel_rules_role_capabilities_72752e36_u_k07bb6011__nm_init) }

pub fn k_strata_kernel_rules_roles_of_b70b3808_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal) -> Tstd_Set_a4e5261e {
let mut t_0: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_2: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
let mut x_3: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_5: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_6: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_7: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_8: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_8 = k_std_set_empty_1c7e9b02();
}
__nm_Tstrata_types_Principal::C1 => {
t_0 = k_strata_kernel_types_public_role_c2db6245(0u8);
r_8 = k_std_set_singleton_da42c43d(t_0);
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_1 = __f0;
x_2 = k_strata_kernel_automation_automation_role_d889f745_u(a0.f_5.clone(), v_1.clone());
{ let __nm_s = x_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c3522f9c::C0 => {
x_3 = k_strata_kernel_rules_assigned_roles_a8e09eeb_u(a0.f_6, a0.f_5, v_1);
t_4 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_types_public_role_c2db6245(0u8);
r_7 = k_std_set_insert_d807bca6_u(t_4, x_3, t_5);
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
v_6 = __f0;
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

pub fn k_strata_kernel_rules_validate_record_0aafab07_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_ObjectTypeDef, mut a3: Tstrata_types_Record, mut a4: Tstd_Option_f8e46209, mut a5: Tstrata_types_Principal, mut a6: Tstrata_types_Timestamp) -> Tstrata_types_Result_bdeb424f {
let mut x_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_2: Arc<String> = Arc::new(String::new());
let mut x_3: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_4: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut x_5: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_6: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_7: Arc<String> = Arc::new(String::new());
let mut x_8: Big = Big::default();
let mut x_9: Big = Big::default();
let mut x_10: Big = Big::default();
let mut t_11: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Tstrata_types_UniqueDef>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_15: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_16: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_17: u8 = 0u8;
let mut t_18: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut r_29: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_30: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_31: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_32: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_33: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_34: u64 = 0u64;
let mut t_35: u64 = 0u64;
let mut v_37: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_38: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_39: u8 = 0u8;
let mut t_40: u8 = 0u8;
let mut t_41: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut r_49: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_50: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_51: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_52: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_53: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_54: u64 = 0u64;
let mut t_55: u64 = 0u64;
let mut v_57: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut x_58: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut x_62: Arc<String> = Arc::new(String::new());
let mut t_63: u8 = 0u8;
let mut t_64: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut r_69: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut r_73: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut x_74: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_75: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_76: Big = Big::default();
let mut t_77: Big = Big::default();
let mut t_78: u8 = 0u8;
let mut t_79: u8 = 0u8;
let mut t_80: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Big = Big::default();
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_90: u8 = 0u8;
let mut t_91: u8 = 0u8;
let mut t_92: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut x_106: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_107: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_108: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_109: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_110: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_111: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_112: u64 = 0u64;
let mut t_113: u64 = 0u64;
let mut t_115: u8 = 0u8;
let mut t_116: u8 = 0u8;
let mut r_117: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_118: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_119: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut x_120: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: Arc<String> = Arc::new(String::new());
let mut v_124: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_125: u8 = 0u8;
let mut t_126: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<String> = Arc::new(String::new());
let mut t_130: u64 = 0u64;
let mut t_131: Big = Big::default();
let mut t_132: Arc<String> = Arc::new(String::new());
let mut t_133: Arc<String> = Arc::new(String::new());
let mut t_134: Arc<String> = Arc::new(String::new());
let mut t_135: Arc<String> = Arc::new(String::new());
let mut t_136: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_137: Arc<String> = Arc::new(String::new());
let mut t_138: Arc<String> = Arc::new(String::new());
let mut t_139: Arc<String> = Arc::new(String::new());
let mut r_140: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut r_141: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut v_142: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_143: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut r_144: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_145: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_146: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_147: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_148: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_149: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_150: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_151: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_152: u64 = 0u64;
let mut t_153: u64 = 0u64;
let mut v_155: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_156: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_157: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_158: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_159: Arc<String> = Arc::new(String::new());
let mut t_160: Arc<String> = Arc::new(String::new());
let mut t_161: Arc<String> = Arc::new(String::new());
let mut t_162: Arc<String> = Arc::new(String::new());
let mut t_163: Big = Big::default();
let mut t_164: Arc<String> = Arc::new(String::new());
let mut t_165: Arc<String> = Arc::new(String::new());
let mut t_166: Arc<String> = Arc::new(String::new());
let mut t_167: Arc<String> = Arc::new(String::new());
let mut t_168: Arc<String> = Arc::new(String::new());
let mut t_169: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut v_170: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_171: Arc<String> = Arc::new(String::new());
let mut t_172: Arc<String> = Arc::new(String::new());
let mut t_173: Arc<String> = Arc::new(String::new());
let mut t_174: Arc<String> = Arc::new(String::new());
let mut t_175: Big = Big::default();
let mut t_176: Arc<String> = Arc::new(String::new());
let mut t_177: Arc<String> = Arc::new(String::new());
let mut t_178: Arc<String> = Arc::new(String::new());
let mut t_179: Arc<String> = Arc::new(String::new());
let mut t_180: Arc<String> = Arc::new(String::new());
let mut t_181: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut r_182: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_183: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_184: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_185: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_186: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut r_187: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_188: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_189: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut r_190: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut r_191: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_192: Arc<String> = Arc::new(String::new());
let mut t_193: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_194: Arc<String> = Arc::new(String::new());
let mut t_195: Arc<String> = Arc::new(String::new());
let mut t_196: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut r_197: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut r_198: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_199: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_200: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_201: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_202: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_203: u64 = 0u64;
let mut t_204: u64 = 0u64;
let mut v_206: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_207: Tstd_Option_d7450b5e = Tstd_Option_d7450b5e::__nm_zero();
let mut t_208: Tstd_Option_d7450b5e = Tstd_Option_d7450b5e::__nm_zero();
let mut t_209: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_210: u64 = 0u64;
let mut t_211: u64 = 0u64;
let mut v_213: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_214: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_215: u8 = 0u8;
let mut t_216: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_217: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_218: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut r_219: Tstd_Option_d7450b5e = Tstd_Option_d7450b5e::__nm_zero();
let mut r_220: Tstd_Option_d7450b5e = Tstd_Option_d7450b5e::__nm_zero();
let mut v_221: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_222: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_223: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_224: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_225: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_226: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_227: u64 = 0u64;
let mut t_228: u64 = 0u64;
let mut t_230: u8 = 0u8;
let mut t_231: u8 = 0u8;
let mut r_232: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_233: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_234: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut x_235: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_236: Arc<String> = Arc::new(String::new());
let mut t_237: Arc<String> = Arc::new(String::new());
let mut t_238: Arc<String> = Arc::new(String::new());
let mut t_239: Arc<String> = Arc::new(String::new());
let mut t_240: Arc<String> = Arc::new(String::new());
let mut t_241: Arc<String> = Arc::new(String::new());
let mut t_242: Arc<String> = Arc::new(String::new());
let mut v_243: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_244: u8 = 0u8;
let mut t_245: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_246: Arc<String> = Arc::new(String::new());
let mut t_247: Arc<String> = Arc::new(String::new());
let mut t_248: Arc<String> = Arc::new(String::new());
let mut t_249: Arc<String> = Arc::new(String::new());
let mut t_250: Arc<String> = Arc::new(String::new());
let mut t_251: Arc<String> = Arc::new(String::new());
let mut t_252: Arc<String> = Arc::new(String::new());
let mut t_253: u64 = 0u64;
let mut t_254: Big = Big::default();
let mut t_255: Arc<String> = Arc::new(String::new());
let mut t_256: Arc<String> = Arc::new(String::new());
let mut t_257: Arc<String> = Arc::new(String::new());
let mut t_258: Arc<String> = Arc::new(String::new());
let mut t_259: Arc<String> = Arc::new(String::new());
let mut t_260: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_261: Arc<String> = Arc::new(String::new());
let mut t_262: Arc<String> = Arc::new(String::new());
let mut t_263: Arc<String> = Arc::new(String::new());
let mut t_264: Arc<String> = Arc::new(String::new());
let mut t_265: Arc<String> = Arc::new(String::new());
let mut t_266: Arc<String> = Arc::new(String::new());
let mut t_267: Arc<String> = Arc::new(String::new());
let mut t_268: Arc<String> = Arc::new(String::new());
let mut r_269: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut r_270: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut v_271: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_272: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut r_273: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_274: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_275: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_276: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_277: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_278: u64 = 0u64;
let mut t_279: u64 = 0u64;
let mut v_281: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_282: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_283: u8 = 0u8;
let mut v_284: i64 = 0i64;
let mut v_285: Arc<String> = Arc::new(String::new());
let mut x_286: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_287: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_288: u8 = 0u8;
let mut t_289: Arc<String> = Arc::new(String::new());
let mut t_290: Arc<String> = Arc::new(String::new());
let mut t_291: Arc<String> = Arc::new(String::new());
let mut t_292: Arc<String> = Arc::new(String::new());
let mut t_293: Arc<String> = Arc::new(String::new());
let mut t_294: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_295: Arc<String> = Arc::new(String::new());
let mut t_296: Arc<String> = Arc::new(String::new());
let mut t_297: Arc<String> = Arc::new(String::new());
let mut t_298: Arc<String> = Arc::new(String::new());
let mut t_299: Arc<String> = Arc::new(String::new());
let mut r_300: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut v_301: i64 = 0i64;
let mut v_302: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_303: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_304: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_305: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_306: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_307: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_308: Big = Big::default();
let mut t_309: Big = Big::default();
let mut t_310: u8 = 0u8;
let mut x_311: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_312: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_313: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_314: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_315: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_316: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_317: Arc<Vec<Tstrata_types_ConstraintDef>> = Arc::new(Vec::new());
let mut t_318: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_319: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_320: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_321: u64 = 0u64;
let mut t_322: u64 = 0u64;
let mut v_324: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut x_325: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut t_326: Arc<String> = Arc::new(String::new());
let mut t_327: Arc<String> = Arc::new(String::new());
let mut t_328: Arc<String> = Arc::new(String::new());
let mut t_329: Arc<String> = Arc::new(String::new());
let mut t_330: Arc<String> = Arc::new(String::new());
let mut x_331: Arc<String> = Arc::new(String::new());
let mut v_332: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_333: u8 = 0u8;
let mut v_334: i64 = 0i64;
let mut v_335: Arc<String> = Arc::new(String::new());
let mut v_336: i64 = 0i64;
let mut v_337: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_338: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_339: u8 = 0u8;
let mut t_340: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_341: Arc<String> = Arc::new(String::new());
let mut t_342: Arc<String> = Arc::new(String::new());
let mut t_343: Arc<String> = Arc::new(String::new());
let mut t_344: Arc<String> = Arc::new(String::new());
let mut t_345: Arc<String> = Arc::new(String::new());
let mut t_346: Arc<String> = Arc::new(String::new());
let mut t_347: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_348: Arc<String> = Arc::new(String::new());
let mut t_349: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut r_350: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_351: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_352: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_353: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_354: Arc<String> = Arc::new(String::new());
let mut t_355: Arc<String> = Arc::new(String::new());
let mut t_356: Arc<String> = Arc::new(String::new());
let mut t_357: Arc<String> = Arc::new(String::new());
let mut t_358: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut v_359: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_360: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut r_361: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_362: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_363: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut r_364: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_365: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_366: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
x_0 = a0.f_0.clone();
x_1 = a2.f_0.clone();
x_2 = x_1.f_0.clone();
x_3 = a2.f_2.clone();
x_4 = a2.f_3.clone();
x_5 = a3.f_6.clone();
x_6 = a3.f_0.clone();
t_7 = k_strata_kernel_json_str_types_Record_07f4e56f(a3.clone());
x_8 = __nm_bofu(((__nm_sblen(&*{t_7})) as u128));
x_9 = k_strata_kernel_limits_MAX_RECORD_BYTES_71423516(0u8);
x_10 = k_strata_kernel_limits_MAX_UNIQUE_BYTES_068b4933(0u8);
t_11 = k_strata_kernel_schema_TenantSchema_workfl_9b00cdb7_u(a1, x_1.clone());
t_12 = k_strata_kernel_definitions_uniques_78652d1e(a2);
t_13 = k_std_map_values_e3472a93(x_3.clone());
t_14 = k_std_map_keys_4df52101(x_5);
t_15 = k_strata_kernel_rules_validate_record_0aafab07_u_k47fac581();
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_16 = __f0;
t_17 = __nm_blt(x_9.clone(), x_8.clone());
if (t_17) != 0 {
t_18 = k_strata_kernel_rules_validate_record_0aafab07_u_k43ce1928();
t_19 = k_strata_kernel_rules_validate_record_0aafab07_u_k427834a2();
t_20 = __nm_cat(t_19, &*{x_2.clone()});
t_21 = k_strata_kernel_rules_validate_record_0aafab07_u_k94aae7a2();
t_22 = __nm_bdec(x_8);
t_23 = k_strata_kernel_rules_validate_record_0aafab07_u_ka6c86450();
t_24 = __nm_bdec(x_9);
t_25 = __nm_cat(t_23, &*{t_24});
t_26 = __nm_cat(t_22, &*{t_25});
t_27 = __nm_cat(t_21, &*{t_26});
t_28 = k_strata_kernel_rules_Validation_fail_38a7897f_u(v_16, t_18, t_20, t_27);
r_29 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_28)) };
} else {
r_29 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_16)) };
}
r_31 = r_29;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_30 = __f0;
r_31 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_30)) };
}
_ => {
__nm_trap();
}
}
}
t_32 = r_31;
t_34 = 0u64;
t_35 = (t_14.len() as u64);
'l_L_36: loop {
__nm_tick("strata.kernel.rules.validate_record");
if ((((t_34) >= (t_35)) as u8)) != 0 {
break 'l_L_36;
} else {
}
t_33 = t_14[__nm_ix(t_34)].clone();
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_37 = __f0;
t_38 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_39 = k_std_map_has_e02d1ba1_u(t_38, x_3.clone(), t_33.clone());
t_40 = ((t_39) ^ (1u8));
if (t_40) != 0 {
t_41 = k_strata_kernel_rules_validate_record_0aafab07_u_k840af07d();
t_42 = k_strata_kernel_rules_validate_record_0aafab07_u_k64c67119();
t_43 = k_strata_kernel_rules_validate_record_0aafab07_u_k51047f83();
t_44 = __nm_cat(t_43, &*{t_33.f_0});
t_45 = __nm_cat(x_2.clone(), &*{t_44});
t_46 = __nm_cat(t_42, &*{t_45});
t_47 = k_strata_kernel_rules_validate_record_0aafab07_u_k235313d9();
t_48 = k_strata_kernel_rules_Validation_fail_38a7897f_u(v_37, t_41, t_46, t_47);
r_49 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_48)) };
} else {
r_49 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_37)) };
}
r_51 = r_49;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_50 = __f0;
r_51 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_50)) };
}
_ => {
__nm_trap();
}
}
}
t_32 = r_51;
t_34 = (t_34).wrapping_add(1u64);
}
t_52 = t_32;
t_54 = 0u64;
t_55 = (t_13.len() as u64);
'l_L_56: loop {
__nm_tick("strata.kernel.rules.validate_record");
if ((((t_54) >= (t_55)) as u8)) != 0 {
break 'l_L_56;
} else {
}
t_53 = t_13[__nm_ix(t_54)].clone();
{ let __nm_s = t_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_57 = __f0;
x_58 = k_strata_kernel_state_Record_get_4ef205d7_u(a3.clone(), t_53.f_0.clone());
t_59 = k_strata_kernel_rules_validate_record_0aafab07_u_k51047f83();
t_60 = t_53.f_0.f_0.clone();
t_61 = __nm_cat(t_59, &*{t_60});
x_62 = __nm_cat(x_2.clone(), &*{t_61});
t_63 = k_strata_kernel_types_Value_is_null_1f043704(x_58.clone());
if (t_63) != 0 {
if (t_53.f_3) != 0 {
t_64 = k_strata_kernel_rules_validate_record_0aafab07_u_kd7231710();
t_65 = k_strata_kernel_rules_validate_record_0aafab07_u_k88d48ad1();
t_66 = __nm_cat(t_65, &*{x_62});
t_67 = k_strata_kernel_rules_validate_record_0aafab07_u_k6117eefa();
t_68 = k_strata_kernel_rules_Validation_fail_38a7897f_u(v_57, t_64, t_66, t_67);
r_69 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_68)) };
} else {
r_69 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_57)) };
}
r_198 = r_69;
} else {
if (t_53.f_3) != 0 {
t_70 = k_strata_kernel_rules_validate_record_0aafab07_u_k88d48ad1();
t_71 = __nm_cat(t_70, &*{x_62.clone()});
t_72 = k_strata_kernel_rules_validate_record_0aafab07_u_k97f15be3();
r_73 = k_strata_kernel_rules_Validation_pass_d5a88897_u(v_57, t_71, t_72);
} else {
r_73 = v_57;
}
x_74 = r_73;
t_75 = k_strata_kernel_limits_value_problem_5fb13762(x_58.clone());
{ let __nm_s = t_75;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_76 = k_strata_kernel_limits_MAX_UNIQUE_BYTES_068b4933(0u8);
t_77 = k_strata_kernel_limits_encoded_len_e589fe17(x_58.clone());
t_78 = __nm_blt(t_76, t_77);
t_79 = ((t_53.f_4.clone()) & (t_78));
if (t_79) != 0 {
t_80 = k_strata_kernel_rules_validate_record_0aafab07_u_k43ce1928();
t_81 = k_strata_kernel_rules_validate_record_0aafab07_u_k7c510f29();
t_82 = __nm_cat(t_81, &*{x_62});
t_83 = k_strata_kernel_rules_validate_record_0aafab07_u_k6563ec63();
t_84 = k_strata_kernel_limits_MAX_UNIQUE_BYTES_068b4933(0u8);
t_85 = __nm_bdec(t_84);
t_86 = k_strata_kernel_rules_validate_record_0aafab07_u_ke79cf139();
t_87 = __nm_cat(t_85, &*{t_86});
t_88 = __nm_cat(t_83, &*{t_87});
t_89 = k_strata_kernel_rules_Validation_fail_38a7897f_u(x_74, t_80, t_82, t_88);
r_191 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_89)) };
} else {
t_90 = k_strata_kernel_types_FieldType_admits_1f78a871_u(t_53.f_2.clone(), x_58.clone());
t_91 = ((t_90) ^ (1u8));
if (t_91) != 0 {
t_92 = k_strata_kernel_rules_validate_record_0aafab07_u_k49cbffca();
t_93 = k_strata_kernel_rules_validate_record_0aafab07_u_k0f223210();
t_94 = __nm_cat(t_93, &*{x_62});
t_95 = k_strata_kernel_rules_validate_record_0aafab07_u_kc9dcdda3();
t_96 = k_strata_kernel_types_FieldType_name_f8696b0f(t_53.f_2);
t_97 = k_strata_kernel_rules_validate_record_0aafab07_u_kd6f0955f();
t_98 = k_strata_kernel_types_Value_kind_9a8444fc(x_58);
t_99 = __nm_cat(t_97, &*{t_98});
t_100 = __nm_cat(t_96, &*{t_99});
t_101 = __nm_cat(t_95, &*{t_100});
t_102 = k_strata_kernel_rules_Validation_fail_38a7897f_u(x_74, t_92, t_94, t_101);
r_190 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_102)) };
} else {
t_103 = k_strata_kernel_rules_validate_record_0aafab07_u_k0f223210();
t_104 = __nm_cat(t_103, &*{x_62.clone()});
t_105 = k_strata_kernel_types_FieldType_name_f8696b0f(t_53.f_2.clone());
x_106 = k_strata_kernel_rules_Validation_pass_d5a88897_u(x_74, t_104, t_105);
if (t_53.f_4) != 0 {
t_107 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u(a0.clone(), x_1.clone(), t_53.f_0, x_58.clone());
{ let __nm_s = t_107;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_108 = __f0;
t_109 = k_strata_kernel_rules_validate_record_0aafab07_u_k989505b3();
t_110 = t_109;
t_112 = 0u64;
t_113 = (v_108.len() as u64);
'l_L_114: loop {
__nm_tick("strata.kernel.rules.validate_record");
if ((((t_112) >= (t_113)) as u8)) != 0 {
break 'l_L_114;
} else {
}
t_111 = v_108[__nm_ix(t_112)].clone();
{ let __nm_s = t_110.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_115 = k_strata_types_RecordId_eq_5262f089_u(t_111.f_0.clone(), x_6.clone());
t_116 = ((t_115) ^ (1u8));
if (t_116) != 0 {
r_117 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_111)) };
} else {
r_117 = k_strata_kernel_rules_validate_record_0aafab07_u_k989505b3();
}
r_119 = r_117;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_118 = __f0.clone();
r_119 = t_110;
}
_ => {
__nm_trap();
}
}
}
t_110 = r_119;
t_112 = (t_112).wrapping_add(1u64);
}
x_120 = t_110;
{ let __nm_s = x_120;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
t_121 = k_strata_kernel_rules_validate_record_0aafab07_u_k7c8354f6();
t_122 = __nm_cat(t_121, &*{x_62.clone()});
t_123 = k_strata_kernel_rules_validate_record_0aafab07_u_k06253bb4();
r_141 = k_strata_kernel_rules_Validation_pass_d5a88897_u(x_106, t_122, t_123);
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_124 = __f0;
t_125 = k_strata_kernel_read_visible_a84b410e_u(x_0.clone(), a5.clone(), v_124.clone(), a6.clone());
if (t_125) != 0 {
t_126 = k_strata_kernel_rules_validate_record_0aafab07_u_k13ebfd93();
t_127 = k_strata_kernel_rules_validate_record_0aafab07_u_k7c8354f6();
t_128 = __nm_cat(t_127, &*{x_62.clone()});
t_129 = k_strata_kernel_rules_validate_record_0aafab07_u_k446e00fe();
t_130 = v_124.f_0.f_0;
t_131 = __nm_bofu(((t_130) as u128));
t_132 = __nm_bdec(t_131);
t_133 = k_strata_kernel_rules_validate_record_0aafab07_u_k5a5ce336();
t_134 = __nm_cat(t_132, &*{t_133});
t_135 = __nm_cat(t_129, &*{t_134});
r_140 = k_strata_kernel_rules_Validation_fail_38a7897f_u(x_106, t_126, t_128, t_135);
} else {
t_136 = k_strata_kernel_rules_validate_record_0aafab07_u_k13ebfd93();
t_137 = k_strata_kernel_rules_validate_record_0aafab07_u_k7c8354f6();
t_138 = __nm_cat(t_137, &*{x_62.clone()});
t_139 = k_strata_kernel_rules_validate_record_0aafab07_u_k4e330862();
r_140 = k_strata_kernel_rules_Validation_fail_38a7897f_u(x_106, t_136, t_138, t_139);
}
r_141 = r_140;
}
_ => {
__nm_trap();
}
}
}
r_143 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(r_141)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_142 = __f0;
r_143 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_142)) };
}
_ => {
__nm_trap();
}
}
}
r_144 = r_143;
} else {
r_144 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(x_106)) };
}
{ let __nm_s = r_144;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_145 = __f0;
t_146 = k_strata_kernel_types_FieldType_ref_target_01044950(t_53.f_2);
{ let __nm_s = t_146;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_187 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_145)) };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_147 = __f0;
t_148 = k_strata_kernel_types_refs_in_8ba8161a(x_58);
t_149 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_145)) };
t_150 = t_149;
t_152 = 0u64;
t_153 = (t_148.len() as u64);
'l_L_154: loop {
__nm_tick("strata.kernel.rules.validate_record");
if ((((t_152) >= (t_153)) as u8)) != 0 {
break 'l_L_154;
} else {
}
t_151 = t_148[__nm_ix(t_152)].clone();
{ let __nm_s = t_150;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_155 = __f0;
t_156 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a0.clone(), v_147.f_0.clone(), t_151.clone());
{ let __nm_s = t_156;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_157 = __f0;
{ let __nm_s = v_157;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
t_158 = k_strata_kernel_rules_validate_record_0aafab07_u_k2985d24b();
t_159 = k_strata_kernel_rules_validate_record_0aafab07_u_k8444a1e0();
t_160 = __nm_cat(t_159, &*{x_62.clone()});
t_161 = v_147.f_0.f_0.clone();
t_162 = k_strata_kernel_rules_validate_record_0aafab07_u_k570828f3();
t_163 = __nm_bofu(((t_151.f_0) as u128));
t_164 = __nm_bdec(t_163);
t_165 = k_strata_kernel_rules_validate_record_0aafab07_u_k2b391e9b();
t_166 = __nm_cat(t_164, &*{t_165});
t_167 = __nm_cat(t_162, &*{t_166});
t_168 = __nm_cat(t_161, &*{t_167});
t_169 = k_strata_kernel_rules_Validation_fail_38a7897f_u(v_155, t_158, t_160, t_168);
r_182 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_169)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_170 = __f0;
t_171 = k_strata_kernel_rules_validate_record_0aafab07_u_k8444a1e0();
t_172 = __nm_cat(t_171, &*{x_62.clone()});
t_173 = v_147.f_0.f_0.clone();
t_174 = k_strata_kernel_rules_validate_record_0aafab07_u_k570828f3();
t_175 = __nm_bofu(((t_151.f_0) as u128));
t_176 = __nm_bdec(t_175);
t_177 = k_strata_kernel_rules_validate_record_0aafab07_u_k88f2a789();
t_178 = __nm_cat(t_176, &*{t_177});
t_179 = __nm_cat(t_174, &*{t_178});
t_180 = __nm_cat(t_173, &*{t_179});
t_181 = k_strata_kernel_rules_Validation_pass_d5a88897_u(v_155, t_172, t_180);
r_182 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_181)) };
}
_ => {
__nm_trap();
}
}
}
r_184 = r_182;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_183 = __f0;
r_184 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_183)) };
}
_ => {
__nm_trap();
}
}
}
r_186 = r_184;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_185 = __f0;
r_186 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_185)) };
}
_ => {
__nm_trap();
}
}
}
t_150 = r_186;
t_152 = (t_152).wrapping_add(1u64);
}
r_187 = t_150;
}
_ => {
__nm_trap();
}
}
}
r_189 = r_187;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_188 = __f0;
r_189 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_188)) };
}
_ => {
__nm_trap();
}
}
}
r_190 = r_189;
}
r_191 = r_190;
}
r_197 = r_191;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_192 = __f0;
t_193 = k_strata_kernel_rules_validate_record_0aafab07_u_k43ce1928();
t_194 = k_strata_kernel_rules_validate_record_0aafab07_u_k484c7c34();
t_195 = __nm_cat(t_194, &*{x_62});
t_196 = k_strata_kernel_rules_Validation_fail_38a7897f_u(x_74, t_193, t_195, v_192);
r_197 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_196)) };
}
_ => {
__nm_trap();
}
}
}
r_198 = r_197;
}
r_200 = r_198;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_199 = __f0;
r_200 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_199)) };
}
_ => {
__nm_trap();
}
}
}
t_52 = r_200;
t_54 = (t_54).wrapping_add(1u64);
}
t_201 = t_52;
t_203 = 0u64;
t_204 = (t_12.len() as u64);
'l_L_205: loop {
__nm_tick("strata.kernel.rules.validate_record");
if ((((t_203) >= (t_204)) as u8)) != 0 {
break 'l_L_205;
} else {
}
t_202 = t_12[__nm_ix(t_203)].clone();
{ let __nm_s = t_201;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_206 = __f0;
t_207 = k_strata_kernel_rules_validate_record_0aafab07_u_kbee29186();
t_208 = t_207;
t_210 = 0u64;
t_211 = (t_202.f_1.len() as u64);
'l_L_212: loop {
__nm_tick("strata.kernel.rules.validate_record");
if ((((t_210) >= (t_211)) as u8)) != 0 {
break 'l_L_212;
} else {
}
t_209 = t_202.f_1[__nm_ix(t_210)].clone();
{ let __nm_s = t_208;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7450b5e::C0 => {
r_220 = k_strata_kernel_rules_validate_record_0aafab07_u_k5831656e();
}
__nm_Tstd_Option_d7450b5e::C1(__f0) => {
v_213 = __f0;
t_214 = k_strata_kernel_state_Record_get_4ef205d7_u(a3.clone(), t_209.clone());
t_215 = k_strata_kernel_types_Value_is_null_1f043704(t_214);
if (t_215) != 0 {
r_219 = k_strata_kernel_rules_validate_record_0aafab07_u_k5831656e();
} else {
t_216 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_217 = k_strata_kernel_state_Record_get_4ef205d7_u(a3.clone(), t_209.clone());
t_218 = k_std_map_insert_a112722b_u(t_216, v_213, t_209, t_217);
r_219 = Tstd_Option_d7450b5e { v: Arc::new(__nm_Tstd_Option_d7450b5e::C1(t_218)) };
}
r_220 = r_219;
}
_ => {
__nm_trap();
}
}
}
t_208 = r_220;
t_210 = (t_210).wrapping_add(1u64);
}
{ let __nm_s = t_208;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7450b5e::C0 => {
r_273 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_206)) };
}
__nm_Tstd_Option_d7450b5e::C1(__f0) => {
v_221 = __f0;
t_222 = k_strata_kernel_rules_Lookup_by_fields_172f92bc_u(a0.clone(), x_1.clone(), v_221);
{ let __nm_s = t_222;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_223 = __f0;
t_224 = k_strata_kernel_rules_validate_record_0aafab07_u_k989505b3();
t_225 = t_224;
t_227 = 0u64;
t_228 = (v_223.len() as u64);
'l_L_229: loop {
__nm_tick("strata.kernel.rules.validate_record");
if ((((t_227) >= (t_228)) as u8)) != 0 {
break 'l_L_229;
} else {
}
t_226 = v_223[__nm_ix(t_227)].clone();
{ let __nm_s = t_225.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_230 = k_strata_types_RecordId_eq_5262f089_u(t_226.f_0.clone(), x_6.clone());
t_231 = ((t_230) ^ (1u8));
if (t_231) != 0 {
r_232 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_226)) };
} else {
r_232 = k_strata_kernel_rules_validate_record_0aafab07_u_k989505b3();
}
r_234 = r_232;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_233 = __f0.clone();
r_234 = t_225;
}
_ => {
__nm_trap();
}
}
}
t_225 = r_234;
t_227 = (t_227).wrapping_add(1u64);
}
x_235 = t_225;
{ let __nm_s = x_235;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
t_236 = k_strata_kernel_rules_validate_record_0aafab07_u_k7c8354f6();
t_237 = k_strata_kernel_rules_validate_record_0aafab07_u_k51047f83();
t_238 = t_202.f_0.f_0;
t_239 = __nm_cat(t_237, &*{t_238});
t_240 = __nm_cat(x_2.clone(), &*{t_239});
t_241 = __nm_cat(t_236, &*{t_240});
t_242 = k_strata_kernel_rules_validate_record_0aafab07_u_k1be093a7();
r_270 = k_strata_kernel_rules_Validation_pass_d5a88897_u(v_206, t_241, t_242);
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_243 = __f0;
t_244 = k_strata_kernel_read_visible_a84b410e_u(x_0.clone(), a5.clone(), v_243.clone(), a6.clone());
if (t_244) != 0 {
t_245 = k_strata_kernel_rules_validate_record_0aafab07_u_k13ebfd93();
t_246 = k_strata_kernel_rules_validate_record_0aafab07_u_k7c8354f6();
t_247 = k_strata_kernel_rules_validate_record_0aafab07_u_k51047f83();
t_248 = t_202.f_0.f_0;
t_249 = __nm_cat(t_247, &*{t_248});
t_250 = __nm_cat(x_2.clone(), &*{t_249});
t_251 = __nm_cat(t_246, &*{t_250});
t_252 = k_strata_kernel_rules_validate_record_0aafab07_u_kc04256ea();
t_253 = v_243.f_0.f_0;
t_254 = __nm_bofu(((t_253) as u128));
t_255 = __nm_bdec(t_254);
t_256 = k_strata_kernel_rules_validate_record_0aafab07_u_k79b03224();
t_257 = __nm_cat(t_255, &*{t_256});
t_258 = __nm_cat(t_252, &*{t_257});
t_259 = __nm_cat(t_202.f_2, &*{t_258});
r_269 = k_strata_kernel_rules_Validation_fail_38a7897f_u(v_206, t_245, t_251, t_259);
} else {
t_260 = k_strata_kernel_rules_validate_record_0aafab07_u_k13ebfd93();
t_261 = k_strata_kernel_rules_validate_record_0aafab07_u_k7c8354f6();
t_262 = k_strata_kernel_rules_validate_record_0aafab07_u_k51047f83();
t_263 = t_202.f_0.f_0;
t_264 = __nm_cat(t_262, &*{t_263});
t_265 = __nm_cat(x_2.clone(), &*{t_264});
t_266 = __nm_cat(t_261, &*{t_265});
t_267 = k_strata_kernel_rules_validate_record_0aafab07_u_k73185e30();
t_268 = __nm_cat(t_202.f_2, &*{t_267});
r_269 = k_strata_kernel_rules_Validation_fail_38a7897f_u(v_206, t_260, t_266, t_268);
}
r_270 = r_269;
}
_ => {
__nm_trap();
}
}
}
r_272 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(r_270)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_271 = __f0;
r_272 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_271)) };
}
_ => {
__nm_trap();
}
}
}
r_273 = r_272;
}
_ => {
__nm_trap();
}
}
}
r_275 = r_273;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_274 = __f0;
r_275 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_274)) };
}
_ => {
__nm_trap();
}
}
}
t_201 = r_275;
t_203 = (t_203).wrapping_add(1u64);
}
t_276 = t_201;
t_278 = 0u64;
t_279 = (t_11.len() as u64);
'l_L_280: loop {
__nm_tick("strata.kernel.rules.validate_record");
if ((((t_278) >= (t_279)) as u8)) != 0 {
break 'l_L_280;
} else {
}
t_277 = t_11[__nm_ix(t_278)].clone();
{ let __nm_s = t_276;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_281 = __f0;
t_282 = k_strata_kernel_state_Record_get_4ef205d7_u(a3.clone(), t_277.f_2.clone());
{ let __nm_s = t_282;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_304 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_281)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_283 = __f0;
r_304 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_281)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_284 = __f0;
r_304 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_281)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_285 = __f0;
x_286 = k_strata_kernel_schema_WorkflowDef_states_4fe6fe87(t_277.clone());
t_287 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_288 = k_std_set_has_d3ea80de_u(t_287, x_286, v_285.clone());
if (t_288) != 0 {
t_289 = k_strata_kernel_rules_validate_record_0aafab07_u_k9d82f5b0();
t_290 = t_277.f_0.f_0;
t_291 = __nm_cat(t_289, &*{t_290});
t_292 = k_strata_kernel_rules_validate_record_0aafab07_u_k6ea105a9();
t_293 = __nm_cat(v_285, &*{t_292});
r_300 = k_strata_kernel_rules_Validation_pass_d5a88897_u(v_281, t_291, t_293);
} else {
t_294 = k_strata_kernel_rules_validate_record_0aafab07_u_ka0dcb426();
t_295 = k_strata_kernel_rules_validate_record_0aafab07_u_k9d82f5b0();
t_296 = t_277.f_0.f_0;
t_297 = __nm_cat(t_295, &*{t_296});
t_298 = k_strata_kernel_rules_validate_record_0aafab07_u_ka0ef953b();
t_299 = __nm_cat(v_285, &*{t_298});
r_300 = k_strata_kernel_rules_Validation_fail_38a7897f_u(v_281, t_294, t_297, t_299);
}
r_304 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(r_300)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_301 = __f0;
r_304 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_281)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_302 = __f0;
r_304 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_281)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_303 = __f0;
r_304 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_281)) };
}
_ => {
__nm_trap();
}
}
}
r_306 = r_304;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_305 = __f0;
r_306 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_305)) };
}
_ => {
__nm_trap();
}
}
}
t_276 = r_306;
t_278 = (t_278).wrapping_add(1u64);
}
{ let __nm_s = t_276;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_307 = __f0;
t_308 = __nm_bofu((((v_307.f_1.len() as u64)) as u128));
t_309 = Big::S(0i64);
t_310 = __nm_beq(t_308, t_309);
if (t_310) != 0 {
x_311 = k_strata_kernel_rules_roles_of_b70b3808_u(x_0, a5.clone());
t_312 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a3.clone())) };
t_313 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a3)) };
t_314 = k_std_map_empty_a5915e25();
t_315 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a0)) };
x_316 = Tstrata_kernel_expr_Env { f_0: t_312, f_1: a4, f_2: t_313, f_3: t_314, f_4: a6, f_5: a5, f_6: x_311, f_7: t_315 };
t_317 = k_std_map_values_8ee93d36(x_4);
t_318 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_307)) };
t_319 = t_318;
t_321 = 0u64;
t_322 = (t_317.len() as u64);
'l_L_323: loop {
__nm_tick("strata.kernel.rules.validate_record");
if ((((t_321) >= (t_322)) as u8)) != 0 {
break 'l_L_323;
} else {
}
t_320 = t_317[__nm_ix(t_321)].clone();
{ let __nm_s = t_319;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_324 = __f0;
x_325 = k_strata_kernel_expr_eval_1a19cd7b_u(t_320.f_1.clone(), x_316.clone());
t_326 = k_strata_kernel_rules_validate_record_0aafab07_u_kc368af49();
t_327 = k_strata_kernel_rules_validate_record_0aafab07_u_k51047f83();
t_328 = t_320.f_0.f_0;
t_329 = __nm_cat(t_327, &*{t_328});
t_330 = __nm_cat(x_2.clone(), &*{t_329});
x_331 = __nm_cat(t_326, &*{t_330});
{ let __nm_s = x_325;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_332 = __f0;
{ let __nm_s = v_332;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_339 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_333 = __f0;
r_339 = ((v_333) ^ (1u8));
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_334 = __f0;
r_339 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_335 = __f0;
r_339 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_336 = __f0;
r_339 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_337 = __f0;
r_339 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_338 = __f0;
r_339 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_339) != 0 {
t_340 = k_strata_kernel_rules_validate_record_0aafab07_u_kfe40659f();
t_341 = k_strata_kernel_rules_validate_record_0aafab07_u_k298b56c2();
t_342 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_320.f_1);
t_343 = k_strata_kernel_rules_validate_record_0aafab07_u_k372a6c29();
t_344 = __nm_cat(t_342, &*{t_343});
t_345 = __nm_cat(t_341, &*{t_344});
t_346 = __nm_cat(t_320.f_2, &*{t_345});
t_347 = k_strata_kernel_rules_Validation_fail_38a7897f_u(v_324, t_340, x_331, t_346);
r_350 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_347)) };
} else {
t_348 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_320.f_1);
t_349 = k_strata_kernel_rules_Validation_pass_d5a88897_u(v_324, x_331, t_348);
r_350 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_349)) };
}
r_361 = r_350;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_351 = __f0;
t_352 = k_strata_kernel_rules_missing_error_4c4b271b_u(t_320.f_1.clone(), x_316.clone());
{ let __nm_s = t_352;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
t_353 = k_strata_kernel_rules_validate_record_0aafab07_u_k95708fc0();
t_354 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_320.f_1);
t_355 = k_strata_kernel_rules_validate_record_0aafab07_u_k6caee88a();
t_356 = __nm_cat(t_355, &*{v_351.f_0});
t_357 = __nm_cat(t_354, &*{t_356});
t_358 = k_strata_kernel_rules_Validation_fail_38a7897f_u(v_324, t_353, x_331, t_357);
r_360 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_358)) };
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_359 = __f0;
r_360 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_359)) };
}
_ => {
__nm_trap();
}
}
}
r_361 = r_360;
}
_ => {
__nm_trap();
}
}
}
r_363 = r_361;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_362 = __f0;
r_363 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_362)) };
}
_ => {
__nm_trap();
}
}
}
t_319 = r_363;
t_321 = (t_321).wrapping_add(1u64);
}
r_364 = t_319;
} else {
r_364 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_307)) };
}
r_366 = r_364;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_365 = __f0;
r_366 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_365)) };
}
_ => {
__nm_trap();
}
}
}
return r_366;
}

fn k_strata_kernel_rules_validate_record_0aafab07_u_k06253bb4__nm_init() -> Arc<String> {
return Arc::new(String::from("no other record has this value"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k06253bb4() -> Arc<String> { __nm_konst(17768308217972808922u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k06253bb4", k_strata_kernel_rules_validate_record_0aafab07_u_k06253bb4__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k0f223210__nm_init() -> Arc<String> {
return Arc::new(String::from("type:"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k0f223210() -> Arc<String> { __nm_konst(13341947786540735472u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k0f223210", k_strata_kernel_rules_validate_record_0aafab07_u_k0f223210__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k13ebfd93__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C12) };
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k13ebfd93() -> Tstrata_types_ErrorKind { __nm_konst(11497081579761187548u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k13ebfd93", k_strata_kernel_rules_validate_record_0aafab07_u_k13ebfd93__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k1be093a7__nm_init() -> Arc<String> {
return Arc::new(String::from("no other record has these values"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k1be093a7() -> Arc<String> { __nm_konst(3266561397098108283u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k1be093a7", k_strata_kernel_rules_validate_record_0aafab07_u_k1be093a7__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k235313d9__nm_init() -> Arc<String> {
return Arc::new(String::from("no such field"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k235313d9() -> Arc<String> { __nm_konst(7360058095529739320u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k235313d9", k_strata_kernel_rules_validate_record_0aafab07_u_k235313d9__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k2985d24b__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C13) };
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k2985d24b() -> Tstrata_types_ErrorKind { __nm_konst(10509733872857901491u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k2985d24b", k_strata_kernel_rules_validate_record_0aafab07_u_k2985d24b__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k298b56c2__nm_init() -> Arc<String> {
return Arc::new(String::from(" ["));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k298b56c2() -> Arc<String> { __nm_konst(14546055837919138789u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k298b56c2", k_strata_kernel_rules_validate_record_0aafab07_u_k298b56c2__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k2b391e9b__nm_init() -> Arc<String> {
return Arc::new(String::from(" does not exist"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k2b391e9b() -> Arc<String> { __nm_konst(5479048724049318667u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k2b391e9b", k_strata_kernel_rules_validate_record_0aafab07_u_k2b391e9b__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k372a6c29__nm_init() -> Arc<String> {
return Arc::new(String::from("]"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k372a6c29() -> Arc<String> { __nm_konst(13919200647036285083u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k372a6c29", k_strata_kernel_rules_validate_record_0aafab07_u_k372a6c29__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k427834a2__nm_init() -> Arc<String> {
return Arc::new(String::from("limit:record:"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k427834a2() -> Arc<String> { __nm_konst(6895616357985638239u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k427834a2", k_strata_kernel_rules_validate_record_0aafab07_u_k427834a2__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k43ce1928__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k43ce1928() -> Tstrata_types_ErrorKind { __nm_konst(11652616230393940422u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k43ce1928", k_strata_kernel_rules_validate_record_0aafab07_u_k43ce1928__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k446e00fe__nm_init() -> Arc<String> {
return Arc::new(String::from("record "));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k446e00fe() -> Arc<String> { __nm_konst(2442021931857528211u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k446e00fe", k_strata_kernel_rules_validate_record_0aafab07_u_k446e00fe__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k47fac581__nm_init() -> Tstrata_types_Result_bdeb424f {
let mut t_0: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_kernel_rules_Failure>> = Arc::new(Vec::new());
let mut t_2: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_1 = Arc::new(Vec::<Tstrata_kernel_rules_Failure>::new());
t_2 = Tstrata_kernel_rules_Validation { f_0: t_0, f_1: t_1 };
return Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_2)) };
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k47fac581() -> Tstrata_types_Result_bdeb424f { __nm_konst(689587416955492919u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k47fac581", k_strata_kernel_rules_validate_record_0aafab07_u_k47fac581__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k484c7c34__nm_init() -> Arc<String> {
return Arc::new(String::from("limit:"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k484c7c34() -> Arc<String> { __nm_konst(16502883511310071625u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k484c7c34", k_strata_kernel_rules_validate_record_0aafab07_u_k484c7c34__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k49cbffca__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C9) };
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k49cbffca() -> Tstrata_types_ErrorKind { __nm_konst(2519670481250134221u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k49cbffca", k_strata_kernel_rules_validate_record_0aafab07_u_k49cbffca__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k4e330862__nm_init() -> Arc<String> {
return Arc::new(String::from("another record already has this value"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k4e330862() -> Arc<String> { __nm_konst(14786918657188846762u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k4e330862", k_strata_kernel_rules_validate_record_0aafab07_u_k4e330862__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k51047f83__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k51047f83() -> Arc<String> { __nm_konst(12648985841339310438u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k51047f83", k_strata_kernel_rules_validate_record_0aafab07_u_k51047f83__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k570828f3__nm_init() -> Arc<String> {
return Arc::new(String::from(" "));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k570828f3() -> Arc<String> { __nm_konst(18162859035872547276u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k570828f3", k_strata_kernel_rules_validate_record_0aafab07_u_k570828f3__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k5831656e__nm_init() -> Tstd_Option_d7450b5e {
return Tstd_Option_d7450b5e { v: Arc::new(__nm_Tstd_Option_d7450b5e::C0) };
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k5831656e() -> Tstd_Option_d7450b5e { __nm_konst(13836338373909344757u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k5831656e", k_strata_kernel_rules_validate_record_0aafab07_u_k5831656e__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k5a5ce336__nm_init() -> Arc<String> {
return Arc::new(String::from(" already has this value"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k5a5ce336() -> Arc<String> { __nm_konst(4820333335766522431u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k5a5ce336", k_strata_kernel_rules_validate_record_0aafab07_u_k5a5ce336__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k6117eefa__nm_init() -> Arc<String> {
return Arc::new(String::from("a value is required"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k6117eefa() -> Arc<String> { __nm_konst(4934493982806179623u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k6117eefa", k_strata_kernel_rules_validate_record_0aafab07_u_k6117eefa__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k64c67119__nm_init() -> Arc<String> {
return Arc::new(String::from("field:"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k64c67119() -> Arc<String> { __nm_konst(5955572065261442148u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k64c67119", k_strata_kernel_rules_validate_record_0aafab07_u_k64c67119__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k6563ec63__nm_init() -> Arc<String> {
return Arc::new(String::from("a value in a unique field is at most "));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k6563ec63() -> Arc<String> { __nm_konst(16113791944114492179u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k6563ec63", k_strata_kernel_rules_validate_record_0aafab07_u_k6563ec63__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k6caee88a__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k6caee88a() -> Arc<String> { __nm_konst(11703012978360434160u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k6caee88a", k_strata_kernel_rules_validate_record_0aafab07_u_k6caee88a__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k6ea105a9__nm_init() -> Arc<String> {
return Arc::new(String::from(" is a state"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k6ea105a9() -> Arc<String> { __nm_konst(14207666339974927089u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k6ea105a9", k_strata_kernel_rules_validate_record_0aafab07_u_k6ea105a9__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k73185e30__nm_init() -> Arc<String> {
return Arc::new(String::from(": another record already has these values"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k73185e30() -> Arc<String> { __nm_konst(9744346839654859500u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k73185e30", k_strata_kernel_rules_validate_record_0aafab07_u_k73185e30__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k79b03224__nm_init() -> Arc<String> {
return Arc::new(String::from(" already has these values"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k79b03224() -> Arc<String> { __nm_konst(5092462513376404459u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k79b03224", k_strata_kernel_rules_validate_record_0aafab07_u_k79b03224__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k7c510f29__nm_init() -> Arc<String> {
return Arc::new(String::from("limit:unique:"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k7c510f29() -> Arc<String> { __nm_konst(131200516161752893u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k7c510f29", k_strata_kernel_rules_validate_record_0aafab07_u_k7c510f29__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k7c8354f6__nm_init() -> Arc<String> {
return Arc::new(String::from("unique:"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k7c8354f6() -> Arc<String> { __nm_konst(13934537189306124798u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k7c8354f6", k_strata_kernel_rules_validate_record_0aafab07_u_k7c8354f6__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k840af07d__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C5) };
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k840af07d() -> Tstrata_types_ErrorKind { __nm_konst(2798117800988751030u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k840af07d", k_strata_kernel_rules_validate_record_0aafab07_u_k840af07d__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k8444a1e0__nm_init() -> Arc<String> {
return Arc::new(String::from("reference:"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k8444a1e0() -> Arc<String> { __nm_konst(16134791344714748516u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k8444a1e0", k_strata_kernel_rules_validate_record_0aafab07_u_k8444a1e0__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k88d48ad1__nm_init() -> Arc<String> {
return Arc::new(String::from("required:"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k88d48ad1() -> Arc<String> { __nm_konst(1863592150660588144u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k88d48ad1", k_strata_kernel_rules_validate_record_0aafab07_u_k88d48ad1__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k88f2a789__nm_init() -> Arc<String> {
return Arc::new(String::from(" exists"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k88f2a789() -> Arc<String> { __nm_konst(2038154512732451379u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k88f2a789", k_strata_kernel_rules_validate_record_0aafab07_u_k88f2a789__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k94aae7a2__nm_init() -> Arc<String> {
return Arc::new(String::from("a record of "));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k94aae7a2() -> Arc<String> { __nm_konst(7797608295426506087u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k94aae7a2", k_strata_kernel_rules_validate_record_0aafab07_u_k94aae7a2__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k95708fc0__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k95708fc0() -> Tstrata_types_ErrorKind { __nm_konst(9744397181888756577u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k95708fc0", k_strata_kernel_rules_validate_record_0aafab07_u_k95708fc0__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k97f15be3__nm_init() -> Arc<String> {
return Arc::new(String::from("present"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k97f15be3() -> Arc<String> { __nm_konst(11480227023452452442u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k97f15be3", k_strata_kernel_rules_validate_record_0aafab07_u_k97f15be3__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k989505b3__nm_init() -> Tstd_Option_f8e46209 {
return Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k989505b3() -> Tstd_Option_f8e46209 { __nm_konst(10794211315328135856u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k989505b3", k_strata_kernel_rules_validate_record_0aafab07_u_k989505b3__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_k9d82f5b0__nm_init() -> Arc<String> {
return Arc::new(String::from("workflow_state:"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_k9d82f5b0() -> Arc<String> { __nm_konst(8748704484951080082u64, "k_strata_kernel_rules_validate_record_0aafab07_u_k9d82f5b0", k_strata_kernel_rules_validate_record_0aafab07_u_k9d82f5b0__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_ka0dcb426__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C15) };
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_ka0dcb426() -> Tstrata_types_ErrorKind { __nm_konst(11395321032296334339u64, "k_strata_kernel_rules_validate_record_0aafab07_u_ka0dcb426", k_strata_kernel_rules_validate_record_0aafab07_u_ka0dcb426__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_ka0ef953b__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a state"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_ka0ef953b() -> Arc<String> { __nm_konst(13440881487370051603u64, "k_strata_kernel_rules_validate_record_0aafab07_u_ka0ef953b", k_strata_kernel_rules_validate_record_0aafab07_u_ka0ef953b__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_ka6c86450__nm_init() -> Arc<String> {
return Arc::new(String::from(" bytes is larger than the maximum of "));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_ka6c86450() -> Arc<String> { __nm_konst(18207506433724322772u64, "k_strata_kernel_rules_validate_record_0aafab07_u_ka6c86450", k_strata_kernel_rules_validate_record_0aafab07_u_ka6c86450__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_kbee29186__nm_init() -> Tstd_Option_d7450b5e {
let mut t_0: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
t_0 = k_std_map_empty_4af37d18();
return Tstd_Option_d7450b5e { v: Arc::new(__nm_Tstd_Option_d7450b5e::C1(t_0)) };
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_kbee29186() -> Tstd_Option_d7450b5e { __nm_konst(6305442283326538475u64, "k_strata_kernel_rules_validate_record_0aafab07_u_kbee29186", k_strata_kernel_rules_validate_record_0aafab07_u_kbee29186__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_kc04256ea__nm_init() -> Arc<String> {
return Arc::new(String::from(": record "));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_kc04256ea() -> Arc<String> { __nm_konst(10335849520049473035u64, "k_strata_kernel_rules_validate_record_0aafab07_u_kc04256ea", k_strata_kernel_rules_validate_record_0aafab07_u_kc04256ea__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_kc368af49__nm_init() -> Arc<String> {
return Arc::new(String::from("constraint:"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_kc368af49() -> Arc<String> { __nm_konst(1458089155076188563u64, "k_strata_kernel_rules_validate_record_0aafab07_u_kc368af49", k_strata_kernel_rules_validate_record_0aafab07_u_kc368af49__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_kc9dcdda3__nm_init() -> Arc<String> {
return Arc::new(String::from("expected "));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_kc9dcdda3() -> Arc<String> { __nm_konst(9768352822506402111u64, "k_strata_kernel_rules_validate_record_0aafab07_u_kc9dcdda3", k_strata_kernel_rules_validate_record_0aafab07_u_kc9dcdda3__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_kd6f0955f__nm_init() -> Arc<String> {
return Arc::new(String::from(", found "));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_kd6f0955f() -> Arc<String> { __nm_konst(1510365619174386103u64, "k_strata_kernel_rules_validate_record_0aafab07_u_kd6f0955f", k_strata_kernel_rules_validate_record_0aafab07_u_kd6f0955f__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_kd7231710__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C10) };
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_kd7231710() -> Tstrata_types_ErrorKind { __nm_konst(12211127953957900852u64, "k_strata_kernel_rules_validate_record_0aafab07_u_kd7231710", k_strata_kernel_rules_validate_record_0aafab07_u_kd7231710__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_ke79cf139__nm_init() -> Arc<String> {
return Arc::new(String::from(" bytes encoded"));
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_ke79cf139() -> Arc<String> { __nm_konst(6807999815463724883u64, "k_strata_kernel_rules_validate_record_0aafab07_u_ke79cf139", k_strata_kernel_rules_validate_record_0aafab07_u_ke79cf139__nm_init) }

fn k_strata_kernel_rules_validate_record_0aafab07_u_kfe40659f__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u_kfe40659f() -> Tstrata_types_ErrorKind { __nm_konst(17606726586335684898u64, "k_strata_kernel_rules_validate_record_0aafab07_u_kfe40659f", k_strata_kernel_rules_validate_record_0aafab07_u_kfe40659f__nm_init) }

pub fn k_strata_kernel_schema_ObjectAction_of_55de556e(mut a0: Tstrata_types_Action) -> Tstd_Option_bdfa7315 {
let mut r_0: Tstd_Option_bdfa7315 = Tstd_Option_bdfa7315::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Action::C0 => {
r_0 = k_strata_kernel_schema_ObjectAction_of_55de556e_k4e088376();
}
__nm_Tstrata_types_Action::C1 => {
r_0 = k_strata_kernel_schema_ObjectAction_of_55de556e_kddeb661a();
}
__nm_Tstrata_types_Action::C2 => {
r_0 = k_strata_kernel_schema_ObjectAction_of_55de556e_k41de97d7();
}
__nm_Tstrata_types_Action::C3 => {
r_0 = k_strata_kernel_schema_ObjectAction_of_55de556e_kf987e83f();
}
__nm_Tstrata_types_Action::C4 => {
r_0 = k_strata_kernel_schema_ObjectAction_of_55de556e_k0254088d();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_schema_ObjectAction_of_55de556e_k0254088d__nm_init() -> Tstd_Option_bdfa7315 {
return Tstd_Option_bdfa7315 { v: Arc::new(__nm_Tstd_Option_bdfa7315::C0) };
}

pub fn k_strata_kernel_schema_ObjectAction_of_55de556e_k0254088d() -> Tstd_Option_bdfa7315 { __nm_konst(17827525065311061474u64, "k_strata_kernel_schema_ObjectAction_of_55de556e_k0254088d", k_strata_kernel_schema_ObjectAction_of_55de556e_k0254088d__nm_init) }

fn k_strata_kernel_schema_ObjectAction_of_55de556e_k41de97d7__nm_init() -> Tstd_Option_bdfa7315 {
let mut t_0: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
t_0 = Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C2) };
return Tstd_Option_bdfa7315 { v: Arc::new(__nm_Tstd_Option_bdfa7315::C1(t_0)) };
}

pub fn k_strata_kernel_schema_ObjectAction_of_55de556e_k41de97d7() -> Tstd_Option_bdfa7315 { __nm_konst(9343370096209977048u64, "k_strata_kernel_schema_ObjectAction_of_55de556e_k41de97d7", k_strata_kernel_schema_ObjectAction_of_55de556e_k41de97d7__nm_init) }

fn k_strata_kernel_schema_ObjectAction_of_55de556e_k4e088376__nm_init() -> Tstd_Option_bdfa7315 {
let mut t_0: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
t_0 = Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C0) };
return Tstd_Option_bdfa7315 { v: Arc::new(__nm_Tstd_Option_bdfa7315::C1(t_0)) };
}

pub fn k_strata_kernel_schema_ObjectAction_of_55de556e_k4e088376() -> Tstd_Option_bdfa7315 { __nm_konst(1030310632874102227u64, "k_strata_kernel_schema_ObjectAction_of_55de556e_k4e088376", k_strata_kernel_schema_ObjectAction_of_55de556e_k4e088376__nm_init) }

fn k_strata_kernel_schema_ObjectAction_of_55de556e_kddeb661a__nm_init() -> Tstd_Option_bdfa7315 {
let mut t_0: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
t_0 = Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C1) };
return Tstd_Option_bdfa7315 { v: Arc::new(__nm_Tstd_Option_bdfa7315::C1(t_0)) };
}

pub fn k_strata_kernel_schema_ObjectAction_of_55de556e_kddeb661a() -> Tstd_Option_bdfa7315 { __nm_konst(12584472640925866287u64, "k_strata_kernel_schema_ObjectAction_of_55de556e_kddeb661a", k_strata_kernel_schema_ObjectAction_of_55de556e_kddeb661a__nm_init) }

fn k_strata_kernel_schema_ObjectAction_of_55de556e_kf987e83f__nm_init() -> Tstd_Option_bdfa7315 {
let mut t_0: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
t_0 = Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C3) };
return Tstd_Option_bdfa7315 { v: Arc::new(__nm_Tstd_Option_bdfa7315::C1(t_0)) };
}

pub fn k_strata_kernel_schema_ObjectAction_of_55de556e_kf987e83f() -> Tstd_Option_bdfa7315 { __nm_konst(16573335805822100717u64, "k_strata_kernel_schema_ObjectAction_of_55de556e_kf987e83f", k_strata_kernel_schema_ObjectAction_of_55de556e_kf987e83f__nm_init) }

pub fn k_strata_kernel_schema_Permission_grants_2675fc16(mut a0: Tstrata_types_Permission) -> Arc<Vec<Tstrata_types_Grant>> {
let mut v_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstd_Set_ce3f58bf = Tstd_Set_ce3f58bf::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_ObjectAction>> = Arc::new(Vec::new());
let mut t_8: Arc<dyn Fn(Tstrata_types_ObjectAction) -> Tstrata_types_Grant> = (Arc::new(|_p0: Tstrata_types_ObjectAction| -> Tstrata_types_Grant { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectAction) -> Tstrata_types_Grant>);
let mut t_9: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut r_13: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Permission::C0(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_schema_Permission_grants_2675fc16_k4a961006();
t_2 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(v_0)) };
r_13 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.schema.Permission.grants", &mut __t, __v); __t };
}
__nm_Tstrata_types_Permission::C1(__f0, __f1) => {
v_3 = __f0;
v_4 = __f1;
t_5 = k_std_set_elements_1cbeed7f(v_4);
t_8 = { let __c0 = v_3; (Arc::new(move |_a0: Tstrata_types_ObjectAction| -> Tstrata_types_Grant { k_strata_kernel_schema_Permission_grants_2675fc16_l_6(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectAction) -> Tstrata_types_Grant>) };
t_9 = Arc::new(Vec::<Tstrata_types_Grant>::new());
t_10 = 0u64;
t_11 = (t_5.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.schema.Permission.grants");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
{ let __v = (&*(t_8.clone()))(t_5[__nm_ix(t_10)].clone()); __nm_push("strata.kernel.schema.Permission.grants", &mut t_9, __v); }
t_10 = (t_10).wrapping_add(1u64);
}
r_13 = t_9;
}
_ => {
__nm_trap();
}
}
}
return r_13;
}

fn k_strata_kernel_schema_Permission_grants_2675fc16_k4a961006__nm_init() -> Arc<Vec<Tstrata_types_Grant>> {
return Arc::new(Vec::<Tstrata_types_Grant>::new());
}

pub fn k_strata_kernel_schema_Permission_grants_2675fc16_k4a961006() -> Arc<Vec<Tstrata_types_Grant>> { __nm_konst(17351212199364627816u64, "k_strata_kernel_schema_Permission_grants_2675fc16_k4a961006", k_strata_kernel_schema_Permission_grants_2675fc16_k4a961006__nm_init) }

pub fn k_strata_kernel_schema_Permission_grants_2675fc16_l_6(mut cp_7: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_ObjectAction) -> Tstrata_types_Grant {
return Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(cp_7, a0)) };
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

pub fn k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_RoleId) -> Tstd_Set_1aa56dfa {
let mut v_0: Tstd_Map_31574068 = Tstd_Map_31574068::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut r_2: Tstd_Option_236bd226 = Tstd_Option_236bd226::__nm_zero();
let mut x_3: Tstd_Option_236bd226 = Tstd_Option_236bd226::__nm_zero();
let mut v_4: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut r_5: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut x_6: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_9: Tstrata_types_Permission = Tstrata_types_Permission::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut x_14: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_15: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
{ let __nm_s = a0.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d6ed177d::C0 => {
r_2 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_k0f8a36df();
}
__nm_Tstd_Option_d6ed177d::C1(__f0) => {
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
r_2 = k_std_map_get_98514bb9_u(t_1, v_0, a1);
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
{ let __nm_s = x_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_236bd226::C0 => {
r_5 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_ka28eb796();
}
__nm_Tstd_Option_236bd226::C1(__f0) => {
v_4 = __f0;
r_5 = v_4;
}
_ => {
__nm_trap();
}
}
}
x_6 = r_5;
t_7 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_k52bede0e();
t_8 = t_7;
t_10 = 0u64;
t_11 = (x_6.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.schema.TenantSchema.grants_of");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = x_6[__nm_ix(t_10)].clone();
t_13 = k_strata_kernel_schema_Permission_grants_2675fc16(t_9);
t_8 = k_std_array_concat_24c5c3a1_u(t_8, t_13);
t_10 = (t_10).wrapping_add(1u64);
}
x_14 = t_8;
t_15 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
return k_std_set_of_array_893d8d87_u(t_15, x_14);
}

fn k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_k0f8a36df__nm_init() -> Tstd_Option_236bd226 {
return Tstd_Option_236bd226 { v: Arc::new(__nm_Tstd_Option_236bd226::C0) };
}

pub fn k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_k0f8a36df() -> Tstd_Option_236bd226 { __nm_konst(1652723229077667527u64, "k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_k0f8a36df", k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_k0f8a36df__nm_init) }

fn k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_k52bede0e__nm_init() -> Arc<Vec<Tstrata_types_Grant>> {
return Arc::new(Vec::<Tstrata_types_Grant>::new());
}

pub fn k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_k52bede0e() -> Arc<Vec<Tstrata_types_Grant>> { __nm_konst(1743301634182450429u64, "k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_k52bede0e", k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_k52bede0e__nm_init) }

fn k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_ka28eb796__nm_init() -> Arc<Vec<Tstrata_types_Permission>> {
return Arc::new(Vec::<Tstrata_types_Permission>::new());
}

pub fn k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_ka28eb796() -> Arc<Vec<Tstrata_types_Permission>> { __nm_konst(5342158373203208226u64, "k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_ka28eb796", k_strata_kernel_schema_TenantSchema_grants_85ea400e_u_ka28eb796__nm_init) }

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_1: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut x_2: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Big = Big::default();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Big = Big::default();
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut x_16: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_17: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_18: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Big = Big::default();
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Big = Big::default();
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut x_31: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_32: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_33: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: u8 = 0u8;
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Big = Big::default();
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Big = Big::default();
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut x_46: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_47: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_48: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_49: Arc<Vec<Tstrata_types_QueryDef>> = Arc::new(Vec::new());
let mut t_50: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_51: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_52: u64 = 0u64;
let mut t_53: u64 = 0u64;
let mut v_55: u32 = 0u32;
let mut t_56: u8 = 0u8;
let mut t_57: u32 = 0u32;
let mut t_58: u8 = 0u8;
let mut t_59: u8 = 0u8;
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: u32 = 0u32;
let mut t_66: Big = Big::default();
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut x_69: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_70: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_71: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_72: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_73: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_74: Tstrata_types_TreeDef = Tstrata_types_TreeDef::__nm_zero();
let mut t_75: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_76: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_77: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_78: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_79: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_80: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_81: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_82: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_83: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_84: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_85: u8 = 0u8;
let mut t_86: Tstd_Tuple2_63fbd647 = Tstd_Tuple2_63fbd647::__nm_zero();
let mut r_87: Tstd_Option_5cf8fb16 = Tstd_Option_5cf8fb16::__nm_zero();
let mut r_88: Tstd_Option_5cf8fb16 = Tstd_Option_5cf8fb16::__nm_zero();
let mut v_89: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_90: Tstd_Option_5cf8fb16 = Tstd_Option_5cf8fb16::__nm_zero();
let mut r_91: Tstd_Option_5cf8fb16 = Tstd_Option_5cf8fb16::__nm_zero();
let mut x_92: Tstd_Option_5cf8fb16 = Tstd_Option_5cf8fb16::__nm_zero();
let mut v_93: Tstd_Tuple2_63fbd647 = Tstd_Tuple2_63fbd647::__nm_zero();
let mut t_94: u8 = 0u8;
let mut r_95: u8 = 0u8;
let mut t_96: u8 = 0u8;
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut x_107: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_108: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_109: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_110: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_111: u8 = 0u8;
let mut t_112: u8 = 0u8;
let mut t_113: Arc<String> = Arc::new(String::new());
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<String> = Arc::new(String::new());
let mut x_121: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_122: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_123: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_124: u8 = 0u8;
let mut t_125: u32 = 0u32;
let mut t_126: u8 = 0u8;
let mut t_127: u8 = 0u8;
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<String> = Arc::new(String::new());
let mut t_130: Arc<String> = Arc::new(String::new());
let mut t_131: Arc<String> = Arc::new(String::new());
let mut t_132: Arc<String> = Arc::new(String::new());
let mut t_133: u32 = 0u32;
let mut t_134: Big = Big::default();
let mut t_135: Arc<String> = Arc::new(String::new());
let mut t_136: Arc<String> = Arc::new(String::new());
let mut x_137: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_138: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_139: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_140: Big = Big::default();
let mut t_141: Big = Big::default();
let mut t_142: u8 = 0u8;
let mut t_143: u8 = 0u8;
let mut v_144: u32 = 0u32;
let mut r_145: u8 = 0u8;
let mut t_146: u8 = 0u8;
let mut v_147: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut r_148: u8 = 0u8;
let mut t_149: u8 = 0u8;
let mut t_150: Arc<String> = Arc::new(String::new());
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: Arc<String> = Arc::new(String::new());
let mut t_154: Arc<String> = Arc::new(String::new());
let mut x_155: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_156: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_157: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_158: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_159: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_160: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_161: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_162: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_163: Arc<Vec<Tstrata_types_ObjectTypeDef>> = Arc::new(Vec::new());
let mut t_164: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_165: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_166: u64 = 0u64;
let mut t_167: u64 = 0u64;
let mut t_169: Big = Big::default();
let mut t_170: Big = Big::default();
let mut t_171: u8 = 0u8;
let mut t_172: Arc<String> = Arc::new(String::new());
let mut t_173: Arc<String> = Arc::new(String::new());
let mut t_174: Arc<String> = Arc::new(String::new());
let mut t_175: Arc<String> = Arc::new(String::new());
let mut t_176: Arc<String> = Arc::new(String::new());
let mut t_177: Big = Big::default();
let mut t_178: Arc<String> = Arc::new(String::new());
let mut t_179: Arc<String> = Arc::new(String::new());
let mut t_180: Arc<String> = Arc::new(String::new());
let mut t_181: Arc<String> = Arc::new(String::new());
let mut t_182: Big = Big::default();
let mut t_183: Arc<String> = Arc::new(String::new());
let mut t_184: Arc<String> = Arc::new(String::new());
let mut x_185: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_186: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_187: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_188: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_189: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut t_190: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_191: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_192: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_193: u64 = 0u64;
let mut t_194: u64 = 0u64;
let mut t_196: Arc<String> = Arc::new(String::new());
let mut t_197: Arc<String> = Arc::new(String::new());
let mut t_198: Arc<String> = Arc::new(String::new());
let mut t_199: Arc<String> = Arc::new(String::new());
let mut x_200: Arc<String> = Arc::new(String::new());
let mut t_201: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_202: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_203: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_204: u8 = 0u8;
let mut t_205: u8 = 0u8;
let mut t_206: Arc<String> = Arc::new(String::new());
let mut t_207: Arc<String> = Arc::new(String::new());
let mut t_208: Arc<String> = Arc::new(String::new());
let mut t_209: Arc<String> = Arc::new(String::new());
let mut x_210: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_211: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_212: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_213: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_214: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_215: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_216: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_217: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_218: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_219: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_220: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_221: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_222: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_223: u64 = 0u64;
let mut v_224: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_225: u8 = 0u8;
let mut t_226: Arc<String> = Arc::new(String::new());
let mut t_227: Arc<String> = Arc::new(String::new());
let mut x_228: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_229: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_230: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_231: Arc<String> = Arc::new(String::new());
let mut t_232: Arc<String> = Arc::new(String::new());
let mut x_233: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_234: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_235: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_236: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_237: u64 = 0u64;
let mut v_238: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_239: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_240: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_241: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_242: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_243: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_244: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut t_245: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut t_246: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_247: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_248: Arc<String> = Arc::new(String::new());
let mut t_249: Arc<String> = Arc::new(String::new());
let mut t_250: Arc<String> = Arc::new(String::new());
let mut t_251: Arc<String> = Arc::new(String::new());
let mut x_252: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_253: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_254: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_255: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_256: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_257: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_258: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut t_259: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_260: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut r_261: u8 = 0u8;
let mut t_262: Arc<String> = Arc::new(String::new());
let mut t_263: Arc<String> = Arc::new(String::new());
let mut t_264: Arc<String> = Arc::new(String::new());
let mut t_265: Arc<String> = Arc::new(String::new());
let mut t_266: Arc<String> = Arc::new(String::new());
let mut t_267: Arc<String> = Arc::new(String::new());
let mut x_268: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_269: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_270: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_271: Arc<String> = Arc::new(String::new());
let mut t_272: Arc<String> = Arc::new(String::new());
let mut t_273: Arc<String> = Arc::new(String::new());
let mut t_274: Arc<String> = Arc::new(String::new());
let mut x_275: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_276: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_277: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_278: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_279: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_280: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_281: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_282: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_283: Arc<Vec<Tstrata_types_ConstraintDef>> = Arc::new(Vec::new());
let mut t_284: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_285: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_286: u64 = 0u64;
let mut t_287: u64 = 0u64;
let mut t_289: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut t_290: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_291: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut r_292: u8 = 0u8;
let mut t_293: Arc<String> = Arc::new(String::new());
let mut t_294: Arc<String> = Arc::new(String::new());
let mut t_295: Arc<String> = Arc::new(String::new());
let mut t_296: Arc<String> = Arc::new(String::new());
let mut t_297: Arc<String> = Arc::new(String::new());
let mut t_298: Arc<String> = Arc::new(String::new());
let mut t_299: Arc<String> = Arc::new(String::new());
let mut t_300: Arc<String> = Arc::new(String::new());
let mut t_301: Arc<String> = Arc::new(String::new());
let mut t_302: Arc<String> = Arc::new(String::new());
let mut t_303: Arc<String> = Arc::new(String::new());
let mut x_304: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_305: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_306: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_307: Arc<String> = Arc::new(String::new());
let mut t_308: Arc<String> = Arc::new(String::new());
let mut t_309: Arc<String> = Arc::new(String::new());
let mut t_310: Arc<String> = Arc::new(String::new());
let mut t_311: Arc<String> = Arc::new(String::new());
let mut t_312: Arc<String> = Arc::new(String::new());
let mut t_313: Arc<String> = Arc::new(String::new());
let mut t_314: Arc<String> = Arc::new(String::new());
let mut t_315: Arc<String> = Arc::new(String::new());
let mut x_316: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_317: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_318: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_319: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_320: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_321: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut r_322: u8 = 0u8;
let mut t_326: Arc<dyn Fn(Tstrata_types_FieldDef) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldDef) -> u8>);
let mut t_327: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_328: u8 = 0u8;
let mut t_329: u8 = 0u8;
let mut t_330: Arc<String> = Arc::new(String::new());
let mut t_331: Arc<String> = Arc::new(String::new());
let mut t_332: Arc<String> = Arc::new(String::new());
let mut x_333: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_334: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_335: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_336: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_337: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_338: Tstd_Map_31574068 = Tstd_Map_31574068::__nm_zero();
let mut t_339: Arc<Vec<Tstd_Tuple2_d72919e0>> = Arc::new(Vec::new());
let mut t_340: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_341: Tstd_Tuple2_d72919e0 = Tstd_Tuple2_d72919e0::__nm_zero();
let mut t_342: u64 = 0u64;
let mut t_343: u64 = 0u64;
let mut t_345: Arc<String> = Arc::new(String::new());
let mut t_346: Arc<String> = Arc::new(String::new());
let mut x_347: Arc<String> = Arc::new(String::new());
let mut t_348: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_349: u8 = 0u8;
let mut t_350: u8 = 0u8;
let mut t_351: Arc<String> = Arc::new(String::new());
let mut t_352: Arc<String> = Arc::new(String::new());
let mut x_353: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_354: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_355: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_356: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_357: u8 = 0u8;
let mut t_358: Arc<String> = Arc::new(String::new());
let mut t_359: Arc<String> = Arc::new(String::new());
let mut x_360: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_361: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_362: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_363: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_364: Tstrata_types_Permission = Tstrata_types_Permission::__nm_zero();
let mut t_365: u64 = 0u64;
let mut t_366: u64 = 0u64;
let mut v_368: Arc<String> = Arc::new(String::new());
let mut t_369: Arc<String> = Arc::new(String::new());
let mut t_370: Big = Big::default();
let mut t_371: Big = Big::default();
let mut t_372: u8 = 0u8;
let mut t_373: Arc<String> = Arc::new(String::new());
let mut t_374: Arc<String> = Arc::new(String::new());
let mut x_375: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_376: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_377: Arc<String> = Arc::new(String::new());
let mut t_378: Arc<String> = Arc::new(String::new());
let mut t_379: Arc<String> = Arc::new(String::new());
let mut t_380: Arc<String> = Arc::new(String::new());
let mut x_381: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_382: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_383: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_384: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_385: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_386: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_387: Tstd_Set_ce3f58bf = Tstd_Set_ce3f58bf::__nm_zero();
let mut t_388: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_389: u8 = 0u8;
let mut t_390: u8 = 0u8;
let mut t_391: Arc<String> = Arc::new(String::new());
let mut t_392: Arc<String> = Arc::new(String::new());
let mut t_393: Arc<String> = Arc::new(String::new());
let mut x_394: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_395: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_396: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_397: Big = Big::default();
let mut t_398: Big = Big::default();
let mut t_399: u8 = 0u8;
let mut t_400: Arc<String> = Arc::new(String::new());
let mut t_401: Arc<String> = Arc::new(String::new());
let mut t_402: Arc<String> = Arc::new(String::new());
let mut t_403: Arc<String> = Arc::new(String::new());
let mut t_404: Arc<String> = Arc::new(String::new());
let mut x_405: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_406: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_407: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_408: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_409: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_410: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_411: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_412: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_413: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_414: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_415: Arc<Vec<Tstrata_types_TeamDef>> = Arc::new(Vec::new());
let mut t_416: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_417: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_418: u64 = 0u64;
let mut t_419: u64 = 0u64;
let mut t_421: Arc<String> = Arc::new(String::new());
let mut t_422: Arc<String> = Arc::new(String::new());
let mut x_423: Arc<String> = Arc::new(String::new());
let mut t_424: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_425: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_426: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_427: u64 = 0u64;
let mut t_428: u64 = 0u64;
let mut t_430: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_431: u8 = 0u8;
let mut t_432: u8 = 0u8;
let mut t_433: Arc<String> = Arc::new(String::new());
let mut t_434: Arc<String> = Arc::new(String::new());
let mut t_435: Arc<String> = Arc::new(String::new());
let mut x_436: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_437: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_438: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_439: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_440: u8 = 0u8;
let mut t_441: Arc<String> = Arc::new(String::new());
let mut t_442: Arc<String> = Arc::new(String::new());
let mut x_443: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_444: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_445: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_446: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_447: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_448: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_449: Arc<Vec<Tstrata_types_InvitationDef>> = Arc::new(Vec::new());
let mut t_450: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_451: Tstrata_types_InvitationDef = Tstrata_types_InvitationDef::__nm_zero();
let mut t_452: u64 = 0u64;
let mut t_453: u64 = 0u64;
let mut t_455: Arc<String> = Arc::new(String::new());
let mut t_456: Arc<String> = Arc::new(String::new());
let mut x_457: Arc<String> = Arc::new(String::new());
let mut t_458: Big = Big::default();
let mut t_459: Big = Big::default();
let mut t_460: u8 = 0u8;
let mut t_461: Arc<String> = Arc::new(String::new());
let mut t_462: Arc<String> = Arc::new(String::new());
let mut x_463: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_464: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_465: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_466: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_467: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_468: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_469: u64 = 0u64;
let mut t_470: u64 = 0u64;
let mut t_472: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_473: u8 = 0u8;
let mut t_474: u8 = 0u8;
let mut t_475: Arc<String> = Arc::new(String::new());
let mut t_476: Arc<String> = Arc::new(String::new());
let mut t_477: Arc<String> = Arc::new(String::new());
let mut x_478: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_479: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_480: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_481: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_482: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_483: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_484: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_485: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_486: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_487: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_488: u64 = 0u64;
let mut t_489: u64 = 0u64;
let mut t_491: Arc<String> = Arc::new(String::new());
let mut t_492: Arc<String> = Arc::new(String::new());
let mut x_493: Arc<String> = Arc::new(String::new());
let mut t_494: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_495: u8 = 0u8;
let mut t_496: u8 = 0u8;
let mut t_497: Arc<String> = Arc::new(String::new());
let mut t_498: Arc<String> = Arc::new(String::new());
let mut t_499: Arc<String> = Arc::new(String::new());
let mut t_500: Arc<String> = Arc::new(String::new());
let mut x_501: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_502: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_503: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_504: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_505: u8 = 0u8;
let mut t_506: Arc<String> = Arc::new(String::new());
let mut t_507: Arc<String> = Arc::new(String::new());
let mut x_508: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_509: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_510: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_511: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_512: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_513: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_514: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut r_515: Tstd_Option_2433a560 = Tstd_Option_2433a560::__nm_zero();
let mut v_516: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut t_517: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut r_518: Tstd_Option_2433a560 = Tstd_Option_2433a560::__nm_zero();
let mut x_519: Tstd_Option_2433a560 = Tstd_Option_2433a560::__nm_zero();
let mut v_520: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_521: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_522: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_523: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut r_524: u8 = 0u8;
let mut t_525: Arc<String> = Arc::new(String::new());
let mut t_526: Arc<String> = Arc::new(String::new());
let mut t_527: Arc<String> = Arc::new(String::new());
let mut x_528: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_529: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_530: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_531: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_532: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_533: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_534: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_535: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_536: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_537: u8 = 0u8;
let mut x_538: u8 = 0u8;
let mut t_539: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_540: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_541: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_542: u64 = 0u64;
let mut t_543: u64 = 0u64;
let mut r_545: u8 = 0u8;
let mut t_546: u8 = 0u8;
let mut t_547: u8 = 0u8;
let mut t_548: Arc<String> = Arc::new(String::new());
let mut t_549: Arc<String> = Arc::new(String::new());
let mut t_550: Arc<String> = Arc::new(String::new());
let mut t_551: Arc<String> = Arc::new(String::new());
let mut t_552: Arc<String> = Arc::new(String::new());
let mut t_553: Arc<String> = Arc::new(String::new());
let mut x_554: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_555: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_556: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_557: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_558: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_559: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut r_560: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_561: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_562: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut v_563: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_564: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_565: u8 = 0u8;
let mut t_566: u8 = 0u8;
let mut t_567: u8 = 0u8;
let mut t_568: Arc<String> = Arc::new(String::new());
let mut t_569: Arc<String> = Arc::new(String::new());
let mut x_570: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_571: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut t_572: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_573: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_574: Arc<String> = Arc::new(String::new());
let mut t_575: Arc<String> = Arc::new(String::new());
let mut t_576: Arc<String> = Arc::new(String::new());
let mut t_577: Arc<String> = Arc::new(String::new());
let mut x_578: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_579: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_580: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_581: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_582: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_583: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_584: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_585: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_586: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_587: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut t_588: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_589: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_590: u64 = 0u64;
let mut t_591: u64 = 0u64;
let mut t_593: Arc<String> = Arc::new(String::new());
let mut t_594: Arc<String> = Arc::new(String::new());
let mut x_595: Arc<String> = Arc::new(String::new());
let mut t_596: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_597: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_598: Arc<String> = Arc::new(String::new());
let mut t_599: Arc<String> = Arc::new(String::new());
let mut t_600: Arc<String> = Arc::new(String::new());
let mut t_601: Arc<String> = Arc::new(String::new());
let mut x_602: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_603: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_604: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_605: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_606: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_607: Arc<String> = Arc::new(String::new());
let mut t_608: Arc<String> = Arc::new(String::new());
let mut t_609: Arc<String> = Arc::new(String::new());
let mut t_610: Arc<String> = Arc::new(String::new());
let mut x_611: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_612: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_613: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_614: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_615: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_616: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_617: u64 = 0u64;
let mut v_618: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_619: u8 = 0u8;
let mut t_620: Arc<String> = Arc::new(String::new());
let mut t_621: Arc<String> = Arc::new(String::new());
let mut t_622: Arc<String> = Arc::new(String::new());
let mut t_623: Arc<String> = Arc::new(String::new());
let mut t_624: Arc<String> = Arc::new(String::new());
let mut t_625: Arc<String> = Arc::new(String::new());
let mut x_626: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_627: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_628: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_629: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_630: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_631: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_632: Big = Big::default();
let mut t_633: Big = Big::default();
let mut t_634: u8 = 0u8;
let mut t_635: Arc<String> = Arc::new(String::new());
let mut t_636: Arc<String> = Arc::new(String::new());
let mut x_637: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_638: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_639: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_640: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_641: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut t_642: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_643: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_644: u64 = 0u64;
let mut t_645: u64 = 0u64;
let mut v_647: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_648: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut t_649: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_650: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_651: Arc<String> = Arc::new(String::new());
let mut t_652: Arc<String> = Arc::new(String::new());
let mut t_653: Arc<String> = Arc::new(String::new());
let mut t_654: Arc<String> = Arc::new(String::new());
let mut t_655: Arc<String> = Arc::new(String::new());
let mut t_656: Arc<String> = Arc::new(String::new());
let mut t_657: Arc<String> = Arc::new(String::new());
let mut x_658: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_659: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_660: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_661: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_662: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_663: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_664: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_665: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_666: u64 = 0u64;
let mut t_667: u64 = 0u64;
let mut t_669: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_670: u8 = 0u8;
let mut t_671: u8 = 0u8;
let mut t_672: Arc<String> = Arc::new(String::new());
let mut t_673: Arc<String> = Arc::new(String::new());
let mut t_674: Arc<String> = Arc::new(String::new());
let mut t_675: Arc<String> = Arc::new(String::new());
let mut t_676: Arc<String> = Arc::new(String::new());
let mut t_677: Arc<String> = Arc::new(String::new());
let mut t_678: Arc<String> = Arc::new(String::new());
let mut x_679: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_680: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_681: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_682: u8 = 0u8;
let mut t_692: Arc<dyn Fn(Tstrata_types_WorkflowDef) -> u8> = (Arc::new(|_p0: Tstrata_types_WorkflowDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowDef) -> u8>);
let mut t_693: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut t_694: u8 = 0u8;
let mut t_695: Arc<String> = Arc::new(String::new());
let mut t_696: Arc<String> = Arc::new(String::new());
let mut t_697: Arc<String> = Arc::new(String::new());
let mut t_698: Arc<String> = Arc::new(String::new());
let mut t_699: Arc<String> = Arc::new(String::new());
let mut t_700: Arc<String> = Arc::new(String::new());
let mut t_701: Arc<String> = Arc::new(String::new());
let mut t_702: Arc<String> = Arc::new(String::new());
let mut t_703: Arc<String> = Arc::new(String::new());
let mut t_704: Arc<String> = Arc::new(String::new());
let mut t_705: Arc<String> = Arc::new(String::new());
let mut t_706: Arc<String> = Arc::new(String::new());
let mut t_707: Arc<String> = Arc::new(String::new());
let mut x_708: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_709: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_710: u8 = 0u8;
let mut v_711: i64 = 0i64;
let mut v_712: Arc<String> = Arc::new(String::new());
let mut v_713: i64 = 0i64;
let mut v_714: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_715: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_716: u8 = 0u8;
let mut v_717: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_718: Arc<String> = Arc::new(String::new());
let mut v_719: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_720: Arc<String> = Arc::new(String::new());
let mut v_721: Arc<String> = Arc::new(String::new());
let mut v_722: Arc<String> = Arc::new(String::new());
let mut v_723: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_724: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_725: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_726: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_727: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_728: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_729: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_730: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_731: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_732: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_733: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_734: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_735: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_736: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_737: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_738: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_739: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_740: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_741: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_742: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_743: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_744: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_745: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_746: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_747: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_748: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_749: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_750: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_751: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_752: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_753: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_754: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_755: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_756: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_757: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_758: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_759: u8 = 0u8;
let mut t_760: u8 = 0u8;
let mut t_761: u8 = 0u8;
let mut t_762: Arc<String> = Arc::new(String::new());
let mut t_763: Arc<String> = Arc::new(String::new());
let mut t_764: Arc<String> = Arc::new(String::new());
let mut t_765: Arc<String> = Arc::new(String::new());
let mut t_766: Arc<String> = Arc::new(String::new());
let mut t_767: Arc<String> = Arc::new(String::new());
let mut t_768: Arc<String> = Arc::new(String::new());
let mut t_769: Arc<String> = Arc::new(String::new());
let mut t_770: Arc<String> = Arc::new(String::new());
let mut x_771: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_772: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_773: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_774: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_775: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_776: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut t_777: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_778: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_779: Arc<String> = Arc::new(String::new());
let mut t_780: Arc<String> = Arc::new(String::new());
let mut t_781: Arc<String> = Arc::new(String::new());
let mut t_782: Arc<String> = Arc::new(String::new());
let mut t_783: Arc<String> = Arc::new(String::new());
let mut t_784: Arc<String> = Arc::new(String::new());
let mut t_785: Arc<String> = Arc::new(String::new());
let mut t_786: Arc<String> = Arc::new(String::new());
let mut t_787: Arc<String> = Arc::new(String::new());
let mut t_788: Arc<String> = Arc::new(String::new());
let mut t_789: Arc<String> = Arc::new(String::new());
let mut x_790: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_791: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_792: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_793: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_794: u8 = 0u8;
let mut v_795: i64 = 0i64;
let mut v_796: Arc<String> = Arc::new(String::new());
let mut t_797: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_798: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_799: u8 = 0u8;
let mut t_800: u8 = 0u8;
let mut t_801: Arc<String> = Arc::new(String::new());
let mut t_802: Arc<String> = Arc::new(String::new());
let mut t_803: Arc<String> = Arc::new(String::new());
let mut t_804: Arc<String> = Arc::new(String::new());
let mut t_805: Arc<String> = Arc::new(String::new());
let mut t_806: Arc<String> = Arc::new(String::new());
let mut t_807: Arc<String> = Arc::new(String::new());
let mut t_808: Arc<String> = Arc::new(String::new());
let mut t_809: Arc<String> = Arc::new(String::new());
let mut t_810: Arc<String> = Arc::new(String::new());
let mut t_811: Arc<String> = Arc::new(String::new());
let mut t_812: Arc<String> = Arc::new(String::new());
let mut t_813: Arc<String> = Arc::new(String::new());
let mut t_814: Arc<String> = Arc::new(String::new());
let mut x_815: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_816: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_817: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_818: i64 = 0i64;
let mut v_819: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_820: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_821: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_822: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_823: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_824: Arc<String> = Arc::new(String::new());
let mut v_825: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_826: Arc<String> = Arc::new(String::new());
let mut v_827: Arc<String> = Arc::new(String::new());
let mut v_828: Arc<String> = Arc::new(String::new());
let mut v_829: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_830: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_831: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_832: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_833: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_834: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_835: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_836: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_837: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_838: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_839: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_840: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_841: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_842: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_843: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_844: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_845: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_846: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_847: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_848: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_849: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_850: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_851: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_852: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_853: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_854: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_855: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_856: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_857: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_858: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_859: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_860: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_861: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_862: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_863: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_864: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_865: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_866: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_867: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_868: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_869: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_870: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_871: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_872: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_873: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_874: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_875: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_876: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_877: Arc<Vec<Tstrata_types_QueryDef>> = Arc::new(Vec::new());
let mut t_878: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_879: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_880: u64 = 0u64;
let mut t_881: u64 = 0u64;
let mut t_883: Arc<String> = Arc::new(String::new());
let mut t_884: Arc<String> = Arc::new(String::new());
let mut x_885: Arc<String> = Arc::new(String::new());
let mut t_886: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_887: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_888: Arc<String> = Arc::new(String::new());
let mut t_889: Arc<String> = Arc::new(String::new());
let mut t_890: Arc<String> = Arc::new(String::new());
let mut t_891: Arc<String> = Arc::new(String::new());
let mut x_892: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_893: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_894: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_895: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut v_896: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_897: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut t_898: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_899: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_900: Arc<String> = Arc::new(String::new());
let mut t_901: Arc<String> = Arc::new(String::new());
let mut t_902: Arc<String> = Arc::new(String::new());
let mut t_903: Arc<String> = Arc::new(String::new());
let mut x_904: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_905: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_906: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_907: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_908: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_909: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_910: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_911: u64 = 0u64;
let mut t_912: u64 = 0u64;
let mut t_914: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut x_915: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_916: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut t_917: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_918: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_919: Arc<String> = Arc::new(String::new());
let mut t_920: Arc<String> = Arc::new(String::new());
let mut t_921: Arc<String> = Arc::new(String::new());
let mut t_922: Arc<String> = Arc::new(String::new());
let mut x_923: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_924: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_925: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_926: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_927: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_928: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_929: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_930: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_931: Arc<Vec<Tstrata_types_ViewDef>> = Arc::new(Vec::new());
let mut t_932: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_933: Tstd_Tuple2_ef805bd5 = Tstd_Tuple2_ef805bd5::__nm_zero();
let mut t_934: Tstd_Tuple2_ef805bd5 = Tstd_Tuple2_ef805bd5::__nm_zero();
let mut t_935: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_936: u64 = 0u64;
let mut t_937: u64 = 0u64;
let mut t_939: Arc<String> = Arc::new(String::new());
let mut t_940: Arc<String> = Arc::new(String::new());
let mut x_941: Arc<String> = Arc::new(String::new());
let mut t_942: Arc<String> = Arc::new(String::new());
let mut t_943: u8 = 0u8;
let mut t_944: u8 = 0u8;
let mut t_945: Arc<String> = Arc::new(String::new());
let mut t_946: Arc<String> = Arc::new(String::new());
let mut x_947: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_948: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_949: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_950: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_951: u8 = 0u8;
let mut t_952: Arc<String> = Arc::new(String::new());
let mut t_953: Arc<String> = Arc::new(String::new());
let mut t_954: Arc<String> = Arc::new(String::new());
let mut t_955: Arc<String> = Arc::new(String::new());
let mut t_956: Arc<String> = Arc::new(String::new());
let mut x_957: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_958: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_959: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_960: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
let mut t_961: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_962: Tstd_Tuple2_12d38a66 = Tstd_Tuple2_12d38a66::__nm_zero();
let mut t_963: u64 = 0u64;
let mut t_964: u64 = 0u64;
let mut t_966: Arc<String> = Arc::new(String::new());
let mut t_967: Arc<String> = Arc::new(String::new());
let mut x_968: Arc<String> = Arc::new(String::new());
let mut t_969: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_970: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_971: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut t_972: Arc<String> = Arc::new(String::new());
let mut t_973: Arc<String> = Arc::new(String::new());
let mut t_974: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_975: Arc<String> = Arc::new(String::new());
let mut x_976: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_977: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut x_978: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_979: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_980: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut t_981: Arc<Vec<Tstd_Tuple2_ee79482c>> = Arc::new(Vec::new());
let mut t_982: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_983: Tstd_Tuple2_ee79482c = Tstd_Tuple2_ee79482c::__nm_zero();
let mut t_984: u64 = 0u64;
let mut t_985: u64 = 0u64;
let mut t_987: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_988: u8 = 0u8;
let mut t_989: u8 = 0u8;
let mut t_990: Arc<String> = Arc::new(String::new());
let mut t_991: Arc<String> = Arc::new(String::new());
let mut t_992: Arc<String> = Arc::new(String::new());
let mut x_993: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_994: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_995: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_996: Arc<String> = Arc::new(String::new());
let mut v_997: Arc<String> = Arc::new(String::new());
let mut v_998: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_999: Arc<String> = Arc::new(String::new());
let mut v_1000: Arc<String> = Arc::new(String::new());
let mut v_1001: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_1002: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_1003: Arc<String> = Arc::new(String::new());
let mut t_1004: Arc<String> = Arc::new(String::new());
let mut t_1005: Arc<String> = Arc::new(String::new());
let mut t_1006: Arc<String> = Arc::new(String::new());
let mut x_1007: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_1008: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1009: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_1010: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1011: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_1012: Arc<String> = Arc::new(String::new());
let mut v_1013: Arc<String> = Arc::new(String::new());
let mut v_1014: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1015: Arc<String> = Arc::new(String::new());
let mut v_1016: Arc<String> = Arc::new(String::new());
let mut t_1017: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_1018: Tstd_Option_52fe7aae = Tstd_Option_52fe7aae::__nm_zero();
let mut t_1019: Arc<String> = Arc::new(String::new());
let mut t_1020: Arc<String> = Arc::new(String::new());
let mut t_1021: Arc<String> = Arc::new(String::new());
let mut x_1022: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_1023: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut t_1024: u8 = 0u8;
let mut t_1025: Arc<String> = Arc::new(String::new());
let mut t_1026: Arc<String> = Arc::new(String::new());
let mut t_1027: Arc<String> = Arc::new(String::new());
let mut t_1028: Arc<String> = Arc::new(String::new());
let mut t_1029: Arc<String> = Arc::new(String::new());
let mut x_1030: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1039: Arc<dyn Fn(Tstrata_types_ArgSource) -> u8> = (Arc::new(|_p0: Tstrata_types_ArgSource| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>);
let mut t_1040: Arc<Vec<Tstrata_types_ArgSource>> = Arc::new(Vec::new());
let mut t_1041: u8 = 0u8;
let mut t_1042: Arc<String> = Arc::new(String::new());
let mut t_1043: Arc<String> = Arc::new(String::new());
let mut t_1044: Arc<String> = Arc::new(String::new());
let mut t_1045: Arc<String> = Arc::new(String::new());
let mut t_1046: Arc<String> = Arc::new(String::new());
let mut x_1047: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_1048: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1049: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_1050: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1051: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1052: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_1053: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1054: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_1055: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_1056: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1057: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1058: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1059: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1060: Tstd_Option_cc8dbedf = Tstd_Option_cc8dbedf::__nm_zero();
let mut v_1061: Tstd_Map_cca7c101 = Tstd_Map_cca7c101::__nm_zero();
let mut t_1062: Arc<Vec<Tstd_Tuple2_5e3756a3>> = Arc::new(Vec::new());
let mut t_1063: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1064: Tstd_Tuple2_5e3756a3 = Tstd_Tuple2_5e3756a3::__nm_zero();
let mut t_1065: u64 = 0u64;
let mut t_1066: u64 = 0u64;
let mut t_1068: Arc<String> = Arc::new(String::new());
let mut t_1069: Arc<String> = Arc::new(String::new());
let mut x_1070: Arc<String> = Arc::new(String::new());
let mut t_1071: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_1072: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_1073: Arc<String> = Arc::new(String::new());
let mut t_1074: Tstd_Option_4754939d = Tstd_Option_4754939d::__nm_zero();
let mut t_1075: Tstd_Tuple4_4e479f68 = Tstd_Tuple4_4e479f68::__nm_zero();
let mut x_1076: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1077: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1078: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1079: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_1080: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1081: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1082: Tstd_Option_6e9b9f74 = Tstd_Option_6e9b9f74::__nm_zero();
let mut v_1083: Tstd_Map_55f0dfeb = Tstd_Map_55f0dfeb::__nm_zero();
let mut t_1084: Arc<Vec<Tstd_Tuple2_00fe6f7c>> = Arc::new(Vec::new());
let mut t_1085: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1086: Tstd_Tuple2_00fe6f7c = Tstd_Tuple2_00fe6f7c::__nm_zero();
let mut t_1087: u64 = 0u64;
let mut t_1088: u64 = 0u64;
let mut t_1090: Arc<String> = Arc::new(String::new());
let mut t_1091: Arc<String> = Arc::new(String::new());
let mut x_1092: Arc<String> = Arc::new(String::new());
let mut t_1093: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_1094: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_1095: Arc<String> = Arc::new(String::new());
let mut t_1096: Tstd_Option_4754939d = Tstd_Option_4754939d::__nm_zero();
let mut t_1097: Tstd_Tuple4_4e479f68 = Tstd_Tuple4_4e479f68::__nm_zero();
let mut x_1098: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1099: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1100: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1101: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_1102: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1103: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1104: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1105: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_1106: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_1107: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_1108: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1109: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_1110: u64 = 0u64;
let mut t_1111: u64 = 0u64;
let mut t_1113: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_1114: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_1115: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_1116: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_1117: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut r_1118: u8 = 0u8;
let mut r_1119: u8 = 0u8;
let mut t_1120: u8 = 0u8;
let mut t_1121: Arc<String> = Arc::new(String::new());
let mut t_1122: Arc<String> = Arc::new(String::new());
let mut t_1123: Arc<String> = Arc::new(String::new());
let mut t_1124: Arc<String> = Arc::new(String::new());
let mut t_1125: Arc<String> = Arc::new(String::new());
let mut x_1126: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_1127: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1128: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1129: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1130: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_1131: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1132: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_1133: u64 = 0u64;
let mut t_1134: u64 = 0u64;
let mut t_1136: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_1137: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_1138: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_1139: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1140: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_1141: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_1142: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_1143: u64 = 0u64;
let mut v_1144: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_1145: u8 = 0u8;
let mut r_1146: u8 = 0u8;
let mut t_1147: u8 = 0u8;
let mut t_1148: Arc<String> = Arc::new(String::new());
let mut t_1149: Arc<String> = Arc::new(String::new());
let mut t_1150: Arc<String> = Arc::new(String::new());
let mut t_1151: Arc<String> = Arc::new(String::new());
let mut t_1152: Arc<String> = Arc::new(String::new());
let mut x_1153: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_1154: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1155: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1156: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_1157: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1158: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_1159: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1160: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1161: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1162: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1163: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_1164: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_1165: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1166: Arc<Vec<Tstrata_types_ObjectTypeDef>> = Arc::new(Vec::new());
let mut t_1167: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1168: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_1169: u64 = 0u64;
let mut t_1170: u64 = 0u64;
let mut x_1172: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1173: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1174: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1175: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1176: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1177: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1178: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1179: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1180: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1181: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1182: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1183: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1184: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1185: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1186: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_1187: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_1 = k_std_map_keys_ba6a3fde(a0.f_2.clone());
x_2 = k_std_set_of_array_d69bd383_u(t_0, t_1);
t_3 = k_strata_kernel_limits_MAX_OBJECTS_47f36b38(0u8);
t_4 = k_std_map_size_009a48ad(a0.f_1.clone());
t_5 = __nm_blt(t_3, t_4);
if (t_5) != 0 {
t_6 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k93431959();
t_7 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k781c759c();
t_8 = k_std_map_size_009a48ad(a0.f_1.clone());
t_9 = __nm_bdec(t_8);
t_10 = __nm_cat(t_7, &*{t_9});
t_11 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k45e5422e();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_limits_MAX_OBJECTS_47f36b38(0u8);
t_14 = __nm_bdec(t_13);
t_15 = __nm_cat(t_12, &*{t_14});
x_16 = { let mut __t = t_6; let __v = t_15; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_17 = x_16;
} else {
r_17 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k93431959();
}
x_18 = r_17;
t_19 = k_strata_kernel_limits_MAX_POLICIES_c54c2726(0u8);
t_20 = k_std_map_size_fe54ebdb(a0.f_6.clone());
t_21 = __nm_blt(t_19, t_20);
if (t_21) != 0 {
t_22 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k781c759c();
t_23 = k_std_map_size_fe54ebdb(a0.f_6.clone());
t_24 = __nm_bdec(t_23);
t_25 = __nm_cat(t_22, &*{t_24});
t_26 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kaf75dd31();
t_27 = __nm_cat(t_25, &*{t_26});
t_28 = k_strata_kernel_limits_MAX_POLICIES_c54c2726(0u8);
t_29 = __nm_bdec(t_28);
t_30 = __nm_cat(t_27, &*{t_29});
x_31 = { let mut __t = x_18; let __v = t_30; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_32 = x_31;
} else {
r_32 = x_18;
}
x_33 = r_32;
t_34 = k_strata_kernel_limits_MAX_QUERIES_7fcfd84e(0u8);
t_35 = k_std_map_size_dbaeead2(a0.f_8.clone());
t_36 = __nm_blt(t_34, t_35);
if (t_36) != 0 {
t_37 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k781c759c();
t_38 = k_std_map_size_dbaeead2(a0.f_8.clone());
t_39 = __nm_bdec(t_38);
t_40 = __nm_cat(t_37, &*{t_39});
t_41 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k3b0a8df0();
t_42 = __nm_cat(t_40, &*{t_41});
t_43 = k_strata_kernel_limits_MAX_QUERIES_7fcfd84e(0u8);
t_44 = __nm_bdec(t_43);
t_45 = __nm_cat(t_42, &*{t_44});
x_46 = { let mut __t = x_33; let __v = t_45; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_47 = x_46;
} else {
r_47 = x_33;
}
x_48 = r_47;
t_49 = k_std_map_values_2725ca6a(a0.f_8.clone());
t_50 = x_48;
t_52 = 0u64;
t_53 = (t_49.len() as u64);
'l_L_54: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_52) >= (t_53)) as u8)) != 0 {
break 'l_L_54;
} else {
}
t_51 = t_49[__nm_ix(t_52)].clone();
{ let __nm_s = t_51.f_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
r_72 = t_50;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_55 = __f0.clone();
t_56 = (((v_55) == (0u32)) as u8);
t_57 = k_strata_kernel_limits_MAX_PAGE_SIZE_76b179c8(0u8);
t_58 = (((v_55) > (t_57)) as u8);
t_59 = ((t_56) | (t_58));
if (t_59) != 0 {
t_60 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcc9862d8();
t_61 = t_51.f_0.f_0.clone();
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
}
_ => {
__nm_trap();
}
}
}
x_73 = r_72;
{ let __nm_s = t_51.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1397fb54::C0 => {
r_159 = x_73;
}
__nm_Tstd_Option_1397fb54::C1(__f0) => {
v_74 = __f0;
t_75 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_76 = k_std_map_get_72d7be2b_u(t_75, a0.f_1.clone(), t_51.f_1.clone());
{ let __nm_s = t_76;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_91 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k90d4b0bb();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_77 = __f0;
t_78 = k_strata_kernel_model_FieldId_new_e8fb91f0(v_74.f_0.clone());
{ let __nm_s = t_78;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_79 = __f0;
t_80 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_81 = k_std_map_get_57f6cd71_u(t_80, v_77.f_2, v_79);
{ let __nm_s = t_81;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_88 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k90d4b0bb();
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_82 = __f0;
t_83 = k_strata_kernel_types_FieldType_ref_target_01044950(v_82.f_2);
{ let __nm_s = t_83;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_87 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k90d4b0bb();
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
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
v_89 = __f0;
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
v_144 = __f0;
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
v_147 = __f0;
r_148 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_149 = ((t_146) | (r_148));
if (t_149) != 0 {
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
}
_ => {
__nm_trap();
}
}
}
x_160 = r_159;
x_161 = x_160;
t_50 = x_161;
t_52 = (t_52).wrapping_add(1u64);
}
x_162 = t_50;
t_163 = k_std_map_values_0e7cc881(a0.f_1.clone());
t_164 = x_162;
t_166 = 0u64;
t_167 = (t_163.len() as u64);
'l_L_168: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_166) >= (t_167)) as u8)) != 0 {
break 'l_L_168;
} else {
}
t_165 = t_163[__nm_ix(t_166)].clone();
t_169 = k_strata_kernel_limits_MAX_FIELDS_PER_OBJE_ff14ced2(0u8);
t_170 = k_std_map_size_d50f4068(t_165.f_2.clone());
t_171 = __nm_blt(t_169, t_170);
if (t_171) != 0 {
t_172 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k781c759c();
t_173 = t_165.f_0.f_0.clone();
t_174 = __nm_cat(t_172, &*{t_173});
t_175 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1ee72d7a();
t_176 = __nm_cat(t_174, &*{t_175});
t_177 = k_std_map_size_d50f4068(t_165.f_2.clone());
t_178 = __nm_bdec(t_177);
t_179 = __nm_cat(t_176, &*{t_178});
t_180 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf16268d8();
t_181 = __nm_cat(t_179, &*{t_180});
t_182 = k_strata_kernel_limits_MAX_FIELDS_PER_OBJE_ff14ced2(0u8);
t_183 = __nm_bdec(t_182);
t_184 = __nm_cat(t_181, &*{t_183});
x_185 = { let mut __t = t_164; let __v = t_184; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_186 = x_185;
} else {
r_186 = t_164;
}
x_187 = r_186;
t_188 = k_std_set_empty_f00da84b();
x_189 = Tstrata_kernel_expr_TypeEnv { f_0: t_165.f_2.clone(), f_1: t_188, f_2: x_2.clone(), f_3: a0.f_1.clone() };
t_190 = k_std_map_values_e3472a93(t_165.f_2.clone());
t_191 = x_187;
t_193 = 0u64;
t_194 = (t_190.len() as u64);
'l_L_195: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_193) >= (t_194)) as u8)) != 0 {
break 'l_L_195;
} else {
}
t_192 = t_190[__nm_ix(t_193)].clone();
t_196 = t_165.f_0.f_0.clone();
t_197 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f();
t_198 = __nm_cat(t_196, &*{t_197});
t_199 = t_192.f_0.f_0;
x_200 = __nm_cat(t_198, &*{t_199});
t_201 = k_strata_kernel_types_FieldType_ref_target_01044950(t_192.f_2.clone());
{ let __nm_s = t_201;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_214 = t_191;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_202 = __f0;
t_203 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_204 = k_std_map_has_603daa88_u(t_203, a0.f_1.clone(), v_202.f_0.clone());
t_205 = ((t_204) ^ (1u8));
if (t_205) != 0 {
t_206 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9ac10855();
t_207 = __nm_cat(x_200.clone(), &*{t_206});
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
}
_ => {
__nm_trap();
}
}
}
x_215 = r_214;
{ let __nm_s = t_192.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_239 = x_215;
}
__nm_Tstrata_types_FieldType::C1 => {
r_239 = x_215;
}
__nm_Tstrata_types_FieldType::C2 => {
r_239 = x_215;
}
__nm_Tstrata_types_FieldType::C3 => {
r_239 = x_215;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_216 = __f0;
v_217 = __f1;
r_239 = x_215;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_218 = __f0;
{ let __nm_s = v_218;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_225 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_225 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_225 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_225 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_219 = __f0;
v_220 = __f1;
r_225 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_221 = __f0;
r_225 = 1u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_222 = __f0;
v_223 = __f1;
v_224 = __f2;
r_225 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_225 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_225) != 0 {
t_226 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke542a0ea();
t_227 = __nm_cat(x_200.clone(), &*{t_226});
x_228 = { let mut __t = x_215; let __v = t_227; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_229 = x_228;
} else {
r_229 = x_215;
}
x_230 = r_229;
if (t_192.f_4) != 0 {
t_231 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k5b0c9a86();
t_232 = __nm_cat(x_200.clone(), &*{t_231});
x_233 = { let mut __t = x_230; let __v = t_232; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_234 = x_233;
} else {
r_234 = x_230;
}
x_235 = r_234;
r_239 = x_235;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_236 = __f0;
v_237 = __f1;
v_238 = __f2;
r_239 = x_215;
}
__nm_Tstrata_types_FieldType::C7 => {
r_239 = x_215;
}
_ => {
__nm_trap();
}
}
}
x_240 = r_239;
{ let __nm_s = t_192.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_255 = x_240;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_241 = __f0;
t_242 = k_std_map_empty_709d5aea();
t_243 = k_std_set_empty_f00da84b();
x_244 = Tstrata_kernel_expr_TypeEnv { f_0: t_242, f_1: t_243, f_2: x_2.clone(), f_3: a0.f_1.clone() };
t_245 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_244);
t_246 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_241, t_245);
{ let __nm_s = t_246;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_247 = __f0;
r_253 = x_240;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_248 = __f0;
t_249 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke3532268();
t_250 = __nm_cat(x_200.clone(), &*{t_249});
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
}
_ => {
__nm_trap();
}
}
}
x_256 = r_255;
{ let __nm_s = t_192.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_278 = x_256;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_257 = __f0;
t_258 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_189.clone());
t_259 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_257, t_258);
{ let __nm_s = t_259;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_260 = __f0;
{ let __nm_s = v_260.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Shape::C0 => {
r_261 = 1u8;
}
__nm_Tstrata_types_Shape::C1 => {
r_261 = 0u8;
}
__nm_Tstrata_types_Shape::C2 => {
r_261 = 0u8;
}
__nm_Tstrata_types_Shape::C3 => {
r_261 = 0u8;
}
__nm_Tstrata_types_Shape::C4 => {
r_261 = 0u8;
}
__nm_Tstrata_types_Shape::C5 => {
r_261 = 0u8;
}
__nm_Tstrata_types_Shape::C6 => {
r_261 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_261) != 0 {
r_269 = x_256;
} else {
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
}
_ => {
__nm_trap();
}
}
}
x_279 = r_278;
x_280 = x_279;
t_191 = x_280;
t_193 = (t_193).wrapping_add(1u64);
}
x_281 = t_191;
x_282 = k_strata_kernel_computed_problems_7588fade_u(a0.clone(), t_165.clone(), x_2.clone(), x_281);
t_283 = k_std_map_values_8ee93d36(t_165.f_3);
t_284 = x_282;
t_286 = 0u64;
t_287 = (t_283.len() as u64);
'l_L_288: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_286) >= (t_287)) as u8)) != 0 {
break 'l_L_288;
} else {
}
t_285 = t_283[__nm_ix(t_286)].clone();
t_289 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_189.clone());
t_290 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(t_285.f_1, t_289);
{ let __nm_s = t_290;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_291 = __f0;
{ let __nm_s = v_291.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Shape::C0 => {
r_292 = 1u8;
}
__nm_Tstrata_types_Shape::C1 => {
r_292 = 0u8;
}
__nm_Tstrata_types_Shape::C2 => {
r_292 = 0u8;
}
__nm_Tstrata_types_Shape::C3 => {
r_292 = 0u8;
}
__nm_Tstrata_types_Shape::C4 => {
r_292 = 0u8;
}
__nm_Tstrata_types_Shape::C5 => {
r_292 = 0u8;
}
__nm_Tstrata_types_Shape::C6 => {
r_292 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_292) != 0 {
r_305 = t_284;
} else {
t_293 = t_165.f_0.f_0.clone();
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
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_307 = __f0;
t_308 = t_165.f_0.f_0.clone();
t_309 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f();
t_310 = __nm_cat(t_308, &*{t_309});
t_311 = t_285.f_0.f_0;
t_312 = __nm_cat(t_310, &*{t_311});
t_313 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ad1de5e();
t_314 = __nm_cat(t_312, &*{t_313});
t_315 = __nm_cat(t_314, &*{v_307});
x_316 = { let mut __t = t_284; let __v = t_315; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_317 = x_316;
}
_ => {
__nm_trap();
}
}
}
x_318 = r_317;
x_319 = x_318;
t_284 = x_319;
t_286 = (t_286).wrapping_add(1u64);
}
x_320 = t_284;
{ let __nm_s = t_165.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_477ee66a::C0 => {
r_322 = 1u8;
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_321 = __f0;
r_322 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_326 = { (Arc::new(move |_a0: Tstrata_types_FieldDef| -> u8 { k_strata_kernel_schema_TenantSchema_proble_9329b14f_l_323(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldDef) -> u8>) };
t_327 = k_std_map_values_e3472a93(t_165.f_2);
t_328 = k_std_array_any_8517e7e8_u(t_326, t_327);
t_329 = ((r_322) & (t_328));
if (t_329) != 0 {
t_330 = t_165.f_0.f_0;
t_331 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k80f7007d();
t_332 = __nm_cat(t_330, &*{t_331});
x_333 = { let mut __t = x_320; let __v = t_332; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_334 = x_333;
} else {
r_334 = x_320;
}
x_335 = r_334;
x_336 = x_335;
t_164 = x_336;
t_166 = (t_166).wrapping_add(1u64);
}
x_337 = t_164;
{ let __nm_s = a0.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d6ed177d::C0 => {
r_413 = x_337;
}
__nm_Tstd_Option_d6ed177d::C1(__f0) => {
v_338 = __f0.clone();
t_339 = k_std_map_entries_36f3a1b3(v_338);
t_340 = x_337;
t_342 = 0u64;
t_343 = (t_339.len() as u64);
'l_L_344: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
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
if ((((t_365) >= (t_366)) as u8)) != 0 {
break 'l_L_367;
} else {
}
t_364 = t_341.f_1[__nm_ix(t_365)].clone();
{ let __nm_s = t_364;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Permission::C0(__f0) => {
v_368 = __f0;
t_369 = k_std_str_trim_f3b21b62(v_368.clone());
t_370 = __nm_bofu(((__nm_slen(&*{t_369})) as u128));
t_371 = Big::S(0i64);
t_372 = __nm_beq(t_370, t_371);
if (t_372) != 0 {
t_373 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9c438717();
t_374 = __nm_cat(x_347.clone(), &*{t_373});
x_375 = { let mut __t = t_363; let __v = t_374; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_384 = x_375;
} else {
t_376 = k_strata_kernel_capabilities_grant_problem_33cb81c1_u(a0.clone(), t_341.f_0.clone(), v_368);
{ let __nm_s = t_376;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_382 = t_363;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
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
v_386 = __f0;
v_387 = __f1;
t_388 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_389 = k_std_map_has_603daa88_u(t_388, a0.f_1.clone(), v_386.clone());
t_390 = ((t_389) ^ (1u8));
if (t_390) != 0 {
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
}
_ => {
__nm_trap();
}
}
}
x_414 = r_413;
t_415 = k_strata_kernel_schema_TenantSchema_all_te_331d645c(a0.clone());
t_416 = x_414;
t_418 = 0u64;
t_419 = (t_415.len() as u64);
'l_L_420: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_418) >= (t_419)) as u8)) != 0 {
break 'l_L_420;
} else {
}
t_417 = t_415[__nm_ix(t_418)].clone();
t_421 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k99457d7d();
t_422 = t_417.f_0.f_0;
x_423 = __nm_cat(t_421, &*{t_422});
t_424 = k_std_set_elements_7ed4fff1(t_417.f_3);
t_425 = t_416;
t_427 = 0u64;
t_428 = (t_424.len() as u64);
'l_L_429: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_427) >= (t_428)) as u8)) != 0 {
break 'l_L_429;
} else {
}
t_426 = t_424[__nm_ix(t_427)].clone();
t_430 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_431 = k_std_set_has_4580e789_u(t_430, x_2.clone(), t_426.clone());
t_432 = ((t_431) ^ (1u8));
if (t_432) != 0 {
t_433 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k583db8ef();
t_434 = __nm_cat(x_423.clone(), &*{t_433});
t_435 = __nm_cat(t_434, &*{t_426.f_0.clone()});
x_436 = { let mut __t = t_425; let __v = t_435; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_437 = x_436;
} else {
r_437 = t_425;
}
x_438 = r_437;
t_439 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_440 = k_strata_types_RoleId_eq_72a603d0_u(t_426, t_439);
if (t_440) != 0 {
t_441 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k908fb66a();
t_442 = __nm_cat(x_423.clone(), &*{t_441});
x_443 = { let mut __t = x_438; let __v = t_442; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_444 = x_443;
} else {
r_444 = x_438;
}
x_445 = r_444;
t_425 = x_445;
t_427 = (t_427).wrapping_add(1u64);
}
x_446 = t_425;
x_447 = x_446;
t_416 = x_447;
t_418 = (t_418).wrapping_add(1u64);
}
x_448 = t_416;
t_449 = k_strata_kernel_schema_TenantSchema_all_in_f85f0ee1(a0.clone());
t_450 = x_448;
t_452 = 0u64;
t_453 = (t_449.len() as u64);
'l_L_454: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_452) >= (t_453)) as u8)) != 0 {
break 'l_L_454;
} else {
}
t_451 = t_449[__nm_ix(t_452)].clone();
t_455 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2c9eb9c7();
t_456 = t_451.f_0.f_0;
x_457 = __nm_cat(t_455, &*{t_456});
t_458 = __nm_bofu(((__nm_slen(&*{t_451.f_1})) as u128));
t_459 = Big::S(0i64);
t_460 = __nm_beq(t_458, t_459);
if (t_460) != 0 {
t_461 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1dee2205();
t_462 = __nm_cat(x_457.clone(), &*{t_461});
x_463 = { let mut __t = t_450; let __v = t_462; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_464 = x_463;
} else {
r_464 = t_450;
}
x_465 = r_464;
t_466 = k_std_set_elements_7ed4fff1(t_451.f_2);
t_467 = x_465;
t_469 = 0u64;
t_470 = (t_466.len() as u64);
'l_L_471: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_469) >= (t_470)) as u8)) != 0 {
break 'l_L_471;
} else {
}
t_468 = t_466[__nm_ix(t_469)].clone();
t_472 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_473 = k_std_set_has_4580e789_u(t_472, x_2.clone(), t_468.clone());
t_474 = ((t_473) ^ (1u8));
if (t_474) != 0 {
t_475 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k583db8ef();
t_476 = __nm_cat(x_457.clone(), &*{t_475});
t_477 = __nm_cat(t_476, &*{t_468.f_0});
x_478 = { let mut __t = t_467; let __v = t_477; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_479 = x_478;
} else {
r_479 = t_467;
}
x_480 = r_479;
t_467 = x_480;
t_469 = (t_469).wrapping_add(1u64);
}
x_481 = t_467;
x_482 = x_481;
t_450 = x_482;
t_452 = (t_452).wrapping_add(1u64);
}
x_483 = t_450;
x_484 = k_strata_kernel_scoped_problems_a1b41f88_u(a0.clone(), x_483);
t_485 = k_std_map_values_8f64977d(a0.f_6.clone());
t_486 = x_484;
t_488 = 0u64;
t_489 = (t_485.len() as u64);
'l_L_490: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_488) >= (t_489)) as u8)) != 0 {
break 'l_L_490;
} else {
}
t_487 = t_485[__nm_ix(t_488)].clone();
t_491 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kbe8ee485();
t_492 = t_487.f_0.f_0.clone();
x_493 = __nm_cat(t_491, &*{t_492});
t_494 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_495 = k_std_set_has_4580e789_u(t_494, x_2.clone(), t_487.f_1.clone());
t_496 = ((t_495) ^ (1u8));
if (t_496) != 0 {
t_497 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k583db8ef();
t_498 = __nm_cat(x_493.clone(), &*{t_497});
t_499 = t_487.f_1.f_0.clone();
t_500 = __nm_cat(t_498, &*{t_499});
x_501 = { let mut __t = t_486; let __v = t_500; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_502 = x_501;
} else {
r_502 = t_486;
}
x_503 = r_502;
t_504 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_505 = k_strata_types_RoleId_eq_72a603d0_u(t_487.f_1.clone(), t_504);
if (t_505) != 0 {
t_506 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka4821fda();
t_507 = __nm_cat(x_493.clone(), &*{t_506});
x_508 = { let mut __t = x_503; let __v = t_507; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_509 = x_508;
} else {
r_509 = x_503;
}
x_510 = r_509;
{ let __nm_s = t_487.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_511 = __f0.clone();
t_512 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_513 = k_std_map_get_72d7be2b_u(t_512, a0.f_1.clone(), v_511);
{ let __nm_s = t_513;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_515 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0c13e0f1();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_514 = __f0;
r_515 = Tstd_Option_2433a560 { v: Arc::new(__nm_Tstd_Option_2433a560::C1(v_514.f_2)) };
}
_ => {
__nm_trap();
}
}
}
r_518 = r_515;
}
__nm_Tstrata_types_Resource::C1 => {
r_518 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0c13e0f1();
}
__nm_Tstrata_types_Resource::C2 => {
r_518 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0c13e0f1();
}
__nm_Tstrata_types_Resource::C3 => {
r_518 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0c13e0f1();
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_516 = __f0.clone();
t_517 = k_strata_kernel_ledger_policy_fields_b1f74f63(0u8);
r_518 = Tstd_Option_2433a560 { v: Arc::new(__nm_Tstd_Option_2433a560::C1(t_517)) };
}
_ => {
__nm_trap();
}
}
}
x_519 = r_518;
{ let __nm_s = t_487.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_520 = __f0.clone();
t_521 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_522 = k_std_map_get_72d7be2b_u(t_521, a0.f_1.clone(), v_520.clone());
{ let __nm_s = t_522;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_524 = 1u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_523 = __f0;
r_524 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_524) != 0 {
t_525 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k24523e67();
t_526 = __nm_cat(x_493.clone(), &*{t_525});
t_527 = __nm_cat(t_526, &*{v_520.f_0});
x_528 = { let mut __t = x_510; let __v = t_527; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_529 = x_528;
} else {
r_529 = x_510;
}
x_530 = r_529;
r_532 = x_530;
}
__nm_Tstrata_types_Resource::C1 => {
r_532 = x_510;
}
__nm_Tstrata_types_Resource::C2 => {
r_532 = x_510;
}
__nm_Tstrata_types_Resource::C3 => {
r_532 = x_510;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_531 = __f0.clone();
r_532 = x_510;
}
_ => {
__nm_trap();
}
}
}
x_533 = r_532;
x_534 = k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u(a0.clone(), t_487.clone(), x_493.clone(), x_533);
{ let __nm_s = t_487.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_535 = __f0.clone();
r_537 = 0u8;
}
__nm_Tstrata_types_Resource::C1 => {
r_537 = 0u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_537 = 1u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_537 = 1u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_536 = __f0.clone();
r_537 = 0u8;
}
_ => {
__nm_trap();
}
}
}
x_538 = r_537;
t_539 = k_std_set_elements_39aac489(t_487.f_3);
t_540 = x_534;
t_542 = 0u64;
t_543 = (t_539.len() as u64);
'l_L_544: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_542) >= (t_543)) as u8)) != 0 {
break 'l_L_544;
} else {
}
t_541 = t_539[__nm_ix(t_542)].clone();
{ let __nm_s = t_541.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Action::C0 => {
r_545 = 0u8;
}
__nm_Tstrata_types_Action::C1 => {
r_545 = 0u8;
}
__nm_Tstrata_types_Action::C2 => {
r_545 = 0u8;
}
__nm_Tstrata_types_Action::C3 => {
r_545 = 0u8;
}
__nm_Tstrata_types_Action::C4 => {
r_545 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_546 = (((x_538) == (r_545)) as u8);
t_547 = ((t_546) ^ (1u8));
if (t_547) != 0 {
t_548 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k732e000b();
t_549 = __nm_cat(x_493.clone(), &*{t_548});
t_550 = k_strata_kernel_debug_types_Action_c1269c7d(t_541);
t_551 = __nm_cat(t_549, &*{t_550});
t_552 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9fdd3ad1();
t_553 = __nm_cat(t_551, &*{t_552});
x_554 = { let mut __t = t_540; let __v = t_553; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_555 = x_554;
} else {
r_555 = t_540;
}
x_556 = r_555;
t_540 = x_556;
t_542 = (t_542).wrapping_add(1u64);
}
x_557 = t_540;
{ let __nm_s = t_487.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_583 = x_557;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_558 = __f0;
{ let __nm_s = x_519;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2433a560::C0 => {
r_560 = k_std_map_empty_709d5aea();
}
__nm_Tstd_Option_2433a560::C1(__f0) => {
v_559 = __f0;
r_560 = v_559;
}
_ => {
__nm_trap();
}
}
}
t_561 = k_std_set_empty_f00da84b();
x_562 = Tstrata_kernel_expr_TypeEnv { f_0: r_560, f_1: t_561, f_2: x_2.clone(), f_3: a0.f_1.clone() };
{ let __nm_s = t_487.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_563 = __f0;
r_565 = 0u8;
}
__nm_Tstrata_types_Resource::C1 => {
r_565 = 1u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_565 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_565 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_564 = __f0;
r_565 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_566 = k_strata_kernel_schema_mentions_field_f70e150d(v_558.clone());
t_567 = ((r_565) & (t_566));
if (t_567) != 0 {
t_568 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k874df44c();
t_569 = __nm_cat(x_493, &*{t_568});
x_570 = { let mut __t = x_557; let __v = t_569; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_581 = x_570;
} else {
t_571 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_562);
t_572 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_558, t_571);
{ let __nm_s = t_572;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_573 = __f0;
r_579 = x_557;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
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
}
_ => {
__nm_trap();
}
}
}
x_584 = r_583;
x_585 = x_584;
t_486 = x_585;
t_488 = (t_488).wrapping_add(1u64);
}
x_586 = t_486;
t_587 = k_std_map_values_c92b1204(a0.f_7.clone());
t_588 = x_586;
t_590 = 0u64;
t_591 = (t_587.len() as u64);
'l_L_592: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_590) >= (t_591)) as u8)) != 0 {
break 'l_L_592;
} else {
}
t_589 = t_587[__nm_ix(t_590)].clone();
t_593 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1b472371();
t_594 = t_589.f_0.f_0.clone();
x_595 = __nm_cat(t_593, &*{t_594});
t_596 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_597 = k_std_map_get_72d7be2b_u(t_596, a0.f_1.clone(), t_589.f_1.clone());
{ let __nm_s = t_597;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_598 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k24523e67();
t_599 = __nm_cat(x_595, &*{t_598});
t_600 = t_589.f_1.f_0;
t_601 = __nm_cat(t_599, &*{t_600});
x_602 = { let mut __t = t_588; let __v = t_601; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_873 = x_602;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_603 = __f0;
x_604 = v_603.f_2;
t_605 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_606 = k_std_map_get_57f6cd71_u(t_605, x_604.clone(), t_589.f_2.clone());
{ let __nm_s = t_606;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_607 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_ked354989();
t_608 = __nm_cat(x_595.clone(), &*{t_607});
t_609 = t_589.f_2.f_0.clone();
t_610 = __nm_cat(t_608, &*{t_609});
x_611 = { let mut __t = t_588; let __v = t_610; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_630 = x_611;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_612 = __f0;
{ let __nm_s = v_612.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_619 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_619 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_619 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_619 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_613 = __f0;
v_614 = __f1;
r_619 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_615 = __f0;
r_619 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_616 = __f0;
v_617 = __f1;
v_618 = __f2;
r_619 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_619 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_619) != 0 {
r_627 = t_588;
} else {
t_620 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka733451c();
t_621 = __nm_cat(x_595.clone(), &*{t_620});
t_622 = t_589.f_2.f_0.clone();
t_623 = __nm_cat(t_621, &*{t_622});
t_624 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k990c0444();
t_625 = __nm_cat(t_623, &*{t_624});
x_626 = { let mut __t = t_588; let __v = t_625; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_627 = x_626;
}
x_628 = r_627;
x_629 = x_628;
r_630 = x_629;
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
t_635 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k787e0358();
t_636 = __nm_cat(x_595.clone(), &*{t_635});
x_637 = { let mut __t = x_631; let __v = t_636; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_638 = x_637;
} else {
r_638 = x_631;
}
x_639 = r_638;
t_640 = k_std_set_empty_f00da84b();
x_641 = Tstrata_kernel_expr_TypeEnv { f_0: x_604.clone(), f_1: t_640, f_2: x_2.clone(), f_3: a0.f_1.clone() };
t_642 = x_639;
t_644 = 0u64;
t_645 = (t_589.f_4.len() as u64);
'l_L_646: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_644) >= (t_645)) as u8)) != 0 {
break 'l_L_646;
} else {
}
t_643 = t_589.f_4[__nm_ix(t_644)].clone();
{ let __nm_s = t_643.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_661 = t_642;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_647 = __f0;
t_648 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_641.clone());
t_649 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_647, t_648);
{ let __nm_s = t_649;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_650 = __f0;
r_659 = t_642;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_651 = __f0;
t_652 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f();
t_653 = __nm_cat(x_595.clone(), &*{t_652});
t_654 = __nm_cat(t_653, &*{t_643.f_0.clone()});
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
}
_ => {
__nm_trap();
}
}
}
x_662 = r_661;
t_663 = k_std_map_entries_72a575c4(t_643.f_4);
t_664 = x_662;
t_666 = 0u64;
t_667 = (t_663.len() as u64);
'l_L_668: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_666) >= (t_667)) as u8)) != 0 {
break 'l_L_668;
} else {
}
t_665 = t_663[__nm_ix(t_666)].clone();
t_669 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_670 = k_std_map_has_e02d1ba1_u(t_669, x_604.clone(), t_665.f_0.clone());
t_671 = ((t_670) ^ (1u8));
if (t_671) != 0 {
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
t_695 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f();
t_696 = __nm_cat(x_595.clone(), &*{t_695});
t_697 = __nm_cat(t_696, &*{t_643.f_0.clone()});
t_698 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2609cc15();
t_699 = __nm_cat(t_697, &*{t_698});
t_700 = t_665.f_0.f_0.clone();
t_701 = __nm_cat(t_699, &*{t_700});
t_702 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kc849f395();
t_703 = __nm_cat(t_701, &*{t_702});
t_704 = t_589.f_1.f_0.clone();
t_705 = __nm_cat(t_703, &*{t_704});
t_706 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke02978fe();
t_707 = __nm_cat(t_705, &*{t_706});
x_708 = { let mut __t = x_681; let __v = t_707; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_774 = x_708;
} else {
{ let __nm_s = t_665.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_709 = __f0.clone();
{ let __nm_s = v_709;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_716 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_710 = __f0;
r_716 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_711 = __f0;
r_716 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_712 = __f0;
r_716 = 1u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_713 = __f0;
r_716 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_714 = __f0;
r_716 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_715 = __f0;
r_716 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_759 = r_716;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_717 = __f0.clone();
v_718 = __f1.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_719 = __f0.clone();
v_720 = __f1.clone();
v_721 = __f2.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_722 = __f0.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C4 => {
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C5 => {
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_723 = __f0.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_724 = __f0.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_725 = __f0.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_726 = __f0.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_727 = __f0.clone();
v_728 = __f1.clone();
v_729 = __f2.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_730 = __f0.clone();
v_731 = __f1.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_732 = __f0.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_733 = __f0.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_734 = __f0.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_735 = __f0.clone();
v_736 = __f1.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_737 = __f0.clone();
v_738 = __f1.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_739 = __f0.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_740 = __f0.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_741 = __f0.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_742 = __f0.clone();
v_743 = __f1.clone();
v_744 = __f2.clone();
v_745 = __f3.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_746 = __f0.clone();
v_747 = __f1.clone();
v_748 = __f2.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_749 = __f0.clone();
v_750 = __f1.clone();
v_751 = __f2.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_752 = __f0.clone();
v_753 = __f1.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_754 = __f0.clone();
v_755 = __f1.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_756 = __f0.clone();
v_757 = __f1.clone();
r_759 = 0u8;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_758 = __f0.clone();
r_759 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_760 = ((r_759) ^ (1u8));
t_761 = ((x_682) & (t_760));
if (t_761) != 0 {
t_762 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f();
t_763 = __nm_cat(x_595.clone(), &*{t_762});
t_764 = __nm_cat(t_763, &*{t_643.f_0.clone()});
t_765 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2609cc15();
t_766 = __nm_cat(t_764, &*{t_765});
t_767 = t_665.f_0.f_0.clone();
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
}
x_775 = r_774;
t_776 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_641.clone());
t_777 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(t_665.f_1.clone(), t_776);
{ let __nm_s = t_777;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_778 = __f0;
r_791 = x_775;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_779 = __f0;
t_780 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f();
t_781 = __nm_cat(x_595.clone(), &*{t_780});
t_782 = __nm_cat(t_781, &*{t_643.f_0.clone()});
t_783 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k35b42cc4();
t_784 = __nm_cat(t_782, &*{t_783});
t_785 = t_665.f_0.f_0.clone();
t_786 = __nm_cat(t_784, &*{t_785});
t_787 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ad1de5e();
t_788 = __nm_cat(t_786, &*{t_787});
t_789 = __nm_cat(t_788, &*{v_779});
x_790 = { let mut __t = x_775; let __v = t_789; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_791 = x_790;
}
_ => {
__nm_trap();
}
}
}
x_792 = r_791;
if (x_682) != 0 {
{ let __nm_s = t_665.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_793 = __f0;
{ let __nm_s = v_793;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_821 = x_792;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_794 = __f0;
r_821 = x_792;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_795 = __f0;
r_821 = x_792;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_796 = __f0;
t_797 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_798 = k_strata_kernel_schema_WorkflowDef_states_4fe6fe87(t_589.clone());
t_799 = k_std_set_has_d3ea80de_u(t_797, t_798, v_796.clone());
t_800 = ((t_799) ^ (1u8));
if (t_800) != 0 {
t_801 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f();
t_802 = __nm_cat(x_595.clone(), &*{t_801});
t_803 = __nm_cat(t_802, &*{t_643.f_0.clone()});
t_804 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2609cc15();
t_805 = __nm_cat(t_803, &*{t_804});
t_806 = t_665.f_0.f_0;
t_807 = __nm_cat(t_805, &*{t_806});
t_808 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k592004d6();
t_809 = __nm_cat(t_807, &*{t_808});
t_810 = __nm_cat(t_809, &*{v_796});
t_811 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1c061583();
t_812 = __nm_cat(t_810, &*{t_811});
t_813 = t_589.f_0.f_0.clone();
t_814 = __nm_cat(t_812, &*{t_813});
x_815 = { let mut __t = x_792; let __v = t_814; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_816 = x_815;
} else {
r_816 = x_792;
}
x_817 = r_816;
r_821 = x_817;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_818 = __f0;
r_821 = x_792;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_819 = __f0;
r_821 = x_792;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_820 = __f0;
r_821 = x_792;
}
_ => {
__nm_trap();
}
}
}
x_822 = r_821;
r_865 = x_822;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_823 = __f0;
v_824 = __f1;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_825 = __f0;
v_826 = __f1;
v_827 = __f2;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_828 = __f0;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C4 => {
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C5 => {
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_829 = __f0;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_830 = __f0;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_831 = __f0;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_832 = __f0;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_833 = __f0;
v_834 = __f1;
v_835 = __f2;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_836 = __f0;
v_837 = __f1;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_838 = __f0;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_839 = __f0;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_840 = __f0;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_841 = __f0;
v_842 = __f1;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_843 = __f0;
v_844 = __f1;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_845 = __f0;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_846 = __f0;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_847 = __f0;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_848 = __f0;
v_849 = __f1;
v_850 = __f2;
v_851 = __f3;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_852 = __f0;
v_853 = __f1;
v_854 = __f2;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_855 = __f0;
v_856 = __f1;
v_857 = __f2;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_858 = __f0;
v_859 = __f1;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_860 = __f0;
v_861 = __f1;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_862 = __f0;
v_863 = __f1;
r_865 = x_792;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_864 = __f0;
r_865 = x_792;
}
_ => {
__nm_trap();
}
}
}
x_866 = r_865;
r_867 = x_866;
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
}
_ => {
__nm_trap();
}
}
}
x_874 = r_873;
t_588 = x_874;
t_590 = (t_590).wrapping_add(1u64);
}
x_875 = t_588;
x_876 = k_strata_kernel_computed_writer_problems_d8ad91fd_u(a0.clone(), x_875);
t_877 = k_std_map_values_2725ca6a(a0.f_8.clone());
t_878 = x_876;
t_880 = 0u64;
t_881 = (t_877.len() as u64);
'l_L_882: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_880) >= (t_881)) as u8)) != 0 {
break 'l_L_882;
} else {
}
t_879 = t_877[__nm_ix(t_880)].clone();
t_883 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kd7c3c568();
t_884 = t_879.f_0.f_0;
x_885 = __nm_cat(t_883, &*{t_884});
t_886 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_887 = k_std_map_get_72d7be2b_u(t_886, a0.f_1.clone(), t_879.f_1.clone());
{ let __nm_s = t_887;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_888 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k24523e67();
t_889 = __nm_cat(x_885, &*{t_888});
t_890 = t_879.f_1.f_0;
t_891 = __nm_cat(t_889, &*{t_890});
x_892 = { let mut __t = t_878; let __v = t_891; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_928 = x_892;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_893 = __f0;
x_894 = v_893.f_2;
x_895 = Tstrata_kernel_expr_TypeEnv { f_0: x_894, f_1: t_879.f_3, f_2: x_2.clone(), f_3: a0.f_1.clone() };
{ let __nm_s = t_879.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_907 = t_878;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_896 = __f0;
t_897 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_895.clone());
t_898 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_896, t_897);
{ let __nm_s = t_898;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_899 = __f0;
r_905 = t_878;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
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
v_918 = __f0;
r_924 = t_909;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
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
}
_ => {
__nm_trap();
}
}
}
x_929 = r_928;
t_878 = x_929;
t_880 = (t_880).wrapping_add(1u64);
}
x_930 = t_878;
t_931 = k_std_map_values_24f5f66b(a0.f_9.clone());
t_932 = k_std_set_empty_f00da84b();
t_933 = Tstd_Tuple2_ef805bd5 { f_0: x_930, f_1: t_932 };
t_934 = t_933;
t_936 = 0u64;
t_937 = (t_931.len() as u64);
'l_L_938: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_936) >= (t_937)) as u8)) != 0 {
break 'l_L_938;
} else {
}
t_935 = t_931[__nm_ix(t_936)].clone();
t_939 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf09345c3();
t_940 = t_935.f_0.f_0;
x_941 = __nm_cat(t_939, &*{t_940});
t_942 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k499930fe();
t_943 = k_std_str_starts_with_27c40306_u(t_935.f_1.clone(), t_942);
t_944 = ((t_943) ^ (1u8));
if (t_944) != 0 {
t_945 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k99e8e045();
t_946 = __nm_cat(x_941.clone(), &*{t_945});
x_947 = { let mut __t = t_934.f_0; let __v = t_946; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_948 = x_947;
} else {
r_948 = t_934.f_0;
}
x_949 = r_948;
t_950 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_951 = k_std_set_has_d3ea80de_u(t_950, t_934.f_1.clone(), t_935.f_1.clone());
if (t_951) != 0 {
t_952 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4fd58ac9();
t_953 = __nm_cat(x_941.clone(), &*{t_952});
t_954 = __nm_cat(t_953, &*{t_935.f_1.clone()});
t_955 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke590abf3();
t_956 = __nm_cat(t_954, &*{t_955});
x_957 = { let mut __t = x_949; let __v = t_956; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_958 = x_957;
} else {
r_958 = x_949;
}
x_959 = r_958;
t_960 = k_std_map_entries_c42aab45(t_935.f_3.clone());
t_961 = x_959;
t_963 = 0u64;
t_964 = (t_960.len() as u64);
'l_L_965: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_963) >= (t_964)) as u8)) != 0 {
break 'l_L_965;
} else {
}
t_962 = t_960[__nm_ix(t_963)].clone();
t_966 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f();
t_967 = __nm_cat(x_941.clone(), &*{t_966});
x_968 = __nm_cat(t_967, &*{t_962.f_0});
t_969 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_970 = t_962.f_1.f_0.clone();
t_971 = k_std_map_get_44a7418e_u(t_969, a0.f_8.clone(), t_970);
{ let __nm_s = t_971;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
t_972 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k5ba3e7fb();
t_973 = __nm_cat(x_968, &*{t_972});
t_974 = t_962.f_1.f_0;
t_975 = __nm_cat(t_973, &*{t_974.f_0});
x_976 = { let mut __t = t_961; let __v = t_975; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_1159 = x_976;
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_977 = __f0;
x_978 = v_977.f_3;
x_979 = v_977.f_1;
t_980 = t_962.f_1.f_1.clone();
t_981 = k_std_map_entries_1d1ceaac(t_980);
t_982 = t_961;
t_984 = 0u64;
t_985 = (t_981.len() as u64);
'l_L_986: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_984) >= (t_985)) as u8)) != 0 {
break 'l_L_986;
} else {
}
t_983 = t_981[__nm_ix(t_984)].clone();
t_987 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_988 = k_std_set_has_d3ea80de_u(t_987, x_978.clone(), t_983.f_0.clone());
t_989 = ((t_988) ^ (1u8));
if (t_989) != 0 {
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
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_996 = __f0.clone();
r_1010 = x_995;
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_997 = __f0.clone();
r_1010 = x_995;
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_998 = __f0.clone();
r_1010 = x_995;
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_999 = __f0.clone();
v_1000 = __f1.clone();
r_1010 = x_995;
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_1001 = __f0.clone();
t_1002 = k_strata_kernel_settings_view_argument_pro_ad5724a0_u(a0.clone(), v_1001);
{ let __nm_s = t_1002;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_1008 = x_995;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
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
__nm_Tstrata_types_ArgSource::C5 => {
r_1010 = x_995;
}
_ => {
__nm_trap();
}
}
}
x_1011 = r_1010;
{ let __nm_s = t_983.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_1012 = __f0;
r_1056 = x_1011;
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_1013 = __f0;
r_1056 = x_1011;
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_1014 = __f0;
r_1056 = x_1011;
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_1015 = __f0;
v_1016 = __f1;
t_1017 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1018 = k_std_map_get_ab55f9eb_u(t_1017, t_935.f_3.clone(), v_1015.clone());
{ let __nm_s = t_1018;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_52fe7aae::C0 => {
t_1019 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kce8a39dd();
t_1020 = __nm_cat(x_968.clone(), &*{t_1019});
t_1021 = __nm_cat(t_1020, &*{v_1015});
x_1022 = { let mut __t = x_1011; let __v = t_1021; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_1053 = x_1022;
}
__nm_Tstd_Option_52fe7aae::C1(__f0) => {
v_1023 = __f0;
t_1024 = ((v_1023.f_4) ^ (1u8));
if (t_1024) != 0 {
t_1025 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ce356bf();
t_1026 = __nm_cat(x_968.clone(), &*{t_1025});
t_1027 = __nm_cat(t_1026, &*{v_1015});
t_1028 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k42856c0b();
t_1029 = __nm_cat(t_1027, &*{t_1028});
x_1030 = { let mut __t = x_1011; let __v = t_1029; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_1050 = x_1030;
} else {
t_1039 = { (Arc::new(move |_a0: Tstrata_types_ArgSource| -> u8 { k_strata_kernel_schema_TenantSchema_proble_9329b14f_l_1031(_a0) }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>) };
t_1040 = k_std_map_values_9d67bb69(v_1023.f_1);
t_1041 = k_std_array_any_354c1bc1_u(t_1039, t_1040);
if (t_1041) != 0 {
t_1042 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ce356bf();
t_1043 = __nm_cat(x_968.clone(), &*{t_1042});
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
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_1055 = __f0;
r_1056 = x_1011;
}
__nm_Tstrata_types_ArgSource::C5 => {
r_1056 = x_1011;
}
_ => {
__nm_trap();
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
v_1061 = __f0;
t_1062 = k_std_map_entries_9d6fd27b(v_1061);
t_1063 = x_1059;
t_1065 = 0u64;
t_1066 = (t_1062.len() as u64);
'l_L_1067: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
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
v_1083 = __f0;
t_1084 = k_std_map_entries_45c2102e(v_1083);
t_1085 = x_1081;
t_1087 = 0u64;
t_1088 = (t_1084.len() as u64);
'l_L_1089: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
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
}
_ => {
__nm_trap();
}
}
}
x_1103 = r_1102;
t_1104 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1105 = k_std_map_get_72d7be2b_u(t_1104, a0.f_1.clone(), x_979);
{ let __nm_s = t_1105;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_1157 = x_1103;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_1106 = __f0;
t_1107 = t_962.f_1.f_2.clone();
t_1108 = x_1103;
t_1110 = 0u64;
t_1111 = (t_1107.len() as u64);
'l_L_1112: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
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
v_1115 = __f0;
t_1116 = k_strata_kernel_types_FieldType_ref_target_01044950(v_1115.f_2);
{ let __nm_s = t_1116;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_1118 = 0u8;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_1117 = __f0;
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
v_1138 = __f0;
{ let __nm_s = v_1138.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_1145 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_1145 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_1145 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_1145 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_1139 = __f0;
v_1140 = __f1;
r_1145 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_1141 = __f0;
r_1145 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_1142 = __f0;
v_1143 = __f1;
v_1144 = __f2;
r_1145 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_1145 = 0u8;
}
_ => {
__nm_trap();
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
}
_ => {
__nm_trap();
}
}
}
x_1158 = r_1157;
r_1159 = x_1158;
}
_ => {
__nm_trap();
}
}
}
x_1160 = r_1159;
x_1161 = x_1160;
t_961 = x_1161;
t_963 = (t_963).wrapping_add(1u64);
}
x_1162 = t_961;
t_1163 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1164 = k_std_set_insert_9d1a40e7_u(t_1163, t_934.f_1, t_935.f_1);
t_934 = Tstd_Tuple2_ef805bd5 { f_0: x_1162, f_1: t_1164 };
t_936 = (t_936).wrapping_add(1u64);
}
x_1165 = t_934.f_0;
t_1166 = k_std_map_values_0e7cc881(a0.f_1.clone());
t_1167 = x_1165;
t_1169 = 0u64;
t_1170 = (t_1166.len() as u64);
'l_L_1171: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_1169) >= (t_1170)) as u8)) != 0 {
break 'l_L_1171;
} else {
}
t_1168 = t_1166[__nm_ix(t_1169)].clone();
x_1172 = k_strata_kernel_definitions_unique_problem_c2f2131d_u(t_1168, t_1167);
t_1167 = x_1172;
t_1169 = (t_1169).wrapping_add(1u64);
}
x_1173 = t_1167;
x_1174 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u(a0.clone(), x_2.clone(), x_1173);
x_1175 = k_strata_kernel_definitions_automation_pro_12d527e1_u(a0.clone(), x_2.clone(), x_1174);
x_1176 = k_strata_kernel_definitions_operation_prob_0777cbb4_u(a0.clone(), x_2, x_1175);
x_1177 = k_strata_kernel_aggregates_problems_17b05020_u(a0.clone(), x_1176);
x_1178 = k_strata_kernel_settings_definition_proble_3256fd2f_u(a0.clone(), x_1177);
x_1179 = k_strata_kernel_capabilities_declaration_p_9ea03c70_u(a0.clone(), x_1178);
x_1180 = k_strata_kernel_holds_problems_9f278cba_u(a0.clone(), x_1179);
x_1181 = k_strata_kernel_duties_problems_53753172_u(a0.clone(), x_1180);
x_1182 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u(a0.clone(), x_1181);
x_1183 = k_strata_kernel_object_meta_problems_6349296e_u(a0.clone(), x_1182);
x_1184 = k_strata_kernel_search_problems_833baaed_u(a0.clone(), x_1183);
x_1185 = k_strata_kernel_templates_problems_ca8fa7cd_u(a0.clone(), x_1184);
x_1186 = k_strata_kernel_products_problems_8aa5d983_u(a0.clone(), x_1185);
x_1187 = k_strata_kernel_ui_problems_8fa4825d_u(a0, x_1186);
return x_1187;
}

pub fn k_strata_kernel_schema_TenantSchema_workfl_9b00cdb7_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId) -> Arc<Vec<Tstrata_types_WorkflowDef>> {
let mut t_2: Arc<dyn Fn(Tstrata_types_WorkflowDef) -> u8> = (Arc::new(|_p0: Tstrata_types_WorkflowDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowDef) -> u8>);
let mut t_3: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
t_2 = { let __c0 = a1; (Arc::new(move |_a0: Tstrata_types_WorkflowDef| -> u8 { k_strata_kernel_schema_TenantSchema_workfl_9b00cdb7_u_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowDef) -> u8>) };
t_3 = k_std_map_values_c92b1204(a0.f_7);
return k_std_array_filter_7fd3ab8b_u(t_2, t_3);
}

pub fn k_strata_kernel_schema_TenantSchema_workfl_9b00cdb7_u_l_0(mut cp_1: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_WorkflowDef) -> u8 {
return k_strata_types_ObjectTypeId_eq_ee014195_u(a0.f_1, cp_1);
}

pub fn k_strata_kernel_scoped_of_8d431571_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_PrincipalId) -> Arc<Vec<Tstrata_types_ScopedRole>> {
let mut v_0: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_3: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8> = (Arc::new(|_p0: Tstrata_types_ScopedRole| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>);
let mut r_4: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_5ecd551b::C0 => {
r_4 = k_strata_kernel_scoped_of_8d431571_u_k507a52e5();
}
__nm_Tstd_Option_5ecd551b::C1(__f0) => {
v_0 = __f0;
t_3 = { let __c0 = a1; (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_scoped_of_8d431571_u_l_1(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
r_4 = k_std_array_filter_718768e5_u(t_3, v_0);
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

fn k_strata_kernel_scoped_of_8d431571_u_k507a52e5__nm_init() -> Arc<Vec<Tstrata_types_ScopedRole>> {
return Arc::new(Vec::<Tstrata_types_ScopedRole>::new());
}

pub fn k_strata_kernel_scoped_of_8d431571_u_k507a52e5() -> Arc<Vec<Tstrata_types_ScopedRole>> { __nm_konst(5434474295337858672u64, "k_strata_kernel_scoped_of_8d431571_u_k507a52e5", k_strata_kernel_scoped_of_8d431571_u_k507a52e5__nm_init) }

pub fn k_strata_kernel_scoped_of_8d431571_u_l_1(mut cp_2: Tstrata_types_PrincipalId, mut a0: Tstrata_types_ScopedRole) -> u8 {
return k_strata_types_PrincipalId_eq_f32e258b_u(a0.f_0, cp_2);
}

pub fn k_strata_kernel_settings_SETTING_DEFINE_338b7429(mut a0: u8) -> Arc<String> {
return k_strata_kernel_settings_SETTING_DEFINE_338b7429_k8b3455b8();
}

fn k_strata_kernel_settings_SETTING_DEFINE_338b7429_k8b3455b8__nm_init() -> Arc<String> {
return Arc::new(String::from("setting-define"));
}

pub fn k_strata_kernel_settings_SETTING_DEFINE_338b7429_k8b3455b8() -> Arc<String> { __nm_konst(4271731950880858706u64, "k_strata_kernel_settings_SETTING_DEFINE_338b7429_k8b3455b8", k_strata_kernel_settings_SETTING_DEFINE_338b7429_k8b3455b8__nm_init) }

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

pub fn k_strata_kernel_transition_TEAM_PREFIX_5c459d22(mut a0: u8) -> Arc<String> {
return k_strata_kernel_transition_TEAM_PREFIX_5c459d22_k5411974a();
}

fn k_strata_kernel_transition_TEAM_PREFIX_5c459d22_k5411974a__nm_init() -> Arc<String> {
return Arc::new(String::from("team:"));
}

pub fn k_strata_kernel_transition_TEAM_PREFIX_5c459d22_k5411974a() -> Arc<String> { __nm_konst(5474739828599386169u64, "k_strata_kernel_transition_TEAM_PREFIX_5c459d22_k5411974a", k_strata_kernel_transition_TEAM_PREFIX_5c459d22_k5411974a__nm_init) }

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

fn k_strata_kernel_triggers_stamp_definitions_4124b3b0_u_k2757ff57__nm_init() -> Tstd_Option_1e1b3699 {
return Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}

pub fn k_strata_kernel_triggers_stamp_definitions_4124b3b0_u_k2757ff57() -> Tstd_Option_1e1b3699 { __nm_konst(14083930160024998102u64, "k_strata_kernel_triggers_stamp_definitions_4124b3b0_u_k2757ff57", k_strata_kernel_triggers_stamp_definitions_4124b3b0_u_k2757ff57__nm_init) }

fn k_strata_kernel_triggers_stamp_definitions_4124b3b0_u_kf15bfafb__nm_init() -> Tstd_Option_9106fc70 {
return Tstd_Option_9106fc70 { v: Arc::new(__nm_Tstd_Option_9106fc70::C0) };
}

pub fn k_strata_kernel_triggers_stamp_definitions_4124b3b0_u_kf15bfafb() -> Tstd_Option_9106fc70 { __nm_konst(17302255061470651063u64, "k_strata_kernel_triggers_stamp_definitions_4124b3b0_u_kf15bfafb", k_strata_kernel_triggers_stamp_definitions_4124b3b0_u_kf15bfafb__nm_init) }

