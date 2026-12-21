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

#[derive(Clone)]
pub struct Tstd_Map_3fb0a56e {
pub f_0: Arc<Vec<Tstd_Tuple2_295394a8>>,
}

impl Tstd_Map_3fb0a56e {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_3fb0a56e { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Map_b4bd2290 {
pub f_0: Arc<Vec<Tstd_Tuple2_b38f3760>>,
}

impl Tstd_Map_b4bd2290 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_b4bd2290 { f_0: Arc::new(Vec::new()) } }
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
pub struct Tstd_Tuple2_4e5103a2 {
pub f_0: Tstrata_types_TenantSchema,
pub f_1: Tstd_Set_af8caed9,
}

impl Tstd_Tuple2_4e5103a2 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_4e5103a2 { f_0: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_1: Tstd_Set_af8caed9 { f_0: Arc::new(Vec::new()) } } }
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
pub struct Tstd_Tuple2_742034e3 {
pub f_0: Tstrata_kernel_dependencies_DependentId,
pub f_1: Big,
}

impl Tstd_Tuple2_742034e3 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_742034e3 { f_0: Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(Tstrata_types_QueryId { f_0: Arc::new(String::new()) })) }, f_1: Big::default() } }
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
pub struct Tstd_Tuple2_b38f3760 {
pub f_0: Tstrata_kernel_dependencies_DependentId,
pub f_1: Tstrata_kernel_dependencies_Reads,
}

impl Tstd_Tuple2_b38f3760 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_b38f3760 { f_0: Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(Tstrata_types_QueryId { f_0: Arc::new(String::new()) })) }, f_1: Tstrata_kernel_dependencies_Reads { f_0: Tstd_Set_ea0251ef { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Set_bdc8c710 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Set_af8caed9 { f_0: Arc::new(Vec::new()) } } } }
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
pub struct Tstrata_kernel_dependencies_DependencyGraph {
pub f_0: Tstd_Map_b4bd2290,
}

impl Tstrata_kernel_dependencies_DependencyGraph {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_dependencies_DependencyGraph { f_0: Tstd_Map_b4bd2290 { f_0: Arc::new(Vec::new()) } } }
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
pub struct Tstrata_kernel_rewrite_Sub {
pub f_0: Tstrata_types_SchemaChange,
pub f_1: Tstrata_types_TenantSchema,
}

impl Tstrata_kernel_rewrite_Sub {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_rewrite_Sub { f_0: Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C0(Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, Arc::new(String::new()))) }, f_1: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } } } }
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
pub enum __nm_Tstrata_types_Result_bbbc54a1 {
C0(Tstd_Tuple2_4e5103a2),
C1(Arc<String>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_bbbc54a1 { pub v: Arc<__nm_Tstrata_types_Result_bbbc54a1> }

impl Tstrata_types_Result_bbbc54a1 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(Tstd_Tuple2_4e5103a2 { f_0: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_1: Tstd_Set_af8caed9 { f_0: Arc::new(Vec::new()) } })) } }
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

pub fn k_std_array_all_30c02516_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>, mut a1: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>) -> u8 {
let mut t_0: u8;
let mut t_2: u64;
let mut t_3: u64;
t_0 = 1u8;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.all");
let mut t_1: Tstrata_kernel_dependencies_DependentId;
let mut r_5: u8;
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

pub fn k_std_array_bsearch_c132e0b8_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId>, mut a2: Arc<Vec<Tstd_Tuple2_295394a8>>, mut a3: Tstrata_kernel_dependencies_DependentId) -> Big {
let mut t_0: Big;
let mut t_1: Big;
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_6bb949e5_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_e8d11e15_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_b38f3760) -> Tstrata_kernel_dependencies_DependentId>, mut a2: Arc<Vec<Tstd_Tuple2_b38f3760>>, mut a3: Tstrata_kernel_dependencies_DependentId) -> Big {
let mut t_0: Big;
let mut t_1: Big;
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_e5d2a040_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_eee6da52_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId>, mut a2: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>, mut a3: Tstrata_kernel_dependencies_DependentId) -> Big {
let mut t_0: Big;
let mut t_1: Big;
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_0eec188a_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_f0e87425_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple4_957159a2) -> Tstrata_kernel_dependencies_DependentId>, mut a2: Arc<Vec<Tstd_Tuple4_957159a2>>, mut a3: Tstrata_kernel_dependencies_DependentId) -> Big {
let mut t_0: Big;
let mut t_1: Big;
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_c0c985b3_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_go_0eec188a_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId>, mut a2: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>, mut a3: Tstrata_kernel_dependencies_DependentId, mut a4: Big, mut a5: Big) -> Big {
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
let mut t_7: Tstrata_kernel_dependencies_DependentId;
let mut t_8: Tstrata_kernel_dependencies_DependentId;
let mut t_9: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>;
let mut t_10: Tstd_Ordering;
let mut r_13: Big;
let mut tcp_a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut tcp_a1: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId>;
let mut tcp_a2: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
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

pub fn k_std_array_bsearch_go_e5d2a040_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_b38f3760) -> Tstrata_kernel_dependencies_DependentId>, mut a2: Arc<Vec<Tstd_Tuple2_b38f3760>>, mut a3: Tstrata_kernel_dependencies_DependentId, mut a4: Big, mut a5: Big) -> Big {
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
let mut t_7: Tstd_Tuple2_b38f3760;
let mut t_8: Tstrata_kernel_dependencies_DependentId;
let mut t_9: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>;
let mut t_10: Tstd_Ordering;
let mut r_13: Big;
let mut tcp_a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_b38f3760) -> Tstrata_kernel_dependencies_DependentId>;
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_b38f3760>>;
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

pub fn k_std_array_concat_91950606_u(mut a0: Arc<Vec<Tstd_Tuple2_b38f3760>>, mut a1: Arc<Vec<Tstd_Tuple2_b38f3760>>) -> Arc<Vec<Tstd_Tuple2_b38f3760>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_b38f3760>>;
let mut t_2: u64;
let mut t_3: u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
let mut t_1: Tstd_Tuple2_b38f3760;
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
let mut t_0: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_2: u64;
let mut t_3: u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
let mut t_1: Tstrata_kernel_dependencies_DependentId;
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
let mut t_0: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_1: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_std_array_filter_c2822460_u_kf1806c9b();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("std.array.filter");
let mut t_2: Tstrata_kernel_dependencies_DependentId;
let mut t_6: u8;
let mut r_7: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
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
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Arc<Vec<Tstd_Tuple2_b38f3760>>;
let mut t_3: Arc<Vec<Tstd_Tuple2_b38f3760>>;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Arc<Vec<Tstd_Tuple2_b38f3760>>;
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
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_3: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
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

pub fn k_std_array_remove_at_6c2a93c6_u(mut a0: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>, mut a1: Big) -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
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

pub fn k_std_fst_c149a84f(mut a0: Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId {
return a0.f_0;
}

pub fn k_std_fst_d6543679(mut a0: Tstd_Tuple2_b38f3760) -> Tstrata_kernel_dependencies_DependentId {
return a0.f_0;
}

fn k_std_map_empty_1508a53d__nm_init() -> Tstd_Map_3fb0a56e {
return k_std_map_empty_1508a53d_k95e4a31b();
}

pub fn k_std_map_empty_1508a53d() -> Tstd_Map_3fb0a56e { __nm_konst(7513827818150238600u64, "k_std_map_empty_1508a53d", k_std_map_empty_1508a53d__nm_init) }

fn k_std_map_empty_1508a53d_k95e4a31b__nm_init() -> Tstd_Map_3fb0a56e {
let mut t_0: Arc<Vec<Tstd_Tuple2_295394a8>>;
t_0 = Arc::new(Vec::<Tstd_Tuple2_295394a8>::new());
return Tstd_Map_3fb0a56e { f_0: t_0 };
}

pub fn k_std_map_empty_1508a53d_k95e4a31b() -> Tstd_Map_3fb0a56e { __nm_konst(15891876924159351939u64, "k_std_map_empty_1508a53d_k95e4a31b", k_std_map_empty_1508a53d_k95e4a31b__nm_init) }

fn k_std_map_empty_4822490b__nm_init() -> Tstd_Map_f6f6da5f {
return k_std_map_empty_4822490b_k2da6d582();
}

pub fn k_std_map_empty_4822490b() -> Tstd_Map_f6f6da5f { __nm_konst(12373283832440655488u64, "k_std_map_empty_4822490b", k_std_map_empty_4822490b__nm_init) }

fn k_std_map_empty_4822490b_k2da6d582__nm_init() -> Tstd_Map_f6f6da5f {
let mut t_0: Arc<Vec<Tstd_Tuple2_7892ccf0>>;
t_0 = Arc::new(Vec::<Tstd_Tuple2_7892ccf0>::new());
return Tstd_Map_f6f6da5f { f_0: t_0 };
}

pub fn k_std_map_empty_4822490b_k2da6d582() -> Tstd_Map_f6f6da5f { __nm_konst(6995129744235582119u64, "k_std_map_empty_4822490b_k2da6d582", k_std_map_empty_4822490b_k2da6d582__nm_init) }

fn k_std_map_empty_cf5e5422__nm_init() -> Tstd_Map_b4bd2290 {
return k_std_map_empty_cf5e5422_kd398fb9c();
}

pub fn k_std_map_empty_cf5e5422() -> Tstd_Map_b4bd2290 { __nm_konst(15532780946981699981u64, "k_std_map_empty_cf5e5422", k_std_map_empty_cf5e5422__nm_init) }

fn k_std_map_empty_cf5e5422_kd398fb9c__nm_init() -> Tstd_Map_b4bd2290 {
let mut t_0: Arc<Vec<Tstd_Tuple2_b38f3760>>;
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
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_6: Tstd_Option_4c40ffcd;
x_0 = k_std_map_search_eeaf3ef7_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
let mut t_3: Arc<Vec<Tstd_Tuple2_b38f3760>>;
let mut t_4: Big;
let mut t_5: Tstd_Tuple2_b38f3760;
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
let mut t_0: Big;
let mut t_1: Big;
t_0 = Big::S(0i64);
t_1 = k_std_map_search_da43d36e_u(a0, a1, a2);
return __nm_ble(t_0, t_1);
}

pub fn k_std_map_insert_f647b98f_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_b4bd2290, mut a2: Tstrata_kernel_dependencies_DependentId, mut a3: Tstrata_kernel_dependencies_Reads) -> Tstd_Map_b4bd2290 {
let mut x_0: Arc<Vec<Tstd_Tuple2_b38f3760>>;
let mut x_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_10: Arc<Vec<Tstd_Tuple2_b38f3760>>;
x_0 = k_std_map_entries_1e9d8282(a1.clone());
x_1 = k_std_map_search_eeaf3ef7_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
let mut t_4: Tstd_Tuple2_b38f3760;
let mut t_5: Big;
t_4 = Tstd_Tuple2_b38f3760 { f_0: a2, f_1: a3 };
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
let mut t_9: Tstd_Tuple2_b38f3760;
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_b38f3760 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_1ccbc98a_u(x_0, t_8, t_9);
}
return Tstd_Map_b4bd2290 { f_0: r_10 };
}

pub fn k_std_map_search_da43d36e_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_3fb0a56e, mut a2: Tstrata_kernel_dependencies_DependentId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId>;
let mut t_1: Arc<Vec<Tstd_Tuple2_295394a8>>;
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_295394a8| -> Tstrata_kernel_dependencies_DependentId { k_std_fst_c149a84f(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId>) };
t_1 = k_std_map_entries_ea108baa(a1);
return k_std_array_bsearch_c132e0b8_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_eeaf3ef7_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_b4bd2290, mut a2: Tstrata_kernel_dependencies_DependentId) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_b38f3760) -> Tstrata_kernel_dependencies_DependentId>;
let mut t_1: Arc<Vec<Tstd_Tuple2_b38f3760>>;
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_b38f3760| -> Tstrata_kernel_dependencies_DependentId { k_std_fst_d6543679(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_b38f3760) -> Tstrata_kernel_dependencies_DependentId>) };
t_1 = k_std_map_entries_1e9d8282(a1);
return k_std_array_bsearch_e8d11e15_u(a0, t_0, t_1, a2);
}

pub fn k_std_set_elements_1e0e2f82(mut a0: Tstd_Set_af8caed9) -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> {
return a0.f_0;
}

fn k_std_set_empty_d71be67b__nm_init() -> Tstd_Set_af8caed9 {
return k_std_set_empty_d71be67b_ka7f95086();
}

pub fn k_std_set_empty_d71be67b() -> Tstd_Set_af8caed9 { __nm_konst(8808762856648805522u64, "k_std_set_empty_d71be67b", k_std_set_empty_d71be67b__nm_init) }

fn k_std_set_empty_d71be67b_ka7f95086__nm_init() -> Tstd_Set_af8caed9 {
let mut t_0: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
t_0 = Arc::new(Vec::<Tstrata_kernel_dependencies_DependentId>::new());
return Tstd_Set_af8caed9 { f_0: t_0 };
}

pub fn k_std_set_empty_d71be67b_ka7f95086() -> Tstd_Set_af8caed9 { __nm_konst(9467688166531060119u64, "k_std_set_empty_d71be67b_ka7f95086", k_std_set_empty_d71be67b_ka7f95086__nm_init) }

pub fn k_std_set_has_e18df56a_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Set_af8caed9, mut a2: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_0: Big;
let mut t_2: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId>;
let mut t_3: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_4: Big;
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
let mut t_1: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId>;
let mut t_2: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut x_3: Big;
let mut t_4: Big;
let mut t_5: u8;
let mut r_11: Tstd_Set_af8caed9;
t_1 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Tstrata_kernel_dependencies_DependentId { k_std_set_insert_a9d5ad60_u_l_0(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId>) };
t_2 = k_std_set_elements_1e0e2f82(a1.clone());
x_3 = k_std_array_bsearch_eee6da52_u(a0, t_1, t_2, a2.clone());
t_4 = Big::S(0i64);
t_5 = __nm_ble(t_4, x_3.clone());
if (t_5) != 0 {
r_11 = a1;
} else {
let mut t_6: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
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

pub fn k_std_set_remove_878118dc_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Set_af8caed9, mut a2: Tstrata_kernel_dependencies_DependentId) -> Tstd_Set_af8caed9 {
let mut t_1: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId>;
let mut t_2: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut x_3: Big;
let mut t_4: Big;
let mut t_5: u8;
let mut r_8: Tstd_Set_af8caed9;
t_1 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Tstrata_kernel_dependencies_DependentId { k_std_set_remove_878118dc_u_l_0(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstrata_kernel_dependencies_DependentId>) };
t_2 = k_std_set_elements_1e0e2f82(a1.clone());
x_3 = k_std_array_bsearch_eee6da52_u(a0, t_1, t_2, a2);
t_4 = Big::S(0i64);
t_5 = __nm_ble(t_4, x_3.clone());
if (t_5) != 0 {
let mut t_6: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_7: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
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

pub fn k_std_set_size_103f45ab(mut a0: Tstd_Set_af8caed9) -> Big {
let mut t_0: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
t_0 = k_std_set_elements_1e0e2f82(a0);
return __nm_bofu(((({t_0}.len() as u64)) as u128));
}

pub fn k_strata_kernel_agents_ADMIN_CAPABILITIES_5e73627d(mut a0: u8) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<String>;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_3: Arc<String>;
let mut t_4: Arc<Vec<Arc<String>>>;
let mut t_5: Arc<String>;
let mut t_6: Arc<Vec<Arc<String>>>;
let mut t_7: Arc<String>;
let mut t_8: Arc<Vec<Arc<String>>>;
let mut t_9: Arc<String>;
let mut t_10: Arc<Vec<Arc<String>>>;
let mut t_11: Arc<String>;
let mut t_12: Arc<Vec<Arc<String>>>;
let mut t_13: Arc<String>;
let mut t_14: Arc<Vec<Arc<String>>>;
let mut t_15: Arc<String>;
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
let mut x_0: Tstd_Set_a4e5261e;
let mut t_1: Arc<Vec<Tstrata_types_PolicyDef>>;
let mut t_2: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_3: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_4: Tstrata_types_RoleId;
let mut t_5: u8;
let mut r_9: Tstd_Set_284063f7;
let mut t_10: Tstd_Set_284063f7;
let mut t_12: u64;
let mut t_13: u64;
let mut t_31: Tstd_Set_284063f7;
let mut t_33: u64;
let mut t_34: u64;
x_0 = k_strata_kernel_agents_roles_held_72ca4d00_u(a0, a1.clone(), a2);
t_1 = k_std_map_values_8f64977d(a1.f_6.clone());
t_2 = k_std_set_elements_7ed4fff1(x_0.clone());
t_3 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_4 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_5 = k_std_set_has_4580e789_u(t_3, x_0.clone(), t_4);
if (t_5) != 0 {
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_7: Tstd_Set_284063f7;
let mut t_8: Arc<String>;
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
let mut t_11: Tstrata_types_RoleId;
let mut t_15: Tstd_Set_284063f7;
let mut t_16: Arc<Vec<Arc<String>>>;
let mut t_17: Tstd_Set_284063f7;
let mut t_19: u64;
let mut t_20: u64;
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
let mut t_18: Arc<String>;
let mut t_24: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_25: Arc<Vec<Arc<String>>>;
let mut t_26: u8;
let mut r_30: Tstd_Set_284063f7;
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
t_18 = t_16[__nm_ix(t_19)].clone();
t_24 = { let __c0 = t_18.clone(); (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_agents_admin_powers_9aa32daf_u_l_22(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_25 = k_strata_kernel_agents_ADMIN_CAPABILITIES_5e73627d(0u8);
t_26 = k_std_array_any_2cbde623_u(t_24, t_25);
if (t_26) != 0 {
let mut t_27: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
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
let mut t_32: Tstrata_types_PolicyDef;
let mut t_36: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_37: u8;
let mut t_38: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_39: Tstrata_types_Action;
let mut t_40: u8;
let mut t_41: u8;
let mut r_49: Tstd_Set_284063f7;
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
let mut r_48: Tstd_Set_284063f7;
{ let __nm_s = t_32.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C2 => {
let mut t_43: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_44: Arc<String>;
t_43 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_44 = k_strata_kernel_agents_admin_powers_9aa32daf_u_k9dc6733e();
r_48 = k_std_set_insert_9d1a40e7_u(t_43, t_31, t_44);
}
__nm_Tstrata_types_Resource::C3 => {
let mut t_45: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_46: Arc<String>;
t_45 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_46 = k_strata_kernel_agents_admin_powers_9aa32daf_u_k6992cd98();
r_48 = k_std_set_insert_9d1a40e7_u(t_45, t_31, t_46);
}
_ => {
r_48 = t_31;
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
let mut t_0: Tstd_Option_ac72a09a;
let mut t_1: Tstd_Option_ac72a09a;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_strata_kernel_agents_admin_scope_fc12d2aa_keda57d20();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.agents.admin_scope");
let mut t_2: Arc<String>;
let mut r_41: Tstd_Option_ac72a09a;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_6: Arc<String>;
let mut x_7: Big;
let mut t_8: Big;
let mut t_9: u8;
let mut r_38: u8;
let mut r_39: Tstd_Option_ac72a09a;
t_6 = k_strata_kernel_agents_admin_scope_fc12d2aa_k0d379ce5();
x_7 = k_std_str_find_f01bda8b_u(t_2.clone(), t_6);
t_8 = Big::S(0i64);
t_9 = __nm_blt(x_7.clone(), t_8);
if (t_9) != 0 {
r_38 = 1u8;
} else {
let mut t_10: Big;
let mut t_11: Big;
let mut t_12: u64;
let mut x_13: Arc<String>;
let mut t_14: Big;
let mut t_15: Big;
let mut t_16: Big;
let mut t_17: Big;
let mut t_18: Big;
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: u64;
let mut x_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: u8;
let mut t_25: Arc<String>;
let mut t_26: u8;
let mut t_27: Arc<String>;
let mut t_28: u8;
let mut t_29: Arc<String>;
let mut t_30: u8;
let mut t_31: u8;
let mut t_32: u8;
let mut t_33: u8;
let mut t_34: u8;
let mut t_35: Big;
let mut t_36: Big;
let mut t_37: u8;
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
let mut v_40: Arc<String>;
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
let mut t_0: Arc<String>;
let mut t_1: u8;
let mut r_11: Tstd_Option_ac72a09a;
t_0 = k_strata_kernel_agents_AGENT_PREFIX_3d92b43c(0u8);
t_1 = k_std_str_starts_with_27c40306_u(a0.f_0.clone(), t_0);
if (t_1) != 0 {
let mut t_2: Arc<String>;
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: Arc<String>;
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: u64;
let mut t_10: Arc<String>;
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

pub fn k_strata_kernel_agents_ceiling_problem_3b7f6427_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_PrincipalId, mut a2: Tstrata_types_Intent) -> Tstd_Option_ac72a09a {
let mut r_266: Tstd_Option_ac72a09a;
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
let mut v_106: Tstrata_types_ObjectTypeId;
let mut t_108: Tstrata_types_Principal;
let mut t_109: Tstrata_types_Action;
let mut t_110: Tstrata_types_Resource;
let mut t_111: u8;
let mut t_112: u8;
let mut r_118: Tstd_Option_ac72a09a;
v_106 = __f0.clone();
t_108 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(a1.clone())) };
t_109 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_kbdd7065c();
t_110 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(v_106.clone())) };
t_111 = k_strata_kernel_rules_may_attempt_b0c6b353_u(a0, t_108, t_109, t_110);
t_112 = ((t_111) ^ (1u8));
if (t_112) != 0 {
let mut t_113: Arc<String>;
let mut t_114: Arc<String>;
let mut t_115: Arc<String>;
let mut t_116: Arc<String>;
let mut t_117: Arc<String>;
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
let mut v_119: Tstrata_types_ObjectTypeId;
let mut t_123: Tstrata_types_Principal;
let mut t_124: Tstrata_types_Action;
let mut t_125: Tstrata_types_Resource;
let mut t_126: u8;
let mut t_127: u8;
let mut r_133: Tstd_Option_ac72a09a;
v_119 = __f0.clone();
t_123 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(a1.clone())) };
t_124 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k28518b35();
t_125 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(v_119.clone())) };
t_126 = k_strata_kernel_rules_may_attempt_b0c6b353_u(a0, t_123, t_124, t_125);
t_127 = ((t_126) ^ (1u8));
if (t_127) != 0 {
let mut t_128: Arc<String>;
let mut t_129: Arc<String>;
let mut t_130: Arc<String>;
let mut t_131: Arc<String>;
let mut t_132: Arc<String>;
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
let mut v_134: Tstrata_types_ObjectTypeId;
let mut t_137: Tstrata_types_Principal;
let mut t_138: Tstrata_types_Action;
let mut t_139: Tstrata_types_Resource;
let mut t_140: u8;
let mut t_141: u8;
let mut r_147: Tstd_Option_ac72a09a;
v_134 = __f0.clone();
t_137 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(a1.clone())) };
t_138 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k68769a48();
t_139 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(v_134.clone())) };
t_140 = k_strata_kernel_rules_may_attempt_b0c6b353_u(a0, t_137, t_138, t_139);
t_141 = ((t_140) ^ (1u8));
if (t_141) != 0 {
let mut t_142: Arc<String>;
let mut t_143: Arc<String>;
let mut t_144: Arc<String>;
let mut t_145: Arc<String>;
let mut t_146: Arc<String>;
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
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
let mut v_160: Tstrata_types_SettingLevel;
let mut t_164: Tstd_Option_ac72a09a;
let mut r_177: Tstd_Option_ac72a09a;
v_160 = __f1.clone();
t_164 = k_strata_kernel_agents_setting_capability_57ddfc6d(v_160);
{ let __nm_s = t_164;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_177 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k57cadc5a();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_165: Arc<String>;
let mut t_166: Tstrata_types_Principal;
let mut t_167: Tstrata_types_Grant;
let mut t_168: Tstd_Set_1aa56dfa;
let mut t_169: u8;
let mut t_170: u8;
let mut r_176: Tstd_Option_ac72a09a;
v_165 = __f0;
t_166 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(a1.clone())) };
t_167 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(v_165.clone())) };
t_168 = k_std_set_singleton_448112f6(t_167);
t_169 = k_strata_kernel_rules_holds_any_eacfda35_u(a0, t_166, t_168);
t_170 = ((t_169) ^ (1u8));
if (t_170) != 0 {
let mut t_171: Arc<String>;
let mut t_172: Arc<String>;
let mut t_173: Arc<String>;
let mut t_174: Arc<String>;
let mut t_175: Arc<String>;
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
let mut v_178: Tstrata_types_TenantOperationId;
let mut t_181: Tstd_Option_3723395b;
let mut r_184: Tstd_Option_113152d7;
let mut r_199: Tstd_Option_ac72a09a;
v_178 = __f0.clone();
t_181 = a0.f_5.f_12.clone();
{ let __nm_s = t_181;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_184 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_kde461244();
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
let mut v_182: Tstd_Map_4319e4a8;
let mut t_183: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>;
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
let mut t_185: Arc<String>;
let mut t_186: Arc<String>;
let mut t_187: Arc<String>;
let mut t_188: Arc<String>;
let mut t_189: Arc<String>;
t_185 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k25f7ad6a();
t_186 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_ka176b15e();
t_187 = __nm_cat(t_186, &*{v_178.f_0});
t_188 = __nm_cat(a1.f_0, &*{t_187});
t_189 = __nm_cat(t_185, &*{t_188});
r_199 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_189)) };
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
let mut v_190: Tstrata_types_TenantOperationDef;
let mut t_191: Tstrata_types_Principal;
let mut t_192: u8;
let mut r_198: Tstd_Option_ac72a09a;
v_190 = __f0;
t_191 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(a1.clone())) };
t_192 = k_strata_kernel_agents_may_invoke_d72525f1_u(a0, t_191, v_190);
if (t_192) != 0 {
r_198 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k57cadc5a();
} else {
let mut t_193: Arc<String>;
let mut t_194: Arc<String>;
let mut t_195: Arc<String>;
let mut t_196: Arc<String>;
let mut t_197: Arc<String>;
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
_ => {
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
t_2 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k25f7ad6a();
t_3 = k_strata_kernel_agents_ceiling_problem_3b7f6427_u_k6a007975();
t_4 = k_strata_kernel_intent_Intent_name_5451fcbd(a2);
t_5 = __nm_cat(t_3, &*{t_4});
t_6 = __nm_cat(a1.f_0, &*{t_5});
t_7 = __nm_cat(t_2, &*{t_6});
r_266 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_7)) };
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
let mut t_0: Tstrata_kernel_agents_Gate;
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

pub fn k_strata_kernel_agents_may_invoke_d72525f1_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_TenantOperationDef) -> u8 {
let mut t_0: u8;
let mut t_1: Big;
let mut t_2: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_3: Tstd_Set_a4e5261e;
let mut t_4: Tstd_Set_a4e5261e;
let mut t_5: Tstd_Set_a4e5261e;
let mut t_6: Big;
let mut t_7: u8;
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
let mut r_77: Tstrata_types_AgentPolicy;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
r_77 = k_strata_kernel_agents_policy_of_ae46c8a6_u_kf519fd1d();
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
r_77 = k_strata_kernel_agents_policy_of_ae46c8a6_u_kf519fd1d();
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
r_77 = k_strata_kernel_agents_policy_of_ae46c8a6_u_kf519fd1d();
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
r_77 = k_strata_kernel_agents_policy_of_ae46c8a6_u_k4ca53f83();
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
let mut v_47: Tstrata_types_TenantOperationId;
let mut t_50: Tstd_Option_3723395b;
let mut r_58: Tstrata_types_AgentPolicy;
v_47 = __f0;
t_50 = a0.f_5.f_12;
{ let __nm_s = t_50;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_58 = k_strata_kernel_agents_policy_of_ae46c8a6_u_ke58d7a4a();
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
let mut v_51: Tstd_Map_4319e4a8;
let mut t_52: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>;
let mut t_53: Tstd_Option_113152d7;
let mut r_57: Tstrata_types_AgentPolicy;
v_51 = __f0;
t_52 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
t_53 = k_std_map_get_086d788b_u(t_52, v_51, v_47);
{ let __nm_s = t_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_113152d7::C0 => {
r_57 = k_strata_kernel_agents_policy_of_ae46c8a6_u_ke58d7a4a();
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
let mut v_54: Tstrata_types_TenantOperationDef;
let mut r_56: Tstrata_types_AgentPolicy;
v_54 = __f0;
{ let __nm_s = v_54.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2a84d40::C0 => {
r_56 = k_strata_kernel_agents_policy_of_ae46c8a6_u_ke58d7a4a();
}
__nm_Tstd_Option_f2a84d40::C1(__f0) => {
let mut v_55: Tstrata_types_AgentPolicy;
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
_ => {
r_77 = k_strata_kernel_agents_policy_of_ae46c8a6_u_ke58d7a4a();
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
let mut t_0: Tstrata_types_DomainError;
let mut t_1: Arc<Vec<Tstrata_types_Check>>;
let mut t_2: Tstrata_types_Check;
let mut t_3: Arc<Vec<Tstrata_types_Check>>;
let mut t_4: Arc<Vec<Tstrata_types_Check>>;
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
let mut x_0: Tstd_Set_a4e5261e;
let mut t_1: Arc<Vec<Tstrata_types_ScopedRole>>;
let mut t_2: Tstd_Set_a4e5261e;
let mut t_4: u64;
let mut t_5: u64;
x_0 = k_strata_kernel_rules_assigned_roles_a8e09eeb_u(a0, a1.clone(), a2.clone());
t_1 = k_strata_kernel_scoped_of_8d431571_u(a1, a2);
t_2 = x_0;
t_4 = 0u64;
t_5 = (t_1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.agents.roles_held");
let mut t_3: Tstrata_types_ScopedRole;
let mut t_7: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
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
let mut t_27: Arc<dyn Fn(Arc<String>) -> u8>;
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
let mut t_1: Arc<String>;
let mut x_2: Big;
let mut t_3: Big;
let mut t_4: u8;
let mut r_26: u8;
t_1 = k_strata_kernel_agents_scope_covers_d271e7a8_u_k41853312();
x_2 = k_std_str_find_f01bda8b_u(a0.clone(), t_1);
t_3 = Big::S(0i64);
t_4 = __nm_blt(x_2.clone(), t_3);
if (t_4) != 0 {
r_26 = 0u8;
} else {
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: u64;
let mut x_8: Arc<String>;
let mut t_9: Big;
let mut t_10: Big;
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: Big;
let mut t_15: Big;
let mut t_16: u64;
let mut x_17: Arc<String>;
let mut t_19: u8;
let mut t_20: Arc<String>;
let mut t_21: u8;
let mut r_24: u8;
let mut t_25: u8;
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
let mut v_23: Tstrata_types_ObjectTypeId;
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
let mut r_115: Tstd_Option_ac72a09a;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
let mut v_28: Tstrata_types_ObjectTypeId;
let mut t_30: Arc<String>;
let mut t_31: Tstd_Option_e247e6e2;
let mut t_32: u8;
let mut t_33: u8;
let mut r_38: Tstd_Option_ac72a09a;
v_28 = __f0;
t_30 = k_strata_kernel_agents_scope_problem_e5050292_u_k367da563();
t_31 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_28.clone())) };
t_32 = k_strata_kernel_agents_scope_covers_d271e7a8_u(a1, t_30, t_31);
t_33 = ((t_32) ^ (1u8));
if (t_33) != 0 {
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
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
let mut v_39: Tstrata_types_ObjectTypeId;
let mut t_43: Arc<String>;
let mut t_44: Tstd_Option_e247e6e2;
let mut t_45: u8;
let mut t_46: u8;
let mut r_51: Tstd_Option_ac72a09a;
v_39 = __f0;
t_43 = k_strata_kernel_agents_scope_problem_e5050292_u_kf0686ad0();
t_44 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_39.clone())) };
t_45 = k_strata_kernel_agents_scope_covers_d271e7a8_u(a1, t_43, t_44);
t_46 = ((t_45) ^ (1u8));
if (t_46) != 0 {
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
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
let mut v_52: Tstrata_types_ObjectTypeId;
let mut t_55: Arc<String>;
let mut t_56: Tstd_Option_e247e6e2;
let mut t_57: u8;
let mut t_58: u8;
let mut r_63: Tstd_Option_ac72a09a;
v_52 = __f0;
t_55 = k_strata_kernel_agents_scope_problem_e5050292_u_k3fde0b6e();
t_56 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_52.clone())) };
t_57 = k_strata_kernel_agents_scope_covers_d271e7a8_u(a1, t_55, t_56);
t_58 = ((t_57) ^ (1u8));
if (t_58) != 0 {
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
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
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
let mut t_74: u8;
let mut t_75: u8;
let mut r_76: Tstd_Option_ac72a09a;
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
let mut v_77: Tstrata_types_TenantOperationId;
let mut t_80: Tstd_Option_3723395b;
let mut r_83: Tstd_Option_113152d7;
let mut r_87: Tstd_Option_e247e6e2;
let mut r_93: u8;
let mut x_94: u8;
let mut t_95: u8;
let mut r_96: Tstd_Option_ac72a09a;
v_77 = __f0;
t_80 = a0.f_5.f_12;
{ let __nm_s = t_80;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_83 = k_strata_kernel_agents_scope_problem_e5050292_u_kcec894a0();
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
let mut v_81: Tstd_Map_4319e4a8;
let mut t_82: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>;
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
let mut v_84: Tstrata_types_TenantOperationDef;
let mut r_86: Tstd_Option_e247e6e2;
v_84 = __f0;
{ let __nm_s = v_84.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_36a743c9::C0 => {
r_86 = k_strata_kernel_agents_scope_problem_e5050292_u_kdb04dc4c();
}
__nm_Tstd_Option_36a743c9::C1(__f0) => {
let mut v_85: Tstrata_types_TenantOperationSubject;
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
let mut v_88: Tstrata_types_ObjectTypeId;
let mut t_89: Arc<String>;
let mut t_90: Tstd_Option_e247e6e2;
let mut t_91: u8;
let mut t_92: u8;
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
_ => {
r_115 = k_strata_kernel_agents_scope_problem_e5050292_u_k0562ca92();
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
let mut t_26: Arc<dyn Fn(Arc<String>) -> u8>;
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
let mut t_1: Arc<String>;
let mut x_2: Big;
let mut t_3: Big;
let mut t_4: u8;
let mut r_25: u8;
t_1 = k_strata_kernel_agents_scope_writes_4201444a_k3bae1336();
x_2 = k_std_str_find_f01bda8b_u(a0.clone(), t_1);
t_3 = Big::S(0i64);
t_4 = __nm_blt(x_2.clone(), t_3);
if (t_4) != 0 {
r_25 = 0u8;
} else {
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: u64;
let mut x_8: Arc<String>;
let mut t_9: Big;
let mut t_10: Big;
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: Big;
let mut t_15: Big;
let mut t_16: u64;
let mut x_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: u8;
let mut t_20: Arc<String>;
let mut t_21: u8;
let mut t_22: Arc<String>;
let mut t_23: u8;
let mut t_24: u8;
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
let mut r_3: Tstd_Option_ac72a09a;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingLevel::C0 => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_settings_SETTING_WRITE_PLA_9224edbb(0u8);
r_3 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_0)) };
}
__nm_Tstrata_types_SettingLevel::C1 => {
let mut t_1: Arc<String>;
t_1 = k_strata_kernel_settings_SETTING_WRITE_TEN_d4d4d81c(0u8);
r_3 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_1)) };
}
__nm_Tstrata_types_SettingLevel::C2 => {
let mut t_2: Arc<String>;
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

pub fn k_strata_kernel_dependencies_DependencyGra_2f45dfad(mut a0: Tstrata_types_TenantSchema) -> Tstrata_kernel_dependencies_DependencyGraph {
let mut t_0: Arc<Vec<Tstrata_types_ObjectTypeDef>>;
let mut t_1: Tstd_Map_b4bd2290;
let mut t_2: Tstd_Map_b4bd2290;
let mut t_4: u64;
let mut t_5: u64;
let mut x_262: Tstd_Map_b4bd2290;
let mut t_263: Arc<Vec<Tstrata_types_PolicyDef>>;
let mut t_264: Tstd_Map_b4bd2290;
let mut t_266: u64;
let mut t_267: u64;
let mut x_294: Tstd_Map_b4bd2290;
let mut t_295: Arc<Vec<Tstrata_types_WorkflowDef>>;
let mut t_296: Tstd_Map_b4bd2290;
let mut t_298: u64;
let mut t_299: u64;
let mut x_326: Tstd_Map_b4bd2290;
let mut t_327: Arc<Vec<Tstrata_types_QueryDef>>;
let mut t_328: Tstd_Map_b4bd2290;
let mut t_330: u64;
let mut t_331: u64;
let mut x_373: Tstd_Map_b4bd2290;
let mut t_374: Arc<Vec<Tstrata_types_ViewDef>>;
let mut t_375: Tstd_Map_b4bd2290;
let mut t_377: u64;
let mut t_378: u64;
let mut x_411: Tstd_Map_b4bd2290;
let mut r_479: Tstd_Map_b4bd2290;
let mut x_480: Tstd_Map_b4bd2290;
let mut r_575: Tstd_Map_b4bd2290;
let mut x_576: Tstd_Map_b4bd2290;
t_0 = k_std_map_values_0e7cc881(a0.f_1.clone());
t_1 = k_std_map_empty_cf5e5422();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
let mut t_3: Tstrata_types_ObjectTypeDef;
let mut r_15: Tstrata_kernel_dependencies_Reads;
let mut x_16: Tstrata_kernel_dependencies_Reads;
let mut r_18: Tstrata_kernel_dependencies_Reads;
let mut x_19: Tstrata_kernel_dependencies_Reads;
let mut r_26: Tstrata_kernel_dependencies_Reads;
let mut x_27: Tstrata_kernel_dependencies_Reads;
let mut r_29: Tstrata_kernel_dependencies_Reads;
let mut x_30: Tstrata_kernel_dependencies_Reads;
let mut t_31: Big;
let mut t_32: Big;
let mut t_33: u8;
let mut r_261: Tstd_Map_b4bd2290;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_3.f_6.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
let mut t_7: Tstd_Set_ea0251ef;
let mut t_8: Tstd_Set_bdc8c710;
let mut t_9: Tstd_Set_af8caed9;
t_7 = k_std_set_empty_a40026b3();
t_8 = k_std_set_empty_3e935d9a();
t_9 = k_std_set_empty_d71be67b();
r_15 = Tstrata_kernel_dependencies_Reads { f_0: t_7, f_1: t_8, f_2: t_9 };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_10: Tstrata_types_FieldId;
v_10 = __f0.clone();
r_15 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_o10(t_3.clone(), v_10);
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
let mut v_17: Tstrata_types_FieldId;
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
let mut v_20: Arc<Vec<Tstrata_types_FieldId>>;
v_20 = __f0.clone();
r_26 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_o11(x_19, v_20, t_3.clone());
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
let mut v_28: Tstrata_types_PublicationDef;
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
r_261 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_o0(t_3, t_2, a0.clone());
} else {
r_261 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_o3(t_3, t_2, a0.clone(), x_30);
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
let mut t_265: Tstrata_types_PolicyDef;
let mut t_269: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_270: Tstrata_kernel_dependencies_DependentId;
let mut r_293: Tstrata_kernel_dependencies_Reads;
if ((((t_266) >= (t_267)) as u8)) != 0 {
break 'l_L_268;
} else {
}
t_265 = t_263[__nm_ix(t_266)].clone();
t_269 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_270 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C1(t_265.f_0.clone())) };
{ let __nm_s = t_265.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
let mut v_271: Tstrata_types_ObjectTypeId;
v_271 = __f0.clone();
r_293 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_o12(v_271, t_265, a0.clone());
}
_ => {
let mut t_280: Tstd_Set_ea0251ef;
let mut t_281: Tstd_Set_bdc8c710;
let mut t_282: Tstd_Set_af8caed9;
t_280 = k_std_set_empty_a40026b3();
t_281 = k_std_set_empty_3e935d9a();
t_282 = k_std_set_empty_d71be67b();
r_293 = Tstrata_kernel_dependencies_Reads { f_0: t_280, f_1: t_281, f_2: t_282 };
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
let mut t_297: Tstrata_types_WorkflowDef;
let mut t_301: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_302: Tstrata_kernel_dependencies_DependentId;
let mut t_303: Tstd_Set_ea0251ef;
let mut t_304: Tstd_Set_bdc8c710;
let mut t_305: Tstd_Set_af8caed9;
let mut t_306: Tstrata_kernel_dependencies_Reads;
let mut t_307: Tstrata_kernel_dependencies_Reads;
let mut x_308: Tstrata_kernel_dependencies_Reads;
let mut t_309: Tstrata_kernel_dependencies_Reads;
let mut t_311: u64;
let mut t_312: u64;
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
let mut t_310: Tstrata_types_WorkflowTransition;
let mut r_316: Tstrata_kernel_dependencies_Reads;
let mut x_317: Tstrata_kernel_dependencies_Reads;
let mut t_318: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>;
let mut t_319: Tstrata_kernel_dependencies_Reads;
let mut t_321: u64;
let mut t_322: u64;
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
let mut v_314: Tstrata_types_Expr;
let mut t_315: Tstd_Option_e247e6e2;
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
let mut t_320: Tstd_Tuple2_a2ca5eaf;
let mut t_324: Tstrata_kernel_dependencies_Reads;
let mut t_325: Tstd_Option_e247e6e2;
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
let mut t_329: Tstrata_types_QueryDef;
let mut t_333: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_334: Tstrata_kernel_dependencies_DependentId;
let mut t_335: Tstd_Set_ea0251ef;
let mut t_336: Tstd_Set_bdc8c710;
let mut t_337: Tstd_Set_af8caed9;
let mut t_338: Tstrata_kernel_dependencies_Reads;
let mut x_339: Tstrata_kernel_dependencies_Reads;
let mut r_342: Tstrata_kernel_dependencies_Reads;
let mut x_343: Tstrata_kernel_dependencies_Reads;
let mut t_344: Tstrata_kernel_dependencies_Reads;
let mut t_346: u64;
let mut t_347: u64;
let mut x_349: Tstrata_kernel_dependencies_Reads;
let mut r_364: Tstrata_kernel_dependencies_Reads;
let mut x_365: Tstrata_kernel_dependencies_Reads;
let mut r_372: Tstrata_kernel_dependencies_Reads;
if ((((t_330) >= (t_331)) as u8)) != 0 {
break 'l_L_332;
} else {
}
t_329 = t_327[__nm_ix(t_330)].clone();
t_333 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_334 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(t_329.f_0.clone())) };
t_335 = k_std_set_empty_a40026b3();
t_336 = k_std_set_empty_3e935d9a();
t_337 = k_std_set_empty_d71be67b();
t_338 = Tstrata_kernel_dependencies_Reads { f_0: t_335, f_1: t_336, f_2: t_337 };
x_339 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_338, t_329.f_1.clone());
{ let __nm_s = t_329.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_342 = x_339;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_340: Tstrata_types_Expr;
let mut t_341: Tstd_Option_e247e6e2;
v_340 = __f0.clone();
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
let mut t_345: Tstrata_types_OrderKey;
if ((((t_346) >= (t_347)) as u8)) != 0 {
break 'l_L_348;
} else {
}
t_345 = t_329.f_4[__nm_ix(t_346)].clone();
t_344 = k_strata_kernel_dependencies_Reads_cell_1bac5a42_u(t_344, t_329.f_1.clone(), t_345.f_0);
t_346 = (t_346).wrapping_add(1u64);
}
x_349 = t_344;
{ let __nm_s = t_329.f_6.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b7a94a80::C0 => {
r_364 = x_349;
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
let mut v_350: Arc<Vec<Tstrata_types_AggregateDef>>;
v_350 = __f0.clone();
r_364 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_o6(x_349, v_350, t_329.clone());
}
_ => {
__nm_trap();
}
}
}
x_365 = r_364;
{ let __nm_s = t_329.f_7.clone();
match &*__nm_s.v {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_372 = x_365;
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
let mut v_366: Arc<Vec<Tstrata_types_FieldId>>;
v_366 = __f0.clone();
r_372 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_o13(x_365, v_366, t_329);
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
let mut t_376: Tstrata_types_ViewDef;
let mut t_380: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_381: Tstrata_kernel_dependencies_DependentId;
let mut t_382: Arc<Vec<Tstrata_types_ViewSection>>;
let mut t_383: Tstd_Set_ea0251ef;
let mut t_384: Tstd_Set_bdc8c710;
let mut t_385: Tstd_Set_af8caed9;
let mut t_386: Tstrata_kernel_dependencies_Reads;
let mut t_387: Tstrata_kernel_dependencies_Reads;
let mut t_389: u64;
let mut t_390: u64;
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
let mut t_388: Tstrata_types_ViewSection;
let mut t_392: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_393: Tstrata_kernel_dependencies_DependentId;
let mut t_394: Tstd_Set_af8caed9;
let mut x_395: Tstrata_kernel_dependencies_Reads;
let mut t_396: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut t_397: Tstd_Option_deb6976a;
let mut r_410: Tstrata_kernel_dependencies_Reads;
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
t_397 = k_std_map_get_44a7418e_u(t_396, a0.f_8.clone(), t_388.f_0.clone());
{ let __nm_s = t_397;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_410 = x_395;
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
let mut v_398: Tstrata_types_QueryDef;
v_398 = __f0;
r_410 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_o7(x_395, t_388, v_398);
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
let mut v_412: Tstd_Map_a25d6b91;
v_412 = __f0.clone();
r_479 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_o8(v_412, x_411, a0.clone());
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
let mut v_481: Tstd_Map_2d8a65c3;
v_481 = __f0.clone();
r_575 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_o9(v_481, x_480, a0);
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

pub fn k_strata_kernel_dependencies_DependencyGra_2f45dfad_o0(mut t_3: Tstrata_types_ObjectTypeDef, mut t_2: Tstd_Map_b4bd2290, mut a0: Tstrata_types_TenantSchema) -> Tstd_Map_b4bd2290 {
let mut t_34: Arc<Vec<Tstrata_types_UniqueDef>>;
let mut t_35: Arc<Vec<Tstrata_types_ConstraintDef>>;
let mut t_36: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_37: Tstd_Map_b4bd2290;
let mut t_39: u64;
let mut t_40: u64;
let mut t_115: Tstd_Map_b4bd2290;
let mut t_117: u64;
let mut t_118: u64;
let mut t_129: Tstd_Map_b4bd2290;
let mut t_131: u64;
let mut t_132: u64;
let mut r_261: Tstd_Map_b4bd2290;
t_34 = k_strata_kernel_definitions_uniques_78652d1e(t_3.clone());
t_35 = k_std_map_values_8ee93d36(t_3.f_3.clone());
t_36 = k_std_map_values_e3472a93(t_3.f_2.clone());
t_37 = t_2;
t_39 = 0u64;
t_40 = (t_36.len() as u64);
'l_L_41: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
let mut t_38: Tstrata_types_FieldDef;
let mut r_114: Tstd_Map_b4bd2290;
if ((((t_39) >= (t_40)) as u8)) != 0 {
break 'l_L_41;
} else {
}
t_38 = t_36[__nm_ix(t_39)].clone();
{ let __nm_s = t_38.f_9.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_114 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_o1(t_38, t_37, t_3.clone(), a0.clone());
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_73: Tstrata_types_Expr;
v_73 = __f0.clone();
r_114 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_o2(t_38, t_37, t_3.clone(), a0.clone(), v_73);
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
let mut t_116: Tstrata_types_ConstraintDef;
let mut t_120: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_121: Tstrata_kernel_dependencies_DependentId;
let mut t_122: Tstd_Set_ea0251ef;
let mut t_123: Tstd_Set_bdc8c710;
let mut t_124: Tstd_Set_af8caed9;
let mut t_125: Tstrata_kernel_dependencies_Reads;
let mut t_126: Tstrata_kernel_dependencies_Reads;
let mut t_127: Tstd_Option_e247e6e2;
let mut t_128: Tstrata_kernel_dependencies_Reads;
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
let mut t_130: Tstrata_types_UniqueDef;
let mut t_134: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_135: Tstrata_kernel_dependencies_DependentId;
let mut t_136: Tstd_Set_ea0251ef;
let mut t_137: Tstd_Set_bdc8c710;
let mut t_138: Tstd_Set_af8caed9;
let mut t_139: Tstrata_kernel_dependencies_Reads;
let mut t_140: Tstrata_kernel_dependencies_Reads;
let mut t_141: Tstrata_kernel_dependencies_Reads;
let mut t_143: u64;
let mut t_144: u64;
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
let mut t_142: Tstrata_types_FieldId;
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
return r_261;
}

pub fn k_strata_kernel_dependencies_DependencyGra_2f45dfad_o1(mut t_38: Tstrata_types_FieldDef, mut t_37: Tstd_Map_b4bd2290, mut t_3: Tstrata_types_ObjectTypeDef, mut a0: Tstrata_types_TenantSchema) -> Tstd_Map_b4bd2290 {
let mut r_72: Tstd_Map_b4bd2290;
let mut r_114: Tstd_Map_b4bd2290;
{ let __nm_s = t_38.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
let mut t_42: Tstd_Option_7c596d00;
let mut r_51: Tstd_Map_b4bd2290;
t_42 = k_strata_kernel_types_FieldType_ref_target_01044950(t_38.f_2);
{ let __nm_s = t_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_51 = t_37;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_43: Tstd_Tuple3_80823475;
let mut t_44: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_45: Tstrata_kernel_dependencies_DependentId;
let mut t_46: Tstd_Set_ea0251ef;
let mut t_47: Tstd_Set_bdc8c710;
let mut t_48: Tstd_Set_af8caed9;
let mut t_49: Tstrata_kernel_dependencies_Reads;
let mut t_50: Tstrata_kernel_dependencies_Reads;
v_43 = __f0;
t_44 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_45 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C10(t_3.f_0, t_38.f_0)) };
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
let mut v_52: Tstrata_types_Expr;
let mut t_53: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_54: Tstd_Option_7c596d00;
let mut r_63: Tstd_Map_b4bd2290;
let mut t_64: Tstrata_kernel_dependencies_DependentId;
let mut t_65: Tstd_Set_ea0251ef;
let mut t_66: Tstd_Set_bdc8c710;
let mut t_67: Tstd_Set_af8caed9;
let mut t_68: Tstrata_kernel_dependencies_Reads;
let mut t_69: Tstrata_kernel_dependencies_Reads;
let mut t_70: Tstd_Option_e247e6e2;
let mut t_71: Tstrata_kernel_dependencies_Reads;
v_52 = __f0;
t_53 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_54 = k_strata_kernel_types_FieldType_ref_target_01044950(t_38.f_2);
{ let __nm_s = t_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_63 = t_37;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_55: Tstd_Tuple3_80823475;
let mut t_56: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_57: Tstrata_kernel_dependencies_DependentId;
let mut t_58: Tstd_Set_ea0251ef;
let mut t_59: Tstd_Set_bdc8c710;
let mut t_60: Tstd_Set_af8caed9;
let mut t_61: Tstrata_kernel_dependencies_Reads;
let mut t_62: Tstrata_kernel_dependencies_Reads;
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
t_70 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_3.f_0)) };
t_71 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_69, a0, t_70, v_52);
r_72 = k_std_map_insert_f647b98f_u(t_53, r_63, t_64, t_71);
}
_ => {
__nm_trap();
}
}
}
r_114 = r_72;
return r_114;
}

pub fn k_strata_kernel_dependencies_DependencyGra_2f45dfad_o10(mut t_3: Tstrata_types_ObjectTypeDef, mut v_10: Tstrata_types_FieldId) -> Tstrata_kernel_dependencies_Reads {
let mut t_11: Tstd_Set_ea0251ef;
let mut t_12: Tstd_Set_bdc8c710;
let mut t_13: Tstd_Set_af8caed9;
let mut t_14: Tstrata_kernel_dependencies_Reads;
let mut r_15: Tstrata_kernel_dependencies_Reads;
t_11 = k_std_set_empty_a40026b3();
t_12 = k_std_set_empty_3e935d9a();
t_13 = k_std_set_empty_d71be67b();
t_14 = Tstrata_kernel_dependencies_Reads { f_0: t_11, f_1: t_12, f_2: t_13 };
r_15 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(t_14, t_3.f_0, v_10);
return r_15;
}

pub fn k_strata_kernel_dependencies_DependencyGra_2f45dfad_o11(mut x_19: Tstrata_kernel_dependencies_Reads, mut v_20: Arc<Vec<Tstrata_types_FieldId>>, mut t_3: Tstrata_types_ObjectTypeDef) -> Tstrata_kernel_dependencies_Reads {
let mut t_21: Tstrata_kernel_dependencies_Reads;
let mut t_23: u64;
let mut t_24: u64;
let mut r_26: Tstrata_kernel_dependencies_Reads;
t_21 = x_19;
t_23 = 0u64;
t_24 = (v_20.len() as u64);
'l_L_25: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
let mut t_22: Tstrata_types_FieldId;
if ((((t_23) >= (t_24)) as u8)) != 0 {
break 'l_L_25;
} else {
}
t_22 = v_20[__nm_ix(t_23)].clone();
t_21 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(t_21, t_3.f_0.clone(), t_22);
t_23 = (t_23).wrapping_add(1u64);
}
r_26 = t_21;
return r_26;
}

pub fn k_strata_kernel_dependencies_DependencyGra_2f45dfad_o12(mut v_271: Tstrata_types_ObjectTypeId, mut t_265: Tstrata_types_PolicyDef, mut a0: Tstrata_types_TenantSchema) -> Tstrata_kernel_dependencies_Reads {
let mut t_272: Tstd_Set_ea0251ef;
let mut t_273: Tstd_Set_bdc8c710;
let mut t_274: Tstd_Set_af8caed9;
let mut t_275: Tstrata_kernel_dependencies_Reads;
let mut x_276: Tstrata_kernel_dependencies_Reads;
let mut r_279: Tstrata_kernel_dependencies_Reads;
let mut r_293: Tstrata_kernel_dependencies_Reads;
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
let mut v_277: Tstrata_types_Expr;
let mut t_278: Tstd_Option_e247e6e2;
v_277 = __f0;
t_278 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_271)) };
r_279 = k_strata_kernel_dependencies_Reads_expr_98896675_u(x_276, a0, t_278, v_277);
}
_ => {
__nm_trap();
}
}
}
r_293 = r_279;
return r_293;
}

pub fn k_strata_kernel_dependencies_DependencyGra_2f45dfad_o13(mut x_365: Tstrata_kernel_dependencies_Reads, mut v_366: Arc<Vec<Tstrata_types_FieldId>>, mut t_329: Tstrata_types_QueryDef) -> Tstrata_kernel_dependencies_Reads {
let mut t_367: Tstrata_kernel_dependencies_Reads;
let mut t_369: u64;
let mut t_370: u64;
let mut r_372: Tstrata_kernel_dependencies_Reads;
t_367 = x_365;
t_369 = 0u64;
t_370 = (v_366.len() as u64);
'l_L_371: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
let mut t_368: Tstrata_types_FieldId;
if ((((t_369) >= (t_370)) as u8)) != 0 {
break 'l_L_371;
} else {
}
t_368 = v_366[__nm_ix(t_369)].clone();
t_367 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(t_367, t_329.f_1.clone(), t_368);
t_369 = (t_369).wrapping_add(1u64);
}
r_372 = t_367;
return r_372;
}

pub fn k_strata_kernel_dependencies_DependencyGra_2f45dfad_o2(mut t_38: Tstrata_types_FieldDef, mut t_37: Tstd_Map_b4bd2290, mut t_3: Tstrata_types_ObjectTypeDef, mut a0: Tstrata_types_TenantSchema, mut v_73: Tstrata_types_Expr) -> Tstd_Map_b4bd2290 {
let mut t_74: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut r_105: Tstd_Map_b4bd2290;
let mut t_106: Tstrata_kernel_dependencies_DependentId;
let mut t_107: Tstd_Set_ea0251ef;
let mut t_108: Tstd_Set_bdc8c710;
let mut t_109: Tstd_Set_af8caed9;
let mut t_110: Tstrata_kernel_dependencies_Reads;
let mut t_111: Tstrata_kernel_dependencies_Reads;
let mut t_112: Tstd_Option_e247e6e2;
let mut t_113: Tstrata_kernel_dependencies_Reads;
let mut r_114: Tstd_Map_b4bd2290;
t_74 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
{ let __nm_s = t_38.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
let mut t_75: Tstd_Option_7c596d00;
let mut r_84: Tstd_Map_b4bd2290;
t_75 = k_strata_kernel_types_FieldType_ref_target_01044950(t_38.f_2);
{ let __nm_s = t_75;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_84 = t_37;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_76: Tstd_Tuple3_80823475;
let mut t_77: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_78: Tstrata_kernel_dependencies_DependentId;
let mut t_79: Tstd_Set_ea0251ef;
let mut t_80: Tstd_Set_bdc8c710;
let mut t_81: Tstd_Set_af8caed9;
let mut t_82: Tstrata_kernel_dependencies_Reads;
let mut t_83: Tstrata_kernel_dependencies_Reads;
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
let mut v_85: Tstrata_types_Expr;
let mut t_86: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_87: Tstd_Option_7c596d00;
let mut r_96: Tstd_Map_b4bd2290;
let mut t_97: Tstrata_kernel_dependencies_DependentId;
let mut t_98: Tstd_Set_ea0251ef;
let mut t_99: Tstd_Set_bdc8c710;
let mut t_100: Tstd_Set_af8caed9;
let mut t_101: Tstrata_kernel_dependencies_Reads;
let mut t_102: Tstrata_kernel_dependencies_Reads;
let mut t_103: Tstd_Option_e247e6e2;
let mut t_104: Tstrata_kernel_dependencies_Reads;
v_85 = __f0;
t_86 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_87 = k_strata_kernel_types_FieldType_ref_target_01044950(t_38.f_2);
{ let __nm_s = t_87;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_96 = t_37;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_88: Tstd_Tuple3_80823475;
let mut t_89: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_90: Tstrata_kernel_dependencies_DependentId;
let mut t_91: Tstd_Set_ea0251ef;
let mut t_92: Tstd_Set_bdc8c710;
let mut t_93: Tstd_Set_af8caed9;
let mut t_94: Tstrata_kernel_dependencies_Reads;
let mut t_95: Tstrata_kernel_dependencies_Reads;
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
t_112 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_3.f_0)) };
t_113 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_111, a0, t_112, v_73);
r_114 = k_std_map_insert_f647b98f_u(t_74, r_105, t_106, t_113);
return r_114;
}

pub fn k_strata_kernel_dependencies_DependencyGra_2f45dfad_o3(mut t_3: Tstrata_types_ObjectTypeDef, mut t_2: Tstd_Map_b4bd2290, mut a0: Tstrata_types_TenantSchema, mut x_30: Tstrata_kernel_dependencies_Reads) -> Tstd_Map_b4bd2290 {
let mut t_146: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_147: Arc<Vec<Tstrata_types_UniqueDef>>;
let mut t_148: Arc<Vec<Tstrata_types_ConstraintDef>>;
let mut t_149: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_150: Tstd_Map_b4bd2290;
let mut t_152: u64;
let mut t_153: u64;
let mut t_228: Tstd_Map_b4bd2290;
let mut t_230: u64;
let mut t_231: u64;
let mut t_242: Tstd_Map_b4bd2290;
let mut t_244: u64;
let mut t_245: u64;
let mut t_259: Tstrata_kernel_dependencies_DependentId;
let mut t_260: Tstrata_kernel_dependencies_Reads;
let mut r_261: Tstd_Map_b4bd2290;
t_146 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_147 = k_strata_kernel_definitions_uniques_78652d1e(t_3.clone());
t_148 = k_std_map_values_8ee93d36(t_3.f_3.clone());
t_149 = k_std_map_values_e3472a93(t_3.f_2.clone());
t_150 = t_2;
t_152 = 0u64;
t_153 = (t_149.len() as u64);
'l_L_154: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
let mut t_151: Tstrata_types_FieldDef;
let mut r_227: Tstd_Map_b4bd2290;
if ((((t_152) >= (t_153)) as u8)) != 0 {
break 'l_L_154;
} else {
}
t_151 = t_149[__nm_ix(t_152)].clone();
{ let __nm_s = t_151.f_9.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_227 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_o4(t_151, t_150, t_3.clone(), a0.clone());
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_186: Tstrata_types_Expr;
v_186 = __f0.clone();
r_227 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_o5(t_151, t_150, t_3.clone(), a0.clone(), v_186);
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
let mut t_229: Tstrata_types_ConstraintDef;
let mut t_233: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_234: Tstrata_kernel_dependencies_DependentId;
let mut t_235: Tstd_Set_ea0251ef;
let mut t_236: Tstd_Set_bdc8c710;
let mut t_237: Tstd_Set_af8caed9;
let mut t_238: Tstrata_kernel_dependencies_Reads;
let mut t_239: Tstrata_kernel_dependencies_Reads;
let mut t_240: Tstd_Option_e247e6e2;
let mut t_241: Tstrata_kernel_dependencies_Reads;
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
let mut t_243: Tstrata_types_UniqueDef;
let mut t_247: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_248: Tstrata_kernel_dependencies_DependentId;
let mut t_249: Tstd_Set_ea0251ef;
let mut t_250: Tstd_Set_bdc8c710;
let mut t_251: Tstd_Set_af8caed9;
let mut t_252: Tstrata_kernel_dependencies_Reads;
let mut t_253: Tstrata_kernel_dependencies_Reads;
let mut t_254: Tstrata_kernel_dependencies_Reads;
let mut t_256: u64;
let mut t_257: u64;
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
let mut t_255: Tstrata_types_FieldId;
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
return r_261;
}

pub fn k_strata_kernel_dependencies_DependencyGra_2f45dfad_o4(mut t_151: Tstrata_types_FieldDef, mut t_150: Tstd_Map_b4bd2290, mut t_3: Tstrata_types_ObjectTypeDef, mut a0: Tstrata_types_TenantSchema) -> Tstd_Map_b4bd2290 {
let mut r_185: Tstd_Map_b4bd2290;
let mut r_227: Tstd_Map_b4bd2290;
{ let __nm_s = t_151.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
let mut t_155: Tstd_Option_7c596d00;
let mut r_164: Tstd_Map_b4bd2290;
t_155 = k_strata_kernel_types_FieldType_ref_target_01044950(t_151.f_2);
{ let __nm_s = t_155;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_164 = t_150;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_156: Tstd_Tuple3_80823475;
let mut t_157: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_158: Tstrata_kernel_dependencies_DependentId;
let mut t_159: Tstd_Set_ea0251ef;
let mut t_160: Tstd_Set_bdc8c710;
let mut t_161: Tstd_Set_af8caed9;
let mut t_162: Tstrata_kernel_dependencies_Reads;
let mut t_163: Tstrata_kernel_dependencies_Reads;
v_156 = __f0;
t_157 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_158 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C10(t_3.f_0, t_151.f_0)) };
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
let mut v_165: Tstrata_types_Expr;
let mut t_166: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_167: Tstd_Option_7c596d00;
let mut r_176: Tstd_Map_b4bd2290;
let mut t_177: Tstrata_kernel_dependencies_DependentId;
let mut t_178: Tstd_Set_ea0251ef;
let mut t_179: Tstd_Set_bdc8c710;
let mut t_180: Tstd_Set_af8caed9;
let mut t_181: Tstrata_kernel_dependencies_Reads;
let mut t_182: Tstrata_kernel_dependencies_Reads;
let mut t_183: Tstd_Option_e247e6e2;
let mut t_184: Tstrata_kernel_dependencies_Reads;
v_165 = __f0;
t_166 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_167 = k_strata_kernel_types_FieldType_ref_target_01044950(t_151.f_2);
{ let __nm_s = t_167;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_176 = t_150;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_168: Tstd_Tuple3_80823475;
let mut t_169: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_170: Tstrata_kernel_dependencies_DependentId;
let mut t_171: Tstd_Set_ea0251ef;
let mut t_172: Tstd_Set_bdc8c710;
let mut t_173: Tstd_Set_af8caed9;
let mut t_174: Tstrata_kernel_dependencies_Reads;
let mut t_175: Tstrata_kernel_dependencies_Reads;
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
t_183 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_3.f_0)) };
t_184 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_182, a0, t_183, v_165);
r_185 = k_std_map_insert_f647b98f_u(t_166, r_176, t_177, t_184);
}
_ => {
__nm_trap();
}
}
}
r_227 = r_185;
return r_227;
}

pub fn k_strata_kernel_dependencies_DependencyGra_2f45dfad_o5(mut t_151: Tstrata_types_FieldDef, mut t_150: Tstd_Map_b4bd2290, mut t_3: Tstrata_types_ObjectTypeDef, mut a0: Tstrata_types_TenantSchema, mut v_186: Tstrata_types_Expr) -> Tstd_Map_b4bd2290 {
let mut t_187: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut r_218: Tstd_Map_b4bd2290;
let mut t_219: Tstrata_kernel_dependencies_DependentId;
let mut t_220: Tstd_Set_ea0251ef;
let mut t_221: Tstd_Set_bdc8c710;
let mut t_222: Tstd_Set_af8caed9;
let mut t_223: Tstrata_kernel_dependencies_Reads;
let mut t_224: Tstrata_kernel_dependencies_Reads;
let mut t_225: Tstd_Option_e247e6e2;
let mut t_226: Tstrata_kernel_dependencies_Reads;
let mut r_227: Tstd_Map_b4bd2290;
t_187 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
{ let __nm_s = t_151.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
let mut t_188: Tstd_Option_7c596d00;
let mut r_197: Tstd_Map_b4bd2290;
t_188 = k_strata_kernel_types_FieldType_ref_target_01044950(t_151.f_2);
{ let __nm_s = t_188;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_197 = t_150;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_189: Tstd_Tuple3_80823475;
let mut t_190: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_191: Tstrata_kernel_dependencies_DependentId;
let mut t_192: Tstd_Set_ea0251ef;
let mut t_193: Tstd_Set_bdc8c710;
let mut t_194: Tstd_Set_af8caed9;
let mut t_195: Tstrata_kernel_dependencies_Reads;
let mut t_196: Tstrata_kernel_dependencies_Reads;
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
let mut v_198: Tstrata_types_Expr;
let mut t_199: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_200: Tstd_Option_7c596d00;
let mut r_209: Tstd_Map_b4bd2290;
let mut t_210: Tstrata_kernel_dependencies_DependentId;
let mut t_211: Tstd_Set_ea0251ef;
let mut t_212: Tstd_Set_bdc8c710;
let mut t_213: Tstd_Set_af8caed9;
let mut t_214: Tstrata_kernel_dependencies_Reads;
let mut t_215: Tstrata_kernel_dependencies_Reads;
let mut t_216: Tstd_Option_e247e6e2;
let mut t_217: Tstrata_kernel_dependencies_Reads;
v_198 = __f0;
t_199 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_200 = k_strata_kernel_types_FieldType_ref_target_01044950(t_151.f_2);
{ let __nm_s = t_200;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_209 = t_150;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_201: Tstd_Tuple3_80823475;
let mut t_202: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_203: Tstrata_kernel_dependencies_DependentId;
let mut t_204: Tstd_Set_ea0251ef;
let mut t_205: Tstd_Set_bdc8c710;
let mut t_206: Tstd_Set_af8caed9;
let mut t_207: Tstrata_kernel_dependencies_Reads;
let mut t_208: Tstrata_kernel_dependencies_Reads;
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
t_225 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_3.f_0)) };
t_226 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_224, a0, t_225, v_186);
r_227 = k_std_map_insert_f647b98f_u(t_187, r_218, t_219, t_226);
return r_227;
}

pub fn k_strata_kernel_dependencies_DependencyGra_2f45dfad_o6(mut x_349: Tstrata_kernel_dependencies_Reads, mut v_350: Arc<Vec<Tstrata_types_AggregateDef>>, mut t_329: Tstrata_types_QueryDef) -> Tstrata_kernel_dependencies_Reads {
let mut t_351: Tstrata_kernel_dependencies_Reads;
let mut t_353: u64;
let mut t_354: u64;
let mut r_364: Tstrata_kernel_dependencies_Reads;
t_351 = x_349;
t_353 = 0u64;
t_354 = (v_350.len() as u64);
'l_L_355: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
let mut t_352: Tstrata_types_AggregateDef;
let mut r_357: Tstrata_kernel_dependencies_Reads;
let mut x_358: Tstrata_kernel_dependencies_Reads;
let mut r_360: Tstrata_kernel_dependencies_Reads;
let mut x_361: Tstrata_kernel_dependencies_Reads;
let mut r_363: Tstrata_kernel_dependencies_Reads;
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
let mut v_356: Tstrata_types_FieldId;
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
let mut v_359: Tstrata_types_FieldId;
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
let mut v_362: Tstrata_types_FieldId;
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
return r_364;
}

pub fn k_strata_kernel_dependencies_DependencyGra_2f45dfad_o7(mut x_395: Tstrata_kernel_dependencies_Reads, mut t_388: Tstrata_types_ViewSection, mut v_398: Tstrata_types_QueryDef) -> Tstrata_kernel_dependencies_Reads {
let mut t_399: Tstrata_kernel_dependencies_Reads;
let mut t_401: u64;
let mut t_402: u64;
let mut x_404: Tstrata_kernel_dependencies_Reads;
let mut t_405: Tstrata_kernel_dependencies_Reads;
let mut t_407: u64;
let mut t_408: u64;
let mut r_410: Tstrata_kernel_dependencies_Reads;
t_399 = x_395;
t_401 = 0u64;
t_402 = (t_388.f_2.len() as u64);
'l_L_403: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
let mut t_400: Tstrata_types_FieldId;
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
let mut t_406: Tstrata_types_FieldId;
if ((((t_407) >= (t_408)) as u8)) != 0 {
break 'l_L_409;
} else {
}
t_406 = t_388.f_3[__nm_ix(t_407)].clone();
t_405 = k_strata_kernel_dependencies_Reads_field_dd2d210e_u(t_405, v_398.f_1.clone(), t_406);
t_407 = (t_407).wrapping_add(1u64);
}
r_410 = t_405;
return r_410;
}

pub fn k_strata_kernel_dependencies_DependencyGra_2f45dfad_o8(mut v_412: Tstd_Map_a25d6b91, mut x_411: Tstd_Map_b4bd2290, mut a0: Tstrata_types_TenantSchema) -> Tstd_Map_b4bd2290 {
let mut t_413: Arc<Vec<Tstrata_types_TriggerDef>>;
let mut t_414: Tstd_Map_b4bd2290;
let mut t_416: u64;
let mut t_417: u64;
let mut r_479: Tstd_Map_b4bd2290;
t_413 = k_std_map_values_bef05adb(v_412);
t_414 = x_411;
t_416 = 0u64;
t_417 = (t_413.len() as u64);
'l_L_418: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
let mut t_415: Tstrata_types_TriggerDef;
let mut t_419: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_420: Tstrata_kernel_dependencies_DependentId;
let mut t_421: Tstd_Set_ea0251ef;
let mut t_422: Tstd_Set_bdc8c710;
let mut t_423: Tstd_Set_af8caed9;
let mut t_424: Tstrata_kernel_dependencies_Reads;
let mut t_425: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_426: Tstrata_kernel_dependencies_DependentId;
let mut t_427: Tstd_Set_af8caed9;
let mut x_428: Tstrata_kernel_dependencies_Reads;
let mut r_440: Tstd_Option_e247e6e2;
let mut x_441: Tstd_Option_e247e6e2;
let mut r_478: Tstrata_kernel_dependencies_Reads;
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
let mut v_429: Tstrata_types_ObjectTypeId;
v_429 = __f0.clone();
r_440 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_429)) };
}
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
let mut v_430: Tstrata_types_ObjectTypeId;
v_430 = __f0.clone();
r_440 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_430)) };
}
__nm_Tstrata_types_TriggerEvent::C2(__f0) => {
let mut v_432: Tstrata_types_ObjectTypeId;
v_432 = __f0.clone();
r_440 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_432)) };
}
_ => {
r_440 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_kb433da64();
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
let mut v_442: Tstrata_types_ObjectTypeId;
let mut x_443: Tstrata_kernel_dependencies_Reads;
let mut r_455: Tstd_Option_ac72a09a;
let mut r_473: Tstrata_kernel_dependencies_Reads;
let mut x_474: Tstrata_kernel_dependencies_Reads;
let mut r_477: Tstrata_kernel_dependencies_Reads;
v_442 = __f0;
x_443 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(x_428, v_442.clone());
{ let __nm_s = t_415.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
let mut v_446: Tstd_Option_ac72a09a;
v_446 = __f1;
r_455 = v_446;
}
_ => {
r_455 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_k815046cf();
}
}
}
{ let __nm_s = r_455;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_473 = x_443;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_456: Arc<String>;
let mut t_457: Arc<Vec<Tstrata_types_WorkflowDef>>;
let mut t_458: Tstrata_kernel_dependencies_Reads;
let mut t_460: u64;
let mut t_461: u64;
v_456 = __f0;
t_457 = k_std_map_values_c92b1204(a0.f_7.clone());
t_458 = x_443;
t_460 = 0u64;
t_461 = (t_457.len() as u64);
'l_L_462: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
let mut t_459: Tstrata_types_WorkflowDef;
let mut t_463: u8;
let mut t_466: Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8>;
let mut t_467: u8;
let mut t_468: u8;
let mut r_472: Tstrata_kernel_dependencies_Reads;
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
let mut t_469: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_470: Tstrata_kernel_dependencies_DependentId;
let mut t_471: Tstd_Set_af8caed9;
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
let mut v_475: Tstrata_types_Expr;
let mut t_476: Tstd_Option_e247e6e2;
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
return r_479;
}

pub fn k_strata_kernel_dependencies_DependencyGra_2f45dfad_o9(mut v_481: Tstd_Map_2d8a65c3, mut x_480: Tstd_Map_b4bd2290, mut a0: Tstrata_types_TenantSchema) -> Tstd_Map_b4bd2290 {
let mut t_482: Arc<Vec<Tstrata_types_AutomationDef>>;
let mut t_483: Tstd_Map_b4bd2290;
let mut t_485: u64;
let mut t_486: u64;
let mut r_575: Tstd_Map_b4bd2290;
t_482 = k_std_map_values_e7ba4442(v_481);
t_483 = x_480;
t_485 = 0u64;
t_486 = (t_482.len() as u64);
'l_L_487: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
let mut t_484: Tstrata_types_AutomationDef;
let mut t_488: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_489: Tstrata_kernel_dependencies_DependentId;
let mut t_490: Arc<Vec<Tstrata_types_AutomationStepDef>>;
let mut t_491: Tstd_Set_ea0251ef;
let mut t_492: Tstd_Set_bdc8c710;
let mut t_493: Tstd_Set_af8caed9;
let mut t_494: Tstrata_kernel_dependencies_Reads;
let mut t_495: Tstrata_kernel_dependencies_Reads;
let mut t_497: u64;
let mut t_498: u64;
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
let mut t_496: Tstrata_types_AutomationStepDef;
let mut r_574: Tstrata_kernel_dependencies_Reads;
if ((((t_497) >= (t_498)) as u8)) != 0 {
break 'l_L_499;
} else {
}
t_496 = t_490[__nm_ix(t_497)].clone();
{ let __nm_s = t_496.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
let mut v_500: Tstrata_types_ObjectTypeId;
let mut v_501: Tstd_Map_43abfc77;
let mut x_502: Tstrata_kernel_dependencies_Reads;
let mut t_503: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>;
let mut t_504: Tstrata_kernel_dependencies_Reads;
let mut t_506: u64;
let mut t_507: u64;
v_500 = __f0;
v_501 = __f1;
x_502 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_495, v_500.clone());
t_503 = k_std_map_entries_72a575c4(v_501);
t_504 = x_502;
t_506 = 0u64;
t_507 = (t_503.len() as u64);
'l_L_508: loop {
__nm_tick("strata.kernel.dependencies.DependencyGraph.of");
let mut t_505: Tstd_Tuple2_a2ca5eaf;
let mut t_509: Tstrata_kernel_dependencies_Reads;
let mut t_510: Tstd_Option_e247e6e2;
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
let mut v_511: Tstrata_types_ObjectTypeId;
let mut v_512: Tstrata_types_Expr;
let mut v_513: Tstd_Map_43abfc77;
let mut x_514: Tstrata_kernel_dependencies_Reads;
let mut t_515: Tstd_Option_e247e6e2;
let mut x_516: Tstrata_kernel_dependencies_Reads;
let mut t_517: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>;
let mut t_518: Tstrata_kernel_dependencies_Reads;
let mut t_520: u64;
let mut t_521: u64;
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
let mut t_519: Tstd_Tuple2_a2ca5eaf;
let mut t_523: Tstrata_kernel_dependencies_Reads;
let mut t_524: Tstd_Option_e247e6e2;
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
let mut v_525: Tstrata_types_ObjectTypeId;
let mut v_526: Tstrata_types_Expr;
let mut x_527: Tstrata_kernel_dependencies_Reads;
let mut t_528: Tstd_Option_e247e6e2;
v_525 = __f0;
v_526 = __f1;
x_527 = k_strata_kernel_dependencies_Reads_object_41c520bc_u(t_495, v_525);
t_528 = k_strata_kernel_dependencies_DependencyGra_2f45dfad_kb433da64();
r_574 = k_strata_kernel_dependencies_Reads_expr_98896675_u(x_527, a0.clone(), t_528, v_526);
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
let mut v_553: Tstrata_types_Expr;
let mut v_554: Tstd_Option_e247e6e2;
let mut r_561: Tstrata_kernel_dependencies_Reads;
v_553 = __f0;
v_554 = __f1;
{ let __nm_s = v_554;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_561 = t_495;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
let mut v_558: Tstrata_types_ObjectTypeId;
let mut t_559: Tstrata_kernel_dependencies_Reads;
let mut t_560: Tstd_Option_e247e6e2;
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
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
let mut v_565: Tstrata_types_PolicyId;
let mut t_569: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_570: Tstrata_kernel_dependencies_DependentId;
let mut t_571: Tstd_Set_af8caed9;
v_565 = __f0;
t_569 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_570 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C1(v_565)) };
t_571 = k_std_set_insert_a9d5ad60_u(t_569, t_495.f_2, t_570);
r_574 = Tstrata_kernel_dependencies_Reads { f_0: t_495.f_0, f_1: t_495.f_1, f_2: t_571 };
}
_ => {
r_574 = t_495;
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
return r_575;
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
let mut r_19: Big;
let mut x_20: Big;
let mut r_38: Big;
let mut x_39: Big;
let mut t_40: u8;
let mut r_311: Tstd_Ordering;
{ let __nm_s = cp_1.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
r_19 = Big::S(0i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
r_19 = Big::S(1i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
r_19 = Big::S(2i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
r_19 = Big::S(3i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
r_19 = Big::S(4i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
r_19 = Big::S(5i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
r_19 = Big::S(6i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
r_19 = Big::S(7i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
r_19 = Big::S(8i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
r_19 = Big::S(9i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
r_19 = Big::S(10i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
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
r_38 = Big::S(0i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
r_38 = Big::S(1i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
r_38 = Big::S(2i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
r_38 = Big::S(3i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
r_38 = Big::S(4i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
r_38 = Big::S(5i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
r_38 = Big::S(6i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
r_38 = Big::S(7i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
r_38 = Big::S(8i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
r_38 = Big::S(9i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
r_38 = Big::S(10i64);
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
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
r_311 = k_strata_kernel_dependencies_DependentId_c_aa439cae_l_0_o0(x_39, x_20, cp_1, a0);
}
return r_311;
}

pub fn k_strata_kernel_dependencies_DependentId_c_aa439cae_l_0_o0(mut x_39: Big, mut x_20: Big, mut cp_1: Tstrata_kernel_dependencies_DependentId, mut a0: Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering {
let mut t_41: u8;
let mut r_310: Tstd_Ordering;
let mut r_311: Tstd_Ordering;
t_41 = __nm_blt(x_39, x_20);
if (t_41) != 0 {
r_310 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k33d99e45();
} else {
r_310 = k_strata_kernel_dependencies_DependentId_c_aa439cae_l_0_o1(cp_1, a0);
}
r_311 = r_310;
return r_311;
}

pub fn k_strata_kernel_dependencies_DependentId_c_aa439cae_l_0_o1(mut cp_1: Tstrata_kernel_dependencies_DependentId, mut a0: Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering {
let mut r_309: Tstd_Ordering;
let mut r_310: Tstd_Ordering;
{ let __nm_s = cp_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
let mut v_42: Tstrata_types_QueryId;
let mut r_62: Tstd_Ordering;
v_42 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
let mut v_43: Tstrata_types_QueryId;
let mut t_44: Tstd_Ordering;
let mut r_45: Tstd_Ordering;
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
_ => {
r_62 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
}
}
r_309 = r_62;
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
let mut v_63: Tstrata_types_PolicyId;
let mut r_83: Tstd_Ordering;
v_63 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
let mut v_65: Tstrata_types_PolicyId;
let mut t_66: Tstd_Ordering;
let mut r_67: Tstd_Ordering;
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
_ => {
r_83 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
}
}
r_309 = r_83;
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
let mut v_84: Tstrata_types_WorkflowId;
let mut r_104: Tstd_Ordering;
v_84 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
let mut v_87: Tstrata_types_WorkflowId;
let mut t_88: Tstd_Ordering;
let mut r_89: Tstd_Ordering;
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
_ => {
r_104 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
}
}
r_309 = r_104;
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
let mut v_105: Tstrata_types_TriggerId;
let mut r_125: Tstd_Ordering;
v_105 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
let mut v_109: Tstrata_types_TriggerId;
let mut t_110: Tstd_Ordering;
let mut r_111: Tstd_Ordering;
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
_ => {
r_125 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
}
}
r_309 = r_125;
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
let mut v_126: Tstrata_types_WorkflowId;
let mut r_146: Tstd_Ordering;
v_126 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
let mut v_131: Tstrata_types_WorkflowId;
let mut t_132: Tstd_Ordering;
let mut r_133: Tstd_Ordering;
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
_ => {
r_146 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
}
}
r_309 = r_146;
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
let mut v_147: Tstrata_types_ViewId;
let mut r_167: Tstd_Ordering;
v_147 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
let mut v_153: Tstrata_types_ViewId;
let mut t_154: Tstd_Ordering;
let mut r_155: Tstd_Ordering;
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
_ => {
r_167 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
}
}
r_309 = r_167;
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
let mut v_168: Tstrata_types_ObjectTypeId;
let mut v_169: Tstrata_types_ConstraintId;
v_168 = __f0;
v_169 = __f1;
r_309 = k_strata_kernel_dependencies_DependentId_c_aa439cae_l_0_o2(a0, v_168, v_169);
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
let mut v_192: Tstrata_types_ObjectTypeId;
let mut v_193: Tstrata_types_ConstraintId;
v_192 = __f0;
v_193 = __f1;
r_309 = k_strata_kernel_dependencies_DependentId_c_aa439cae_l_0_o3(a0, v_192, v_193);
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
let mut v_216: Tstrata_types_ObjectTypeId;
let mut v_217: Tstrata_types_FieldId;
v_216 = __f0;
v_217 = __f1;
r_309 = k_strata_kernel_dependencies_DependentId_c_aa439cae_l_0_o4(a0, v_216, v_217);
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
let mut v_240: Tstrata_types_ObjectTypeId;
let mut v_241: Tstrata_types_FieldId;
v_240 = __f0;
v_241 = __f1;
r_309 = k_strata_kernel_dependencies_DependentId_c_aa439cae_l_0_o5(a0, v_240, v_241);
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
let mut v_264: Tstrata_types_ObjectTypeId;
let mut v_265: Tstrata_types_FieldId;
v_264 = __f0;
v_265 = __f1;
r_309 = k_strata_kernel_dependencies_DependentId_c_aa439cae_l_0_o6(a0, v_264, v_265);
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
let mut v_288: Tstrata_types_ObjectTypeId;
let mut r_308: Tstd_Ordering;
v_288 = __f0;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
let mut v_305: Tstrata_types_ObjectTypeId;
let mut t_306: Tstd_Ordering;
let mut r_307: Tstd_Ordering;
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
r_308 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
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
return r_310;
}

pub fn k_strata_kernel_dependencies_DependentId_c_aa439cae_l_0_o2(mut a0: Tstrata_kernel_dependencies_DependentId, mut v_168: Tstrata_types_ObjectTypeId, mut v_169: Tstrata_types_ConstraintId) -> Tstd_Ordering {
let mut r_191: Tstd_Ordering;
let mut r_309: Tstd_Ordering;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
let mut v_176: Tstrata_types_ObjectTypeId;
let mut v_177: Tstrata_types_ConstraintId;
let mut t_178: Tstd_Ordering;
let mut r_181: Tstd_Ordering;
v_176 = __f0;
v_177 = __f1;
t_178 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(v_168, v_176);
{ let __nm_s = t_178;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_181 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k36eb9a5a();
}
__nm_Tstd_Ordering::C1 => {
let mut t_179: Tstd_Ordering;
let mut r_180: Tstd_Ordering;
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
_ => {
r_191 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
}
}
r_309 = r_191;
return r_309;
}

pub fn k_strata_kernel_dependencies_DependentId_c_aa439cae_l_0_o3(mut a0: Tstrata_kernel_dependencies_DependentId, mut v_192: Tstrata_types_ObjectTypeId, mut v_193: Tstrata_types_ConstraintId) -> Tstd_Ordering {
let mut r_215: Tstd_Ordering;
let mut r_309: Tstd_Ordering;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
let mut v_202: Tstrata_types_ObjectTypeId;
let mut v_203: Tstrata_types_ConstraintId;
let mut t_204: Tstd_Ordering;
let mut r_207: Tstd_Ordering;
v_202 = __f0;
v_203 = __f1;
t_204 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(v_192, v_202);
{ let __nm_s = t_204;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_207 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k36eb9a5a();
}
__nm_Tstd_Ordering::C1 => {
let mut t_205: Tstd_Ordering;
let mut r_206: Tstd_Ordering;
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
_ => {
r_215 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
}
}
r_309 = r_215;
return r_309;
}

pub fn k_strata_kernel_dependencies_DependentId_c_aa439cae_l_0_o4(mut a0: Tstrata_kernel_dependencies_DependentId, mut v_216: Tstrata_types_ObjectTypeId, mut v_217: Tstrata_types_FieldId) -> Tstd_Ordering {
let mut r_239: Tstd_Ordering;
let mut r_309: Tstd_Ordering;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
let mut v_228: Tstrata_types_ObjectTypeId;
let mut v_229: Tstrata_types_FieldId;
let mut t_230: Tstd_Ordering;
let mut r_233: Tstd_Ordering;
v_228 = __f0;
v_229 = __f1;
t_230 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(v_216, v_228);
{ let __nm_s = t_230;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_233 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k36eb9a5a();
}
__nm_Tstd_Ordering::C1 => {
let mut t_231: Tstd_Ordering;
let mut r_232: Tstd_Ordering;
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
_ => {
r_239 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
}
}
r_309 = r_239;
return r_309;
}

pub fn k_strata_kernel_dependencies_DependentId_c_aa439cae_l_0_o5(mut a0: Tstrata_kernel_dependencies_DependentId, mut v_240: Tstrata_types_ObjectTypeId, mut v_241: Tstrata_types_FieldId) -> Tstd_Ordering {
let mut r_263: Tstd_Ordering;
let mut r_309: Tstd_Ordering;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
let mut v_254: Tstrata_types_ObjectTypeId;
let mut v_255: Tstrata_types_FieldId;
let mut t_256: Tstd_Ordering;
let mut r_259: Tstd_Ordering;
v_254 = __f0;
v_255 = __f1;
t_256 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(v_240, v_254);
{ let __nm_s = t_256;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_259 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k36eb9a5a();
}
__nm_Tstd_Ordering::C1 => {
let mut t_257: Tstd_Ordering;
let mut r_258: Tstd_Ordering;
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
_ => {
r_263 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
}
}
r_309 = r_263;
return r_309;
}

pub fn k_strata_kernel_dependencies_DependentId_c_aa439cae_l_0_o6(mut a0: Tstrata_kernel_dependencies_DependentId, mut v_264: Tstrata_types_ObjectTypeId, mut v_265: Tstrata_types_FieldId) -> Tstd_Ordering {
let mut r_287: Tstd_Ordering;
let mut r_309: Tstd_Ordering;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
let mut v_280: Tstrata_types_ObjectTypeId;
let mut v_281: Tstrata_types_FieldId;
let mut t_282: Tstd_Ordering;
let mut r_285: Tstd_Ordering;
v_280 = __f0;
v_281 = __f1;
t_282 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(v_264, v_280);
{ let __nm_s = t_282;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_285 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k36eb9a5a();
}
__nm_Tstd_Ordering::C1 => {
let mut t_283: Tstd_Ordering;
let mut r_284: Tstd_Ordering;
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
_ => {
r_287 = k_strata_kernel_dependencies_DependentId_c_aa439cae_k47a0f2cc();
}
}
}
r_309 = r_287;
return r_309;
}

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

pub fn k_strata_kernel_dependencies_DependentId_d_e324a192(mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<String> {
let mut r_44: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
let mut v_0: Tstrata_types_QueryId;
let mut t_1: Arc<String>;
v_0 = __f0;
t_1 = k_strata_kernel_dependencies_DependentId_d_e324a192_kd04930e9();
r_44 = __nm_cat(t_1, &*{v_0.f_0});
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
let mut v_2: Tstrata_types_PolicyId;
let mut t_3: Arc<String>;
v_2 = __f0;
t_3 = k_strata_kernel_dependencies_DependentId_d_e324a192_k8a94046c();
r_44 = __nm_cat(t_3, &*{v_2.f_0});
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
let mut v_4: Tstrata_types_WorkflowId;
let mut t_5: Arc<String>;
v_4 = __f0;
t_5 = k_strata_kernel_dependencies_DependentId_d_e324a192_k8514d127();
r_44 = __nm_cat(t_5, &*{v_4.f_0});
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
let mut v_6: Tstrata_types_TriggerId;
let mut t_7: Arc<String>;
v_6 = __f0;
t_7 = k_strata_kernel_dependencies_DependentId_d_e324a192_k1b7fb47c();
r_44 = __nm_cat(t_7, &*{v_6.f_0});
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
let mut v_8: Tstrata_types_WorkflowId;
let mut t_9: Arc<String>;
v_8 = __f0;
t_9 = k_strata_kernel_dependencies_DependentId_d_e324a192_ke475ddab();
r_44 = __nm_cat(t_9, &*{v_8.f_0});
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
let mut v_10: Tstrata_types_ViewId;
let mut t_11: Arc<String>;
v_10 = __f0;
t_11 = k_strata_kernel_dependencies_DependentId_d_e324a192_kaf560375();
r_44 = __nm_cat(t_11, &*{v_10.f_0});
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
let mut v_12: Tstrata_types_ObjectTypeId;
let mut v_13: Tstrata_types_ConstraintId;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
v_12 = __f0;
v_13 = __f1;
t_14 = k_strata_kernel_dependencies_DependentId_d_e324a192_kac92de06();
t_15 = __nm_cat(t_14, &*{v_12.f_0});
t_16 = k_strata_kernel_dependencies_DependentId_d_e324a192_kefad5d81();
t_17 = __nm_cat(t_15, &*{t_16});
r_44 = __nm_cat(t_17, &*{v_13.f_0});
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
let mut v_18: Tstrata_types_ObjectTypeId;
let mut v_19: Tstrata_types_ConstraintId;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
v_18 = __f0;
v_19 = __f1;
t_20 = k_strata_kernel_dependencies_DependentId_d_e324a192_k62281e75();
t_21 = __nm_cat(t_20, &*{v_18.f_0});
t_22 = k_strata_kernel_dependencies_DependentId_d_e324a192_kefad5d81();
t_23 = __nm_cat(t_21, &*{t_22});
r_44 = __nm_cat(t_23, &*{v_19.f_0});
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
let mut v_24: Tstrata_types_ObjectTypeId;
let mut v_25: Tstrata_types_FieldId;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
v_24 = __f0;
v_25 = __f1;
t_26 = k_strata_kernel_dependencies_DependentId_d_e324a192_k8e839da2();
t_27 = __nm_cat(t_26, &*{v_24.f_0});
t_28 = k_strata_kernel_dependencies_DependentId_d_e324a192_kefad5d81();
t_29 = __nm_cat(t_27, &*{t_28});
r_44 = __nm_cat(t_29, &*{v_25.f_0});
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
let mut v_30: Tstrata_types_ObjectTypeId;
let mut v_31: Tstrata_types_FieldId;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
v_30 = __f0;
v_31 = __f1;
t_32 = k_strata_kernel_dependencies_DependentId_d_e324a192_k4a453418();
t_33 = __nm_cat(t_32, &*{v_30.f_0});
t_34 = k_strata_kernel_dependencies_DependentId_d_e324a192_kefad5d81();
t_35 = __nm_cat(t_33, &*{t_34});
r_44 = __nm_cat(t_35, &*{v_31.f_0});
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
let mut v_36: Tstrata_types_ObjectTypeId;
let mut v_37: Tstrata_types_FieldId;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
v_36 = __f0;
v_37 = __f1;
t_38 = k_strata_kernel_dependencies_DependentId_d_e324a192_kc041d75a();
t_39 = __nm_cat(t_38, &*{v_36.f_0});
t_40 = k_strata_kernel_dependencies_DependentId_d_e324a192_kefad5d81();
t_41 = __nm_cat(t_39, &*{t_40});
r_44 = __nm_cat(t_41, &*{v_37.f_0});
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
let mut v_42: Tstrata_types_ObjectTypeId;
let mut t_43: Arc<String>;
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

pub fn k_strata_kernel_dependencies_DependentId_e_fda2d344_u(mut a0: Tstrata_kernel_dependencies_DependentId, mut a1: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut r_17: Big;
let mut x_18: Big;
let mut r_36: Big;
let mut x_37: Big;
let mut t_38: u8;
let mut r_283: u8;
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
t_38 = __nm_beq(x_18, x_37);
if (t_38) != 0 {
let mut r_282: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
let mut v_39: Tstrata_types_QueryId;
let mut r_57: u8;
v_39 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C0(__f0) => {
let mut v_40: Tstrata_types_QueryId;
v_40 = __f0;
r_57 = k_strata_types_QueryId_eq_87ddd27b_u(v_39, v_40);
}
_ => {
r_57 = 0u8;
}
}
}
r_282 = r_57;
}
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
let mut v_58: Tstrata_types_PolicyId;
let mut r_76: u8;
v_58 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C1(__f0) => {
let mut v_60: Tstrata_types_PolicyId;
v_60 = __f0;
r_76 = k_strata_types_PolicyId_eq_5f0816e1_u(v_58, v_60);
}
_ => {
r_76 = 0u8;
}
}
}
r_282 = r_76;
}
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
let mut v_77: Tstrata_types_WorkflowId;
let mut r_95: u8;
v_77 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C2(__f0) => {
let mut v_80: Tstrata_types_WorkflowId;
v_80 = __f0;
r_95 = k_strata_types_WorkflowId_eq_48098d37_u(v_77, v_80);
}
_ => {
r_95 = 0u8;
}
}
}
r_282 = r_95;
}
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
let mut v_96: Tstrata_types_TriggerId;
let mut r_114: u8;
v_96 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C3(__f0) => {
let mut v_100: Tstrata_types_TriggerId;
v_100 = __f0;
r_114 = k_strata_types_TriggerId_eq_bd3e3219_u(v_96, v_100);
}
_ => {
r_114 = 0u8;
}
}
}
r_282 = r_114;
}
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
let mut v_115: Tstrata_types_WorkflowId;
let mut r_133: u8;
v_115 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C4(__f0) => {
let mut v_120: Tstrata_types_WorkflowId;
v_120 = __f0;
r_133 = k_strata_types_WorkflowId_eq_48098d37_u(v_115, v_120);
}
_ => {
r_133 = 0u8;
}
}
}
r_282 = r_133;
}
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
let mut v_134: Tstrata_types_ViewId;
let mut r_152: u8;
v_134 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C5(__f0) => {
let mut v_140: Tstrata_types_ViewId;
v_140 = __f0;
r_152 = k_strata_types_ViewId_eq_65b841fe_u(v_134, v_140);
}
_ => {
r_152 = 0u8;
}
}
}
r_282 = r_152;
}
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
let mut v_153: Tstrata_types_ObjectTypeId;
let mut v_154: Tstrata_types_ConstraintId;
let mut r_174: u8;
v_153 = __f0;
v_154 = __f1;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C6(__f0, __f1) => {
let mut v_161: Tstrata_types_ObjectTypeId;
let mut v_162: Tstrata_types_ConstraintId;
let mut t_163: u8;
let mut r_164: u8;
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
_ => {
r_174 = 0u8;
}
}
}
r_282 = r_174;
}
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
let mut v_175: Tstrata_types_ObjectTypeId;
let mut v_176: Tstrata_types_ConstraintId;
let mut r_196: u8;
v_175 = __f0;
v_176 = __f1;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C7(__f0, __f1) => {
let mut v_185: Tstrata_types_ObjectTypeId;
let mut v_186: Tstrata_types_ConstraintId;
let mut t_187: u8;
let mut r_188: u8;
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
_ => {
r_196 = 0u8;
}
}
}
r_282 = r_196;
}
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
let mut v_197: Tstrata_types_ObjectTypeId;
let mut v_198: Tstrata_types_FieldId;
let mut r_218: u8;
v_197 = __f0;
v_198 = __f1;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C8(__f0, __f1) => {
let mut v_209: Tstrata_types_ObjectTypeId;
let mut v_210: Tstrata_types_FieldId;
let mut t_211: u8;
let mut r_212: u8;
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
_ => {
r_218 = 0u8;
}
}
}
r_282 = r_218;
}
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
let mut v_219: Tstrata_types_ObjectTypeId;
let mut v_220: Tstrata_types_FieldId;
let mut r_240: u8;
v_219 = __f0;
v_220 = __f1;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C9(__f0, __f1) => {
let mut v_233: Tstrata_types_ObjectTypeId;
let mut v_234: Tstrata_types_FieldId;
let mut t_235: u8;
let mut r_236: u8;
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
_ => {
r_240 = 0u8;
}
}
}
r_282 = r_240;
}
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
let mut v_241: Tstrata_types_ObjectTypeId;
let mut v_242: Tstrata_types_FieldId;
let mut r_262: u8;
v_241 = __f0;
v_242 = __f1;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C10(__f0, __f1) => {
let mut v_257: Tstrata_types_ObjectTypeId;
let mut v_258: Tstrata_types_FieldId;
let mut t_259: u8;
let mut r_260: u8;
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
_ => {
r_262 = 0u8;
}
}
}
r_282 = r_262;
}
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
let mut v_263: Tstrata_types_ObjectTypeId;
let mut r_281: u8;
v_263 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_dependencies_DependentId::C11(__f0) => {
let mut v_280: Tstrata_types_ObjectTypeId;
v_280 = __f0;
r_281 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_263, v_280);
}
_ => {
r_281 = 0u8;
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

pub fn k_strata_kernel_dependencies_Reads_cell_1bac5a42_u(mut a0: Tstrata_kernel_dependencies_Reads, mut a1: Tstrata_types_ObjectTypeId, mut a2: Arc<String>) -> Tstrata_kernel_dependencies_Reads {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_28: Tstrata_kernel_dependencies_Reads;
t_0 = k_std_str_char_len_96e96389(a2.clone());
t_1 = Big::S(1i64);
t_2 = __nm_blt(t_0, t_1);
if (t_2) != 0 {
r_28 = Tstrata_kernel_dependencies_Reads { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2 };
} else {
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: u8;
let mut r_27: Tstrata_kernel_dependencies_Reads;
t_3 = Big::S(64i64);
t_4 = k_std_str_char_len_96e96389(a2.clone());
t_5 = __nm_blt(t_3, t_4);
if (t_5) != 0 {
r_27 = Tstrata_kernel_dependencies_Reads { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2 };
} else {
let mut t_6: Big;
let mut t_7: u32;
let mut t_8: u8;
let mut r_26: Tstrata_kernel_dependencies_Reads;
t_6 = Big::S(0i64);
t_7 = k_std_str_char_at_1cb2f1fd_u(a2.clone(), t_6);
t_8 = k_std_char_is_ascii_lower_bf9a6c9e(t_7);
if (t_8) != 0 {
let mut t_16: Arc<dyn Fn(u32) -> u8>;
let mut t_17: u8;
let mut r_25: Tstrata_kernel_dependencies_Reads;
t_16 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_dependencies_Reads_cell_1bac5a42_u_l_9(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
t_17 = k_std_str_all_chars_2cab6ee1_u(a2.clone(), t_16);
if (t_17) != 0 {
let mut t_18: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_19: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>;
let mut t_20: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_21: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>;
let mut t_22: Tstrata_types_FieldId;
let mut t_23: Tstd_Tuple2_8f02d251;
let mut t_24: Tstd_Set_bdc8c710;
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
let mut t_10: u8;
let mut r_15: u8;
t_10 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_10) != 0 {
r_15 = 1u8;
} else {
let mut t_11: u8;
let mut r_14: u8;
t_11 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_11) != 0 {
r_14 = 1u8;
} else {
let mut t_12: Big;
let mut t_13: Big;
t_12 = k_std_char_code_b1b749bb(a0);
t_13 = Big::S(95i64);
r_14 = __nm_beq(t_12, t_13);
}
r_15 = r_14;
}
return r_15;
}

pub fn k_strata_kernel_dependencies_Reads_expr_98896675_u(mut a0: Tstrata_kernel_dependencies_Reads, mut a1: Tstrata_types_TenantSchema, mut a2: Tstd_Option_e247e6e2, mut a3: Tstrata_types_Expr) -> Tstrata_kernel_dependencies_Reads {
'l_tail: loop {
__nm_tick("strata.kernel.dependencies.Reads.expr");
let mut r_112: Tstrata_kernel_dependencies_Reads;
let mut tcp_a0: Tstrata_kernel_dependencies_Reads;
let mut tcp_a1: Tstrata_types_TenantSchema;
let mut tcp_a2: Tstd_Option_e247e6e2;
let mut tcp_a3: Tstrata_types_Expr;
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
let mut v_2: Arc<String>;
v_2 = __f1;
r_112 = k_strata_kernel_dependencies_Reads_expr_98896675_u_o1(a2, a0, v_2);
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
let mut v_10: Arc<String>;
let mut v_11: Arc<String>;
v_10 = __f1;
v_11 = __f2;
r_112 = k_strata_kernel_dependencies_Reads_expr_98896675_u_o0(a2, a0, v_10, a1, v_11);
}
__nm_Tstrata_types_Expr::C7(__f0) => {
let mut v_55: Tstrata_types_Expr;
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
let mut v_56: Arc<Vec<Tstrata_types_Expr>>;
v_56 = __f0;
r_112 = k_strata_kernel_dependencies_Reads_expr_98896675_u_o2(a0, v_56, a1, a2);
}
__nm_Tstrata_types_Expr::C9(__f0) => {
let mut v_62: Arc<Vec<Tstrata_types_Expr>>;
v_62 = __f0;
r_112 = k_strata_kernel_dependencies_Reads_expr_98896675_u_o3(a0, v_62, a1, a2);
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
let mut v_69: Tstrata_types_Expr;
let mut v_70: Tstrata_types_Expr;
let mut t_71: Tstrata_kernel_dependencies_Reads;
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
let mut v_72: Tstrata_types_Expr;
let mut v_73: Tstrata_types_Expr;
let mut t_74: Tstrata_kernel_dependencies_Reads;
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
let mut v_75: Tstrata_types_Expr;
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
let mut v_76: Tstrata_types_Expr;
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
let mut v_77: Tstrata_types_Expr;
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
let mut v_78: Tstrata_types_Expr;
let mut v_79: Tstrata_types_Expr;
let mut t_80: Tstrata_kernel_dependencies_Reads;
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
let mut v_81: Tstrata_types_Expr;
let mut v_82: Tstrata_types_Expr;
let mut t_83: Tstrata_kernel_dependencies_Reads;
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
let mut v_84: Tstrata_types_Expr;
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
let mut v_85: Tstrata_types_Expr;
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
let mut v_86: Tstrata_types_Expr;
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
let mut v_87: Tstrata_types_Expr;
let mut v_88: Tstrata_types_Expr;
let mut v_89: Tstrata_types_Expr;
let mut v_90: Tstrata_types_Expr;
let mut t_91: Tstrata_kernel_dependencies_Reads;
let mut t_92: Tstrata_kernel_dependencies_Reads;
let mut t_93: Tstrata_kernel_dependencies_Reads;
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
let mut v_94: Tstrata_types_Expr;
let mut v_95: Tstrata_types_Expr;
let mut v_96: Tstrata_types_Expr;
let mut t_97: Tstrata_kernel_dependencies_Reads;
let mut t_98: Tstrata_kernel_dependencies_Reads;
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
let mut v_100: Tstrata_types_Expr;
let mut v_101: Tstrata_types_Expr;
let mut t_102: Tstrata_kernel_dependencies_Reads;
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
let mut v_103: Tstrata_types_Expr;
let mut v_104: Tstrata_types_Expr;
let mut t_105: Tstrata_kernel_dependencies_Reads;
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
let mut v_107: Tstrata_types_Expr;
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
let mut v_108: Tstrata_types_Expr;
let mut v_109: Tstrata_types_Expr;
let mut t_110: Tstrata_kernel_dependencies_Reads;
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
let mut v_111: Tstrata_types_Expr;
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
r_112 = a0;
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
let mut t_24: u8;
let mut r_29: u8;
t_24 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_24) != 0 {
r_29 = 1u8;
} else {
let mut t_25: u8;
let mut r_28: u8;
t_25 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_25) != 0 {
r_28 = 1u8;
} else {
let mut t_26: Big;
let mut t_27: Big;
t_26 = k_std_char_code_b1b749bb(a0);
t_27 = Big::S(95i64);
r_28 = __nm_beq(t_26, t_27);
}
r_29 = r_28;
}
return r_29;
}

pub fn k_strata_kernel_dependencies_Reads_expr_98896675_u_o0(mut a2: Tstd_Option_e247e6e2, mut a0: Tstrata_kernel_dependencies_Reads, mut v_10: Arc<String>, mut a1: Tstrata_types_TenantSchema, mut v_11: Arc<String>) -> Tstrata_kernel_dependencies_Reads {
let mut r_52: Tstrata_kernel_dependencies_Reads;
let mut r_112: Tstrata_kernel_dependencies_Reads;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_52 = a0;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
let mut v_12: Tstrata_types_ObjectTypeId;
let mut x_13: Tstrata_kernel_dependencies_Reads;
let mut t_14: Big;
let mut t_15: Big;
let mut t_16: u8;
let mut r_33: u8;
let mut r_46: Tstd_Option_e247e6e2;
let mut x_47: Tstd_Option_e247e6e2;
let mut r_51: Tstrata_kernel_dependencies_Reads;
v_12 = __f0;
x_13 = k_strata_kernel_dependencies_Reads_cell_1bac5a42_u(a0, v_12.clone(), v_10.clone());
t_14 = k_std_str_char_len_96e96389(v_10.clone());
t_15 = Big::S(1i64);
t_16 = __nm_blt(t_14, t_15);
if (t_16) != 0 {
r_33 = 0u8;
} else {
let mut t_17: Big;
let mut t_18: Big;
let mut t_19: u8;
let mut r_32: u8;
t_17 = Big::S(64i64);
t_18 = k_std_str_char_len_96e96389(v_10.clone());
t_19 = __nm_blt(t_17, t_18);
if (t_19) != 0 {
r_32 = 0u8;
} else {
let mut t_20: Big;
let mut t_21: u32;
let mut t_22: u8;
let mut r_31: u8;
t_20 = Big::S(0i64);
t_21 = k_std_str_char_at_1cb2f1fd_u(v_10.clone(), t_20);
t_22 = k_std_char_is_ascii_lower_bf9a6c9e(t_21);
if (t_22) != 0 {
let mut t_30: Arc<dyn Fn(u32) -> u8>;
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
let mut t_34: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_35: Tstd_Option_c840c1c2;
let mut r_45: Tstd_Option_e247e6e2;
t_34 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_35 = k_std_map_get_72d7be2b_u(t_34, a1.f_1, v_12);
{ let __nm_s = t_35;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_45 = k_strata_kernel_dependencies_Reads_expr_98896675_u_k1151dad5();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_36: Tstrata_types_ObjectTypeDef;
let mut t_37: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_38: Tstrata_types_FieldId;
let mut t_39: Tstd_Option_0e9265c3;
let mut r_44: Tstd_Option_e247e6e2;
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
let mut v_40: Tstrata_types_FieldDef;
let mut t_41: Tstd_Option_7c596d00;
let mut r_43: Tstd_Option_e247e6e2;
v_40 = __f0;
t_41 = k_strata_kernel_types_FieldType_ref_target_01044950(v_40.f_2);
{ let __nm_s = t_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_43 = k_strata_kernel_dependencies_Reads_expr_98896675_u_k1151dad5();
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_42: Tstd_Tuple3_80823475;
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
let mut v_48: Tstrata_types_ObjectTypeId;
let mut x_49: Tstrata_kernel_dependencies_Reads;
let mut x_50: Tstrata_kernel_dependencies_Reads;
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
return r_112;
}

pub fn k_strata_kernel_dependencies_Reads_expr_98896675_u_o1(mut a2: Tstd_Option_e247e6e2, mut a0: Tstrata_kernel_dependencies_Reads, mut v_2: Arc<String>) -> Tstrata_kernel_dependencies_Reads {
let mut r_8: Tstrata_kernel_dependencies_Reads;
let mut r_112: Tstrata_kernel_dependencies_Reads;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_8 = a0;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
let mut v_3: Tstrata_types_ObjectTypeId;
let mut t_4: Arc<String>;
let mut t_5: u8;
let mut t_6: u8;
let mut r_7: Tstrata_kernel_dependencies_Reads;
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
return r_112;
}

pub fn k_strata_kernel_dependencies_Reads_expr_98896675_u_o2(mut a0: Tstrata_kernel_dependencies_Reads, mut v_56: Arc<Vec<Tstrata_types_Expr>>, mut a1: Tstrata_types_TenantSchema, mut a2: Tstd_Option_e247e6e2) -> Tstrata_kernel_dependencies_Reads {
let mut t_57: Tstrata_kernel_dependencies_Reads;
let mut t_59: u64;
let mut t_60: u64;
let mut r_112: Tstrata_kernel_dependencies_Reads;
t_57 = a0;
t_59 = 0u64;
t_60 = (v_56.len() as u64);
'l_L_61: loop {
__nm_tick("strata.kernel.dependencies.Reads.expr");
let mut t_58: Tstrata_types_Expr;
if ((((t_59) >= (t_60)) as u8)) != 0 {
break 'l_L_61;
} else {
}
t_58 = v_56[__nm_ix(t_59)].clone();
t_57 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_57, a1.clone(), a2.clone(), t_58);
t_59 = (t_59).wrapping_add(1u64);
}
r_112 = t_57;
return r_112;
}

pub fn k_strata_kernel_dependencies_Reads_expr_98896675_u_o3(mut a0: Tstrata_kernel_dependencies_Reads, mut v_62: Arc<Vec<Tstrata_types_Expr>>, mut a1: Tstrata_types_TenantSchema, mut a2: Tstd_Option_e247e6e2) -> Tstrata_kernel_dependencies_Reads {
let mut t_63: Tstrata_kernel_dependencies_Reads;
let mut t_65: u64;
let mut t_66: u64;
let mut r_112: Tstrata_kernel_dependencies_Reads;
t_63 = a0;
t_65 = 0u64;
t_66 = (v_62.len() as u64);
'l_L_67: loop {
__nm_tick("strata.kernel.dependencies.Reads.expr");
let mut t_64: Tstrata_types_Expr;
if ((((t_65) >= (t_66)) as u8)) != 0 {
break 'l_L_67;
} else {
}
t_64 = v_62[__nm_ix(t_65)].clone();
t_63 = k_strata_kernel_dependencies_Reads_expr_98896675_u(t_63, a1.clone(), a2.clone(), t_64);
t_65 = (t_65).wrapping_add(1u64);
}
r_112 = t_63;
return r_112;
}

pub fn k_strata_kernel_dependencies_Reads_field_dd2d210e_u(mut a0: Tstrata_kernel_dependencies_Reads, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_FieldId) -> Tstrata_kernel_dependencies_Reads {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_1: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>;
let mut t_2: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_3: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>;
let mut t_4: Tstd_Tuple2_8f02d251;
let mut t_5: Tstd_Set_bdc8c710;
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_Tuple2_cmp_04ec56b6(t_0);
t_2 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_3 = (&*(t_1))(t_2);
t_4 = Tstd_Tuple2_8f02d251 { f_0: a1, f_1: a2 };
t_5 = k_std_set_insert_cf303724_u(t_3, a0.f_1, t_4);
return Tstrata_kernel_dependencies_Reads { f_0: a0.f_0, f_1: t_5, f_2: a0.f_2 };
}

pub fn k_strata_kernel_dependencies_Reads_object_41c520bc_u(mut a0: Tstrata_kernel_dependencies_Reads, mut a1: Tstrata_types_ObjectTypeId) -> Tstrata_kernel_dependencies_Reads {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_1: Tstd_Set_ea0251ef;
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_set_insert_05310601_u(t_0, a0.f_0, a1);
return Tstrata_kernel_dependencies_Reads { f_0: t_1, f_1: a0.f_1, f_2: a0.f_2 };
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

pub fn k_strata_kernel_evolution_PinBook_is_pinne_251ff849_u(mut a0: Tstrata_kernel_evolution_PinBook, mut a1: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
t_0 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
return k_std_map_has_0415908f_u(t_0, a0.f_1, a1);
}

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
let mut r_77: Tstd_Option_78041ebc;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
let mut v_5: Tstrata_types_PrincipalId;
let mut v_6: Tstrata_types_RoleId;
let mut t_7: Tstrata_types_HeldChange;
v_5 = __f0;
v_6 = __f1;
t_7 = Tstrata_types_HeldChange { v: Arc::new(__nm_Tstrata_types_HeldChange::C1(v_5, v_6)) };
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C1(t_7)) };
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
let mut v_12: Tstrata_types_PrincipalId;
let mut v_13: Tstrata_types_RoleId;
let mut t_14: Tstrata_types_HeldChange;
v_12 = __f0;
v_13 = __f1;
t_14 = Tstrata_types_HeldChange { v: Arc::new(__nm_Tstrata_types_HeldChange::C2(v_12, v_13)) };
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C1(t_14)) };
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
let mut v_17: Tstrata_types_TeamId;
let mut v_18: Tstrata_types_RoleId;
let mut t_19: Tstrata_types_HeldChange;
v_17 = __f0;
v_18 = __f1;
t_19 = Tstrata_types_HeldChange { v: Arc::new(__nm_Tstrata_types_HeldChange::C3(v_17, v_18)) };
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C1(t_19)) };
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
let mut v_20: Tstrata_types_TeamId;
let mut v_21: Tstrata_types_RoleId;
let mut t_22: Tstrata_types_HeldChange;
v_20 = __f0;
v_21 = __f1;
t_22 = Tstrata_types_HeldChange { v: Arc::new(__nm_Tstrata_types_HeldChange::C4(v_20, v_21)) };
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C1(t_22)) };
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
let mut v_23: Tstrata_types_TeamId;
let mut v_24: Tstrata_types_PrincipalId;
let mut t_25: Tstrata_types_HeldChange;
v_23 = __f0;
v_24 = __f1;
t_25 = Tstrata_types_HeldChange { v: Arc::new(__nm_Tstrata_types_HeldChange::C5(v_23, v_24)) };
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C1(t_25)) };
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
let mut v_26: Tstrata_types_TeamId;
let mut v_27: Tstrata_types_PrincipalId;
let mut t_28: Tstrata_types_HeldChange;
v_26 = __f0;
v_27 = __f1;
t_28 = Tstrata_types_HeldChange { v: Arc::new(__nm_Tstrata_types_HeldChange::C6(v_26, v_27)) };
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C1(t_28)) };
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
let mut v_29: Tstrata_types_InvitationId;
let mut v_30: Arc<String>;
let mut v_31: Tstd_Set_a4e5261e;
let mut t_32: Tstrata_types_HeldChange;
v_29 = __f0;
v_30 = __f1;
v_31 = __f2;
t_32 = Tstrata_types_HeldChange { v: Arc::new(__nm_Tstrata_types_HeldChange::C7(v_29, v_30, v_31)) };
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C1(t_32)) };
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
let mut v_49: Tstrata_types_SettingId;
let mut v_50: Tstrata_types_SettingLevel;
let mut v_51: Tstd_Option_55a4d743;
let mut v_52: Tstd_Option_c822ccc5;
let mut v_53: u64;
let mut t_54: Tstrata_types_HeldChange;
v_49 = __f0;
v_50 = __f1;
v_51 = __f2;
v_52 = __f3;
v_53 = __f4;
t_54 = Tstrata_types_HeldChange { v: Arc::new(__nm_Tstrata_types_HeldChange::C8(v_49, v_50, v_51, v_52, v_53)) };
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C1(t_54)) };
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
let mut v_55: Tstrata_types_TenantOperationId;
let mut v_56: Tstd_Map_7ba94ddd;
let mut v_57: Arc<String>;
let mut t_58: Tstrata_types_HeldChange;
v_55 = __f0;
v_56 = __f1;
v_57 = __f2;
t_58 = Tstrata_types_HeldChange { v: Arc::new(__nm_Tstrata_types_HeldChange::C0(v_55, v_56, v_57)) };
r_77 = Tstd_Option_78041ebc { v: Arc::new(__nm_Tstd_Option_78041ebc::C1(t_58)) };
}
_ => {
r_77 = k_strata_kernel_holds_change_of_433a459d_k144834bc();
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

pub fn k_strata_kernel_holds_intent_of_c57e0e9d(mut a0: Tstrata_types_HeldChange) -> Tstrata_types_Intent {
let mut r_23: Tstrata_types_Intent;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_HeldChange::C0(__f0, __f1, __f2) => {
let mut v_0: Tstrata_types_TenantOperationId;
let mut v_1: Tstd_Map_7ba94ddd;
let mut v_2: Arc<String>;
v_0 = __f0;
v_1 = __f1;
v_2 = __f2;
r_23 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C18(v_0, v_1, v_2)) };
}
__nm_Tstrata_types_HeldChange::C1(__f0, __f1) => {
let mut v_3: Tstrata_types_PrincipalId;
let mut v_4: Tstrata_types_RoleId;
v_3 = __f0;
v_4 = __f1;
r_23 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C2(v_3, v_4)) };
}
__nm_Tstrata_types_HeldChange::C2(__f0, __f1) => {
let mut v_5: Tstrata_types_PrincipalId;
let mut v_6: Tstrata_types_RoleId;
v_5 = __f0;
v_6 = __f1;
r_23 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C4(v_5, v_6)) };
}
__nm_Tstrata_types_HeldChange::C3(__f0, __f1) => {
let mut v_7: Tstrata_types_TeamId;
let mut v_8: Tstrata_types_RoleId;
v_7 = __f0;
v_8 = __f1;
r_23 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C6(v_7, v_8)) };
}
__nm_Tstrata_types_HeldChange::C4(__f0, __f1) => {
let mut v_9: Tstrata_types_TeamId;
let mut v_10: Tstrata_types_RoleId;
v_9 = __f0;
v_10 = __f1;
r_23 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C7(v_9, v_10)) };
}
__nm_Tstrata_types_HeldChange::C5(__f0, __f1) => {
let mut v_11: Tstrata_types_TeamId;
let mut v_12: Tstrata_types_PrincipalId;
v_11 = __f0;
v_12 = __f1;
r_23 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C8(v_11, v_12)) };
}
__nm_Tstrata_types_HeldChange::C6(__f0, __f1) => {
let mut v_13: Tstrata_types_TeamId;
let mut v_14: Tstrata_types_PrincipalId;
v_13 = __f0;
v_14 = __f1;
r_23 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C9(v_13, v_14)) };
}
__nm_Tstrata_types_HeldChange::C7(__f0, __f1, __f2) => {
let mut v_15: Tstrata_types_InvitationId;
let mut v_16: Arc<String>;
let mut v_17: Tstd_Set_a4e5261e;
v_15 = __f0;
v_16 = __f1;
v_17 = __f2;
r_23 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C10(v_15, v_16, v_17)) };
}
__nm_Tstrata_types_HeldChange::C8(__f0, __f1, __f2, __f3, __f4) => {
let mut v_18: Tstrata_types_SettingId;
let mut v_19: Tstrata_types_SettingLevel;
let mut v_20: Tstd_Option_55a4d743;
let mut v_21: Tstd_Option_c822ccc5;
let mut v_22: u64;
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
let mut r_53: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_HoldTarget::C0(__f0) => {
let mut v_0: Tstrata_types_TenantOperationId;
let mut r_24: u8;
v_0 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_HeldChange::C0(__f0, __f1, __f2) => {
let mut v_1: Tstrata_types_TenantOperationId;
v_1 = __f0;
r_24 = k_strata_types_TenantOperationId_eq_14ff8681_u(v_0, v_1);
}
_ => {
r_24 = 0u8;
}
}
}
r_53 = r_24;
}
__nm_Tstrata_types_HoldTarget::C1(__f0) => {
let mut v_25: Tstrata_types_RoleId;
let mut t_26: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_27: Tstd_Set_a4e5261e;
v_25 = __f0;
t_26 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_27 = k_strata_kernel_holds_roles_touched_2f2b29be_u(a1, a2);
r_53 = k_std_set_has_4580e789_u(t_26, t_27, v_25);
}
__nm_Tstrata_types_HoldTarget::C2(__f0) => {
let mut v_28: Tstrata_types_SettingId;
let mut r_52: u8;
v_28 = __f0;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_HeldChange::C8(__f0, __f1, __f2, __f3, __f4) => {
let mut v_47: Tstrata_types_SettingId;
v_47 = __f0;
r_52 = k_strata_types_SettingId_eq_2c123bba_u(v_28, v_47);
}
_ => {
r_52 = 0u8;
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

pub fn k_strata_kernel_holds_params_of_785dfc91(mut a0: Tstrata_types_HeldChange) -> Tstd_Map_7ba94ddd {
let mut r_126: Tstd_Map_7ba94ddd;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_HeldChange::C0(__f0, __f1, __f2) => {
let mut v_1: Tstd_Map_7ba94ddd;
v_1 = __f1;
r_126 = v_1;
}
__nm_Tstrata_types_HeldChange::C1(__f0, __f1) => {
let mut v_3: Tstrata_types_PrincipalId;
let mut v_4: Tstrata_types_RoleId;
v_3 = __f0;
v_4 = __f1;
r_126 = k_strata_kernel_holds_params_of_785dfc91_o0(v_3, v_4);
}
__nm_Tstrata_types_HeldChange::C2(__f0, __f1) => {
let mut v_17: Tstrata_types_PrincipalId;
let mut v_18: Tstrata_types_RoleId;
v_17 = __f0;
v_18 = __f1;
r_126 = k_strata_kernel_holds_params_of_785dfc91_o1(v_17, v_18);
}
__nm_Tstrata_types_HeldChange::C3(__f0, __f1) => {
let mut v_31: Tstrata_types_TeamId;
let mut v_32: Tstrata_types_RoleId;
v_31 = __f0;
v_32 = __f1;
r_126 = k_strata_kernel_holds_params_of_785dfc91_o2(v_31, v_32);
}
__nm_Tstrata_types_HeldChange::C4(__f0, __f1) => {
let mut v_45: Tstrata_types_TeamId;
let mut v_46: Tstrata_types_RoleId;
v_45 = __f0;
v_46 = __f1;
r_126 = k_strata_kernel_holds_params_of_785dfc91_o3(v_45, v_46);
}
__nm_Tstrata_types_HeldChange::C5(__f0, __f1) => {
let mut v_59: Tstrata_types_TeamId;
let mut v_60: Tstrata_types_PrincipalId;
v_59 = __f0;
v_60 = __f1;
r_126 = k_strata_kernel_holds_params_of_785dfc91_o4(v_59, v_60);
}
__nm_Tstrata_types_HeldChange::C6(__f0, __f1) => {
let mut v_73: Tstrata_types_TeamId;
let mut v_74: Tstrata_types_PrincipalId;
v_73 = __f0;
v_74 = __f1;
r_126 = k_strata_kernel_holds_params_of_785dfc91_o5(v_73, v_74);
}
__nm_Tstrata_types_HeldChange::C7(__f0, __f1, __f2) => {
let mut v_87: Tstrata_types_InvitationId;
let mut v_88: Arc<String>;
v_87 = __f0;
v_88 = __f1;
r_126 = k_strata_kernel_holds_params_of_785dfc91_o6(v_87, v_88);
}
__nm_Tstrata_types_HeldChange::C8(__f0, __f1, __f2, __f3, __f4) => {
let mut v_102: Tstrata_types_SettingId;
let mut v_103: Tstrata_types_SettingLevel;
let mut v_104: Tstd_Option_55a4d743;
let mut v_105: Tstd_Option_c822ccc5;
v_102 = __f0;
v_103 = __f1;
v_104 = __f2;
v_105 = __f3;
r_126 = k_strata_kernel_holds_params_of_785dfc91_o7(v_102, v_103, v_104, v_105);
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

pub fn k_strata_kernel_holds_params_of_785dfc91_o0(mut v_3: Tstrata_types_PrincipalId, mut v_4: Tstrata_types_RoleId) -> Tstd_Map_7ba94ddd {
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_8: Tstd_Map_7ba94ddd;
let mut t_9: Arc<String>;
let mut t_10: Tstrata_types_Value;
let mut t_11: Tstd_Map_7ba94ddd;
let mut t_12: Arc<String>;
let mut t_13: Tstrata_types_Value;
let mut t_14: Tstd_Map_7ba94ddd;
let mut t_15: Arc<String>;
let mut t_16: Tstrata_types_Value;
let mut r_126: Tstd_Map_7ba94ddd;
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
return r_126;
}

pub fn k_strata_kernel_holds_params_of_785dfc91_o1(mut v_17: Tstrata_types_PrincipalId, mut v_18: Tstrata_types_RoleId) -> Tstd_Map_7ba94ddd {
let mut t_19: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_20: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_21: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_22: Tstd_Map_7ba94ddd;
let mut t_23: Arc<String>;
let mut t_24: Tstrata_types_Value;
let mut t_25: Tstd_Map_7ba94ddd;
let mut t_26: Arc<String>;
let mut t_27: Tstrata_types_Value;
let mut t_28: Tstd_Map_7ba94ddd;
let mut t_29: Arc<String>;
let mut t_30: Tstrata_types_Value;
let mut r_126: Tstd_Map_7ba94ddd;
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
return r_126;
}

pub fn k_strata_kernel_holds_params_of_785dfc91_o2(mut v_31: Tstrata_types_TeamId, mut v_32: Tstrata_types_RoleId) -> Tstd_Map_7ba94ddd {
let mut t_33: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_34: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_35: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_36: Tstd_Map_7ba94ddd;
let mut t_37: Arc<String>;
let mut t_38: Tstrata_types_Value;
let mut t_39: Tstd_Map_7ba94ddd;
let mut t_40: Arc<String>;
let mut t_41: Tstrata_types_Value;
let mut t_42: Tstd_Map_7ba94ddd;
let mut t_43: Arc<String>;
let mut t_44: Tstrata_types_Value;
let mut r_126: Tstd_Map_7ba94ddd;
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
return r_126;
}

pub fn k_strata_kernel_holds_params_of_785dfc91_o3(mut v_45: Tstrata_types_TeamId, mut v_46: Tstrata_types_RoleId) -> Tstd_Map_7ba94ddd {
let mut t_47: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_48: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_49: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_50: Tstd_Map_7ba94ddd;
let mut t_51: Arc<String>;
let mut t_52: Tstrata_types_Value;
let mut t_53: Tstd_Map_7ba94ddd;
let mut t_54: Arc<String>;
let mut t_55: Tstrata_types_Value;
let mut t_56: Tstd_Map_7ba94ddd;
let mut t_57: Arc<String>;
let mut t_58: Tstrata_types_Value;
let mut r_126: Tstd_Map_7ba94ddd;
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
return r_126;
}

pub fn k_strata_kernel_holds_params_of_785dfc91_o4(mut v_59: Tstrata_types_TeamId, mut v_60: Tstrata_types_PrincipalId) -> Tstd_Map_7ba94ddd {
let mut t_61: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_62: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_63: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_64: Tstd_Map_7ba94ddd;
let mut t_65: Arc<String>;
let mut t_66: Tstrata_types_Value;
let mut t_67: Tstd_Map_7ba94ddd;
let mut t_68: Arc<String>;
let mut t_69: Tstrata_types_Value;
let mut t_70: Tstd_Map_7ba94ddd;
let mut t_71: Arc<String>;
let mut t_72: Tstrata_types_Value;
let mut r_126: Tstd_Map_7ba94ddd;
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
return r_126;
}

pub fn k_strata_kernel_holds_params_of_785dfc91_o5(mut v_73: Tstrata_types_TeamId, mut v_74: Tstrata_types_PrincipalId) -> Tstd_Map_7ba94ddd {
let mut t_75: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_76: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_77: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_78: Tstd_Map_7ba94ddd;
let mut t_79: Arc<String>;
let mut t_80: Tstrata_types_Value;
let mut t_81: Tstd_Map_7ba94ddd;
let mut t_82: Arc<String>;
let mut t_83: Tstrata_types_Value;
let mut t_84: Tstd_Map_7ba94ddd;
let mut t_85: Arc<String>;
let mut t_86: Tstrata_types_Value;
let mut r_126: Tstd_Map_7ba94ddd;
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
return r_126;
}

pub fn k_strata_kernel_holds_params_of_785dfc91_o6(mut v_87: Tstrata_types_InvitationId, mut v_88: Arc<String>) -> Tstd_Map_7ba94ddd {
let mut t_90: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_91: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_92: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_93: Tstd_Map_7ba94ddd;
let mut t_94: Arc<String>;
let mut t_95: Tstrata_types_Value;
let mut t_96: Tstd_Map_7ba94ddd;
let mut t_97: Arc<String>;
let mut t_98: Tstrata_types_Value;
let mut t_99: Tstd_Map_7ba94ddd;
let mut t_100: Arc<String>;
let mut t_101: Tstrata_types_Value;
let mut r_126: Tstd_Map_7ba94ddd;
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
return r_126;
}

pub fn k_strata_kernel_holds_params_of_785dfc91_o7(mut v_102: Tstrata_types_SettingId, mut v_103: Tstrata_types_SettingLevel, mut v_104: Tstd_Option_55a4d743, mut v_105: Tstd_Option_c822ccc5) -> Tstd_Map_7ba94ddd {
let mut t_107: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_108: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_109: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_110: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_111: Tstd_Map_7ba94ddd;
let mut t_112: Arc<String>;
let mut t_113: Tstrata_types_Value;
let mut t_114: Tstd_Map_7ba94ddd;
let mut t_115: Arc<String>;
let mut r_116: Arc<String>;
let mut t_117: Tstrata_types_Value;
let mut t_118: Tstd_Map_7ba94ddd;
let mut t_119: Arc<String>;
let mut r_121: Tstrata_types_Value;
let mut t_122: Tstd_Map_7ba94ddd;
let mut t_123: Arc<String>;
let mut r_125: Tstrata_types_Value;
let mut r_126: Tstd_Map_7ba94ddd;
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
let mut v_120: Tstrata_types_TeamId;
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
let mut v_124: Tstrata_types_Value;
v_124 = __f0;
r_125 = v_124;
}
_ => {
__nm_trap();
}
}
}
r_126 = k_std_map_insert_6f72ce72_u(t_107, t_122, t_123, r_125);
return r_126;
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

pub fn k_strata_kernel_holds_roles_touched_2f2b29be_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_HeldChange) -> Tstd_Set_a4e5261e {
let mut r_39: Tstd_Set_a4e5261e;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_HeldChange::C1(__f0, __f1) => {
let mut v_4: Tstrata_types_RoleId;
v_4 = __f1;
r_39 = k_std_set_singleton_da42c43d(v_4);
}
__nm_Tstrata_types_HeldChange::C2(__f0, __f1) => {
let mut v_6: Tstrata_types_RoleId;
v_6 = __f1;
r_39 = k_std_set_singleton_da42c43d(v_6);
}
__nm_Tstrata_types_HeldChange::C3(__f0, __f1) => {
let mut v_8: Tstrata_types_RoleId;
v_8 = __f1;
r_39 = k_std_set_singleton_da42c43d(v_8);
}
__nm_Tstrata_types_HeldChange::C4(__f0, __f1) => {
let mut v_10: Tstrata_types_RoleId;
v_10 = __f1;
r_39 = k_std_set_singleton_da42c43d(v_10);
}
__nm_Tstrata_types_HeldChange::C5(__f0, __f1) => {
let mut v_11: Tstrata_types_TeamId;
let mut x_13: Tstrata_types_TenantSchema;
let mut x_14: Tstd_Option_c530722e;
let mut r_17: Tstd_Option_f234e490;
let mut x_18: Tstd_Option_f234e490;
let mut r_20: Tstd_Set_a4e5261e;
v_11 = __f0;
x_13 = a0.f_5;
x_14 = x_13.f_4;
{ let __nm_s = x_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c530722e::C0 => {
r_17 = k_strata_kernel_holds_roles_touched_2f2b29be_u_k56b365da();
}
__nm_Tstd_Option_c530722e::C1(__f0) => {
let mut v_15: Tstd_Map_190c4ff7;
let mut t_16: Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>;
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
let mut v_19: Tstrata_types_TeamDef;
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
let mut v_21: Tstrata_types_TeamId;
let mut x_23: Tstrata_types_TenantSchema;
let mut x_24: Tstd_Option_c530722e;
let mut r_27: Tstd_Option_f234e490;
let mut x_28: Tstd_Option_f234e490;
let mut r_30: Tstd_Set_a4e5261e;
v_21 = __f0;
x_23 = a0.f_5;
x_24 = x_23.f_4;
{ let __nm_s = x_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c530722e::C0 => {
r_27 = k_strata_kernel_holds_roles_touched_2f2b29be_u_k56b365da();
}
__nm_Tstd_Option_c530722e::C1(__f0) => {
let mut v_25: Tstd_Map_190c4ff7;
let mut t_26: Arc<dyn Fn(Tstrata_types_TeamId) -> Arc<dyn Fn(Tstrata_types_TeamId) -> Tstd_Ordering>>;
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
let mut v_29: Tstrata_types_TeamDef;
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
let mut v_33: Tstd_Set_a4e5261e;
v_33 = __f2;
r_39 = v_33;
}
_ => {
r_39 = k_std_set_empty_1c7e9b02();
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

pub fn k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c(mut a0: u8) -> Arc<String> {
return k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c_k1c73a5e6();
}

fn k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c_k1c73a5e6__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger-configure"));
}

pub fn k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c_k1c73a5e6() -> Arc<String> { __nm_konst(14546861581064197527u64, "k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c_k1c73a5e6", k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c_k1c73a5e6__nm_init) }

pub fn k_strata_kernel_object_meta_object_e137fa90_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId) -> Tstrata_types_Result_e536e12a {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_1: Tstd_Option_c840c1c2;
let mut r_5: Tstrata_types_Result_e536e12a;
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_72d7be2b_u(t_0, a0.f_1, a1.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_2 = k_strata_kernel_object_meta_object_e137fa90_u_kc717b55e();
t_3 = __nm_cat(t_2, &*{a1.f_0});
r_5 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_3)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_4: Tstrata_types_ObjectTypeDef;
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
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_1: Tstd_Map_8000f1a8;
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_map_insert_45005843_u(t_0, a0.f_1, a1, a2);
return Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: t_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Tstrata_types_ObjectTypeDef>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_std_map_values_0e7cc881(a0.f_1.clone());
t_1 = a1;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.object_meta.problems");
let mut t_2: Tstrata_types_ObjectTypeDef;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut x_8: Arc<String>;
let mut r_33: Arc<Vec<Arc<String>>>;
let mut x_34: Arc<Vec<Arc<String>>>;
let mut t_35: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_36: Arc<Vec<Arc<String>>>;
let mut t_38: u64;
let mut t_39: u64;
let mut x_74: Arc<Vec<Arc<String>>>;
let mut r_76: Arc<Vec<Arc<String>>>;
let mut x_77: Arc<Vec<Arc<String>>>;
let mut r_97: Arc<Vec<Arc<String>>>;
let mut x_98: Arc<Vec<Arc<String>>>;
let mut r_114: Arc<Vec<Arc<String>>>;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
t_6 = t_2.f_0.f_0.clone();
t_7 = k_strata_kernel_object_meta_problems_6349296e_u_k9dd5ba46();
x_8 = __nm_cat(t_6, &*{t_7});
{ let __nm_s = t_2.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_477ee66a::C0 => {
r_33 = t_1;
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
let mut v_9: Tstrata_types_RetentionRule;
v_9 = __f0.clone();
r_33 = k_strata_kernel_object_meta_problems_6349296e_u_o0(v_9, x_8.clone(), t_1, t_2.clone());
}
_ => {
__nm_trap();
}
}
}
x_34 = r_33;
t_35 = k_std_map_values_e3472a93(t_2.f_2.clone());
t_36 = x_34;
t_38 = 0u64;
t_39 = (t_35.len() as u64);
'l_L_40: loop {
__nm_tick("strata.kernel.object_meta.problems");
let mut t_37: Tstrata_types_FieldDef;
let mut r_73: Arc<Vec<Arc<String>>>;
if ((((t_38) >= (t_39)) as u8)) != 0 {
break 'l_L_40;
} else {
}
t_37 = t_35[__nm_ix(t_38)].clone();
{ let __nm_s = t_37.f_7.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_73 = t_36;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
let mut v_41: Tstrata_types_PersonalDeclaration;
v_41 = __f0.clone();
r_73 = k_strata_kernel_object_meta_problems_6349296e_u_o1(v_41, t_36, t_2.clone(), t_37);
}
_ => {
__nm_trap();
}
}
}
t_36 = r_73;
t_38 = (t_38).wrapping_add(1u64);
}
x_74 = t_36;
{ let __nm_s = t_2.f_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e79a6ca2::C0 => {
r_76 = x_74;
}
__nm_Tstd_Option_e79a6ca2::C1(__f0) => {
let mut v_75: Tstrata_types_PublicationDef;
v_75 = __f0.clone();
r_76 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u(a0.clone(), t_2.clone(), v_75, x_74);
}
_ => {
__nm_trap();
}
}
}
x_77 = r_76;
{ let __nm_s = t_2.f_6.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_97 = x_77;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_78: Tstrata_types_FieldId;
v_78 = __f0.clone();
r_97 = k_strata_kernel_object_meta_problems_6349296e_u_o2(t_2.clone(), v_78, x_8.clone(), x_77);
}
_ => {
__nm_trap();
}
}
}
x_98 = r_97;
{ let __nm_s = t_2.f_7.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_114 = x_98;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_99: Tstrata_types_FieldId;
v_99 = __f0.clone();
r_114 = k_strata_kernel_object_meta_problems_6349296e_u_o3(t_2, v_99, x_8, x_98);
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

pub fn k_strata_kernel_rewrite_Sub_cell_e41aa3ff(mut a0: Tstrata_kernel_rewrite_Sub) -> Tstd_Tuple2_8f02d251 {
let mut r_152: Tstd_Tuple2_8f02d251;
{ let __nm_s = a0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
let mut r_2: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_2;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
let mut r_5: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_5;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
let mut r_12: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_12;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
let mut r_15: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_15;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
let mut r_18: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_18;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
let mut r_21: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_21;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
let mut r_23: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_23;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
let mut r_26: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_26;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
let mut r_28: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_28;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
let mut r_30: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_30;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
let mut r_32: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_32;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
let mut r_34: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_34;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
let mut r_36: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_36;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
let mut r_38: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_38;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
let mut r_40: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_40;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
let mut r_42: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_42;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
let mut r_44: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_44;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
let mut r_46: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_46;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
let mut r_48: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_48;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
let mut r_50: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_50;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
let mut r_52: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_52;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
let mut r_54: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_54;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
let mut r_57: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_57;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
let mut r_60: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_60;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
let mut r_62: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_62;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
let mut r_64: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_64;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
let mut r_66: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_66;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
let mut r_68: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_68;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
let mut r_70: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_70;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
let mut r_72: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_72;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
let mut r_74: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_74;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
let mut r_76: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_76;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
let mut r_79: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_79;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
let mut r_81: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_81;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
let mut r_84: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_84;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
let mut r_86: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_86;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
let mut r_89: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_89;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
let mut r_91: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_91;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
let mut r_94: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_94;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
let mut r_96: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_96;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
let mut r_99: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_99;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
let mut r_101: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_101;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
let mut r_103: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_103;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
let mut r_105: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_105;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
let mut r_107: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_107;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
let mut r_109: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_109;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
let mut r_111: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_111;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
let mut r_113: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_113;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
let mut r_115: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_115;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
let mut r_117: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_117;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
let mut r_120: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_120;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
let mut r_122: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_122;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
let mut r_124: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_124;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
let mut v_125: Tstrata_types_ObjectTypeId;
let mut v_126: Tstrata_types_FieldId;
v_125 = __f0;
v_126 = __f1;
r_152 = Tstd_Tuple2_8f02d251 { f_0: v_125, f_1: v_126 };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
let mut v_128: Tstrata_types_ObjectTypeId;
let mut v_129: Tstrata_types_FieldId;
v_128 = __f0;
v_129 = __f1;
r_152 = Tstd_Tuple2_8f02d251 { f_0: v_128, f_1: v_129 };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
let mut r_138: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_138;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
let mut r_141: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_141;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
let mut r_143: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_143;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
let mut r_145: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_145;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
let mut r_147: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_147;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
let mut r_149: Tstd_Tuple2_8f02d251;
__nm_fail("strata.kernel.rewrite.Sub.cell", &*{Arc::new(String::from("only a rewriting change is substituted"))});
r_152 = r_149;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
let mut r_151: Tstd_Tuple2_8f02d251;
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
let mut t_0: Tstd_Tuple2_8f02d251;
let mut r_647: Tstrata_types_Result_51e0da99;
t_0 = k_strata_kernel_rewrite_Sub_cell_e41aa3ff(a0.clone());
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
let mut v_2: Tstrata_types_Scope;
let mut v_3: Arc<String>;
v_2 = __f0.clone();
v_3 = __f1.clone();
r_647 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_o0(a1, v_2, v_3, t_0, a0);
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
let mut v_17: Tstrata_types_Scope;
let mut v_18: Arc<String>;
let mut v_19: Arc<String>;
v_17 = __f0.clone();
v_18 = __f1.clone();
v_19 = __f2.clone();
r_647 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_o1(a1, v_17, v_18, v_19, a0, t_0);
}
__nm_Tstrata_types_Expr::C7(__f0) => {
let mut v_464: Tstrata_types_Expr;
let mut t_465: Tstrata_types_Result_51e0da99;
let mut r_469: Tstrata_types_Result_51e0da99;
v_464 = __f0.clone();
t_465 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_464);
{ let __nm_s = t_465;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_466: Tstrata_types_Expr;
let mut t_467: Tstrata_types_Expr;
v_466 = __f0;
t_467 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C7(v_466)) };
r_469 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_467)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_468: Arc<String>;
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
let mut v_470: Arc<Vec<Tstrata_types_Expr>>;
let mut t_471: Tstrata_types_Result_0cdf51ad;
let mut r_475: Tstrata_types_Result_51e0da99;
v_470 = __f0.clone();
t_471 = k_strata_kernel_rewrite_Sub_exprs_e14eed72_u(a0, a1, v_470);
{ let __nm_s = t_471;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0cdf51ad::C0(__f0) => {
let mut v_472: Arc<Vec<Tstrata_types_Expr>>;
let mut t_473: Tstrata_types_Expr;
v_472 = __f0;
t_473 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C8(v_472)) };
r_475 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_473)) };
}
__nm_Tstrata_types_Result_0cdf51ad::C1(__f0) => {
let mut v_474: Arc<String>;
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
let mut v_476: Arc<Vec<Tstrata_types_Expr>>;
let mut t_477: Tstrata_types_Result_0cdf51ad;
let mut r_481: Tstrata_types_Result_51e0da99;
v_476 = __f0.clone();
t_477 = k_strata_kernel_rewrite_Sub_exprs_e14eed72_u(a0, a1, v_476);
{ let __nm_s = t_477;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0cdf51ad::C0(__f0) => {
let mut v_478: Arc<Vec<Tstrata_types_Expr>>;
let mut t_479: Tstrata_types_Expr;
v_478 = __f0;
t_479 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C9(v_478)) };
r_481 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_479)) };
}
__nm_Tstrata_types_Result_0cdf51ad::C1(__f0) => {
let mut v_480: Arc<String>;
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
let mut v_482: Tstrata_types_CmpOp;
let mut v_483: Tstrata_types_Expr;
let mut v_484: Tstrata_types_Expr;
v_482 = __f0.clone();
v_483 = __f1.clone();
v_484 = __f2.clone();
r_647 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_o7(a0, a1, v_483, v_484, v_482);
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
let mut v_494: Tstrata_types_Expr;
let mut v_495: Tstrata_types_Expr;
v_494 = __f0.clone();
v_495 = __f1.clone();
r_647 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_o8(a0, a1, v_494, v_495);
}
__nm_Tstrata_types_Expr::C12(__f0) => {
let mut v_505: Tstrata_types_Expr;
let mut t_506: Tstrata_types_Result_51e0da99;
let mut r_510: Tstrata_types_Result_51e0da99;
v_505 = __f0.clone();
t_506 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_505);
{ let __nm_s = t_506;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_507: Tstrata_types_Expr;
let mut t_508: Tstrata_types_Expr;
v_507 = __f0;
t_508 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C12(v_507)) };
r_510 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_508)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_509: Arc<String>;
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
let mut v_511: Tstrata_types_Expr;
let mut t_512: Tstrata_types_Result_51e0da99;
let mut r_516: Tstrata_types_Result_51e0da99;
v_511 = __f0.clone();
t_512 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_511);
{ let __nm_s = t_512;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_513: Tstrata_types_Expr;
let mut t_514: Tstrata_types_Expr;
v_513 = __f0;
t_514 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C13(v_513)) };
r_516 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_514)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_515: Arc<String>;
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
let mut v_517: Tstrata_types_Expr;
let mut t_518: Tstrata_types_Result_51e0da99;
let mut r_522: Tstrata_types_Result_51e0da99;
v_517 = __f0.clone();
t_518 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_517);
{ let __nm_s = t_518;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_519: Tstrata_types_Expr;
let mut t_520: Tstrata_types_Expr;
v_519 = __f0;
t_520 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C14(v_519)) };
r_522 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_520)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_521: Arc<String>;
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
let mut v_523: Tstrata_types_Expr;
let mut v_524: Tstrata_types_Expr;
v_523 = __f0.clone();
v_524 = __f1.clone();
r_647 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_o9(a0, a1, v_523, v_524);
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
let mut v_534: Tstrata_types_Expr;
let mut v_535: Tstrata_types_Expr;
v_534 = __f0.clone();
v_535 = __f1.clone();
r_647 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_o10(a0, a1, v_534, v_535);
}
__nm_Tstrata_types_Expr::C17(__f0) => {
let mut v_545: Tstrata_types_Expr;
let mut t_546: Tstrata_types_Result_51e0da99;
let mut r_550: Tstrata_types_Result_51e0da99;
v_545 = __f0.clone();
t_546 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_545);
{ let __nm_s = t_546;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_547: Tstrata_types_Expr;
let mut t_548: Tstrata_types_Expr;
v_547 = __f0;
t_548 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C17(v_547)) };
r_550 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_548)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_549: Arc<String>;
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
let mut v_551: Tstrata_types_Expr;
let mut t_552: Tstrata_types_Result_51e0da99;
let mut r_556: Tstrata_types_Result_51e0da99;
v_551 = __f0.clone();
t_552 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_551);
{ let __nm_s = t_552;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_553: Tstrata_types_Expr;
let mut t_554: Tstrata_types_Expr;
v_553 = __f0;
t_554 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C18(v_553)) };
r_556 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_554)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_555: Arc<String>;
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
let mut v_557: Tstrata_types_Expr;
let mut t_558: Tstrata_types_Result_51e0da99;
let mut r_562: Tstrata_types_Result_51e0da99;
v_557 = __f0.clone();
t_558 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_557);
{ let __nm_s = t_558;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_559: Tstrata_types_Expr;
let mut t_560: Tstrata_types_Expr;
v_559 = __f0;
t_560 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C19(v_559)) };
r_562 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_560)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_561: Arc<String>;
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
let mut v_563: Tstrata_types_Expr;
let mut v_564: Tstrata_types_Expr;
let mut v_565: Tstrata_types_Expr;
let mut v_566: Tstrata_types_Expr;
v_563 = __f0.clone();
v_564 = __f1.clone();
v_565 = __f2.clone();
v_566 = __f3.clone();
r_647 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_o11(a0, a1, v_563, v_564, v_565, v_566);
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
let mut v_584: Tstrata_types_Expr;
let mut v_585: Tstrata_types_Expr;
let mut v_586: Tstrata_types_Expr;
v_584 = __f0.clone();
v_585 = __f1.clone();
v_586 = __f2.clone();
r_647 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_o12(a0, a1, v_584, v_585, v_586);
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
let mut v_600: Tstrata_types_ArithOp;
let mut v_601: Tstrata_types_Expr;
let mut v_602: Tstrata_types_Expr;
v_600 = __f0.clone();
v_601 = __f1.clone();
v_602 = __f2.clone();
r_647 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_o13(a0, a1, v_601, v_602, v_600);
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
let mut v_612: Tstrata_types_Expr;
let mut v_613: Tstrata_types_Expr;
v_612 = __f0.clone();
v_613 = __f1.clone();
r_647 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_o14(a0, a1, v_612, v_613);
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
let mut v_623: Tstrata_types_DurationUnit;
let mut v_624: Tstrata_types_Expr;
let mut t_625: Tstrata_types_Result_51e0da99;
let mut r_629: Tstrata_types_Result_51e0da99;
v_623 = __f0.clone();
v_624 = __f1.clone();
t_625 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_624);
{ let __nm_s = t_625;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_626: Tstrata_types_Expr;
let mut t_627: Tstrata_types_Expr;
v_626 = __f0;
t_627 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C24(v_623, v_626)) };
r_629 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_627)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_628: Arc<String>;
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
let mut v_630: Tstrata_types_Expr;
let mut v_631: Tstrata_types_Expr;
v_630 = __f0.clone();
v_631 = __f1.clone();
r_647 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_o15(a0, a1, v_630, v_631);
}
__nm_Tstrata_types_Expr::C26(__f0) => {
let mut v_641: Tstrata_types_Expr;
let mut t_642: Tstrata_types_Result_51e0da99;
let mut r_646: Tstrata_types_Result_51e0da99;
v_641 = __f0.clone();
t_642 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_641);
{ let __nm_s = t_642;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_643: Tstrata_types_Expr;
let mut t_644: Tstrata_types_Expr;
v_643 = __f0;
t_644 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C26(v_643)) };
r_646 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_644)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_645: Arc<String>;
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
r_647 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(a2)) };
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

pub fn k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_o0(mut a1: Tstd_Option_e247e6e2, mut v_2: Tstrata_types_Scope, mut v_3: Arc<String>, mut t_0: Tstd_Tuple2_8f02d251, mut a0: Tstrata_kernel_rewrite_Sub) -> Tstrata_types_Result_51e0da99 {
let mut r_16: Tstrata_types_Result_51e0da99;
let mut r_647: Tstrata_types_Result_51e0da99;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
let mut t_4: Tstrata_types_Expr;
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(v_2, v_3)) };
r_16 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_4)) };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
let mut v_5: Tstrata_types_ObjectTypeId;
let mut t_6: u8;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut t_9: u8;
let mut r_15: Tstrata_types_Result_51e0da99;
v_5 = __f0;
t_6 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_5, t_0.f_0);
t_7 = t_0.f_1.f_0;
t_8 = __nm_seq(&*{v_3.clone()}, &*{t_7});
t_9 = ((t_6) & (t_8));
if (t_9) != 0 {
let mut t_10: Tstrata_types_Result_51e0da99;
let mut r_13: Tstrata_types_Result_51e0da99;
t_10 = k_strata_kernel_rewrite_Sub_var_2c295283_u(a0, v_2, v_3);
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_11: Tstrata_types_Expr;
v_11 = __f0;
r_13 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(v_11)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_12: Arc<String>;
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
let mut t_14: Tstrata_types_Expr;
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
return r_647;
}

pub fn k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_o1(mut a1: Tstd_Option_e247e6e2, mut v_17: Tstrata_types_Scope, mut v_18: Arc<String>, mut v_19: Arc<String>, mut a0: Tstrata_kernel_rewrite_Sub, mut t_0: Tstd_Tuple2_8f02d251) -> Tstrata_types_Result_51e0da99 {
let mut r_461: Tstrata_types_Result_51e0da99;
let mut r_647: Tstrata_types_Result_51e0da99;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
let mut t_20: Tstrata_types_Expr;
t_20 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C2(v_17, v_18, v_19)) };
r_461 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_20)) };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
let mut v_21: Tstrata_types_ObjectTypeId;
v_21 = __f0;
r_461 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_o2(a0, v_21, t_0, v_18, v_19, v_17);
}
_ => {
__nm_trap();
}
}
}
r_647 = r_461;
return r_647;
}

pub fn k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_o10(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstd_Option_e247e6e2, mut v_534: Tstrata_types_Expr, mut v_535: Tstrata_types_Expr) -> Tstrata_types_Result_51e0da99 {
let mut t_536: Tstrata_types_Result_51e0da99;
let mut r_544: Tstrata_types_Result_51e0da99;
let mut r_647: Tstrata_types_Result_51e0da99;
t_536 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_534);
{ let __nm_s = t_536;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_537: Tstrata_types_Expr;
let mut t_538: Tstrata_types_Result_51e0da99;
let mut r_542: Tstrata_types_Result_51e0da99;
v_537 = __f0;
t_538 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_535);
{ let __nm_s = t_538;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_539: Tstrata_types_Expr;
let mut t_540: Tstrata_types_Expr;
v_539 = __f0;
t_540 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C16(v_537, v_539)) };
r_542 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_540)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_541: Arc<String>;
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
let mut v_543: Arc<String>;
v_543 = __f0;
r_544 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_543)) };
}
_ => {
__nm_trap();
}
}
}
r_647 = r_544;
return r_647;
}

pub fn k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_o11(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstd_Option_e247e6e2, mut v_563: Tstrata_types_Expr, mut v_564: Tstrata_types_Expr, mut v_565: Tstrata_types_Expr, mut v_566: Tstrata_types_Expr) -> Tstrata_types_Result_51e0da99 {
let mut t_567: Tstrata_types_Result_51e0da99;
let mut r_583: Tstrata_types_Result_51e0da99;
let mut r_647: Tstrata_types_Result_51e0da99;
t_567 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_563);
{ let __nm_s = t_567;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_568: Tstrata_types_Expr;
let mut t_569: Tstrata_types_Result_51e0da99;
let mut r_581: Tstrata_types_Result_51e0da99;
v_568 = __f0;
t_569 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_564);
{ let __nm_s = t_569;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_570: Tstrata_types_Expr;
let mut t_571: Tstrata_types_Result_51e0da99;
let mut r_579: Tstrata_types_Result_51e0da99;
v_570 = __f0;
t_571 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_565);
{ let __nm_s = t_571;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_572: Tstrata_types_Expr;
let mut t_573: Tstrata_types_Result_51e0da99;
let mut r_577: Tstrata_types_Result_51e0da99;
v_572 = __f0;
t_573 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_566);
{ let __nm_s = t_573;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_574: Tstrata_types_Expr;
let mut t_575: Tstrata_types_Expr;
v_574 = __f0;
t_575 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C20(v_568, v_570, v_572, v_574)) };
r_577 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_575)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_576: Arc<String>;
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
let mut v_578: Arc<String>;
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
let mut v_580: Arc<String>;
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
let mut v_582: Arc<String>;
v_582 = __f0;
r_583 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_582)) };
}
_ => {
__nm_trap();
}
}
}
r_647 = r_583;
return r_647;
}

pub fn k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_o12(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstd_Option_e247e6e2, mut v_584: Tstrata_types_Expr, mut v_585: Tstrata_types_Expr, mut v_586: Tstrata_types_Expr) -> Tstrata_types_Result_51e0da99 {
let mut t_587: Tstrata_types_Result_51e0da99;
let mut r_599: Tstrata_types_Result_51e0da99;
let mut r_647: Tstrata_types_Result_51e0da99;
t_587 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_584);
{ let __nm_s = t_587;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_588: Tstrata_types_Expr;
let mut t_589: Tstrata_types_Result_51e0da99;
let mut r_597: Tstrata_types_Result_51e0da99;
v_588 = __f0;
t_589 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_585);
{ let __nm_s = t_589;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_590: Tstrata_types_Expr;
let mut t_591: Tstrata_types_Result_51e0da99;
let mut r_595: Tstrata_types_Result_51e0da99;
v_590 = __f0;
t_591 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_586);
{ let __nm_s = t_591;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_592: Tstrata_types_Expr;
let mut t_593: Tstrata_types_Expr;
v_592 = __f0;
t_593 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C21(v_588, v_590, v_592)) };
r_595 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_593)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_594: Arc<String>;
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
let mut v_596: Arc<String>;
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
let mut v_598: Arc<String>;
v_598 = __f0;
r_599 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_598)) };
}
_ => {
__nm_trap();
}
}
}
r_647 = r_599;
return r_647;
}

pub fn k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_o13(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstd_Option_e247e6e2, mut v_601: Tstrata_types_Expr, mut v_602: Tstrata_types_Expr, mut v_600: Tstrata_types_ArithOp) -> Tstrata_types_Result_51e0da99 {
let mut t_603: Tstrata_types_Result_51e0da99;
let mut r_611: Tstrata_types_Result_51e0da99;
let mut r_647: Tstrata_types_Result_51e0da99;
t_603 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_601);
{ let __nm_s = t_603;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_604: Tstrata_types_Expr;
let mut t_605: Tstrata_types_Result_51e0da99;
let mut r_609: Tstrata_types_Result_51e0da99;
v_604 = __f0;
t_605 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_602);
{ let __nm_s = t_605;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_606: Tstrata_types_Expr;
let mut t_607: Tstrata_types_Expr;
v_606 = __f0;
t_607 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C22(v_600, v_604, v_606)) };
r_609 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_607)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_608: Arc<String>;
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
let mut v_610: Arc<String>;
v_610 = __f0;
r_611 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_610)) };
}
_ => {
__nm_trap();
}
}
}
r_647 = r_611;
return r_647;
}

pub fn k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_o14(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstd_Option_e247e6e2, mut v_612: Tstrata_types_Expr, mut v_613: Tstrata_types_Expr) -> Tstrata_types_Result_51e0da99 {
let mut t_614: Tstrata_types_Result_51e0da99;
let mut r_622: Tstrata_types_Result_51e0da99;
let mut r_647: Tstrata_types_Result_51e0da99;
t_614 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_612);
{ let __nm_s = t_614;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_615: Tstrata_types_Expr;
let mut t_616: Tstrata_types_Result_51e0da99;
let mut r_620: Tstrata_types_Result_51e0da99;
v_615 = __f0;
t_616 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_613);
{ let __nm_s = t_616;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_617: Tstrata_types_Expr;
let mut t_618: Tstrata_types_Expr;
v_617 = __f0;
t_618 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C23(v_615, v_617)) };
r_620 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_618)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_619: Arc<String>;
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
let mut v_621: Arc<String>;
v_621 = __f0;
r_622 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_621)) };
}
_ => {
__nm_trap();
}
}
}
r_647 = r_622;
return r_647;
}

pub fn k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_o15(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstd_Option_e247e6e2, mut v_630: Tstrata_types_Expr, mut v_631: Tstrata_types_Expr) -> Tstrata_types_Result_51e0da99 {
let mut t_632: Tstrata_types_Result_51e0da99;
let mut r_640: Tstrata_types_Result_51e0da99;
let mut r_647: Tstrata_types_Result_51e0da99;
t_632 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_630);
{ let __nm_s = t_632;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_633: Tstrata_types_Expr;
let mut t_634: Tstrata_types_Result_51e0da99;
let mut r_638: Tstrata_types_Result_51e0da99;
v_633 = __f0;
t_634 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_631);
{ let __nm_s = t_634;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_635: Tstrata_types_Expr;
let mut t_636: Tstrata_types_Expr;
v_635 = __f0;
t_636 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C25(v_633, v_635)) };
r_638 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_636)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_637: Arc<String>;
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
let mut v_639: Arc<String>;
v_639 = __f0;
r_640 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_639)) };
}
_ => {
__nm_trap();
}
}
}
r_647 = r_640;
return r_647;
}

pub fn k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_o2(mut a0: Tstrata_kernel_rewrite_Sub, mut v_21: Tstrata_types_ObjectTypeId, mut t_0: Tstd_Tuple2_8f02d251, mut v_18: Arc<String>, mut v_19: Arc<String>, mut v_17: Tstrata_types_Scope) -> Tstrata_types_Result_51e0da99 {
let mut r_114: u8;
let mut r_460: Tstrata_types_Result_51e0da99;
let mut r_461: Tstrata_types_Result_51e0da99;
{ let __nm_s = a0.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
r_114 = 1u8;
}
_ => {
r_114 = 0u8;
}
}
}
if (r_114) != 0 {
r_460 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_o3(v_21, t_0, v_18, a0, v_19, v_17);
} else {
r_460 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_o6(v_21, t_0, v_18, a0, v_19, v_17);
}
r_461 = r_460;
return r_461;
}

pub fn k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_o3(mut v_21: Tstrata_types_ObjectTypeId, mut t_0: Tstd_Tuple2_8f02d251, mut v_18: Arc<String>, mut a0: Tstrata_kernel_rewrite_Sub, mut v_19: Arc<String>, mut v_17: Tstrata_types_Scope) -> Tstrata_types_Result_51e0da99 {
let mut t_115: u8;
let mut t_116: Arc<String>;
let mut t_117: u8;
let mut t_118: u8;
let mut r_273: Arc<String>;
let mut t_274: Tstrata_types_FieldId;
let mut t_275: Tstd_Option_e247e6e2;
let mut r_277: u8;
let mut t_278: Arc<String>;
let mut t_279: u8;
let mut t_280: u8;
let mut r_435: Arc<String>;
let mut t_436: Tstrata_types_Expr;
let mut r_460: Tstrata_types_Result_51e0da99;
t_115 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_21.clone(), t_0.f_0.clone());
t_116 = t_0.f_1.f_0.clone();
t_117 = __nm_seq(&*{v_18.clone()}, &*{t_116});
t_118 = ((t_115) & (t_117));
if (t_118) != 0 {
r_273 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_o4(a0.clone());
} else {
r_273 = v_18.clone();
}
t_274 = Tstrata_types_FieldId { f_0: v_18 };
t_275 = k_strata_kernel_rewrite_reached_63eaa4d7_u(a0.f_1.clone(), v_21, t_274);
{ let __nm_s = t_275;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_277 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
let mut v_276: Tstrata_types_ObjectTypeId;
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
r_435 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_o5(a0);
} else {
r_435 = v_19;
}
t_436 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C2(v_17, r_273, r_435)) };
r_460 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_436)) };
return r_460;
}

pub fn k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_o4(mut a0: Tstrata_kernel_rewrite_Sub) -> Arc<String> {
let mut r_272: Tstrata_types_FieldId;
let mut r_273: Arc<String>;
{ let __nm_s = a0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
let mut r_121: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_121;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
let mut r_124: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_124;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
let mut r_131: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_131;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
let mut r_134: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_134;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
let mut r_137: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_137;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
let mut r_140: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_140;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
let mut r_142: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_142;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
let mut r_145: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_145;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
let mut r_147: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_147;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
let mut r_149: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_149;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
let mut r_151: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_151;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
let mut r_153: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_153;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
let mut r_155: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_155;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
let mut r_157: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_157;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
let mut r_159: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_159;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
let mut r_161: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_161;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
let mut r_163: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_163;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
let mut r_165: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_165;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
let mut r_167: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_167;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
let mut r_169: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_169;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
let mut r_171: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_171;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
let mut r_173: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_173;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
let mut r_176: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_176;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
let mut r_179: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_179;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
let mut r_181: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_181;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
let mut r_183: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_183;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
let mut r_185: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_185;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
let mut r_187: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_187;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
let mut r_189: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_189;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
let mut r_191: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_191;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
let mut r_193: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_193;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
let mut r_195: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_195;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
let mut r_198: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_198;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
let mut r_200: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_200;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
let mut r_203: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_203;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
let mut r_205: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_205;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
let mut r_208: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_208;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
let mut r_210: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_210;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
let mut r_213: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_213;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
let mut r_215: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_215;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
let mut r_218: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_218;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
let mut r_220: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_220;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
let mut r_222: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_222;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
let mut r_224: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_224;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
let mut r_226: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_226;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
let mut r_228: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_228;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
let mut r_230: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_230;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
let mut r_232: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_232;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
let mut r_234: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_234;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
let mut r_236: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_236;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
let mut r_239: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_239;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
let mut r_241: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_241;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
let mut r_243: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_243;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
let mut v_246: Tstrata_types_FieldId;
v_246 = __f2;
r_272 = v_246;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
let mut r_251: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_251;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
let mut r_258: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_258;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
let mut r_261: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_261;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
let mut r_263: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_263;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
let mut r_265: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_265;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
let mut r_267: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_267;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
let mut r_269: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_269;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
let mut r_271: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_272 = r_271;
}
_ => {
__nm_trap();
}
}
}
r_273 = r_272.f_0;
return r_273;
}

pub fn k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_o5(mut a0: Tstrata_kernel_rewrite_Sub) -> Arc<String> {
let mut r_434: Tstrata_types_FieldId;
let mut r_435: Arc<String>;
{ let __nm_s = a0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
let mut r_283: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_283;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
let mut r_286: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_286;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
let mut r_293: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_293;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
let mut r_296: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_296;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
let mut r_299: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_299;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
let mut r_302: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_302;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
let mut r_304: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_304;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
let mut r_307: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_307;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
let mut r_309: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_309;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
let mut r_311: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_311;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
let mut r_313: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_313;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
let mut r_315: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_315;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
let mut r_317: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_317;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
let mut r_319: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_319;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
let mut r_321: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_321;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
let mut r_323: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_323;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
let mut r_325: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_325;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
let mut r_327: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_327;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
let mut r_329: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_329;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
let mut r_331: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_331;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
let mut r_333: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_333;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
let mut r_335: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_335;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
let mut r_338: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_338;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
let mut r_341: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_341;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
let mut r_343: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_343;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
let mut r_345: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_345;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
let mut r_347: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_347;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
let mut r_349: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_349;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
let mut r_351: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_351;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
let mut r_353: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_353;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
let mut r_355: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_355;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
let mut r_357: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_357;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
let mut r_360: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_360;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
let mut r_362: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_362;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
let mut r_365: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_365;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
let mut r_367: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_367;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
let mut r_370: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_370;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
let mut r_372: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_372;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
let mut r_375: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_375;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
let mut r_377: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_377;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
let mut r_380: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_380;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
let mut r_382: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_382;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
let mut r_384: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_384;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
let mut r_386: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_386;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
let mut r_388: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_388;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
let mut r_390: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_390;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
let mut r_392: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_392;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
let mut r_394: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_394;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
let mut r_396: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_396;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
let mut r_398: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_398;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
let mut r_401: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_401;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
let mut r_403: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_403;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
let mut r_405: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_405;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
let mut v_408: Tstrata_types_FieldId;
v_408 = __f2;
r_434 = v_408;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
let mut r_413: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_413;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
let mut r_420: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_420;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
let mut r_423: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_423;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
let mut r_425: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_425;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
let mut r_427: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_427;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
let mut r_429: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_429;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
let mut r_431: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_431;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
let mut r_433: Tstrata_types_FieldId;
__nm_fail("strata.kernel.rewrite.Sub.expr", &*{Arc::new(String::from("not a rename"))});
r_434 = r_433;
}
_ => {
__nm_trap();
}
}
}
r_435 = r_434.f_0;
return r_435;
}

pub fn k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_o6(mut v_21: Tstrata_types_ObjectTypeId, mut t_0: Tstd_Tuple2_8f02d251, mut v_18: Arc<String>, mut a0: Tstrata_kernel_rewrite_Sub, mut v_19: Arc<String>, mut v_17: Tstrata_types_Scope) -> Tstrata_types_Result_51e0da99 {
let mut t_437: u8;
let mut t_438: Arc<String>;
let mut t_439: u8;
let mut t_440: u8;
let mut t_441: Tstrata_types_FieldId;
let mut t_442: Tstd_Option_e247e6e2;
let mut r_444: u8;
let mut t_445: Arc<String>;
let mut t_446: u8;
let mut t_447: u8;
let mut t_448: u8;
let mut r_459: Tstrata_types_Result_51e0da99;
let mut r_460: Tstrata_types_Result_51e0da99;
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
let mut v_443: Tstrata_types_ObjectTypeId;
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
let mut t_449: Arc<String>;
let mut t_450: Arc<String>;
let mut t_451: Arc<String>;
let mut t_452: Arc<String>;
let mut t_453: Arc<String>;
let mut t_454: Arc<String>;
let mut t_455: Arc<String>;
let mut t_456: Arc<String>;
let mut t_457: Arc<String>;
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
let mut t_458: Tstrata_types_Expr;
t_458 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C2(v_17, v_18, v_19)) };
r_459 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_458)) };
}
r_460 = r_459;
return r_460;
}

pub fn k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_o7(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstd_Option_e247e6e2, mut v_483: Tstrata_types_Expr, mut v_484: Tstrata_types_Expr, mut v_482: Tstrata_types_CmpOp) -> Tstrata_types_Result_51e0da99 {
let mut t_485: Tstrata_types_Result_51e0da99;
let mut r_493: Tstrata_types_Result_51e0da99;
let mut r_647: Tstrata_types_Result_51e0da99;
t_485 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_483);
{ let __nm_s = t_485;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_486: Tstrata_types_Expr;
let mut t_487: Tstrata_types_Result_51e0da99;
let mut r_491: Tstrata_types_Result_51e0da99;
v_486 = __f0;
t_487 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_484);
{ let __nm_s = t_487;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_488: Tstrata_types_Expr;
let mut t_489: Tstrata_types_Expr;
v_488 = __f0;
t_489 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(v_482, v_486, v_488)) };
r_491 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_489)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_490: Arc<String>;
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
let mut v_492: Arc<String>;
v_492 = __f0;
r_493 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_492)) };
}
_ => {
__nm_trap();
}
}
}
r_647 = r_493;
return r_647;
}

pub fn k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_o8(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstd_Option_e247e6e2, mut v_494: Tstrata_types_Expr, mut v_495: Tstrata_types_Expr) -> Tstrata_types_Result_51e0da99 {
let mut t_496: Tstrata_types_Result_51e0da99;
let mut r_504: Tstrata_types_Result_51e0da99;
let mut r_647: Tstrata_types_Result_51e0da99;
t_496 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_494);
{ let __nm_s = t_496;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_497: Tstrata_types_Expr;
let mut t_498: Tstrata_types_Result_51e0da99;
let mut r_502: Tstrata_types_Result_51e0da99;
v_497 = __f0;
t_498 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_495);
{ let __nm_s = t_498;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_499: Tstrata_types_Expr;
let mut t_500: Tstrata_types_Expr;
v_499 = __f0;
t_500 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C11(v_497, v_499)) };
r_502 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_500)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_501: Arc<String>;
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
let mut v_503: Arc<String>;
v_503 = __f0;
r_504 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_503)) };
}
_ => {
__nm_trap();
}
}
}
r_647 = r_504;
return r_647;
}

pub fn k_strata_kernel_rewrite_Sub_expr_c84ee34e_u_o9(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstd_Option_e247e6e2, mut v_523: Tstrata_types_Expr, mut v_524: Tstrata_types_Expr) -> Tstrata_types_Result_51e0da99 {
let mut t_525: Tstrata_types_Result_51e0da99;
let mut r_533: Tstrata_types_Result_51e0da99;
let mut r_647: Tstrata_types_Result_51e0da99;
t_525 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), v_523);
{ let __nm_s = t_525;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_526: Tstrata_types_Expr;
let mut t_527: Tstrata_types_Result_51e0da99;
let mut r_531: Tstrata_types_Result_51e0da99;
v_526 = __f0;
t_527 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_524);
{ let __nm_s = t_527;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_528: Tstrata_types_Expr;
let mut t_529: Tstrata_types_Expr;
v_528 = __f0;
t_529 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C15(v_526, v_528)) };
r_531 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_529)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_530: Arc<String>;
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
let mut v_532: Arc<String>;
v_532 = __f0;
r_533 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(v_532)) };
}
_ => {
__nm_trap();
}
}
}
r_647 = r_533;
return r_647;
}

pub fn k_strata_kernel_rewrite_Sub_exprs_e14eed72_u(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstd_Option_e247e6e2, mut a2: Arc<Vec<Tstrata_types_Expr>>) -> Tstrata_types_Result_0cdf51ad {
let mut t_0: Tstrata_types_Result_0cdf51ad;
let mut t_1: Tstrata_types_Result_0cdf51ad;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_strata_kernel_rewrite_Sub_exprs_e14eed72_u_kb95a1c6c();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a2.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.rewrite.Sub.exprs");
let mut t_2: Tstrata_types_Expr;
let mut r_13: Tstrata_types_Result_0cdf51ad;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a2[__nm_ix(t_3)].clone();
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0cdf51ad::C0(__f0) => {
let mut v_6: Arc<Vec<Tstrata_types_Expr>>;
let mut t_7: Tstrata_types_Result_51e0da99;
let mut r_11: Tstrata_types_Result_0cdf51ad;
v_6 = __f0;
t_7 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a1.clone(), t_2);
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_8: Tstrata_types_Expr;
let mut t_9: Arc<Vec<Tstrata_types_Expr>>;
v_8 = __f0;
t_9 = { let mut __t = v_6; let __v = v_8; __nm_push("strata.kernel.rewrite.Sub.exprs", &mut __t, __v); __t };
r_11 = Tstrata_types_Result_0cdf51ad { v: Arc::new(__nm_Tstrata_types_Result_0cdf51ad::C0(t_9)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_10: Arc<String>;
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
let mut v_12: Arc<String>;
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
let mut t_0: Arc<Vec<Tstrata_types_Expr>>;
t_0 = Arc::new(Vec::<Tstrata_types_Expr>::new());
return Tstrata_types_Result_0cdf51ad { v: Arc::new(__nm_Tstrata_types_Result_0cdf51ad::C0(t_0)) };
}

pub fn k_strata_kernel_rewrite_Sub_exprs_e14eed72_u_kb95a1c6c() -> Tstrata_types_Result_0cdf51ad { __nm_konst(14291034370855111384u64, "k_strata_kernel_rewrite_Sub_exprs_e14eed72_u_kb95a1c6c", k_strata_kernel_rewrite_Sub_exprs_e14eed72_u_kb95a1c6c__nm_init) }

pub fn k_strata_kernel_rewrite_Sub_keys_e509b134_u(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstd_Option_e247e6e2, mut a3: Tstd_Map_43abfc77) -> Tstrata_types_Result_335fe3b6 {
let mut t_0: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>;
let mut t_1: Tstrata_types_Result_335fe3b6;
let mut t_2: Tstrata_types_Result_335fe3b6;
let mut t_4: u64;
let mut t_5: u64;
t_0 = k_std_map_entries_72a575c4(a3);
t_1 = k_strata_kernel_rewrite_Sub_keys_e509b134_u_k254f5198();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.rewrite.Sub.keys");
let mut t_3: Tstd_Tuple2_a2ca5eaf;
let mut r_19: Tstrata_types_Result_335fe3b6;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_335fe3b6::C0(__f0) => {
let mut v_7: Tstd_Map_43abfc77;
let mut t_8: Tstrata_types_Result_fda84735;
let mut r_17: Tstrata_types_Result_335fe3b6;
v_7 = __f0;
t_8 = k_strata_kernel_rewrite_Sub_name_5656b156_u(a0.clone(), a1.clone(), t_3.f_0);
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_9: Tstrata_types_FieldId;
let mut t_10: Tstrata_types_Result_51e0da99;
let mut r_15: Tstrata_types_Result_335fe3b6;
v_9 = __f0;
t_10 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0.clone(), a2.clone(), t_3.f_1);
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_11: Tstrata_types_Expr;
let mut t_12: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_13: Tstd_Map_43abfc77;
v_11 = __f0;
t_12 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_13 = k_std_map_insert_51512a07_u(t_12, v_7, v_9, v_11);
r_15 = Tstrata_types_Result_335fe3b6 { v: Arc::new(__nm_Tstrata_types_Result_335fe3b6::C0(t_13)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_14: Arc<String>;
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
let mut v_16: Arc<String>;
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
let mut v_18: Arc<String>;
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
let mut t_0: Tstd_Map_43abfc77;
t_0 = k_std_map_empty_d25071cb();
return Tstrata_types_Result_335fe3b6 { v: Arc::new(__nm_Tstrata_types_Result_335fe3b6::C0(t_0)) };
}

pub fn k_strata_kernel_rewrite_Sub_keys_e509b134_u_k254f5198() -> Tstrata_types_Result_335fe3b6 { __nm_konst(15829633293263279306u64, "k_strata_kernel_rewrite_Sub_keys_e509b134_u_k254f5198", k_strata_kernel_rewrite_Sub_keys_e509b134_u_k254f5198__nm_init) }

pub fn k_strata_kernel_rewrite_Sub_name_5656b156_u(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_FieldId) -> Tstrata_types_Result_fda84735 {
let mut t_0: Tstd_Tuple2_8f02d251;
let mut t_1: u8;
let mut t_2: u8;
let mut t_3: u8;
let mut t_4: u8;
let mut t_5: u8;
let mut r_526: Tstrata_types_Result_fda84735;
t_0 = k_strata_kernel_rewrite_Sub_cell_e41aa3ff(a0.clone());
t_1 = k_strata_types_ObjectTypeId_eq_ee014195_u(a1.clone(), t_0.f_0);
t_2 = ((t_1) ^ (1u8));
t_3 = k_strata_types_FieldId_eq_929a38f5_u(a2.clone(), t_0.f_1);
t_4 = ((t_3) ^ (1u8));
t_5 = ((t_2) | (t_4));
if (t_5) != 0 {
r_526 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C0(a2)) };
} else {
let mut r_525: Tstrata_types_Result_fda84735;
{ let __nm_s = a0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
let mut v_451: Tstrata_types_FieldId;
v_451 = __f2;
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C0(v_451)) };
}
_ => {
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
t_8 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k7c7d6388();
t_9 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k1b033b45();
t_10 = k_strata_kernel_rewrite_Sub_name_5656b156_u_k011b1088();
t_11 = __nm_cat(a2.f_0, &*{t_10});
t_12 = __nm_cat(t_9, &*{t_11});
t_13 = __nm_cat(a1.f_0, &*{t_12});
t_14 = __nm_cat(t_8, &*{t_13});
r_525 = Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(t_14)) };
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
let mut t_0: Tstrata_types_Result_45087c4d;
let mut t_1: Tstrata_types_Result_45087c4d;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_strata_kernel_rewrite_Sub_names_354c63c7_u_kd3038d03();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a2.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.rewrite.Sub.names");
let mut t_2: Tstrata_types_FieldId;
let mut r_13: Tstrata_types_Result_45087c4d;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a2[__nm_ix(t_3)].clone();
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
let mut v_6: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_7: Tstrata_types_Result_fda84735;
let mut r_11: Tstrata_types_Result_45087c4d;
v_6 = __f0;
t_7 = k_strata_kernel_rewrite_Sub_name_5656b156_u(a0.clone(), a1.clone(), t_2);
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_8: Tstrata_types_FieldId;
let mut t_9: Arc<Vec<Tstrata_types_FieldId>>;
v_8 = __f0;
t_9 = { let mut __t = v_6; let __v = v_8; __nm_push("strata.kernel.rewrite.Sub.names", &mut __t, __v); __t };
r_11 = Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C0(t_9)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_10: Arc<String>;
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
let mut v_12: Arc<String>;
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
let mut t_0: Arc<Vec<Tstrata_types_FieldId>>;
t_0 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
return Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C0(t_0)) };
}

pub fn k_strata_kernel_rewrite_Sub_names_354c63c7_u_kd3038d03() -> Tstrata_types_Result_45087c4d { __nm_konst(11965833169367649257u64, "k_strata_kernel_rewrite_Sub_names_354c63c7_u_kd3038d03", k_strata_kernel_rewrite_Sub_names_354c63c7_u_kd3038d03__nm_init) }

pub fn k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstd_Option_e247e6e2, mut a2: Tstd_Option_28e54c83) -> Tstrata_types_Result_9f986ba3 {
let mut r_6: Tstrata_types_Result_9f986ba3;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_6 = k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u_k54cfbd76();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_0: Tstrata_types_Expr;
let mut t_1: Tstrata_types_Result_51e0da99;
let mut r_5: Tstrata_types_Result_9f986ba3;
v_0 = __f0;
t_1 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(a0, a1, v_0);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_2: Tstrata_types_Expr;
let mut t_3: Tstd_Option_28e54c83;
v_2 = __f0;
t_3 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(v_2)) };
r_5 = Tstrata_types_Result_9f986ba3 { v: Arc::new(__nm_Tstrata_types_Result_9f986ba3::C0(t_3)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_4: Arc<String>;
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
let mut t_0: Tstd_Option_28e54c83;
t_0 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
return Tstrata_types_Result_9f986ba3 { v: Arc::new(__nm_Tstrata_types_Result_9f986ba3::C0(t_0)) };
}

pub fn k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u_k54cfbd76() -> Tstrata_types_Result_9f986ba3 { __nm_konst(14749328580651022748u64, "k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u_k54cfbd76", k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u_k54cfbd76__nm_init) }

pub fn k_strata_kernel_rewrite_Sub_text_a353f413_u(mut a0: Tstrata_kernel_rewrite_Sub, mut a1: Tstrata_types_ObjectTypeId, mut a2: Arc<String>) -> Tstrata_types_Result_bf59562b {
let mut t_0: Tstrata_types_FieldId;
let mut t_1: Tstrata_types_Result_fda84735;
let mut r_4: Tstrata_types_Result_bf59562b;
t_0 = Tstrata_types_FieldId { f_0: a2 };
t_1 = k_strata_kernel_rewrite_Sub_name_5656b156_u(a0, a1, t_0);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_2: Tstrata_types_FieldId;
v_2 = __f0;
r_4 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_2.f_0)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_3: Arc<String>;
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
let mut r_161: Tstrata_types_Result_51e0da99;
{ let __nm_s = a0.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
let mut v_127: Tstrata_types_FieldId;
let mut t_128: Tstrata_types_Expr;
v_127 = __f2.clone();
t_128 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, v_127.f_0)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_128)) };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
let mut v_129: Tstrata_types_ObjectTypeId;
let mut v_131: Tstrata_types_FieldId;
let mut v_132: Tstrata_types_FieldId;
let mut t_133: Tstrata_types_FieldId;
let mut t_134: Tstrata_kernel_rewrite_Read;
let mut r_140: Tstrata_types_Result_51e0da99;
v_129 = __f0.clone();
v_131 = __f2.clone();
v_132 = __f3.clone();
t_133 = Tstrata_types_FieldId { f_0: a2.clone() };
t_134 = k_strata_kernel_rewrite_cell_sub_d8b381f3_u(a0.f_0, a0.f_1, v_129, t_133);
{ let __nm_s = t_134;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_rewrite_Read::C0(__f0) => {
let mut t_136: Tstrata_types_Expr;
t_136 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_140 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_136)) };
}
__nm_Tstrata_kernel_rewrite_Read::C1(__f0, __f1) => {
let mut t_139: Tstrata_types_Expr;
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
_ => {
let mut t_2: Tstrata_types_Expr;
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(a1, a2)) };
r_161 = Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C0(t_2)) };
}
}
}
return r_161;
}

pub fn k_strata_kernel_rewrite_automation_base_1bd62740_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_WorkflowId) -> Tstd_Option_e247e6e2 {
let mut r_26: Arc<Vec<Tstrata_types_ObjectTypeId>>;
let mut x_27: Arc<Vec<Tstrata_types_ObjectTypeId>>;
let mut t_28: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_29: Tstd_Set_ea0251ef;
let mut t_30: Big;
let mut t_31: Big;
let mut t_32: u8;
let mut r_39: Tstd_Option_e247e6e2;
{ let __nm_s = a0.f_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_26 = k_strata_kernel_rewrite_automation_base_1bd62740_u_ka2bc0178();
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
let mut v_0: Tstd_Map_a25d6b91;
let mut t_1: Arc<Vec<Tstd_Tuple2_54c62a41>>;
let mut t_2: Arc<Vec<Tstrata_types_ObjectTypeId>>;
let mut t_3: Arc<Vec<Tstrata_types_ObjectTypeId>>;
let mut t_5: u64;
let mut t_6: u64;
v_0 = __f0;
t_1 = k_std_map_entries_df1ad85a(v_0);
t_2 = k_strata_kernel_rewrite_automation_base_1bd62740_u_ka2bc0178();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.rewrite.automation_base");
let mut t_4: Tstd_Tuple2_54c62a41;
let mut t_8: Tstrata_types_WorkflowId;
let mut t_9: u8;
let mut r_25: Arc<Vec<Tstrata_types_ObjectTypeId>>;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = t_4.f_1.f_3.clone();
t_9 = k_strata_types_WorkflowId_eq_48098d37_u(t_8, a1.clone());
if (t_9) != 0 {
let mut t_10: Tstrata_types_TriggerEvent;
let mut r_22: Tstd_Option_e247e6e2;
let mut r_24: Arc<Vec<Tstrata_types_ObjectTypeId>>;
t_10 = t_4.f_1.f_1;
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TriggerEvent::C0(__f0) => {
let mut v_11: Tstrata_types_ObjectTypeId;
v_11 = __f0;
r_22 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_11)) };
}
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
let mut v_12: Tstrata_types_ObjectTypeId;
v_12 = __f0;
r_22 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_12)) };
}
__nm_Tstrata_types_TriggerEvent::C2(__f0) => {
let mut v_14: Tstrata_types_ObjectTypeId;
v_14 = __f0;
r_22 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_14)) };
}
_ => {
r_22 = k_strata_kernel_rewrite_automation_base_1bd62740_u_k98777bcf();
}
}
}
{ let __nm_s = r_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_24 = t_3;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
let mut v_23: Tstrata_types_ObjectTypeId;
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
let mut t_33: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_34: Tstd_Set_ea0251ef;
let mut t_35: Arc<Vec<Tstrata_types_ObjectTypeId>>;
let mut t_36: Big;
let mut t_37: Big;
let mut t_38: Tstrata_types_ObjectTypeId;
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

pub fn k_strata_kernel_rewrite_cell_sub_d8b381f3_u(mut a0: Tstrata_types_SchemaChange, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_FieldId) -> Tstrata_kernel_rewrite_Read {
let mut r_169: Tstrata_kernel_rewrite_Read;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
let mut v_125: Tstrata_types_ObjectTypeId;
let mut v_126: Tstrata_types_FieldId;
let mut v_127: Tstrata_types_FieldId;
let mut t_128: u8;
let mut t_129: u8;
let mut t_130: u8;
let mut r_133: Tstrata_kernel_rewrite_Read;
v_125 = __f0;
v_126 = __f1;
v_127 = __f2;
t_128 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_125.clone(), a2.clone());
t_129 = k_strata_types_FieldId_eq_929a38f5_u(v_126, a3.clone());
t_130 = ((t_128) & (t_129));
if (t_130) != 0 {
let mut t_131: Tstd_Tuple2_8f02d251;
t_131 = Tstd_Tuple2_8f02d251 { f_0: v_125, f_1: v_127 };
r_133 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_131)) };
} else {
let mut t_132: Tstd_Tuple2_8f02d251;
t_132 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_133 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_132)) };
}
r_169 = r_133;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
let mut v_134: Tstrata_types_ObjectTypeId;
let mut v_135: Tstrata_types_FieldId;
let mut v_136: Tstrata_types_FieldId;
let mut v_137: Tstrata_types_FieldId;
let mut t_138: u8;
let mut t_139: u8;
let mut t_140: u8;
let mut r_148: Tstrata_kernel_rewrite_Read;
v_134 = __f0;
v_135 = __f1;
v_136 = __f2;
v_137 = __f3;
t_138 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_134.clone(), a2.clone());
t_139 = k_strata_types_FieldId_eq_929a38f5_u(v_135, a3.clone());
t_140 = ((t_138) & (t_139));
if (t_140) != 0 {
let mut t_141: Tstd_Option_e247e6e2;
let mut r_146: Tstrata_kernel_rewrite_Read;
t_141 = k_strata_kernel_rewrite_reached_63eaa4d7_u(a1, v_134.clone(), v_136.clone());
{ let __nm_s = t_141;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
let mut t_142: Tstd_Tuple2_8f02d251;
t_142 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_146 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_142)) };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
let mut v_143: Tstrata_types_ObjectTypeId;
let mut t_144: Tstd_Tuple2_8f02d251;
let mut t_145: Tstd_Tuple2_8f02d251;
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
let mut t_147: Tstd_Tuple2_8f02d251;
t_147 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_148 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_147)) };
}
r_169 = r_148;
}
_ => {
let mut t_2: Tstd_Tuple2_8f02d251;
t_2 = Tstd_Tuple2_8f02d251 { f_0: a2, f_1: a3 };
r_169 = Tstrata_kernel_rewrite_Read { v: Arc::new(__nm_Tstrata_kernel_rewrite_Read::C0(t_2)) };
}
}
}
return r_169;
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

pub fn k_strata_kernel_rewrite_check_2872f9ec_u_o0(mut a1: Tstrata_types_TenantSchema, mut v_72: Tstrata_types_ObjectTypeId, mut v_73: Tstrata_types_FieldId, mut v_74: Tstrata_types_FieldId) -> Tstrata_types_Result_6525f067 {
let mut t_75: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_76: Tstd_Option_c840c1c2;
let mut r_102: Tstrata_types_Result_6525f067;
let mut r_213: Tstrata_types_Result_6525f067;
t_75 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_76 = k_std_map_get_72d7be2b_u(t_75, a1.f_1, v_72.clone());
{ let __nm_s = t_76;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
t_77 = k_strata_kernel_rewrite_check_2872f9ec_u_k3d4ea542();
t_78 = __nm_cat(t_77, &*{v_72.f_0});
r_102 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_78)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_79: Tstrata_types_ObjectTypeDef;
let mut t_80: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_81: u8;
let mut t_82: u8;
let mut r_101: Tstrata_types_Result_6525f067;
v_79 = __f0;
t_80 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_81 = k_std_map_has_e02d1ba1_u(t_80, v_79.f_2.clone(), v_73.clone());
t_82 = ((t_81) ^ (1u8));
if (t_82) != 0 {
let mut t_83: Arc<String>;
let mut t_84: Arc<String>;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
t_83 = k_strata_kernel_rewrite_check_2872f9ec_u_k665b1d6e();
t_84 = k_strata_kernel_rewrite_check_2872f9ec_u_kd74e66ca();
t_85 = __nm_cat(t_84, &*{v_73.f_0});
t_86 = __nm_cat(v_72.f_0, &*{t_85});
t_87 = __nm_cat(t_83, &*{t_86});
r_101 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_87)) };
} else {
let mut t_88: u8;
let mut t_89: u8;
let mut t_90: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_91: u8;
let mut t_92: u8;
let mut r_100: Tstrata_types_Result_6525f067;
t_88 = k_strata_types_FieldId_eq_929a38f5_u(v_73, v_74.clone());
t_89 = ((t_88) ^ (1u8));
t_90 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_91 = k_std_map_has_e02d1ba1_u(t_90, v_79.f_2, v_74.clone());
t_92 = ((t_89) & (t_91));
if (t_92) != 0 {
let mut t_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Arc<String>;
let mut t_98: Arc<String>;
let mut t_99: Arc<String>;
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
return r_213;
}

pub fn k_strata_kernel_rewrite_in_dependency_orde_5ddb6c6a_u(mut a0: Tstrata_kernel_dependencies_DependencyGraph, mut a1: Tstd_Tuple2_be592a6f) -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> {
'l_tail: loop {
__nm_tick("strata.kernel.rewrite.in_dependency_order/loop0");
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_38: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
t_0 = k_std_set_size_103f45ab(a1.f_0.clone());
t_1 = Big::S(0i64);
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
r_38 = a1.f_1;
} else {
let mut t_19: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>;
let mut t_20: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut x_21: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_22: Big;
let mut t_23: Big;
let mut t_24: u8;
let mut r_25: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut x_26: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_27: Tstd_Tuple2_be592a6f;
let mut t_28: Tstd_Tuple2_be592a6f;
let mut t_30: u64;
let mut t_31: u64;
let mut x_36: Tstd_Tuple2_be592a6f;
let mut t_37: Tstd_Tuple2_be592a6f;
let mut tcp_a0: Tstrata_kernel_dependencies_DependencyGraph;
let mut tcp_a1: Tstd_Tuple2_be592a6f;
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
let mut t_29: Tstrata_kernel_dependencies_DependentId;
let mut t_33: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_34: Tstd_Set_af8caed9;
let mut t_35: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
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
let mut t_4: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_6: Tstd_Option_4c40ffcd;
let mut r_18: u8;
t_4 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_6 = k_std_map_get_38f59e90_u(t_4, cp_5, a0.clone());
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4c40ffcd::C0 => {
r_18 = 1u8;
}
__nm_Tstd_Option_4c40ffcd::C1(__f0) => {
let mut v_7: Tstrata_kernel_dependencies_Reads;
let mut t_16: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>;
let mut t_17: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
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
let mut t_9: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_11: u8;
let mut t_12: u8;
let mut t_14: u8;
t_9 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_11 = k_std_set_has_e18df56a_u(t_9, cp_10, a0.clone());
t_12 = ((t_11) ^ (1u8));
t_14 = k_strata_kernel_dependencies_DependentId_e_fda2d344_u(a0, cp_13);
return ((t_12) | (t_14));
}

pub fn k_strata_kernel_rewrite_in_dependency_orde_d28657f9_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstd_Set_af8caed9) -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> {
let mut x_0: Tstrata_kernel_dependencies_DependencyGraph;
let mut t_1: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_2: Tstd_Tuple2_be592a6f;
x_0 = k_strata_kernel_dependencies_DependencyGra_2f45dfad(a0);
t_1 = k_strata_kernel_rewrite_in_dependency_orde_d28657f9_u_k0a2ef2a4();
t_2 = Tstd_Tuple2_be592a6f { f_0: a1, f_1: t_1 };
return k_strata_kernel_rewrite_in_dependency_orde_5ddb6c6a_u(x_0, t_2);
}

fn k_strata_kernel_rewrite_in_dependency_orde_d28657f9_u_k0a2ef2a4__nm_init() -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> {
return Arc::new(Vec::<Tstrata_kernel_dependencies_DependentId>::new());
}

pub fn k_strata_kernel_rewrite_in_dependency_orde_d28657f9_u_k0a2ef2a4() -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> { __nm_konst(6812022687527340234u64, "k_strata_kernel_rewrite_in_dependency_orde_d28657f9_u_k0a2ef2a4", k_strata_kernel_rewrite_in_dependency_orde_d28657f9_u_k0a2ef2a4__nm_init) }

pub fn k_strata_kernel_rewrite_reached_63eaa4d7_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_FieldId) -> Tstd_Option_e247e6e2 {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_1: Tstd_Option_c840c1c2;
let mut r_11: Tstd_Option_e247e6e2;
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_72d7be2b_u(t_0, a0.f_1, a1);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_11 = k_strata_kernel_rewrite_reached_63eaa4d7_u_kd5a7d9c9();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_2: Tstrata_types_ObjectTypeDef;
let mut t_3: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_4: Tstd_Option_0e9265c3;
let mut r_10: Tstd_Option_e247e6e2;
v_2 = __f0;
t_3 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_4 = k_std_map_get_57f6cd71_u(t_3, v_2.f_2, a2);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_10 = k_strata_kernel_rewrite_reached_63eaa4d7_u_kd5a7d9c9();
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_5: Tstrata_types_FieldDef;
let mut t_6: Tstd_Option_7c596d00;
let mut r_9: Tstd_Option_e247e6e2;
v_5 = __f0;
t_6 = k_strata_kernel_types_FieldType_ref_target_01044950(v_5.f_2);
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_9 = k_strata_kernel_rewrite_reached_63eaa4d7_u_kd5a7d9c9();
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_7: Tstd_Tuple3_80823475;
let mut r_8: Tstd_Option_e247e6e2;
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

fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k2f71c355__nm_init() -> Tstrata_types_Result_af4f4cf7 {
let mut t_0: Tstd_Option_e79a6ca2;
t_0 = Tstd_Option_e79a6ca2 { v: Arc::new(__nm_Tstd_Option_e79a6ca2::C0) };
return Tstrata_types_Result_af4f4cf7 { v: Arc::new(__nm_Tstrata_types_Result_af4f4cf7::C0(t_0)) };
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k2f71c355() -> Tstrata_types_Result_af4f4cf7 { __nm_konst(4998260921354552482u64, "k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k2f71c355", k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k2f71c355__nm_init) }

fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k30609140__nm_init() -> Tstrata_types_Result_b0cdcc13 {
let mut t_0: Tstd_Option_a1c65d1b;
t_0 = Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) };
return Tstrata_types_Result_b0cdcc13 { v: Arc::new(__nm_Tstrata_types_Result_b0cdcc13::C0(t_0)) };
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k30609140() -> Tstrata_types_Result_b0cdcc13 { __nm_konst(9253052505407091901u64, "k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k30609140", k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k30609140__nm_init) }

fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k3657b8c9__nm_init() -> Tstrata_types_Result_0debdeea {
let mut t_0: Arc<Vec<Tstrata_types_OrderKey>>;
t_0 = Arc::new(Vec::<Tstrata_types_OrderKey>::new());
return Tstrata_types_Result_0debdeea { v: Arc::new(__nm_Tstrata_types_Result_0debdeea::C0(t_0)) };
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k3657b8c9() -> Tstrata_types_Result_0debdeea { __nm_konst(10532137421782145591u64, "k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k3657b8c9", k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k3657b8c9__nm_init) }

fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k3dae9fa4__nm_init() -> Tstrata_types_Result_af9d5fe1 {
let mut t_0: Tstd_Option_e67dac91;
t_0 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
return Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_0)) };
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k3dae9fa4() -> Tstrata_types_Result_af9d5fe1 { __nm_konst(17936408682485869680u64, "k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k3dae9fa4", k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k3dae9fa4__nm_init) }

fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k47410ab7__nm_init() -> Tstd_Option_cd1e9084 {
return Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) };
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k47410ab7() -> Tstd_Option_cd1e9084 { __nm_konst(2824021566020030032u64, "k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k47410ab7", k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k47410ab7__nm_init) }

fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k4d43d329__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k4d43d329() -> Arc<String> { __nm_konst(6924208538687488891u64, "k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k4d43d329", k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k4d43d329__nm_init) }

fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k6138f8f7__nm_init() -> Tstrata_types_Result_68a988c6 {
let mut t_0: Arc<Vec<Tstrata_types_WorkflowTransition>>;
t_0 = Arc::new(Vec::<Tstrata_types_WorkflowTransition>::new());
return Tstrata_types_Result_68a988c6 { v: Arc::new(__nm_Tstrata_types_Result_68a988c6::C0(t_0)) };
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k6138f8f7() -> Tstrata_types_Result_68a988c6 { __nm_konst(204882719684672371u64, "k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k6138f8f7", k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k6138f8f7__nm_init) }

fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k78fc6665__nm_init() -> Tstrata_types_Result_358e0e88 {
let mut t_0: Tstd_Option_b7a94a80;
t_0 = Tstd_Option_b7a94a80 { v: Arc::new(__nm_Tstd_Option_b7a94a80::C0) };
return Tstrata_types_Result_358e0e88 { v: Arc::new(__nm_Tstrata_types_Result_358e0e88::C0(t_0)) };
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k78fc6665() -> Tstrata_types_Result_358e0e88 { __nm_konst(12492869261007971591u64, "k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k78fc6665", k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k78fc6665__nm_init) }

fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k81937e58__nm_init() -> Tstrata_types_Result_9fde56c7 {
let mut t_0: Tstd_Map_fbadeb07;
t_0 = k_std_map_empty_2f84ad61();
return Tstrata_types_Result_9fde56c7 { v: Arc::new(__nm_Tstrata_types_Result_9fde56c7::C0(t_0)) };
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k81937e58() -> Tstrata_types_Result_9fde56c7 { __nm_konst(13361336196936278235u64, "k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k81937e58", k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k81937e58__nm_init) }

fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k82a14ab3__nm_init() -> Tstd_Option_e247e6e2 {
return Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k82a14ab3() -> Tstd_Option_e247e6e2 { __nm_konst(14726935460584757603u64, "k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k82a14ab3", k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k82a14ab3__nm_init) }

fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_ka5cafa26__nm_init() -> Tstrata_types_Result_5a91c367 {
let mut t_0: Arc<Vec<Tstrata_types_AggregateDef>>;
t_0 = Arc::new(Vec::<Tstrata_types_AggregateDef>::new());
return Tstrata_types_Result_5a91c367 { v: Arc::new(__nm_Tstrata_types_Result_5a91c367::C0(t_0)) };
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_ka5cafa26() -> Tstrata_types_Result_5a91c367 { __nm_konst(2537137321775772355u64, "k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_ka5cafa26", k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_ka5cafa26__nm_init) }

fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_kaa813bdf__nm_init() -> Tstd_Option_ebc7eed1 {
return Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) };
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_kaa813bdf() -> Tstd_Option_ebc7eed1 { __nm_konst(17582403327379659848u64, "k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_kaa813bdf", k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_kaa813bdf__nm_init) }

fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_kd8c37ee5__nm_init() -> Tstrata_types_Result_af8d8444 {
let mut t_0: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
t_0 = Arc::new(Vec::<Tstrata_kernel_dependencies_DependentId>::new());
return Tstrata_types_Result_af8d8444 { v: Arc::new(__nm_Tstrata_types_Result_af8d8444::C0(t_0)) };
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_kd8c37ee5() -> Tstrata_types_Result_af8d8444 { __nm_konst(9538555802629131843u64, "k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_kd8c37ee5", k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_kd8c37ee5__nm_init) }

fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_kdfd7703e__nm_init() -> Tstd_Option_c9be13ba {
return Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C0) };
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_kdfd7703e() -> Tstd_Option_c9be13ba { __nm_konst(7406468288742571900u64, "k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_kdfd7703e", k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_kdfd7703e__nm_init) }

fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_kf3f09928__nm_init() -> Tstrata_types_Result_a483b3ec {
let mut t_0: Tstd_Option_477ee66a;
t_0 = Tstd_Option_477ee66a { v: Arc::new(__nm_Tstd_Option_477ee66a::C0) };
return Tstrata_types_Result_a483b3ec { v: Arc::new(__nm_Tstrata_types_Result_a483b3ec::C0(t_0)) };
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_kf3f09928() -> Tstrata_types_Result_a483b3ec { __nm_konst(3704812515211107454u64, "k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_kf3f09928", k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_kf3f09928__nm_init) }

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o1(mut a0: Tstrata_types_SchemaChange, mut a1: Tstrata_types_TenantSchema) -> Tstd_Tuple2_5af82ece {
let mut x_5: Tstrata_kernel_rewrite_Sub;
let mut t_6: Arc<Vec<Tstrata_types_ViewDef>>;
let mut t_7: Arc<Vec<Tstrata_types_QueryDef>>;
let mut t_8: Arc<Vec<Tstrata_types_WorkflowDef>>;
let mut t_9: Arc<Vec<Tstrata_types_PolicyDef>>;
let mut t_10: Arc<Vec<Tstrata_types_ObjectTypeDef>>;
let mut t_11: Tstd_Set_af8caed9;
let mut t_12: Tstd_Tuple2_4e5103a2;
let mut t_13: Tstrata_types_Result_bbbc54a1;
let mut t_14: Tstrata_types_Result_bbbc54a1;
let mut t_16: u64;
let mut t_17: u64;
let mut t_337: Tstrata_types_Result_bbbc54a1;
let mut t_339: u64;
let mut t_340: u64;
let mut t_375: Tstrata_types_Result_bbbc54a1;
let mut t_377: u64;
let mut t_378: u64;
let mut t_434: Tstrata_types_Result_bbbc54a1;
let mut t_436: u64;
let mut t_437: u64;
let mut t_558: Tstrata_types_Result_bbbc54a1;
let mut t_560: u64;
let mut t_561: u64;
let mut x_668: Tstrata_types_Result_bbbc54a1;
let mut r_720: Tstrata_types_Result_bbbc54a1;
let mut x_721: Tstrata_types_Result_bbbc54a1;
let mut r_881: Tstrata_types_Result_bbbc54a1;
let mut r_887: Tstd_Tuple2_5af82ece;
let mut r_890: Tstd_Tuple2_5af82ece;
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
let mut t_15: Tstrata_types_ObjectTypeDef;
let mut t_19: Arc<Vec<Tstrata_types_ConstraintDef>>;
let mut t_20: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_21: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_22: Tstrata_types_Result_bbbc54a1;
let mut t_24: u64;
let mut t_25: u64;
let mut t_66: Tstrata_types_Result_bbbc54a1;
let mut t_68: u64;
let mut t_69: u64;
let mut t_110: Tstrata_types_Result_bbbc54a1;
let mut t_112: u64;
let mut t_113: u64;
let mut x_151: Tstrata_types_Result_bbbc54a1;
let mut r_197: Tstrata_types_Result_bbbc54a1;
let mut r_336: Tstrata_types_Result_bbbc54a1;
if ((((t_16) >= (t_17)) as u8)) != 0 {
break 'l_L_18;
} else {
}
t_15 = t_10[__nm_ix(t_16)].clone();
t_19 = k_std_map_values_8ee93d36(t_15.f_3.clone());
t_20 = k_std_map_values_e3472a93(t_15.f_2.clone());
t_21 = k_std_map_values_e3472a93(t_15.f_2.clone());
t_22 = t_14;
t_24 = 0u64;
t_25 = (t_21.len() as u64);
'l_L_26: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
let mut t_23: Tstrata_types_FieldDef;
let mut r_65: Tstrata_types_Result_bbbc54a1;
if ((((t_24) >= (t_25)) as u8)) != 0 {
break 'l_L_26;
} else {
}
t_23 = t_21[__nm_ix(t_24)].clone();
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
let mut v_27: Tstd_Tuple2_4e5103a2;
v_27 = __f0;
r_65 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o2(t_23, v_27, t_15.clone(), x_5.clone());
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
let mut v_64: Arc<String>;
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
let mut t_67: Tstrata_types_FieldDef;
let mut r_109: Tstrata_types_Result_bbbc54a1;
if ((((t_68) >= (t_69)) as u8)) != 0 {
break 'l_L_70;
} else {
}
t_67 = t_20[__nm_ix(t_68)].clone();
{ let __nm_s = t_66;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
let mut v_71: Tstd_Tuple2_4e5103a2;
v_71 = __f0;
r_109 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o3(t_67, v_71, t_15.clone(), x_5.clone());
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
let mut v_108: Arc<String>;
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
let mut t_111: Tstrata_types_ConstraintDef;
let mut r_150: Tstrata_types_Result_bbbc54a1;
if ((((t_112) >= (t_113)) as u8)) != 0 {
break 'l_L_114;
} else {
}
t_111 = t_19[__nm_ix(t_112)].clone();
{ let __nm_s = t_110;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
let mut v_115: Tstd_Tuple2_4e5103a2;
v_115 = __f0;
r_150 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o4(t_15.clone(), x_5.clone(), t_111, v_115);
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
let mut v_149: Arc<String>;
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
{ let __nm_s = t_15.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c9be13ba::C0 => {
r_197 = x_151;
}
__nm_Tstd_Option_c9be13ba::C1(__f0) => {
let mut v_152: Tstd_Map_0cc11342;
v_152 = __f0.clone();
r_197 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o5(v_152, x_151, x_5.clone(), t_15.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_197;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
let mut v_198: Tstd_Tuple2_4e5103a2;
v_198 = __f0;
r_336 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o6(t_15, x_5.clone(), v_198);
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
let mut v_335: Arc<String>;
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
let mut t_338: Tstrata_types_PolicyDef;
let mut r_374: Tstrata_types_Result_bbbc54a1;
if ((((t_339) >= (t_340)) as u8)) != 0 {
break 'l_L_341;
} else {
}
t_338 = t_9[__nm_ix(t_339)].clone();
{ let __nm_s = t_337;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
let mut v_342: Tstd_Tuple2_4e5103a2;
v_342 = __f0;
r_374 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o10(t_338, x_5.clone(), v_342);
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
let mut v_373: Arc<String>;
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
let mut t_376: Tstrata_types_WorkflowDef;
let mut r_433: Tstrata_types_Result_bbbc54a1;
if ((((t_377) >= (t_378)) as u8)) != 0 {
break 'l_L_379;
} else {
}
t_376 = t_8[__nm_ix(t_377)].clone();
{ let __nm_s = t_375;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
let mut v_380: Tstd_Tuple2_4e5103a2;
v_380 = __f0;
r_433 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o11(x_5.clone(), t_376, v_380);
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
let mut v_432: Arc<String>;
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
let mut t_435: Tstrata_types_QueryDef;
let mut r_557: Tstrata_types_Result_bbbc54a1;
if ((((t_436) >= (t_437)) as u8)) != 0 {
break 'l_L_438;
} else {
}
t_435 = t_7[__nm_ix(t_436)].clone();
{ let __nm_s = t_434;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
let mut v_439: Tstd_Tuple2_4e5103a2;
v_439 = __f0;
r_557 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o12(t_435, x_5.clone(), v_439);
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
let mut v_556: Arc<String>;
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
let mut t_559: Tstrata_types_ViewDef;
let mut r_667: Tstrata_types_Result_bbbc54a1;
if ((((t_560) >= (t_561)) as u8)) != 0 {
break 'l_L_562;
} else {
}
t_559 = t_6[__nm_ix(t_560)].clone();
{ let __nm_s = t_558;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
let mut v_563: Tstd_Tuple2_4e5103a2;
v_563 = __f0;
r_667 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o15(t_559, a1.clone(), x_5.clone(), v_563);
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
let mut v_666: Arc<String>;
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
let mut v_669: Tstd_Map_a25d6b91;
v_669 = __f0.clone();
r_720 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o18(v_669, x_668, x_5.clone());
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
let mut v_722: Tstd_Map_2d8a65c3;
v_722 = __f0.clone();
r_881 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o19(v_722, x_721, a1.clone(), x_5);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_881;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
let mut v_882: Tstd_Tuple2_4e5103a2;
v_882 = __f0;
r_887 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o22(a1, v_882);
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
let mut v_885: Arc<String>;
let mut t_886: Tstrata_types_Result_af8d8444;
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
return r_890;
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o10(mut t_338: Tstrata_types_PolicyDef, mut x_5: Tstrata_kernel_rewrite_Sub, mut v_342: Tstd_Tuple2_4e5103a2) -> Tstrata_types_Result_bbbc54a1 {
let mut r_372: Tstrata_types_Result_bbbc54a1;
let mut r_374: Tstrata_types_Result_bbbc54a1;
{ let __nm_s = t_338.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
let mut v_343: Tstrata_types_ObjectTypeId;
let mut t_344: Tstd_Option_e247e6e2;
let mut t_345: Tstrata_types_Result_9f986ba3;
let mut r_370: Tstrata_types_Result_bbbc54a1;
v_343 = __f0;
t_344 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_343)) };
t_345 = k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u(x_5, t_344, t_338.f_4.clone());
{ let __nm_s = t_345;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_346: Tstd_Option_28e54c83;
let mut t_347: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>;
let mut t_348: u8;
let mut t_349: u8;
let mut r_363: Tstrata_types_Result_bbbc54a1;
v_346 = __f0;
t_347 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
t_348 = k_std_Option_eq_bcc6a724_u(t_347, v_346.clone(), t_338.f_4);
t_349 = ((t_348) ^ (1u8));
if (t_349) != 0 {
let mut x_350: Tstd_Map_c09b7cca;
let mut t_351: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>;
let mut t_352: Tstd_Option_827ff9e5;
let mut r_356: Tstd_Map_c09b7cca;
let mut t_357: Tstrata_types_TenantSchema;
let mut t_358: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_359: Tstrata_kernel_dependencies_DependentId;
let mut t_360: Tstd_Set_af8caed9;
let mut t_361: Tstd_Tuple2_4e5103a2;
x_350 = v_342.f_0.f_6.clone();
t_351 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { k_strata_types_PolicyId_cmp_5090e73e(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>) };
t_352 = k_std_map_get_6d22c7d4_u(t_351, x_350.clone(), t_338.f_0.clone());
{ let __nm_s = t_352;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_827ff9e5::C0 => {
r_356 = x_350;
}
__nm_Tstd_Option_827ff9e5::C1(__f0) => {
let mut v_353: Tstrata_types_PolicyDef;
let mut t_354: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>;
let mut t_355: Tstrata_types_PolicyDef;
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
let mut t_362: Tstd_Tuple2_4e5103a2;
t_362 = Tstd_Tuple2_4e5103a2 { f_0: v_342.f_0, f_1: v_342.f_1 };
r_363 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_362)) };
}
r_370 = r_363;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_364: Arc<String>;
let mut t_365: Tstrata_kernel_dependencies_DependentId;
let mut t_366: Arc<String>;
let mut t_367: Arc<String>;
let mut t_368: Arc<String>;
let mut t_369: Arc<String>;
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
_ => {
r_372 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(v_342)) };
}
}
}
r_374 = r_372;
return r_374;
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o11(mut x_5: Tstrata_kernel_rewrite_Sub, mut t_376: Tstrata_types_WorkflowDef, mut v_380: Tstd_Tuple2_4e5103a2) -> Tstrata_types_Result_bbbc54a1 {
let mut t_381: Tstrata_types_Result_fda84735;
let mut r_431: Tstrata_types_Result_bbbc54a1;
let mut r_433: Tstrata_types_Result_bbbc54a1;
t_381 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_5.clone(), t_376.f_1.clone(), t_376.f_2.clone());
{ let __nm_s = t_381;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_382: Tstrata_types_FieldId;
let mut t_383: Tstrata_types_Result_68a988c6;
let mut t_384: Tstrata_types_Result_68a988c6;
let mut t_386: u64;
let mut t_387: u64;
let mut r_424: Tstrata_types_Result_bbbc54a1;
v_382 = __f0;
t_383 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k6138f8f7();
t_384 = t_383;
t_386 = 0u64;
t_387 = (t_376.f_4.len() as u64);
'l_L_388: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
let mut t_385: Tstrata_types_WorkflowTransition;
let mut r_403: Tstrata_types_Result_68a988c6;
if ((((t_386) >= (t_387)) as u8)) != 0 {
break 'l_L_388;
} else {
}
t_385 = t_376.f_4[__nm_ix(t_386)].clone();
{ let __nm_s = t_384;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_68a988c6::C0(__f0) => {
let mut v_389: Arc<Vec<Tstrata_types_WorkflowTransition>>;
let mut t_390: Tstd_Option_e247e6e2;
let mut t_391: Tstrata_types_Result_9f986ba3;
let mut r_401: Tstrata_types_Result_68a988c6;
v_389 = __f0;
t_390 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_376.f_1.clone())) };
t_391 = k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u(x_5.clone(), t_390, t_385.f_3);
{ let __nm_s = t_391;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_392: Tstd_Option_28e54c83;
let mut t_393: Tstd_Option_e247e6e2;
let mut t_394: Tstrata_types_Result_335fe3b6;
let mut r_399: Tstrata_types_Result_68a988c6;
v_392 = __f0;
t_393 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_376.f_1.clone())) };
t_394 = k_strata_kernel_rewrite_Sub_keys_e509b134_u(x_5.clone(), t_376.f_1.clone(), t_393, t_385.f_4);
{ let __nm_s = t_394;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_335fe3b6::C0(__f0) => {
let mut v_395: Tstd_Map_43abfc77;
let mut t_396: Tstrata_types_WorkflowTransition;
let mut t_397: Arc<Vec<Tstrata_types_WorkflowTransition>>;
v_395 = __f0;
t_396 = Tstrata_types_WorkflowTransition { f_0: t_385.f_0, f_1: t_385.f_1, f_2: t_385.f_2, f_3: v_392, f_4: v_395 };
t_397 = { let mut __t = v_389; let __v = t_396; __nm_push("strata.kernel.rewrite.rewrite_schema", &mut __t, __v); __t };
r_399 = Tstrata_types_Result_68a988c6 { v: Arc::new(__nm_Tstrata_types_Result_68a988c6::C0(t_397)) };
}
__nm_Tstrata_types_Result_335fe3b6::C1(__f0) => {
let mut v_398: Arc<String>;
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
let mut v_400: Arc<String>;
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
let mut v_402: Arc<String>;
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
let mut v_404: Arc<Vec<Tstrata_types_WorkflowTransition>>;
let mut x_405: Tstrata_types_WorkflowDef;
let mut t_406: u8;
let mut t_407: u8;
let mut r_417: Tstrata_types_Result_bbbc54a1;
v_404 = __f0;
x_405 = Tstrata_types_WorkflowDef { f_0: t_376.f_0.clone(), f_1: t_376.f_1.clone(), f_2: v_382, f_3: t_376.f_3.clone(), f_4: v_404 };
t_406 = k_strata_types_WorkflowDef_eq_55e65b68_u(x_405.clone(), t_376.clone());
t_407 = ((t_406) ^ (1u8));
if (t_407) != 0 {
let mut t_408: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>;
let mut t_409: Tstd_Map_c971934e;
let mut t_410: Tstd_Map_c971934e;
let mut t_411: Tstrata_types_TenantSchema;
let mut t_412: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_413: Tstrata_kernel_dependencies_DependentId;
let mut t_414: Tstd_Set_af8caed9;
let mut t_415: Tstd_Tuple2_4e5103a2;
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
let mut t_416: Tstd_Tuple2_4e5103a2;
t_416 = Tstd_Tuple2_4e5103a2 { f_0: v_380.f_0, f_1: v_380.f_1 };
r_417 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_416)) };
}
r_424 = r_417;
}
__nm_Tstrata_types_Result_68a988c6::C1(__f0) => {
let mut v_418: Arc<String>;
let mut t_419: Tstrata_kernel_dependencies_DependentId;
let mut t_420: Arc<String>;
let mut t_421: Arc<String>;
let mut t_422: Arc<String>;
let mut t_423: Arc<String>;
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
let mut v_425: Arc<String>;
let mut t_426: Tstrata_kernel_dependencies_DependentId;
let mut t_427: Arc<String>;
let mut t_428: Arc<String>;
let mut t_429: Arc<String>;
let mut t_430: Arc<String>;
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
return r_433;
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o12(mut t_435: Tstrata_types_QueryDef, mut x_5: Tstrata_kernel_rewrite_Sub, mut v_439: Tstd_Tuple2_4e5103a2) -> Tstrata_types_Result_bbbc54a1 {
let mut t_440: Tstd_Option_e247e6e2;
let mut t_441: Tstrata_types_Result_9f986ba3;
let mut r_555: Tstrata_types_Result_bbbc54a1;
let mut r_557: Tstrata_types_Result_bbbc54a1;
t_440 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_435.f_1.clone())) };
t_441 = k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u(x_5.clone(), t_440, t_435.f_2.clone());
{ let __nm_s = t_441;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_442: Tstd_Option_28e54c83;
v_442 = __f0;
r_555 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o13(t_435, x_5, v_442, v_439);
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_549: Arc<String>;
let mut t_550: Tstrata_kernel_dependencies_DependentId;
let mut t_551: Arc<String>;
let mut t_552: Arc<String>;
let mut t_553: Arc<String>;
let mut t_554: Arc<String>;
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
return r_557;
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o13(mut t_435: Tstrata_types_QueryDef, mut x_5: Tstrata_kernel_rewrite_Sub, mut v_442: Tstd_Option_28e54c83, mut v_439: Tstd_Tuple2_4e5103a2) -> Tstrata_types_Result_bbbc54a1 {
let mut t_443: Tstrata_types_Result_0debdeea;
let mut t_444: Tstrata_types_Result_0debdeea;
let mut t_446: u64;
let mut t_447: u64;
let mut r_548: Tstrata_types_Result_bbbc54a1;
let mut r_555: Tstrata_types_Result_bbbc54a1;
t_443 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k3657b8c9();
t_444 = t_443;
t_446 = 0u64;
t_447 = (t_435.f_4.len() as u64);
'l_L_448: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
let mut t_445: Tstrata_types_OrderKey;
let mut r_457: Tstrata_types_Result_0debdeea;
if ((((t_446) >= (t_447)) as u8)) != 0 {
break 'l_L_448;
} else {
}
t_445 = t_435.f_4[__nm_ix(t_446)].clone();
{ let __nm_s = t_444;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0debdeea::C0(__f0) => {
let mut v_449: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_450: Tstrata_types_Result_bf59562b;
let mut r_455: Tstrata_types_Result_0debdeea;
v_449 = __f0;
t_450 = k_strata_kernel_rewrite_Sub_text_a353f413_u(x_5.clone(), t_435.f_1.clone(), t_445.f_0);
{ let __nm_s = t_450;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_451: Arc<String>;
let mut t_452: Tstrata_types_OrderKey;
let mut t_453: Arc<Vec<Tstrata_types_OrderKey>>;
v_451 = __f0;
t_452 = Tstrata_types_OrderKey { f_0: v_451, f_1: t_445.f_1 };
t_453 = { let mut __t = v_449; let __v = t_452; __nm_push("strata.kernel.rewrite.rewrite_schema", &mut __t, __v); __t };
r_455 = Tstrata_types_Result_0debdeea { v: Arc::new(__nm_Tstrata_types_Result_0debdeea::C0(t_453)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_454: Arc<String>;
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
let mut v_456: Arc<String>;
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
let mut v_458: Arc<Vec<Tstrata_types_OrderKey>>;
v_458 = __f0;
r_548 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o14(t_435, x_5, v_442, v_458, v_439);
}
__nm_Tstrata_types_Result_0debdeea::C1(__f0) => {
let mut v_542: Arc<String>;
let mut t_543: Tstrata_kernel_dependencies_DependentId;
let mut t_544: Arc<String>;
let mut t_545: Arc<String>;
let mut t_546: Arc<String>;
let mut t_547: Arc<String>;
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
return r_555;
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o14(mut t_435: Tstrata_types_QueryDef, mut x_5: Tstrata_kernel_rewrite_Sub, mut v_442: Tstd_Option_28e54c83, mut v_458: Arc<Vec<Tstrata_types_OrderKey>>, mut v_439: Tstd_Tuple2_4e5103a2) -> Tstrata_types_Result_bbbc54a1 {
let mut r_505: Tstrata_types_Result_358e0e88;
let mut r_541: Tstrata_types_Result_bbbc54a1;
let mut r_548: Tstrata_types_Result_bbbc54a1;
{ let __nm_s = t_435.f_6.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b7a94a80::C0 => {
r_505 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k78fc6665();
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
let mut v_459: Arc<Vec<Tstrata_types_AggregateDef>>;
let mut t_460: Tstrata_types_Result_5a91c367;
let mut t_461: Tstrata_types_Result_5a91c367;
let mut t_463: u64;
let mut t_464: u64;
let mut r_504: Tstrata_types_Result_358e0e88;
v_459 = __f0.clone();
t_460 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_ka5cafa26();
t_461 = t_460;
t_463 = 0u64;
t_464 = (v_459.len() as u64);
'l_L_465: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
let mut t_462: Tstrata_types_AggregateDef;
let mut r_500: Tstrata_types_Result_5a91c367;
if ((((t_463) >= (t_464)) as u8)) != 0 {
break 'l_L_465;
} else {
}
t_462 = v_459[__nm_ix(t_463)].clone();
{ let __nm_s = t_461;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5a91c367::C0(__f0) => {
let mut v_466: Arc<Vec<Tstrata_types_AggregateDef>>;
let mut r_473: Tstrata_types_Result_af9d5fe1;
let mut r_498: Tstrata_types_Result_5a91c367;
v_466 = __f0;
{ let __nm_s = t_462.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_473 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k3dae9fa4();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_467: Tstrata_types_FieldId;
let mut t_468: Tstrata_types_Result_fda84735;
let mut r_472: Tstrata_types_Result_af9d5fe1;
v_467 = __f0;
t_468 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_5.clone(), t_435.f_1.clone(), v_467);
{ let __nm_s = t_468;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_469: Tstrata_types_FieldId;
let mut t_470: Tstd_Option_e67dac91;
v_469 = __f0;
t_470 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_469)) };
r_472 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_470)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_471: Arc<String>;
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
let mut v_474: Tstd_Option_e67dac91;
let mut r_481: Tstrata_types_Result_af9d5fe1;
let mut r_496: Tstrata_types_Result_5a91c367;
v_474 = __f0;
{ let __nm_s = t_462.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_481 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k3dae9fa4();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_475: Tstrata_types_FieldId;
let mut t_476: Tstrata_types_Result_fda84735;
let mut r_480: Tstrata_types_Result_af9d5fe1;
v_475 = __f0;
t_476 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_5.clone(), t_435.f_1.clone(), v_475);
{ let __nm_s = t_476;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_477: Tstrata_types_FieldId;
let mut t_478: Tstd_Option_e67dac91;
v_477 = __f0;
t_478 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_477)) };
r_480 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_478)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_479: Arc<String>;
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
let mut v_482: Tstd_Option_e67dac91;
let mut r_489: Tstrata_types_Result_af9d5fe1;
let mut r_494: Tstrata_types_Result_5a91c367;
v_482 = __f0;
{ let __nm_s = t_462.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_489 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k3dae9fa4();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_483: Tstrata_types_FieldId;
let mut t_484: Tstrata_types_Result_fda84735;
let mut r_488: Tstrata_types_Result_af9d5fe1;
v_483 = __f0;
t_484 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_5.clone(), t_435.f_1.clone(), v_483);
{ let __nm_s = t_484;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_485: Tstrata_types_FieldId;
let mut t_486: Tstd_Option_e67dac91;
v_485 = __f0;
t_486 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_485)) };
r_488 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_486)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_487: Arc<String>;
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
let mut v_490: Tstd_Option_e67dac91;
let mut t_491: Tstrata_types_AggregateDef;
let mut t_492: Arc<Vec<Tstrata_types_AggregateDef>>;
v_490 = __f0;
t_491 = Tstrata_types_AggregateDef { f_0: t_462.f_0, f_1: t_462.f_1, f_2: v_474, f_3: v_482, f_4: v_490, f_5: t_462.f_5, f_6: t_462.f_6, f_7: t_462.f_7, f_8: t_462.f_8, f_9: t_462.f_9 };
t_492 = { let mut __t = v_466; let __v = t_491; __nm_push("strata.kernel.rewrite.rewrite_schema", &mut __t, __v); __t };
r_494 = Tstrata_types_Result_5a91c367 { v: Arc::new(__nm_Tstrata_types_Result_5a91c367::C0(t_492)) };
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_493: Arc<String>;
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
let mut v_495: Arc<String>;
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
let mut v_497: Arc<String>;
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
let mut v_499: Arc<String>;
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
let mut v_501: Arc<Vec<Tstrata_types_AggregateDef>>;
let mut t_502: Tstd_Option_b7a94a80;
v_501 = __f0;
t_502 = Tstd_Option_b7a94a80 { v: Arc::new(__nm_Tstd_Option_b7a94a80::C1(v_501)) };
r_504 = Tstrata_types_Result_358e0e88 { v: Arc::new(__nm_Tstrata_types_Result_358e0e88::C0(t_502)) };
}
__nm_Tstrata_types_Result_5a91c367::C1(__f0) => {
let mut v_503: Arc<String>;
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
let mut v_506: Tstd_Option_b7a94a80;
let mut r_513: Tstrata_types_Result_b0cdcc13;
let mut r_534: Tstrata_types_Result_bbbc54a1;
v_506 = __f0;
{ let __nm_s = t_435.f_7.clone();
match &*__nm_s.v {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_513 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k30609140();
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
let mut v_507: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_508: Tstrata_types_Result_45087c4d;
let mut r_512: Tstrata_types_Result_b0cdcc13;
v_507 = __f0.clone();
t_508 = k_strata_kernel_rewrite_Sub_names_354c63c7_u(x_5, t_435.f_1.clone(), v_507);
{ let __nm_s = t_508;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
let mut v_509: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_510: Tstd_Option_a1c65d1b;
v_509 = __f0;
t_510 = Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C1(v_509)) };
r_512 = Tstrata_types_Result_b0cdcc13 { v: Arc::new(__nm_Tstrata_types_Result_b0cdcc13::C0(t_510)) };
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
let mut v_511: Arc<String>;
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
let mut v_514: Tstd_Option_a1c65d1b;
let mut x_515: Tstrata_types_QueryDef;
let mut t_516: u8;
let mut t_517: u8;
let mut r_527: Tstrata_types_Result_bbbc54a1;
v_514 = __f0;
x_515 = Tstrata_types_QueryDef { f_0: t_435.f_0.clone(), f_1: t_435.f_1.clone(), f_2: v_442, f_3: t_435.f_3.clone(), f_4: v_458, f_5: t_435.f_5.clone(), f_6: v_506, f_7: v_514, f_8: t_435.f_8.clone() };
t_516 = k_strata_types_QueryDef_eq_7e1e37d1_u(x_515.clone(), t_435.clone());
t_517 = ((t_516) ^ (1u8));
if (t_517) != 0 {
let mut t_518: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut t_519: Tstd_Map_83000ed9;
let mut t_520: Tstd_Map_83000ed9;
let mut t_521: Tstrata_types_TenantSchema;
let mut t_522: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_523: Tstrata_kernel_dependencies_DependentId;
let mut t_524: Tstd_Set_af8caed9;
let mut t_525: Tstd_Tuple2_4e5103a2;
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
let mut t_526: Tstd_Tuple2_4e5103a2;
t_526 = Tstd_Tuple2_4e5103a2 { f_0: v_439.f_0, f_1: v_439.f_1 };
r_527 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_526)) };
}
r_534 = r_527;
}
__nm_Tstrata_types_Result_b0cdcc13::C1(__f0) => {
let mut v_528: Arc<String>;
let mut t_529: Tstrata_kernel_dependencies_DependentId;
let mut t_530: Arc<String>;
let mut t_531: Arc<String>;
let mut t_532: Arc<String>;
let mut t_533: Arc<String>;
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
let mut v_535: Arc<String>;
let mut t_536: Tstrata_kernel_dependencies_DependentId;
let mut t_537: Arc<String>;
let mut t_538: Arc<String>;
let mut t_539: Arc<String>;
let mut t_540: Arc<String>;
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
return r_548;
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o15(mut t_559: Tstrata_types_ViewDef, mut a1: Tstrata_types_TenantSchema, mut x_5: Tstrata_kernel_rewrite_Sub, mut v_563: Tstd_Tuple2_4e5103a2) -> Tstrata_types_Result_bbbc54a1 {
let mut t_564: Arc<Vec<Tstd_Tuple2_12d38a66>>;
let mut t_565: Tstrata_types_Result_9fde56c7;
let mut t_566: Tstrata_types_Result_9fde56c7;
let mut t_568: u64;
let mut t_569: u64;
let mut r_645: Tstrata_types_Result_cc5ebdc6;
let mut r_665: Tstrata_types_Result_bbbc54a1;
let mut r_667: Tstrata_types_Result_bbbc54a1;
t_564 = k_std_map_entries_c42aab45(t_559.f_3.clone());
t_565 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k81937e58();
t_566 = t_565;
t_568 = 0u64;
t_569 = (t_564.len() as u64);
'l_L_570: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
let mut t_567: Tstd_Tuple2_12d38a66;
let mut r_641: Tstrata_types_Result_9fde56c7;
if ((((t_568) >= (t_569)) as u8)) != 0 {
break 'l_L_570;
} else {
}
t_567 = t_564[__nm_ix(t_568)].clone();
{ let __nm_s = t_566;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9fde56c7::C0(__f0) => {
let mut v_571: Tstd_Map_fbadeb07;
v_571 = __f0;
r_641 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o16(t_567, a1.clone(), x_5.clone(), t_559.clone(), v_571);
}
__nm_Tstrata_types_Result_9fde56c7::C1(__f0) => {
let mut v_640: Arc<String>;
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
let mut v_642: Tstd_Map_fbadeb07;
let mut t_643: Tstrata_types_ViewDef;
v_642 = __f0;
t_643 = Tstrata_types_ViewDef { f_0: t_559.f_0.clone(), f_1: t_559.f_1.clone(), f_2: t_559.f_2.clone(), f_3: v_642 };
r_645 = Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C0(t_643)) };
}
__nm_Tstrata_types_Result_9fde56c7::C1(__f0) => {
let mut v_644: Arc<String>;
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
let mut v_646: Tstrata_types_ViewDef;
v_646 = __f0;
r_665 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o17(v_646, t_559, v_563);
}
__nm_Tstrata_types_Result_cc5ebdc6::C1(__f0) => {
let mut v_659: Arc<String>;
let mut t_660: Tstrata_kernel_dependencies_DependentId;
let mut t_661: Arc<String>;
let mut t_662: Arc<String>;
let mut t_663: Arc<String>;
let mut t_664: Arc<String>;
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
return r_667;
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o16(mut t_567: Tstd_Tuple2_12d38a66, mut a1: Tstrata_types_TenantSchema, mut x_5: Tstrata_kernel_rewrite_Sub, mut t_559: Tstrata_types_ViewDef, mut v_571: Tstd_Map_fbadeb07) -> Tstrata_types_Result_9fde56c7 {
let mut t_572: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut t_573: Tstrata_types_QueryId;
let mut t_574: Tstd_Option_deb6976a;
let mut r_593: Tstrata_types_Result_ef75d7ff;
let mut r_634: Tstrata_types_Result_ef75d7ff;
let mut r_639: Tstrata_types_Result_9fde56c7;
let mut r_641: Tstrata_types_Result_9fde56c7;
t_572 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_573 = t_567.f_1.f_0.clone();
t_574 = k_std_map_get_44a7418e_u(t_572, a1.f_8.clone(), t_573);
{ let __nm_s = t_574;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_593 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C0(t_567.f_1)) };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
let mut v_575: Tstrata_types_QueryDef;
let mut t_576: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_577: Tstrata_types_Result_45087c4d;
let mut r_592: Tstrata_types_Result_ef75d7ff;
v_575 = __f0;
t_576 = t_567.f_1.f_2.clone();
t_577 = k_strata_kernel_rewrite_Sub_names_354c63c7_u(x_5.clone(), v_575.f_1.clone(), t_576);
{ let __nm_s = t_577;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
let mut v_578: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_579: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_580: Tstrata_types_Result_45087c4d;
let mut r_590: Tstrata_types_Result_ef75d7ff;
v_578 = __f0;
t_579 = t_567.f_1.f_3.clone();
t_580 = k_strata_kernel_rewrite_Sub_names_354c63c7_u(x_5.clone(), v_575.f_1, t_579);
{ let __nm_s = t_580;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
let mut v_581: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_582: Tstrata_types_QueryId;
let mut t_583: Tstd_Map_be31dcb4;
let mut t_584: u8;
let mut t_585: Tstd_Option_b8b0810d;
let mut t_586: Tstd_Option_cc8dbedf;
let mut t_587: Tstd_Option_6e9b9f74;
let mut t_588: Tstrata_types_ViewSection;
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
let mut v_589: Arc<String>;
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
let mut v_591: Arc<String>;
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
let mut v_594: Tstrata_types_ViewSection;
let mut t_595: Arc<Vec<Tstd_Tuple2_ee79482c>>;
let mut t_596: Tstrata_types_Result_ac914ddd;
let mut t_597: Tstrata_types_Result_ac914ddd;
let mut t_599: u64;
let mut t_600: u64;
let mut r_632: Tstrata_types_Result_ef75d7ff;
v_594 = __f0;
t_595 = k_std_map_entries_1d1ceaac(v_594.f_1.clone());
t_596 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C0(v_594.f_1)) };
t_597 = t_596;
t_599 = 0u64;
t_600 = (t_595.len() as u64);
'l_L_601: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
let mut t_598: Tstd_Tuple2_ee79482c;
let mut r_628: Tstrata_types_Result_ac914ddd;
if ((((t_599) >= (t_600)) as u8)) != 0 {
break 'l_L_601;
} else {
}
t_598 = t_595[__nm_ix(t_599)].clone();
{ let __nm_s = t_597;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ac914ddd::C0(__f0) => {
let mut v_602: Tstd_Map_be31dcb4;
let mut r_626: Tstrata_types_Result_ac914ddd;
v_602 = __f0;
{ let __nm_s = t_598.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
let mut v_606: Arc<String>;
let mut v_607: Arc<String>;
let mut t_608: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_609: Tstd_Option_52fe7aae;
let mut r_615: Tstd_Option_e247e6e2;
let mut r_624: Tstrata_types_Result_ac914ddd;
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
let mut v_610: Tstrata_types_ViewSection;
let mut t_611: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut t_612: Tstd_Option_deb6976a;
let mut r_614: Tstd_Option_e247e6e2;
v_610 = __f0;
t_611 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_612 = k_std_map_get_44a7418e_u(t_611, a1.f_8.clone(), v_610.f_0);
{ let __nm_s = t_612;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_614 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k82a14ab3();
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
let mut v_613: Tstrata_types_QueryDef;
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
let mut v_616: Tstrata_types_ObjectTypeId;
let mut t_617: Tstrata_types_Result_bf59562b;
let mut r_623: Tstrata_types_Result_ac914ddd;
v_616 = __f0;
t_617 = k_strata_kernel_rewrite_Sub_text_a353f413_u(x_5.clone(), v_616, v_607);
{ let __nm_s = t_617;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_618: Arc<String>;
let mut t_619: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_620: Tstrata_types_ArgSource;
let mut t_621: Tstd_Map_be31dcb4;
v_618 = __f0;
t_619 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_620 = Tstrata_types_ArgSource { v: Arc::new(__nm_Tstrata_types_ArgSource::C3(v_606, v_618)) };
t_621 = k_std_map_insert_7d730fc7_u(t_619, v_602, t_598.f_0, t_620);
r_623 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C0(t_621)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_622: Arc<String>;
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
_ => {
r_626 = Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C0(v_602)) };
}
}
}
r_628 = r_626;
}
__nm_Tstrata_types_Result_ac914ddd::C1(__f0) => {
let mut v_627: Arc<String>;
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
let mut v_629: Tstd_Map_be31dcb4;
let mut t_630: Tstrata_types_ViewSection;
v_629 = __f0;
t_630 = Tstrata_types_ViewSection { f_0: v_594.f_0, f_1: v_629, f_2: v_594.f_2, f_3: v_594.f_3, f_4: v_594.f_4, f_5: v_594.f_5, f_6: v_594.f_6, f_7: v_594.f_7 };
r_632 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C0(t_630)) };
}
__nm_Tstrata_types_Result_ac914ddd::C1(__f0) => {
let mut v_631: Arc<String>;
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
let mut v_633: Arc<String>;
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
let mut v_635: Tstrata_types_ViewSection;
let mut t_636: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_637: Tstd_Map_fbadeb07;
v_635 = __f0;
t_636 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_637 = k_std_map_insert_0e6b8331_u(t_636, v_571, t_567.f_0, v_635);
r_639 = Tstrata_types_Result_9fde56c7 { v: Arc::new(__nm_Tstrata_types_Result_9fde56c7::C0(t_637)) };
}
__nm_Tstrata_types_Result_ef75d7ff::C1(__f0) => {
let mut v_638: Arc<String>;
v_638 = __f0;
r_639 = Tstrata_types_Result_9fde56c7 { v: Arc::new(__nm_Tstrata_types_Result_9fde56c7::C1(v_638)) };
}
_ => {
__nm_trap();
}
}
}
r_641 = r_639;
return r_641;
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o17(mut v_646: Tstrata_types_ViewDef, mut t_559: Tstrata_types_ViewDef, mut v_563: Tstd_Tuple2_4e5103a2) -> Tstrata_types_Result_bbbc54a1 {
let mut t_647: u8;
let mut t_648: u8;
let mut r_658: Tstrata_types_Result_bbbc54a1;
let mut r_665: Tstrata_types_Result_bbbc54a1;
t_647 = k_strata_types_ViewDef_eq_a25380da_u(v_646.clone(), t_559.clone());
t_648 = ((t_647) ^ (1u8));
if (t_648) != 0 {
let mut t_649: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>;
let mut t_650: Tstd_Map_2cf67cf9;
let mut t_651: Tstd_Map_2cf67cf9;
let mut t_652: Tstrata_types_TenantSchema;
let mut t_653: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_654: Tstrata_kernel_dependencies_DependentId;
let mut t_655: Tstd_Set_af8caed9;
let mut t_656: Tstd_Tuple2_4e5103a2;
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
let mut t_657: Tstd_Tuple2_4e5103a2;
t_657 = Tstd_Tuple2_4e5103a2 { f_0: v_563.f_0, f_1: v_563.f_1 };
r_658 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_657)) };
}
r_665 = r_658;
return r_665;
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o18(mut v_669: Tstd_Map_a25d6b91, mut x_668: Tstrata_types_Result_bbbc54a1, mut x_5: Tstrata_kernel_rewrite_Sub) -> Tstrata_types_Result_bbbc54a1 {
let mut t_670: Arc<Vec<Tstrata_types_TriggerDef>>;
let mut t_671: Tstrata_types_Result_bbbc54a1;
let mut t_673: u64;
let mut t_674: u64;
let mut r_720: Tstrata_types_Result_bbbc54a1;
t_670 = k_std_map_values_bef05adb(v_669);
t_671 = x_668;
t_673 = 0u64;
t_674 = (t_670.len() as u64);
'l_L_675: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
let mut t_672: Tstrata_types_TriggerDef;
let mut r_719: Tstrata_types_Result_bbbc54a1;
if ((((t_673) >= (t_674)) as u8)) != 0 {
break 'l_L_675;
} else {
}
t_672 = t_670[__nm_ix(t_673)].clone();
{ let __nm_s = t_671;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
let mut v_676: Tstd_Tuple2_4e5103a2;
let mut r_688: Tstd_Option_e247e6e2;
let mut t_689: Tstrata_types_Result_9f986ba3;
let mut r_717: Tstrata_types_Result_bbbc54a1;
v_676 = __f0;
{ let __nm_s = t_672.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TriggerEvent::C0(__f0) => {
let mut v_677: Tstrata_types_ObjectTypeId;
v_677 = __f0;
r_688 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_677)) };
}
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
let mut v_678: Tstrata_types_ObjectTypeId;
v_678 = __f0;
r_688 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_678)) };
}
__nm_Tstrata_types_TriggerEvent::C2(__f0) => {
let mut v_680: Tstrata_types_ObjectTypeId;
v_680 = __f0;
r_688 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_680)) };
}
_ => {
r_688 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k82a14ab3();
}
}
}
t_689 = k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u(x_5.clone(), r_688, t_672.f_2.clone());
{ let __nm_s = t_689;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_690: Tstd_Option_28e54c83;
let mut t_691: Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>;
let mut t_692: u8;
let mut t_693: u8;
let mut r_710: Tstrata_types_Result_bbbc54a1;
v_690 = __f0;
t_691 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Arc<dyn Fn(Tstrata_types_Expr) -> u8> { k_strata_types_Expr_eq_d8adcf0d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_types_Expr) -> u8>>) };
t_692 = k_std_Option_eq_bcc6a724_u(t_691, v_690.clone(), t_672.f_2);
t_693 = ((t_692) ^ (1u8));
if (t_693) != 0 {
let mut t_694: Tstd_Option_ebc7eed1;
let mut r_703: Tstd_Option_ebc7eed1;
let mut t_704: Tstrata_types_TenantSchema;
let mut t_705: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_706: Tstrata_kernel_dependencies_DependentId;
let mut t_707: Tstd_Set_af8caed9;
let mut t_708: Tstd_Tuple2_4e5103a2;
t_694 = v_676.f_0.f_10.clone();
{ let __nm_s = t_694;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_703 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_kaa813bdf();
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
let mut v_695: Tstd_Map_a25d6b91;
let mut x_696: Tstd_Map_a25d6b91;
let mut t_697: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>;
let mut t_698: Tstd_Option_39bada3f;
let mut r_702: Tstd_Map_a25d6b91;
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
let mut v_699: Tstrata_types_TriggerDef;
let mut t_700: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>;
let mut t_701: Tstrata_types_TriggerDef;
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
let mut t_709: Tstd_Tuple2_4e5103a2;
t_709 = Tstd_Tuple2_4e5103a2 { f_0: v_676.f_0, f_1: v_676.f_1 };
r_710 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_709)) };
}
r_717 = r_710;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_711: Arc<String>;
let mut t_712: Tstrata_kernel_dependencies_DependentId;
let mut t_713: Arc<String>;
let mut t_714: Arc<String>;
let mut t_715: Arc<String>;
let mut t_716: Arc<String>;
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
let mut v_718: Arc<String>;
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
return r_720;
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o19(mut v_722: Tstd_Map_2d8a65c3, mut x_721: Tstrata_types_Result_bbbc54a1, mut a1: Tstrata_types_TenantSchema, mut x_5: Tstrata_kernel_rewrite_Sub) -> Tstrata_types_Result_bbbc54a1 {
let mut t_723: Arc<Vec<Tstrata_types_AutomationDef>>;
let mut t_724: Tstrata_types_Result_bbbc54a1;
let mut t_726: u64;
let mut t_727: u64;
let mut r_881: Tstrata_types_Result_bbbc54a1;
t_723 = k_std_map_values_e7ba4442(v_722);
t_724 = x_721;
t_726 = 0u64;
t_727 = (t_723.len() as u64);
'l_L_728: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
let mut t_725: Tstrata_types_AutomationDef;
let mut r_880: Tstrata_types_Result_bbbc54a1;
if ((((t_726) >= (t_727)) as u8)) != 0 {
break 'l_L_728;
} else {
}
t_725 = t_723[__nm_ix(t_726)].clone();
{ let __nm_s = t_724;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
let mut v_729: Tstd_Tuple2_4e5103a2;
v_729 = __f0;
r_880 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o20(a1.clone(), t_725, x_5.clone(), v_729);
}
__nm_Tstrata_types_Result_bbbc54a1::C1(__f0) => {
let mut v_879: Arc<String>;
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
return r_881;
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o2(mut t_23: Tstrata_types_FieldDef, mut v_27: Tstd_Tuple2_4e5103a2, mut t_15: Tstrata_types_ObjectTypeDef, mut x_5: Tstrata_kernel_rewrite_Sub) -> Tstrata_types_Result_bbbc54a1 {
let mut r_63: Tstrata_types_Result_bbbc54a1;
let mut r_65: Tstrata_types_Result_bbbc54a1;
{ let __nm_s = t_23.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_63 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(v_27)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_28: Tstrata_types_Expr;
let mut t_29: Tstd_Option_e247e6e2;
let mut t_30: Tstrata_types_Result_51e0da99;
let mut r_62: Tstrata_types_Result_bbbc54a1;
v_28 = __f0;
t_29 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_15.f_0.clone())) };
t_30 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(x_5, t_29, v_28.clone());
{ let __nm_s = t_30;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_31: Tstrata_types_Expr;
let mut t_32: u8;
let mut t_33: u8;
let mut r_55: Tstrata_types_Result_bbbc54a1;
v_31 = __f0;
t_32 = k_strata_types_Expr_eq_d8adcf0d_u(v_31.clone(), v_28);
t_33 = ((t_32) ^ (1u8));
if (t_33) != 0 {
let mut x_34: Tstd_Map_8000f1a8;
let mut t_35: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_36: Tstd_Option_c840c1c2;
let mut r_48: Tstd_Map_8000f1a8;
let mut t_49: Tstrata_types_TenantSchema;
let mut t_50: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_51: Tstrata_kernel_dependencies_DependentId;
let mut t_52: Tstd_Set_af8caed9;
let mut t_53: Tstd_Tuple2_4e5103a2;
x_34 = v_27.f_0.f_1.clone();
t_35 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_36 = k_std_map_get_72d7be2b_u(t_35, x_34.clone(), t_15.f_0.clone());
{ let __nm_s = t_36;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_48 = x_34;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_37: Tstrata_types_ObjectTypeDef;
let mut t_38: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut x_39: Tstd_Map_32c06dab;
let mut t_40: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_41: Tstd_Option_0e9265c3;
let mut r_46: Tstd_Map_32c06dab;
let mut t_47: Tstrata_types_ObjectTypeDef;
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
let mut v_42: Tstrata_types_FieldDef;
let mut t_43: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_44: Tstd_Option_28e54c83;
let mut t_45: Tstrata_types_FieldDef;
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
t_51 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C8(t_15.f_0, t_23.f_0)) };
t_52 = k_std_set_insert_a9d5ad60_u(t_50, v_27.f_1, t_51);
t_53 = Tstd_Tuple2_4e5103a2 { f_0: t_49, f_1: t_52 };
r_55 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_53)) };
} else {
let mut t_54: Tstd_Tuple2_4e5103a2;
t_54 = Tstd_Tuple2_4e5103a2 { f_0: v_27.f_0, f_1: v_27.f_1 };
r_55 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_54)) };
}
r_62 = r_55;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_56: Arc<String>;
let mut t_57: Tstrata_kernel_dependencies_DependentId;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
v_56 = __f0;
t_57 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C8(t_15.f_0, t_23.f_0)) };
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
return r_65;
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o20(mut a1: Tstrata_types_TenantSchema, mut t_725: Tstrata_types_AutomationDef, mut x_5: Tstrata_kernel_rewrite_Sub, mut v_729: Tstd_Tuple2_4e5103a2) -> Tstrata_types_Result_bbbc54a1 {
let mut t_730: Tstd_Option_e247e6e2;
let mut t_731: Tstrata_types_Result_9f986ba3;
let mut r_878: Tstrata_types_Result_bbbc54a1;
let mut r_880: Tstrata_types_Result_bbbc54a1;
t_730 = k_strata_kernel_rewrite_automation_base_1bd62740_u(a1.clone(), t_725.f_0.clone());
t_731 = k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u(x_5.clone(), t_730, t_725.f_3.clone());
{ let __nm_s = t_731;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_732: Tstd_Option_28e54c83;
v_732 = __f0;
r_878 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o21(t_725, a1, x_5, v_732, v_729);
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_872: Arc<String>;
let mut t_873: Tstrata_kernel_dependencies_DependentId;
let mut t_874: Arc<String>;
let mut t_875: Arc<String>;
let mut t_876: Arc<String>;
let mut t_877: Arc<String>;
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
return r_880;
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o21(mut t_725: Tstrata_types_AutomationDef, mut a1: Tstrata_types_TenantSchema, mut x_5: Tstrata_kernel_rewrite_Sub, mut v_732: Tstd_Option_28e54c83, mut v_729: Tstd_Tuple2_4e5103a2) -> Tstrata_types_Result_bbbc54a1 {
let mut t_733: Arc<Vec<Tstd_Tuple2_f4f1e80d>>;
let mut t_734: Tstrata_types_Result_db3949fc;
let mut t_735: Tstrata_types_Result_db3949fc;
let mut t_737: u64;
let mut t_738: u64;
let mut r_871: Tstrata_types_Result_bbbc54a1;
let mut r_878: Tstrata_types_Result_bbbc54a1;
t_733 = k_std_map_entries_34121954(t_725.f_5.clone());
t_734 = Tstrata_types_Result_db3949fc { v: Arc::new(__nm_Tstrata_types_Result_db3949fc::C0(t_725.f_5.clone())) };
t_735 = t_734;
t_737 = 0u64;
t_738 = (t_733.len() as u64);
'l_L_739: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
let mut t_736: Tstd_Tuple2_f4f1e80d;
let mut r_848: Tstrata_types_Result_db3949fc;
if ((((t_737) >= (t_738)) as u8)) != 0 {
break 'l_L_739;
} else {
}
t_736 = t_733[__nm_ix(t_737)].clone();
{ let __nm_s = t_735;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_db3949fc::C0(__f0) => {
let mut v_740: Tstd_Map_24ea284f;
let mut t_741: Tstrata_types_AutomationStep;
let mut r_836: Tstrata_types_Result_11cfdfbe;
let mut r_846: Tstrata_types_Result_db3949fc;
v_740 = __f0;
t_741 = t_736.f_1.f_0.clone();
{ let __nm_s = t_741;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
let mut v_742: Tstrata_types_ObjectTypeId;
let mut v_743: Tstd_Map_43abfc77;
let mut t_744: Tstd_Option_e247e6e2;
let mut t_745: Tstrata_types_Result_335fe3b6;
let mut r_749: Tstrata_types_Result_11cfdfbe;
v_742 = __f0;
v_743 = __f1;
t_744 = k_strata_kernel_rewrite_automation_base_1bd62740_u(a1.clone(), t_725.f_0.clone());
t_745 = k_strata_kernel_rewrite_Sub_keys_e509b134_u(x_5.clone(), v_742.clone(), t_744, v_743);
{ let __nm_s = t_745;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_335fe3b6::C0(__f0) => {
let mut v_746: Tstd_Map_43abfc77;
let mut t_747: Tstrata_types_AutomationStep;
v_746 = __f0;
t_747 = Tstrata_types_AutomationStep { v: Arc::new(__nm_Tstrata_types_AutomationStep::C0(v_742, v_746)) };
r_749 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_747)) };
}
__nm_Tstrata_types_Result_335fe3b6::C1(__f0) => {
let mut v_748: Arc<String>;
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
let mut v_750: Tstrata_types_ObjectTypeId;
let mut v_751: Tstrata_types_Expr;
let mut v_752: Tstd_Map_43abfc77;
let mut t_753: Tstd_Option_e247e6e2;
let mut t_754: Tstrata_types_Result_51e0da99;
let mut r_763: Tstrata_types_Result_11cfdfbe;
v_750 = __f0;
v_751 = __f1;
v_752 = __f2;
t_753 = k_strata_kernel_rewrite_automation_base_1bd62740_u(a1.clone(), t_725.f_0.clone());
t_754 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(x_5.clone(), t_753, v_751);
{ let __nm_s = t_754;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_755: Tstrata_types_Expr;
let mut t_756: Tstd_Option_e247e6e2;
let mut t_757: Tstrata_types_Result_335fe3b6;
let mut r_761: Tstrata_types_Result_11cfdfbe;
v_755 = __f0;
t_756 = k_strata_kernel_rewrite_automation_base_1bd62740_u(a1.clone(), t_725.f_0.clone());
t_757 = k_strata_kernel_rewrite_Sub_keys_e509b134_u(x_5.clone(), v_750.clone(), t_756, v_752);
{ let __nm_s = t_757;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_335fe3b6::C0(__f0) => {
let mut v_758: Tstd_Map_43abfc77;
let mut t_759: Tstrata_types_AutomationStep;
v_758 = __f0;
t_759 = Tstrata_types_AutomationStep { v: Arc::new(__nm_Tstrata_types_AutomationStep::C1(v_750, v_755, v_758)) };
r_761 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_759)) };
}
__nm_Tstrata_types_Result_335fe3b6::C1(__f0) => {
let mut v_760: Arc<String>;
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
let mut v_762: Arc<String>;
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
let mut v_764: Tstrata_types_ObjectTypeId;
let mut v_765: Tstrata_types_Expr;
let mut t_766: Tstd_Option_e247e6e2;
let mut t_767: Tstrata_types_Result_51e0da99;
let mut r_771: Tstrata_types_Result_11cfdfbe;
v_764 = __f0;
v_765 = __f1;
t_766 = k_strata_kernel_rewrite_automation_base_1bd62740_u(a1.clone(), t_725.f_0.clone());
t_767 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(x_5.clone(), t_766, v_765);
{ let __nm_s = t_767;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_768: Tstrata_types_Expr;
let mut t_769: Tstrata_types_AutomationStep;
v_768 = __f0;
t_769 = Tstrata_types_AutomationStep { v: Arc::new(__nm_Tstrata_types_AutomationStep::C2(v_764, v_768)) };
r_771 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_769)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_770: Arc<String>;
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
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
let mut v_803: Tstrata_types_Expr;
let mut v_804: Tstd_Option_e247e6e2;
let mut v_805: Tstd_Option_28e54c83;
let mut v_806: Tstrata_types_StepName;
let mut v_807: Tstrata_types_StepName;
let mut r_822: Tstrata_types_Result_11cfdfbe;
v_803 = __f0;
v_804 = __f1;
v_805 = __f2;
v_806 = __f3;
v_807 = __f4;
{ let __nm_s = v_804;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
let mut t_808: Tstrata_types_AutomationStep;
t_808 = t_736.f_1.f_0.clone();
r_822 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_808)) };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
let mut v_809: Tstrata_types_ObjectTypeId;
let mut t_810: Tstd_Option_e247e6e2;
let mut t_811: Tstrata_types_Result_51e0da99;
let mut r_821: Tstrata_types_Result_11cfdfbe;
v_809 = __f0;
t_810 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_809.clone())) };
t_811 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(x_5.clone(), t_810, v_803);
{ let __nm_s = t_811;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_812: Tstrata_types_Expr;
let mut t_813: Tstd_Option_e247e6e2;
let mut t_814: Tstrata_types_Result_9f986ba3;
let mut r_819: Tstrata_types_Result_11cfdfbe;
v_812 = __f0;
t_813 = k_strata_kernel_rewrite_automation_base_1bd62740_u(a1.clone(), t_725.f_0.clone());
t_814 = k_strata_kernel_rewrite_Sub_optional_dc0f6cab_u(x_5.clone(), t_813, v_805);
{ let __nm_s = t_814;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_815: Tstd_Option_28e54c83;
let mut t_816: Tstd_Option_e247e6e2;
let mut t_817: Tstrata_types_AutomationStep;
v_815 = __f0;
t_816 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_809)) };
t_817 = Tstrata_types_AutomationStep { v: Arc::new(__nm_Tstrata_types_AutomationStep::C10(v_812, t_816, v_815, v_806, v_807)) };
r_819 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_817)) };
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_818: Arc<String>;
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
let mut v_820: Arc<String>;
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
_ => {
let mut t_776: Tstrata_types_AutomationStep;
t_776 = t_736.f_1.f_0.clone();
r_836 = Tstrata_types_Result_11cfdfbe { v: Arc::new(__nm_Tstrata_types_Result_11cfdfbe::C0(t_776)) };
}
}
}
{ let __nm_s = r_836;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_11cfdfbe::C0(__f0) => {
let mut v_837: Tstrata_types_AutomationStep;
let mut t_838: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>;
let mut t_839: Tstd_Option_aee9d329;
let mut t_840: Tstd_Option_8bec8ae4;
let mut t_841: Tstd_Option_a74aeb0f;
let mut t_842: Tstd_Option_aee9d329;
let mut t_843: Tstrata_types_AutomationStepDef;
let mut t_844: Tstd_Map_24ea284f;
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
let mut v_845: Arc<String>;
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
let mut v_847: Arc<String>;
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
let mut v_849: Tstd_Map_24ea284f;
let mut x_850: Tstrata_types_AutomationDef;
let mut t_851: u8;
let mut t_852: u8;
let mut r_864: Tstrata_types_Result_bbbc54a1;
v_849 = __f0;
x_850 = Tstrata_types_AutomationDef { f_0: t_725.f_0.clone(), f_1: t_725.f_1.clone(), f_2: t_725.f_2.clone(), f_3: v_732, f_4: t_725.f_4.clone(), f_5: v_849, f_6: t_725.f_6.clone(), f_7: t_725.f_7.clone(), f_8: t_725.f_8.clone(), f_9: t_725.f_9.clone() };
t_851 = k_strata_types_AutomationDef_eq_f187706c_u(x_850.clone(), t_725.clone());
t_852 = ((t_851) ^ (1u8));
if (t_852) != 0 {
let mut t_853: Tstd_Option_cd1e9084;
let mut r_857: Tstd_Option_cd1e9084;
let mut t_858: Tstrata_types_TenantSchema;
let mut t_859: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_860: Tstrata_kernel_dependencies_DependentId;
let mut t_861: Tstd_Set_af8caed9;
let mut t_862: Tstd_Tuple2_4e5103a2;
t_853 = v_729.f_0.f_11.clone();
{ let __nm_s = t_853;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd1e9084::C0 => {
r_857 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k47410ab7();
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
let mut v_854: Tstd_Map_2d8a65c3;
let mut t_855: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>;
let mut t_856: Tstd_Map_2d8a65c3;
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
let mut t_863: Tstd_Tuple2_4e5103a2;
t_863 = Tstd_Tuple2_4e5103a2 { f_0: v_729.f_0, f_1: v_729.f_1 };
r_864 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_863)) };
}
r_871 = r_864;
}
__nm_Tstrata_types_Result_db3949fc::C1(__f0) => {
let mut v_865: Arc<String>;
let mut t_866: Tstrata_kernel_dependencies_DependentId;
let mut t_867: Arc<String>;
let mut t_868: Arc<String>;
let mut t_869: Arc<String>;
let mut t_870: Arc<String>;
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
return r_878;
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o22(mut a1: Tstrata_types_TenantSchema, mut v_882: Tstd_Tuple2_4e5103a2) -> Tstd_Tuple2_5af82ece {
let mut t_883: Arc<Vec<Tstrata_kernel_dependencies_DependentId>>;
let mut t_884: Tstrata_types_Result_af8d8444;
let mut r_887: Tstd_Tuple2_5af82ece;
t_883 = k_strata_kernel_rewrite_in_dependency_orde_d28657f9_u(a1, v_882.f_1);
t_884 = Tstrata_types_Result_af8d8444 { v: Arc::new(__nm_Tstrata_types_Result_af8d8444::C0(t_883)) };
r_887 = Tstd_Tuple2_5af82ece { f_0: t_884, f_1: v_882.f_0 };
return r_887;
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o3(mut t_67: Tstrata_types_FieldDef, mut v_71: Tstd_Tuple2_4e5103a2, mut t_15: Tstrata_types_ObjectTypeDef, mut x_5: Tstrata_kernel_rewrite_Sub) -> Tstrata_types_Result_bbbc54a1 {
let mut r_107: Tstrata_types_Result_bbbc54a1;
let mut r_109: Tstrata_types_Result_bbbc54a1;
{ let __nm_s = t_67.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_107 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(v_71)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_72: Tstrata_types_Expr;
let mut t_73: Tstd_Option_e247e6e2;
let mut t_74: Tstrata_types_Result_51e0da99;
let mut r_106: Tstrata_types_Result_bbbc54a1;
v_72 = __f0;
t_73 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_15.f_0.clone())) };
t_74 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(x_5, t_73, v_72.clone());
{ let __nm_s = t_74;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_75: Tstrata_types_Expr;
let mut t_76: u8;
let mut t_77: u8;
let mut r_99: Tstrata_types_Result_bbbc54a1;
v_75 = __f0;
t_76 = k_strata_types_Expr_eq_d8adcf0d_u(v_75.clone(), v_72);
t_77 = ((t_76) ^ (1u8));
if (t_77) != 0 {
let mut x_78: Tstd_Map_8000f1a8;
let mut t_79: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_80: Tstd_Option_c840c1c2;
let mut r_92: Tstd_Map_8000f1a8;
let mut t_93: Tstrata_types_TenantSchema;
let mut t_94: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_95: Tstrata_kernel_dependencies_DependentId;
let mut t_96: Tstd_Set_af8caed9;
let mut t_97: Tstd_Tuple2_4e5103a2;
x_78 = v_71.f_0.f_1.clone();
t_79 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_80 = k_std_map_get_72d7be2b_u(t_79, x_78.clone(), t_15.f_0.clone());
{ let __nm_s = t_80;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_92 = x_78;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_81: Tstrata_types_ObjectTypeDef;
let mut t_82: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut x_83: Tstd_Map_32c06dab;
let mut t_84: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_85: Tstd_Option_0e9265c3;
let mut r_90: Tstd_Map_32c06dab;
let mut t_91: Tstrata_types_ObjectTypeDef;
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
let mut v_86: Tstrata_types_FieldDef;
let mut t_87: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_88: Tstd_Option_28e54c83;
let mut t_89: Tstrata_types_FieldDef;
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
t_95 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C9(t_15.f_0, t_67.f_0)) };
t_96 = k_std_set_insert_a9d5ad60_u(t_94, v_71.f_1, t_95);
t_97 = Tstd_Tuple2_4e5103a2 { f_0: t_93, f_1: t_96 };
r_99 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_97)) };
} else {
let mut t_98: Tstd_Tuple2_4e5103a2;
t_98 = Tstd_Tuple2_4e5103a2 { f_0: v_71.f_0, f_1: v_71.f_1 };
r_99 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_98)) };
}
r_106 = r_99;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_100: Arc<String>;
let mut t_101: Tstrata_kernel_dependencies_DependentId;
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
v_100 = __f0;
t_101 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C9(t_15.f_0, t_67.f_0)) };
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
return r_109;
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o4(mut t_15: Tstrata_types_ObjectTypeDef, mut x_5: Tstrata_kernel_rewrite_Sub, mut t_111: Tstrata_types_ConstraintDef, mut v_115: Tstd_Tuple2_4e5103a2) -> Tstrata_types_Result_bbbc54a1 {
let mut t_116: Tstd_Option_e247e6e2;
let mut t_117: Tstrata_types_Result_51e0da99;
let mut r_148: Tstrata_types_Result_bbbc54a1;
let mut r_150: Tstrata_types_Result_bbbc54a1;
t_116 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_15.f_0.clone())) };
t_117 = k_strata_kernel_rewrite_Sub_expr_c84ee34e_u(x_5, t_116, t_111.f_1.clone());
{ let __nm_s = t_117;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_118: Tstrata_types_Expr;
let mut t_119: u8;
let mut t_120: u8;
let mut r_141: Tstrata_types_Result_bbbc54a1;
v_118 = __f0;
t_119 = k_strata_types_Expr_eq_d8adcf0d_u(v_118.clone(), t_111.f_1);
t_120 = ((t_119) ^ (1u8));
if (t_120) != 0 {
let mut x_121: Tstd_Map_8000f1a8;
let mut t_122: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_123: Tstd_Option_c840c1c2;
let mut r_134: Tstd_Map_8000f1a8;
let mut t_135: Tstrata_types_TenantSchema;
let mut t_136: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_137: Tstrata_kernel_dependencies_DependentId;
let mut t_138: Tstd_Set_af8caed9;
let mut t_139: Tstd_Tuple2_4e5103a2;
x_121 = v_115.f_0.f_1.clone();
t_122 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_123 = k_std_map_get_72d7be2b_u(t_122, x_121.clone(), t_15.f_0.clone());
{ let __nm_s = t_123;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_134 = x_121;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_124: Tstrata_types_ObjectTypeDef;
let mut t_125: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut x_126: Tstd_Map_59763ed2;
let mut t_127: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>;
let mut t_128: Tstd_Option_67697896;
let mut r_132: Tstd_Map_59763ed2;
let mut t_133: Tstrata_types_ObjectTypeDef;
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
let mut v_129: Tstrata_types_ConstraintDef;
let mut t_130: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>;
let mut t_131: Tstrata_types_ConstraintDef;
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
t_137 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C6(t_15.f_0, t_111.f_0)) };
t_138 = k_std_set_insert_a9d5ad60_u(t_136, v_115.f_1, t_137);
t_139 = Tstd_Tuple2_4e5103a2 { f_0: t_135, f_1: t_138 };
r_141 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_139)) };
} else {
let mut t_140: Tstd_Tuple2_4e5103a2;
t_140 = Tstd_Tuple2_4e5103a2 { f_0: v_115.f_0, f_1: v_115.f_1 };
r_141 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_140)) };
}
r_148 = r_141;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_142: Arc<String>;
let mut t_143: Tstrata_kernel_dependencies_DependentId;
let mut t_144: Arc<String>;
let mut t_145: Arc<String>;
let mut t_146: Arc<String>;
let mut t_147: Arc<String>;
v_142 = __f0;
t_143 = Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C6(t_15.f_0, t_111.f_0)) };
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
return r_150;
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o5(mut v_152: Tstd_Map_0cc11342, mut x_151: Tstrata_types_Result_bbbc54a1, mut x_5: Tstrata_kernel_rewrite_Sub, mut t_15: Tstrata_types_ObjectTypeDef) -> Tstrata_types_Result_bbbc54a1 {
let mut t_153: Arc<Vec<Tstrata_types_UniqueDef>>;
let mut t_154: Tstrata_types_Result_bbbc54a1;
let mut t_156: u64;
let mut t_157: u64;
let mut r_197: Tstrata_types_Result_bbbc54a1;
t_153 = k_std_map_values_1c697a39(v_152);
t_154 = x_151;
t_156 = 0u64;
t_157 = (t_153.len() as u64);
'l_L_158: loop {
__nm_tick("strata.kernel.rewrite.rewrite_schema");
let mut t_155: Tstrata_types_UniqueDef;
let mut r_196: Tstrata_types_Result_bbbc54a1;
if ((((t_156) >= (t_157)) as u8)) != 0 {
break 'l_L_158;
} else {
}
t_155 = t_153[__nm_ix(t_156)].clone();
{ let __nm_s = t_154;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bbbc54a1::C0(__f0) => {
let mut v_159: Tstd_Tuple2_4e5103a2;
let mut t_160: Tstrata_types_Result_45087c4d;
let mut r_194: Tstrata_types_Result_bbbc54a1;
v_159 = __f0;
t_160 = k_strata_kernel_rewrite_Sub_names_354c63c7_u(x_5.clone(), t_15.f_0.clone(), t_155.f_1.clone());
{ let __nm_s = t_160;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
let mut v_161: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_162: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>;
let mut t_163: u8;
let mut t_164: u8;
let mut r_187: Tstrata_types_Result_bbbc54a1;
v_161 = __f0;
t_162 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_163 = k_std_eq_array_2a1b7027_u(t_162, v_161.clone(), t_155.f_1);
t_164 = ((t_163) ^ (1u8));
if (t_164) != 0 {
let mut x_165: Tstd_Map_8000f1a8;
let mut t_166: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_167: Tstd_Option_c840c1c2;
let mut r_180: Tstd_Map_8000f1a8;
let mut t_181: Tstrata_types_TenantSchema;
let mut t_182: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_183: Tstrata_kernel_dependencies_DependentId;
let mut t_184: Tstd_Set_af8caed9;
let mut t_185: Tstd_Tuple2_4e5103a2;
x_165 = v_159.f_0.f_1.clone();
t_166 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_167 = k_std_map_get_72d7be2b_u(t_166, x_165.clone(), t_15.f_0.clone());
{ let __nm_s = t_167;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_180 = x_165;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_168: Tstrata_types_ObjectTypeDef;
let mut t_169: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut r_178: Tstd_Option_c9be13ba;
let mut t_179: Tstrata_types_ObjectTypeDef;
v_168 = __f0;
t_169 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
{ let __nm_s = v_168.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c9be13ba::C0 => {
r_178 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_kdfd7703e();
}
__nm_Tstd_Option_c9be13ba::C1(__f0) => {
let mut v_170: Tstd_Map_0cc11342;
let mut x_171: Tstd_Map_0cc11342;
let mut t_172: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>;
let mut t_173: Tstd_Option_6ec737ea;
let mut r_177: Tstd_Map_0cc11342;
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
let mut v_174: Tstrata_types_UniqueDef;
let mut t_175: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>;
let mut t_176: Tstrata_types_UniqueDef;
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
let mut t_186: Tstd_Tuple2_4e5103a2;
t_186 = Tstd_Tuple2_4e5103a2 { f_0: v_159.f_0, f_1: v_159.f_1 };
r_187 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_186)) };
}
r_194 = r_187;
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
let mut v_188: Arc<String>;
let mut t_189: Tstrata_kernel_dependencies_DependentId;
let mut t_190: Arc<String>;
let mut t_191: Arc<String>;
let mut t_192: Arc<String>;
let mut t_193: Arc<String>;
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
let mut v_195: Arc<String>;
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
return r_197;
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o6(mut t_15: Tstrata_types_ObjectTypeDef, mut x_5: Tstrata_kernel_rewrite_Sub, mut v_198: Tstd_Tuple2_4e5103a2) -> Tstrata_types_Result_bbbc54a1 {
let mut r_205: Tstrata_types_Result_af9d5fe1;
let mut r_334: Tstrata_types_Result_bbbc54a1;
let mut r_336: Tstrata_types_Result_bbbc54a1;
{ let __nm_s = t_15.f_6.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_205 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k3dae9fa4();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_199: Tstrata_types_FieldId;
let mut t_200: Tstrata_types_Result_fda84735;
let mut r_204: Tstrata_types_Result_af9d5fe1;
v_199 = __f0.clone();
t_200 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_5.clone(), t_15.f_0.clone(), v_199);
{ let __nm_s = t_200;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_201: Tstrata_types_FieldId;
let mut t_202: Tstd_Option_e67dac91;
v_201 = __f0;
t_202 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_201)) };
r_204 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_202)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_203: Arc<String>;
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
let mut v_206: Tstd_Option_e67dac91;
v_206 = __f0;
r_334 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o7(t_15, x_5, v_206, v_198);
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_328: Arc<String>;
let mut t_329: Tstrata_kernel_dependencies_DependentId;
let mut t_330: Arc<String>;
let mut t_331: Arc<String>;
let mut t_332: Arc<String>;
let mut t_333: Arc<String>;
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
return r_336;
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o7(mut t_15: Tstrata_types_ObjectTypeDef, mut x_5: Tstrata_kernel_rewrite_Sub, mut v_206: Tstd_Option_e67dac91, mut v_198: Tstd_Tuple2_4e5103a2) -> Tstrata_types_Result_bbbc54a1 {
let mut r_213: Tstrata_types_Result_af9d5fe1;
let mut r_327: Tstrata_types_Result_bbbc54a1;
let mut r_334: Tstrata_types_Result_bbbc54a1;
{ let __nm_s = t_15.f_7.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_213 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k3dae9fa4();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_207: Tstrata_types_FieldId;
let mut t_208: Tstrata_types_Result_fda84735;
let mut r_212: Tstrata_types_Result_af9d5fe1;
v_207 = __f0.clone();
t_208 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_5.clone(), t_15.f_0.clone(), v_207);
{ let __nm_s = t_208;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_209: Tstrata_types_FieldId;
let mut t_210: Tstd_Option_e67dac91;
v_209 = __f0;
t_210 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_209)) };
r_212 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_210)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_211: Arc<String>;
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
let mut v_214: Tstd_Option_e67dac91;
v_214 = __f0;
r_327 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o8(t_15, x_5, v_206, v_214, v_198);
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_321: Arc<String>;
let mut t_322: Tstrata_kernel_dependencies_DependentId;
let mut t_323: Arc<String>;
let mut t_324: Arc<String>;
let mut t_325: Arc<String>;
let mut t_326: Arc<String>;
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
return r_334;
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o8(mut t_15: Tstrata_types_ObjectTypeDef, mut x_5: Tstrata_kernel_rewrite_Sub, mut v_206: Tstd_Option_e67dac91, mut v_214: Tstd_Option_e67dac91, mut v_198: Tstd_Tuple2_4e5103a2) -> Tstrata_types_Result_bbbc54a1 {
let mut r_221: Tstrata_types_Result_b0cdcc13;
let mut r_320: Tstrata_types_Result_bbbc54a1;
let mut r_327: Tstrata_types_Result_bbbc54a1;
{ let __nm_s = t_15.f_9.clone();
match &*__nm_s.v {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_221 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k30609140();
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
let mut v_215: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_216: Tstrata_types_Result_45087c4d;
let mut r_220: Tstrata_types_Result_b0cdcc13;
v_215 = __f0.clone();
t_216 = k_strata_kernel_rewrite_Sub_names_354c63c7_u(x_5.clone(), t_15.f_0.clone(), v_215);
{ let __nm_s = t_216;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
let mut v_217: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_218: Tstd_Option_a1c65d1b;
v_217 = __f0;
t_218 = Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C1(v_217)) };
r_220 = Tstrata_types_Result_b0cdcc13 { v: Arc::new(__nm_Tstrata_types_Result_b0cdcc13::C0(t_218)) };
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
let mut v_219: Arc<String>;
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
let mut v_222: Tstd_Option_a1c65d1b;
v_222 = __f0;
r_320 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o9(t_15, x_5, v_206, v_214, v_222, v_198);
}
__nm_Tstrata_types_Result_b0cdcc13::C1(__f0) => {
let mut v_314: Arc<String>;
let mut t_315: Tstrata_kernel_dependencies_DependentId;
let mut t_316: Arc<String>;
let mut t_317: Arc<String>;
let mut t_318: Arc<String>;
let mut t_319: Arc<String>;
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
return r_327;
}

pub fn k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_o9(mut t_15: Tstrata_types_ObjectTypeDef, mut x_5: Tstrata_kernel_rewrite_Sub, mut v_206: Tstd_Option_e67dac91, mut v_214: Tstd_Option_e67dac91, mut v_222: Tstd_Option_a1c65d1b, mut v_198: Tstd_Tuple2_4e5103a2) -> Tstrata_types_Result_bbbc54a1 {
let mut r_250: Tstrata_types_Result_af4f4cf7;
let mut r_313: Tstrata_types_Result_bbbc54a1;
let mut r_320: Tstrata_types_Result_bbbc54a1;
{ let __nm_s = t_15.f_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e79a6ca2::C0 => {
r_250 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k2f71c355();
}
__nm_Tstd_Option_e79a6ca2::C1(__f0) => {
let mut v_223: Tstrata_types_PublicationDef;
let mut t_224: Tstrata_types_Result_fda84735;
let mut r_249: Tstrata_types_Result_af4f4cf7;
v_223 = __f0.clone();
t_224 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_5.clone(), t_15.f_0.clone(), v_223.f_0);
{ let __nm_s = t_224;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_225: Tstrata_types_FieldId;
let mut r_232: Tstrata_types_Result_af9d5fe1;
let mut r_247: Tstrata_types_Result_af4f4cf7;
v_225 = __f0;
{ let __nm_s = v_223.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_232 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k3dae9fa4();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_226: Tstrata_types_FieldId;
let mut t_227: Tstrata_types_Result_fda84735;
let mut r_231: Tstrata_types_Result_af9d5fe1;
v_226 = __f0;
t_227 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_5.clone(), t_15.f_0.clone(), v_226);
{ let __nm_s = t_227;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_228: Tstrata_types_FieldId;
let mut t_229: Tstd_Option_e67dac91;
v_228 = __f0;
t_229 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_228)) };
r_231 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_229)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_230: Arc<String>;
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
let mut v_233: Tstd_Option_e67dac91;
let mut r_240: Tstrata_types_Result_af9d5fe1;
let mut r_245: Tstrata_types_Result_af4f4cf7;
v_233 = __f0;
{ let __nm_s = v_223.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_240 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_k3dae9fa4();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_234: Tstrata_types_FieldId;
let mut t_235: Tstrata_types_Result_fda84735;
let mut r_239: Tstrata_types_Result_af9d5fe1;
v_234 = __f0;
t_235 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_5.clone(), t_15.f_0.clone(), v_234);
{ let __nm_s = t_235;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_236: Tstrata_types_FieldId;
let mut t_237: Tstd_Option_e67dac91;
v_236 = __f0;
t_237 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_236)) };
r_239 = Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_237)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_238: Arc<String>;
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
let mut v_241: Tstd_Option_e67dac91;
let mut t_242: Tstrata_types_PublicationDef;
let mut t_243: Tstd_Option_e79a6ca2;
v_241 = __f0;
t_242 = Tstrata_types_PublicationDef { f_0: v_225, f_1: v_223.f_1, f_2: v_223.f_2, f_3: v_223.f_3, f_4: v_223.f_4, f_5: v_223.f_5, f_6: v_233, f_7: v_223.f_7, f_8: v_241 };
t_243 = Tstd_Option_e79a6ca2 { v: Arc::new(__nm_Tstd_Option_e79a6ca2::C1(t_242)) };
r_245 = Tstrata_types_Result_af4f4cf7 { v: Arc::new(__nm_Tstrata_types_Result_af4f4cf7::C0(t_243)) };
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_244: Arc<String>;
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
let mut v_246: Arc<String>;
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
let mut v_248: Arc<String>;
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
let mut v_251: Tstd_Option_e79a6ca2;
let mut r_264: Tstrata_types_Result_a483b3ec;
let mut r_306: Tstrata_types_Result_bbbc54a1;
v_251 = __f0;
{ let __nm_s = t_15.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_477ee66a::C0 => {
r_264 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u_kf3f09928();
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
let mut v_252: Tstrata_types_RetentionRule;
let mut r_263: Tstrata_types_Result_a483b3ec;
v_252 = __f0.clone();
{ let __nm_s = v_252.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_RetentionStart::C2(__f0) => {
let mut v_255: Tstrata_types_FieldId;
let mut t_256: Tstrata_types_Result_fda84735;
let mut r_262: Tstrata_types_Result_a483b3ec;
v_255 = __f0.clone();
t_256 = k_strata_kernel_rewrite_Sub_name_5656b156_u(x_5, t_15.f_0.clone(), v_255);
{ let __nm_s = t_256;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_257: Tstrata_types_FieldId;
let mut t_258: Tstrata_types_RetentionStart;
let mut t_259: Tstrata_types_RetentionRule;
let mut t_260: Tstd_Option_477ee66a;
v_257 = __f0;
t_258 = Tstrata_types_RetentionStart { v: Arc::new(__nm_Tstrata_types_RetentionStart::C2(v_257)) };
t_259 = Tstrata_types_RetentionRule { f_0: v_252.f_0, f_1: t_258 };
t_260 = Tstd_Option_477ee66a { v: Arc::new(__nm_Tstd_Option_477ee66a::C1(t_259)) };
r_262 = Tstrata_types_Result_a483b3ec { v: Arc::new(__nm_Tstrata_types_Result_a483b3ec::C0(t_260)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_261: Arc<String>;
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
let mut t_253: Tstd_Option_477ee66a;
t_253 = Tstd_Option_477ee66a { v: Arc::new(__nm_Tstd_Option_477ee66a::C1(v_252)) };
r_263 = Tstrata_types_Result_a483b3ec { v: Arc::new(__nm_Tstrata_types_Result_a483b3ec::C0(t_253)) };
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
let mut v_265: Tstd_Option_477ee66a;
let mut t_266: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>;
let mut t_267: u8;
let mut t_268: u8;
let mut t_269: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>;
let mut t_270: u8;
let mut t_271: u8;
let mut t_272: u8;
let mut t_273: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>;
let mut t_274: Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_FieldId>>) -> u8>>;
let mut t_275: u8;
let mut t_276: u8;
let mut t_277: u8;
let mut t_278: Arc<dyn Fn(Tstrata_types_PublicationDef) -> Arc<dyn Fn(Tstrata_types_PublicationDef) -> u8>>;
let mut t_279: u8;
let mut t_280: u8;
let mut t_281: u8;
let mut t_282: Arc<dyn Fn(Tstrata_types_RetentionRule) -> Arc<dyn Fn(Tstrata_types_RetentionRule) -> u8>>;
let mut t_283: u8;
let mut t_284: u8;
let mut t_285: u8;
let mut r_299: Tstrata_types_Result_bbbc54a1;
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
let mut x_286: Tstd_Map_8000f1a8;
let mut t_287: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_288: Tstd_Option_c840c1c2;
let mut r_292: Tstd_Map_8000f1a8;
let mut t_293: Tstrata_types_TenantSchema;
let mut t_294: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>;
let mut t_295: Tstrata_kernel_dependencies_DependentId;
let mut t_296: Tstd_Set_af8caed9;
let mut t_297: Tstd_Tuple2_4e5103a2;
x_286 = v_198.f_0.f_1.clone();
t_287 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_288 = k_std_map_get_72d7be2b_u(t_287, x_286.clone(), t_15.f_0.clone());
{ let __nm_s = t_288;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_292 = x_286;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_289: Tstrata_types_ObjectTypeDef;
let mut t_290: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_291: Tstrata_types_ObjectTypeDef;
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
let mut t_298: Tstd_Tuple2_4e5103a2;
t_298 = Tstd_Tuple2_4e5103a2 { f_0: v_198.f_0, f_1: v_198.f_1 };
r_299 = Tstrata_types_Result_bbbc54a1 { v: Arc::new(__nm_Tstrata_types_Result_bbbc54a1::C0(t_298)) };
}
r_306 = r_299;
}
__nm_Tstrata_types_Result_a483b3ec::C1(__f0) => {
let mut v_300: Arc<String>;
let mut t_301: Tstrata_kernel_dependencies_DependentId;
let mut t_302: Arc<String>;
let mut t_303: Arc<String>;
let mut t_304: Arc<String>;
let mut t_305: Arc<String>;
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
let mut v_307: Arc<String>;
let mut t_308: Tstrata_kernel_dependencies_DependentId;
let mut t_309: Arc<String>;
let mut t_310: Arc<String>;
let mut t_311: Arc<String>;
let mut t_312: Arc<String>;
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
return r_320;
}

pub fn k_strata_kernel_rules_holds_any_eacfda35_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstd_Set_1aa56dfa) -> u8 {
let mut t_0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_1: Tstd_Set_a4e5261e;
let mut t_2: Tstrata_types_RoleId;
let mut t_3: u8;
let mut t_4: Big;
let mut t_5: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>;
let mut t_6: Tstd_Set_1aa56dfa;
let mut t_7: Tstd_Set_1aa56dfa;
let mut t_8: Big;
let mut t_9: u8;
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

pub fn k_strata_kernel_rules_may_attempt_b0c6b353_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Action, mut a3: Tstrata_types_Resource) -> u8 {
let mut x_0: Tstd_Set_a4e5261e;
let mut r_9: u8;
let mut x_10: u8;
let mut t_11: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_12: Tstrata_types_RoleId;
let mut t_13: u8;
let mut t_31: Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>;
let mut t_32: Tstd_Map_c09b7cca;
let mut t_33: Arc<Vec<Tstrata_types_PolicyDef>>;
let mut t_34: u8;
let mut t_35: u8;
let mut t_36: u8;
let mut t_37: u8;
x_0 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.clone(), a1.clone());
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
let mut v_1: Tstrata_types_ObjectTypeId;
let mut t_2: Tstd_Option_bdfa7315;
let mut r_7: u8;
v_1 = __f0.clone();
t_2 = k_strata_kernel_schema_ObjectAction_of_55de556e(a2.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bdfa7315::C0 => {
r_7 = 0u8;
}
__nm_Tstd_Option_bdfa7315::C1(__f0) => {
let mut v_3: Tstrata_types_ObjectAction;
let mut t_4: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>;
let mut t_5: Tstd_Set_1aa56dfa;
let mut t_6: Tstrata_types_Grant;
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
_ => {
r_9 = 0u8;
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
let mut t_15: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_17: u8;
let mut t_18: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_20: u8;
let mut t_22: u8;
let mut r_28: u8;
let mut t_29: u8;
let mut t_30: u8;
t_15 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_17 = k_std_set_has_4580e789_u(t_15, cp_16, a0.f_1);
t_18 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_20 = k_std_set_has_996aac9e_u(t_18, a0.f_3, cp_19);
t_22 = k_strata_types_Resource_eq_ea274497_u(a0.f_2.clone(), cp_21.clone());
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C1 => {
let mut r_26: u8;
{ let __nm_s = cp_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
r_26 = 1u8;
}
_ => {
r_26 = 0u8;
}
}
}
r_28 = r_26;
}
_ => {
r_28 = 0u8;
}
}
}
t_29 = ((t_22) | (r_28));
t_30 = ((t_20) & (t_29));
return ((t_17) & (t_30));
}

pub fn k_strata_kernel_rules_may_attempt_through__d75b4633_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Action, mut a3: Tstrata_types_Resource) -> u8 {
let mut r_37: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_0: Tstrata_types_PrincipalId;
let mut r_36: u8;
v_0 = __f0;
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C0(__f0) => {
let mut v_1: Tstrata_types_ObjectTypeId;
let mut t_29: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>;
let mut t_32: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>;
let mut t_33: Arc<Vec<Tstrata_types_ScopedRole>>;
let mut t_34: Arc<Vec<Tstrata_types_ScopedRole>>;
v_1 = __f0;
t_29 = { let __c0 = a2; let __c1 = a0.f_5.clone(); let __c2 = v_1.clone(); let __c3 = a0.f_5.f_6.clone(); (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_rules_may_attempt_through__d75b4633_u_l_2(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
t_32 = { let __c0 = v_1; (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_rules_may_attempt_through__d75b4633_u_l_30(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
t_33 = k_strata_kernel_scoped_of_8d431571_u(a0.f_5, v_0);
t_34 = k_std_array_filter_718768e5_u(t_32, t_33);
r_36 = k_std_array_any_e06f10a6_u(t_29, t_34);
}
_ => {
r_36 = 0u8;
}
}
}
r_37 = r_36;
}
_ => {
r_37 = 0u8;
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
let mut t_14: u8;
let mut t_15: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_17: u8;
let mut t_18: Tstrata_types_Resource;
let mut t_19: u8;
let mut t_21: Tstrata_types_Resource;
let mut t_22: u8;
let mut t_23: u8;
let mut t_24: u8;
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
let mut t_4: Tstd_Option_bdfa7315;
let mut r_11: u8;
let mut t_25: Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>;
let mut t_27: Arc<Vec<Tstrata_types_PolicyDef>>;
let mut t_28: u8;
t_4 = k_strata_kernel_schema_ObjectAction_of_55de556e(cp_3.clone());
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bdfa7315::C0 => {
r_11 = 0u8;
}
__nm_Tstd_Option_bdfa7315::C1(__f0) => {
let mut v_5: Tstrata_types_ObjectAction;
let mut t_6: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>;
let mut t_8: Tstd_Set_1aa56dfa;
let mut t_10: Tstrata_types_Grant;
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

pub fn k_strata_kernel_rules_role_capabilities_72752e36_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_RoleId) -> Tstd_Set_284063f7 {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1: Tstd_Set_1aa56dfa;
let mut t_2: Arc<Vec<Tstrata_types_Grant>>;
let mut t_3: Arc<Vec<Arc<String>>>;
let mut t_4: Arc<Vec<Arc<String>>>;
let mut t_6: u64;
let mut t_7: u64;
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(a0, a1);
t_2 = k_std_set_elements_900ebbb8(t_1);
t_3 = k_strata_kernel_rules_role_capabilities_72752e36_u_k07bb6011();
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.rules.role_capabilities");
let mut t_5: Tstrata_types_Grant;
let mut r_12: Arc<Vec<Arc<String>>>;
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Grant::C0(__f0) => {
let mut v_9: Arc<String>;
v_9 = __f0;
r_12 = { let mut __t = t_4; let __v = v_9; __nm_push("strata.kernel.rules.role_capabilities", &mut __t, __v); __t };
}
__nm_Tstrata_types_Grant::C1(__f0, __f1) => {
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

pub fn k_strata_kernel_schema_TenantSchema_genesi_b4ea7512(mut a0: u8) -> Tstrata_types_TenantSchema {
let mut t_0: Big;
let mut t_1: u64;
let mut t_2: Tstrata_types_SchemaVersion;
let mut t_3: Tstd_Map_8000f1a8;
let mut t_4: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_5: Arc<Vec<Tstd_Tuple2_243d0800>>;
let mut t_6: Tstrata_types_RoleId;
let mut t_7: Tstrata_types_RoleId;
let mut t_8: Arc<String>;
let mut t_9: Tstrata_types_RoleDef;
let mut t_10: Tstd_Tuple2_243d0800;
let mut t_11: Arc<Vec<Tstd_Tuple2_243d0800>>;
let mut t_12: Tstrata_types_RoleId;
let mut t_13: Tstrata_types_RoleId;
let mut t_14: Arc<String>;
let mut t_15: Tstrata_types_RoleDef;
let mut t_16: Tstd_Tuple2_243d0800;
let mut t_17: Arc<Vec<Tstd_Tuple2_243d0800>>;
let mut t_18: Tstd_Map_d57eb5a3;
let mut t_19: Tstd_Option_d6ed177d;
let mut t_20: Tstd_Option_c530722e;
let mut t_21: Tstd_Option_e14a480e;
let mut t_22: Tstd_Map_c09b7cca;
let mut t_23: Tstd_Map_c971934e;
let mut t_24: Tstd_Map_83000ed9;
let mut t_25: Tstd_Map_2cf67cf9;
let mut t_26: Tstd_Option_ebc7eed1;
let mut t_27: Tstd_Option_cd1e9084;
let mut t_28: Tstd_Option_3723395b;
let mut t_29: Tstd_Option_d569fa66;
let mut t_30: Tstd_Option_036c948e;
let mut t_31: Tstd_Option_65b8b3a0;
let mut t_32: Tstd_Option_4aadd276;
let mut t_33: Tstd_Option_08182db2;
let mut t_34: Tstd_Option_b7b7d024;
let mut t_35: Tstd_Option_7acb0ed7;
let mut t_36: Tstd_Option_edc7e578;
let mut t_37: Tstd_Option_5ecd551b;
let mut t_38: Tstd_Option_ad3387a8;
let mut t_39: Tstd_Option_8d0e0e39;
let mut t_40: Tstd_Option_a89b1db4;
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

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_1: Arc<Vec<Tstrata_types_RoleId>>;
let mut x_2: Tstd_Set_a4e5261e;
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: u8;
let mut r_17: Arc<Vec<Arc<String>>>;
let mut x_18: Arc<Vec<Arc<String>>>;
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: u8;
let mut r_32: Arc<Vec<Arc<String>>>;
let mut x_33: Arc<Vec<Arc<String>>>;
let mut t_34: Big;
let mut t_35: Big;
let mut t_36: u8;
let mut r_47: Arc<Vec<Arc<String>>>;
let mut x_48: Arc<Vec<Arc<String>>>;
let mut t_49: Arc<Vec<Tstrata_types_QueryDef>>;
let mut t_50: Arc<Vec<Arc<String>>>;
let mut t_52: u64;
let mut t_53: u64;
let mut x_162: Arc<Vec<Arc<String>>>;
let mut t_163: Arc<Vec<Tstrata_types_ObjectTypeDef>>;
let mut t_164: Arc<Vec<Arc<String>>>;
let mut t_166: u64;
let mut t_167: u64;
let mut x_337: Arc<Vec<Arc<String>>>;
let mut r_413: Arc<Vec<Arc<String>>>;
let mut x_414: Arc<Vec<Arc<String>>>;
let mut t_415: Arc<Vec<Tstrata_types_TeamDef>>;
let mut t_416: Arc<Vec<Arc<String>>>;
let mut t_418: u64;
let mut t_419: u64;
let mut x_448: Arc<Vec<Arc<String>>>;
let mut t_449: Arc<Vec<Tstrata_types_InvitationDef>>;
let mut t_450: Arc<Vec<Arc<String>>>;
let mut t_452: u64;
let mut t_453: u64;
let mut x_483: Arc<Vec<Arc<String>>>;
let mut x_484: Arc<Vec<Arc<String>>>;
let mut t_485: Arc<Vec<Tstrata_types_PolicyDef>>;
let mut t_486: Arc<Vec<Arc<String>>>;
let mut t_488: u64;
let mut t_489: u64;
let mut x_586: Arc<Vec<Arc<String>>>;
let mut t_587: Arc<Vec<Tstrata_types_WorkflowDef>>;
let mut t_588: Arc<Vec<Arc<String>>>;
let mut t_590: u64;
let mut t_591: u64;
let mut x_875: Arc<Vec<Arc<String>>>;
let mut x_876: Arc<Vec<Arc<String>>>;
let mut t_877: Arc<Vec<Tstrata_types_QueryDef>>;
let mut t_878: Arc<Vec<Arc<String>>>;
let mut t_880: u64;
let mut t_881: u64;
let mut x_930: Arc<Vec<Arc<String>>>;
let mut t_931: Arc<Vec<Tstrata_types_ViewDef>>;
let mut t_932: Tstd_Set_284063f7;
let mut t_933: Tstd_Tuple2_ef805bd5;
let mut t_934: Tstd_Tuple2_ef805bd5;
let mut t_936: u64;
let mut t_937: u64;
let mut x_1165: Arc<Vec<Arc<String>>>;
let mut t_1166: Arc<Vec<Tstrata_types_ObjectTypeDef>>;
let mut t_1167: Arc<Vec<Arc<String>>>;
let mut t_1169: u64;
let mut t_1170: u64;
let mut x_1173: Arc<Vec<Arc<String>>>;
let mut x_1174: Arc<Vec<Arc<String>>>;
let mut x_1175: Arc<Vec<Arc<String>>>;
let mut x_1176: Arc<Vec<Arc<String>>>;
let mut x_1177: Arc<Vec<Arc<String>>>;
let mut x_1178: Arc<Vec<Arc<String>>>;
let mut x_1179: Arc<Vec<Arc<String>>>;
let mut x_1180: Arc<Vec<Arc<String>>>;
let mut x_1181: Arc<Vec<Arc<String>>>;
let mut x_1182: Arc<Vec<Arc<String>>>;
let mut x_1183: Arc<Vec<Arc<String>>>;
let mut x_1184: Arc<Vec<Arc<String>>>;
let mut x_1185: Arc<Vec<Arc<String>>>;
let mut x_1186: Arc<Vec<Arc<String>>>;
let mut x_1187: Arc<Vec<Arc<String>>>;
t_0 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_1 = k_std_map_keys_ba6a3fde(a0.f_2.clone());
x_2 = k_std_set_of_array_d69bd383_u(t_0, t_1);
t_3 = k_strata_kernel_limits_MAX_OBJECTS_47f36b38(0u8);
t_4 = k_std_map_size_009a48ad(a0.f_1.clone());
t_5 = __nm_blt(t_3, t_4);
if (t_5) != 0 {
r_17 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o0(a0.clone());
} else {
r_17 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k93431959();
}
x_18 = r_17;
t_19 = k_strata_kernel_limits_MAX_POLICIES_c54c2726(0u8);
t_20 = k_std_map_size_fe54ebdb(a0.f_6.clone());
t_21 = __nm_blt(t_19, t_20);
if (t_21) != 0 {
r_32 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o25(a0.clone(), x_18);
} else {
r_32 = x_18;
}
x_33 = r_32;
t_34 = k_strata_kernel_limits_MAX_QUERIES_7fcfd84e(0u8);
t_35 = k_std_map_size_dbaeead2(a0.f_8.clone());
t_36 = __nm_blt(t_34, t_35);
if (t_36) != 0 {
r_47 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o26(a0.clone(), x_33);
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
let mut t_51: Tstrata_types_QueryDef;
let mut r_72: Arc<Vec<Arc<String>>>;
let mut x_73: Arc<Vec<Arc<String>>>;
let mut r_159: Arc<Vec<Arc<String>>>;
let mut x_160: Arc<Vec<Arc<String>>>;
let mut x_161: Arc<Vec<Arc<String>>>;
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
let mut v_55: u32;
v_55 = __f0.clone();
r_72 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o1(v_55, t_51.clone(), t_50);
}
_ => {
__nm_trap();
}
}
}
x_73 = r_72;
{ let __nm_s = t_51.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1397fb54::C0 => {
r_159 = x_73;
}
__nm_Tstd_Option_1397fb54::C1(__f0) => {
let mut v_74: Tstrata_types_TreeDef;
v_74 = __f0.clone();
r_159 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o2(a0.clone(), t_51, v_74, x_73);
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
let mut t_165: Tstrata_types_ObjectTypeDef;
let mut t_169: Big;
let mut t_170: Big;
let mut t_171: u8;
let mut r_186: Arc<Vec<Arc<String>>>;
let mut x_187: Arc<Vec<Arc<String>>>;
let mut t_188: Tstd_Set_284063f7;
let mut x_189: Tstrata_kernel_expr_TypeEnv;
let mut t_190: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_191: Arc<Vec<Arc<String>>>;
let mut t_193: u64;
let mut t_194: u64;
let mut x_281: Arc<Vec<Arc<String>>>;
let mut x_282: Arc<Vec<Arc<String>>>;
let mut t_283: Arc<Vec<Tstrata_types_ConstraintDef>>;
let mut t_284: Arc<Vec<Arc<String>>>;
let mut t_286: u64;
let mut t_287: u64;
let mut x_320: Arc<Vec<Arc<String>>>;
let mut r_322: u8;
let mut t_326: Arc<dyn Fn(Tstrata_types_FieldDef) -> u8>;
let mut t_327: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_328: u8;
let mut t_329: u8;
let mut r_334: Arc<Vec<Arc<String>>>;
let mut x_335: Arc<Vec<Arc<String>>>;
let mut x_336: Arc<Vec<Arc<String>>>;
if ((((t_166) >= (t_167)) as u8)) != 0 {
break 'l_L_168;
} else {
}
t_165 = t_163[__nm_ix(t_166)].clone();
t_169 = k_strata_kernel_limits_MAX_FIELDS_PER_OBJE_ff14ced2(0u8);
t_170 = k_std_map_size_d50f4068(t_165.f_2.clone());
t_171 = __nm_blt(t_169, t_170);
if (t_171) != 0 {
r_186 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o3(t_165.clone(), t_164);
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
let mut t_192: Tstrata_types_FieldDef;
let mut t_196: Arc<String>;
let mut t_197: Arc<String>;
let mut t_198: Arc<String>;
let mut t_199: Arc<String>;
let mut x_200: Arc<String>;
let mut t_201: Tstd_Option_7c596d00;
let mut r_214: Arc<Vec<Arc<String>>>;
let mut x_215: Arc<Vec<Arc<String>>>;
let mut r_239: Arc<Vec<Arc<String>>>;
let mut x_240: Arc<Vec<Arc<String>>>;
let mut r_255: Arc<Vec<Arc<String>>>;
let mut x_256: Arc<Vec<Arc<String>>>;
let mut r_278: Arc<Vec<Arc<String>>>;
let mut x_279: Arc<Vec<Arc<String>>>;
let mut x_280: Arc<Vec<Arc<String>>>;
if ((((t_193) >= (t_194)) as u8)) != 0 {
break 'l_L_195;
} else {
}
t_192 = t_190[__nm_ix(t_193)].clone();
t_196 = t_165.f_0.f_0.clone();
t_197 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f();
t_198 = __nm_cat(t_196, &*{t_197});
t_199 = t_192.f_0.f_0.clone();
x_200 = __nm_cat(t_198, &*{t_199});
t_201 = k_strata_kernel_types_FieldType_ref_target_01044950(t_192.f_2.clone());
{ let __nm_s = t_201;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_214 = t_191;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_202: Tstd_Tuple3_80823475;
v_202 = __f0;
r_214 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o4(a0.clone(), v_202, x_200.clone(), t_191);
}
_ => {
__nm_trap();
}
}
}
x_215 = r_214;
{ let __nm_s = t_192.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C5(__f0) => {
let mut v_218: Tstrata_types_FieldType;
v_218 = __f0.clone();
r_239 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o5(v_218, x_200.clone(), x_215, t_192.clone());
}
_ => {
r_239 = x_215;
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
let mut v_241: Tstrata_types_Expr;
v_241 = __f0;
r_255 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o6(x_2.clone(), a0.clone(), v_241, x_240, x_200.clone());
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
let mut v_257: Tstrata_types_Expr;
v_257 = __f0;
r_278 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o7(x_189.clone(), v_257, x_256, x_200);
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
t_283 = k_std_map_values_8ee93d36(t_165.f_3.clone());
t_284 = x_282;
t_286 = 0u64;
t_287 = (t_283.len() as u64);
'l_L_288: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
let mut t_285: Tstrata_types_ConstraintDef;
let mut t_289: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv;
let mut t_290: Tstrata_types_Result_5281cd8e;
let mut r_317: Arc<Vec<Arc<String>>>;
let mut x_318: Arc<Vec<Arc<String>>>;
let mut x_319: Arc<Vec<Arc<String>>>;
if ((((t_286) >= (t_287)) as u8)) != 0 {
break 'l_L_288;
} else {
}
t_285 = t_283[__nm_ix(t_286)].clone();
t_289 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_189.clone());
t_290 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(t_285.f_1.clone(), t_289);
{ let __nm_s = t_290;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_291: Tstrata_types_Shape;
v_291 = __f0;
r_317 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o8(v_291, t_284, t_165.clone(), t_285);
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_307: Arc<String>;
v_307 = __f0;
r_317 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o27(t_165.clone(), t_285, v_307, t_284);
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
{ let __nm_s = t_165.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_477ee66a::C0 => {
r_322 = 1u8;
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
r_322 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_326 = { (Arc::new(move |_a0: Tstrata_types_FieldDef| -> u8 { k_strata_kernel_schema_TenantSchema_proble_9329b14f_l_323(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldDef) -> u8>) };
t_327 = k_std_map_values_e3472a93(t_165.f_2.clone());
t_328 = k_std_array_any_8517e7e8_u(t_326, t_327);
t_329 = ((r_322) & (t_328));
if (t_329) != 0 {
r_334 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o28(t_165, x_320);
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
let mut v_338: Tstd_Map_31574068;
v_338 = __f0.clone();
r_413 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o9(v_338, x_337, x_2.clone(), a0.clone());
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
let mut t_417: Tstrata_types_TeamDef;
let mut t_421: Arc<String>;
let mut t_422: Arc<String>;
let mut x_423: Arc<String>;
let mut t_424: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_425: Arc<Vec<Arc<String>>>;
let mut t_427: u64;
let mut t_428: u64;
let mut x_446: Arc<Vec<Arc<String>>>;
let mut x_447: Arc<Vec<Arc<String>>>;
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
let mut t_426: Tstrata_types_RoleId;
let mut t_430: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_431: u8;
let mut t_432: u8;
let mut r_437: Arc<Vec<Arc<String>>>;
let mut x_438: Arc<Vec<Arc<String>>>;
let mut t_439: Tstrata_types_RoleId;
let mut t_440: u8;
let mut r_444: Arc<Vec<Arc<String>>>;
let mut x_445: Arc<Vec<Arc<String>>>;
if ((((t_427) >= (t_428)) as u8)) != 0 {
break 'l_L_429;
} else {
}
t_426 = t_424[__nm_ix(t_427)].clone();
t_430 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_431 = k_std_set_has_4580e789_u(t_430, x_2.clone(), t_426.clone());
t_432 = ((t_431) ^ (1u8));
if (t_432) != 0 {
r_437 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o29(x_423.clone(), t_426.clone(), t_425);
} else {
r_437 = t_425;
}
x_438 = r_437;
t_439 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_440 = k_strata_types_RoleId_eq_72a603d0_u(t_426, t_439);
if (t_440) != 0 {
r_444 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o30(x_423.clone(), x_438);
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
let mut t_451: Tstrata_types_InvitationDef;
let mut t_455: Arc<String>;
let mut t_456: Arc<String>;
let mut x_457: Arc<String>;
let mut t_458: Big;
let mut t_459: Big;
let mut t_460: u8;
let mut r_464: Arc<Vec<Arc<String>>>;
let mut x_465: Arc<Vec<Arc<String>>>;
let mut t_466: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_467: Arc<Vec<Arc<String>>>;
let mut t_469: u64;
let mut t_470: u64;
let mut x_481: Arc<Vec<Arc<String>>>;
let mut x_482: Arc<Vec<Arc<String>>>;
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
r_464 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o31(x_457.clone(), t_450);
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
let mut t_468: Tstrata_types_RoleId;
let mut t_472: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_473: u8;
let mut t_474: u8;
let mut r_479: Arc<Vec<Arc<String>>>;
let mut x_480: Arc<Vec<Arc<String>>>;
if ((((t_469) >= (t_470)) as u8)) != 0 {
break 'l_L_471;
} else {
}
t_468 = t_466[__nm_ix(t_469)].clone();
t_472 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_473 = k_std_set_has_4580e789_u(t_472, x_2.clone(), t_468.clone());
t_474 = ((t_473) ^ (1u8));
if (t_474) != 0 {
r_479 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o32(x_457.clone(), t_468, t_467);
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
let mut t_487: Tstrata_types_PolicyDef;
let mut t_491: Arc<String>;
let mut t_492: Arc<String>;
let mut x_493: Arc<String>;
let mut t_494: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_495: u8;
let mut t_496: u8;
let mut r_502: Arc<Vec<Arc<String>>>;
let mut x_503: Arc<Vec<Arc<String>>>;
let mut t_504: Tstrata_types_RoleId;
let mut t_505: u8;
let mut r_509: Arc<Vec<Arc<String>>>;
let mut x_510: Arc<Vec<Arc<String>>>;
let mut r_518: Tstd_Option_2433a560;
let mut x_519: Tstd_Option_2433a560;
let mut r_532: Arc<Vec<Arc<String>>>;
let mut x_533: Arc<Vec<Arc<String>>>;
let mut x_534: Arc<Vec<Arc<String>>>;
let mut r_537: u8;
let mut x_538: u8;
let mut t_539: Arc<Vec<Tstrata_types_Action>>;
let mut t_540: Arc<Vec<Arc<String>>>;
let mut t_542: u64;
let mut t_543: u64;
let mut x_557: Arc<Vec<Arc<String>>>;
let mut r_583: Arc<Vec<Arc<String>>>;
let mut x_584: Arc<Vec<Arc<String>>>;
let mut x_585: Arc<Vec<Arc<String>>>;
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
r_502 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o33(x_493.clone(), t_487.clone(), t_486);
} else {
r_502 = t_486;
}
x_503 = r_502;
t_504 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_505 = k_strata_types_RoleId_eq_72a603d0_u(t_487.f_1.clone(), t_504);
if (t_505) != 0 {
r_509 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o34(x_493.clone(), x_503);
} else {
r_509 = x_503;
}
x_510 = r_509;
{ let __nm_s = t_487.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
let mut v_511: Tstrata_types_ObjectTypeId;
v_511 = __f0.clone();
r_518 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o35(a0.clone(), v_511);
}
__nm_Tstrata_types_Resource::C4(__f0) => {
let mut t_517: Tstd_Map_32c06dab;
t_517 = k_strata_kernel_ledger_policy_fields_b1f74f63(0u8);
r_518 = Tstd_Option_2433a560 { v: Arc::new(__nm_Tstd_Option_2433a560::C1(t_517)) };
}
_ => {
r_518 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0c13e0f1();
}
}
}
x_519 = r_518;
{ let __nm_s = t_487.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
let mut v_520: Tstrata_types_ObjectTypeId;
v_520 = __f0.clone();
r_532 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o10(a0.clone(), v_520, x_493.clone(), x_510);
}
_ => {
r_532 = x_510;
}
}
}
x_533 = r_532;
x_534 = k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u(a0.clone(), t_487.clone(), x_493.clone(), x_533);
{ let __nm_s = t_487.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C2 => {
r_537 = 1u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_537 = 1u8;
}
_ => {
r_537 = 0u8;
}
}
}
x_538 = r_537;
t_539 = k_std_set_elements_39aac489(t_487.f_3.clone());
t_540 = x_534;
t_542 = 0u64;
t_543 = (t_539.len() as u64);
'l_L_544: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
let mut t_541: Tstrata_types_Action;
let mut r_545: u8;
let mut t_546: u8;
let mut t_547: u8;
let mut r_555: Arc<Vec<Arc<String>>>;
let mut x_556: Arc<Vec<Arc<String>>>;
if ((((t_542) >= (t_543)) as u8)) != 0 {
break 'l_L_544;
} else {
}
t_541 = t_539[__nm_ix(t_542)].clone();
{ let __nm_s = t_541.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Action::C4 => {
r_545 = 1u8;
}
_ => {
r_545 = 0u8;
}
}
}
t_546 = (((x_538) == (r_545)) as u8);
t_547 = ((t_546) ^ (1u8));
if (t_547) != 0 {
r_555 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o36(x_493.clone(), t_541, t_540);
} else {
r_555 = t_540;
}
x_556 = r_555;
t_540 = x_556;
t_542 = (t_542).wrapping_add(1u64);
}
x_557 = t_540;
{ let __nm_s = t_487.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_583 = x_557;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_558: Tstrata_types_Expr;
v_558 = __f0.clone();
r_583 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o11(x_519, x_2.clone(), a0.clone(), t_487, v_558, x_493, x_557);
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
let mut t_589: Tstrata_types_WorkflowDef;
let mut t_593: Arc<String>;
let mut t_594: Arc<String>;
let mut x_595: Arc<String>;
let mut t_596: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_597: Tstd_Option_c840c1c2;
let mut r_873: Arc<Vec<Arc<String>>>;
let mut x_874: Arc<Vec<Arc<String>>>;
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
r_873 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o37(x_595, t_589, t_588);
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_603: Tstrata_types_ObjectTypeDef;
v_603 = __f0;
r_873 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o12(v_603, t_589, x_595, t_588, x_2.clone(), a0.clone());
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
let mut t_879: Tstrata_types_QueryDef;
let mut t_883: Arc<String>;
let mut t_884: Arc<String>;
let mut x_885: Arc<String>;
let mut t_886: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_887: Tstd_Option_c840c1c2;
let mut r_928: Arc<Vec<Arc<String>>>;
let mut x_929: Arc<Vec<Arc<String>>>;
if ((((t_880) >= (t_881)) as u8)) != 0 {
break 'l_L_882;
} else {
}
t_879 = t_877[__nm_ix(t_880)].clone();
t_883 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kd7c3c568();
t_884 = t_879.f_0.f_0.clone();
x_885 = __nm_cat(t_883, &*{t_884});
t_886 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_887 = k_std_map_get_72d7be2b_u(t_886, a0.f_1.clone(), t_879.f_1.clone());
{ let __nm_s = t_887;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_928 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o38(x_885, t_879, t_878);
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_893: Tstrata_types_ObjectTypeDef;
v_893 = __f0;
r_928 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o19(v_893, t_879, x_2.clone(), a0.clone(), t_878, x_885);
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
let mut t_935: Tstrata_types_ViewDef;
let mut t_939: Arc<String>;
let mut t_940: Arc<String>;
let mut x_941: Arc<String>;
let mut t_942: Arc<String>;
let mut t_943: u8;
let mut t_944: u8;
let mut r_948: Arc<Vec<Arc<String>>>;
let mut x_949: Arc<Vec<Arc<String>>>;
let mut t_950: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_951: u8;
let mut r_958: Arc<Vec<Arc<String>>>;
let mut x_959: Arc<Vec<Arc<String>>>;
let mut t_960: Arc<Vec<Tstd_Tuple2_12d38a66>>;
let mut t_961: Arc<Vec<Arc<String>>>;
let mut t_963: u64;
let mut t_964: u64;
let mut x_1162: Arc<Vec<Arc<String>>>;
let mut t_1163: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1164: Tstd_Set_284063f7;
if ((((t_936) >= (t_937)) as u8)) != 0 {
break 'l_L_938;
} else {
}
t_935 = t_931[__nm_ix(t_936)].clone();
t_939 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf09345c3();
t_940 = t_935.f_0.f_0.clone();
x_941 = __nm_cat(t_939, &*{t_940});
t_942 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_k499930fe();
t_943 = k_std_str_starts_with_27c40306_u(t_935.f_1.clone(), t_942);
t_944 = ((t_943) ^ (1u8));
if (t_944) != 0 {
r_948 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o39(x_941.clone(), t_934.clone());
} else {
r_948 = t_934.f_0;
}
x_949 = r_948;
t_950 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_951 = k_std_set_has_d3ea80de_u(t_950, t_934.f_1.clone(), t_935.f_1.clone());
if (t_951) != 0 {
r_958 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o40(x_941.clone(), t_935.clone(), x_949);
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
let mut t_962: Tstd_Tuple2_12d38a66;
let mut t_966: Arc<String>;
let mut t_967: Arc<String>;
let mut x_968: Arc<String>;
let mut t_969: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut t_970: Tstrata_types_QueryId;
let mut t_971: Tstd_Option_deb6976a;
let mut r_1159: Arc<Vec<Arc<String>>>;
let mut x_1160: Arc<Vec<Arc<String>>>;
let mut x_1161: Arc<Vec<Arc<String>>>;
if ((((t_963) >= (t_964)) as u8)) != 0 {
break 'l_L_965;
} else {
}
t_962 = t_960[__nm_ix(t_963)].clone();
t_966 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f();
t_967 = __nm_cat(x_941.clone(), &*{t_966});
x_968 = __nm_cat(t_967, &*{t_962.f_0.clone()});
t_969 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_970 = t_962.f_1.f_0.clone();
t_971 = k_std_map_get_44a7418e_u(t_969, a0.f_8.clone(), t_970);
{ let __nm_s = t_971;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_1159 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o41(x_968, t_962, t_961);
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
let mut v_977: Tstrata_types_QueryDef;
v_977 = __f0;
r_1159 = k_strata_kernel_schema_TenantSchema_proble_9329b14f_o20(v_977, t_962, t_961, x_968, a0.clone(), t_935.clone());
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
let mut t_1168: Tstrata_types_ObjectTypeDef;
let mut x_1172: Arc<Vec<Arc<String>>>;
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

pub fn k_strata_kernel_schema_TenantSchema_set_ro_2ac51eba_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_RoleId, mut a2: Arc<Vec<Tstrata_types_Permission>>) -> Tstrata_types_TenantSchema {
let mut r_1: Tstd_Map_31574068;
let mut x_2: Tstd_Map_31574068;
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: u8;
let mut r_8: Tstd_Map_31574068;
let mut x_9: Tstd_Map_31574068;
let mut t_10: Big;
let mut t_11: Big;
let mut t_12: u8;
let mut r_13: Tstd_Option_d6ed177d;
let mut x_14: Tstd_Option_d6ed177d;
{ let __nm_s = a0.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d6ed177d::C0 => {
r_1 = k_std_map_empty_91e5b045();
}
__nm_Tstd_Option_d6ed177d::C1(__f0) => {
let mut v_0: Tstd_Map_31574068;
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
let mut t_6: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
t_6 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
r_8 = k_std_map_remove_d64c36e7_u(t_6, x_2, a1);
} else {
let mut t_7: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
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

fn k_strata_kernel_transition_apply_change_fec3a354_u_k1998519f__nm_init() -> Tstd_Option_eb5e3c8e {
return Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) };
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k1998519f() -> Tstd_Option_eb5e3c8e { __nm_konst(7786168966237674590u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k1998519f", k_strata_kernel_transition_apply_change_fec3a354_u_k1998519f__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k19c9f4e3__nm_init() -> Tstd_Option_ebc7eed1 {
return Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) };
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k19c9f4e3() -> Tstd_Option_ebc7eed1 { __nm_konst(4333390233001936894u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k19c9f4e3", k_strata_kernel_transition_apply_change_fec3a354_u_k19c9f4e3__nm_init) }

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

fn k_strata_kernel_transition_apply_change_fec3a354_u_k8c41b6b5__nm_init() -> Tstd_Option_c9be13ba {
return Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C0) };
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k8c41b6b5() -> Tstd_Option_c9be13ba { __nm_konst(18277211580210233079u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k8c41b6b5", k_strata_kernel_transition_apply_change_fec3a354_u_k8c41b6b5__nm_init) }

fn k_strata_kernel_transition_apply_change_fec3a354_u_k910969a8__nm_init() -> Arc<String> {
return Arc::new(String::from("remove operation "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_k910969a8() -> Arc<String> { __nm_konst(1605939236293033284u64, "k_strata_kernel_transition_apply_change_fec3a354_u_k910969a8", k_strata_kernel_transition_apply_change_fec3a354_u_k910969a8__nm_init) }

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

fn k_strata_kernel_transition_apply_change_fec3a354_u_ke19707ea__nm_init() -> Arc<String> {
return Arc::new(String::from("define operation "));
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_ke19707ea() -> Arc<String> { __nm_konst(12925434570626730591u64, "k_strata_kernel_transition_apply_change_fec3a354_u_ke19707ea", k_strata_kernel_transition_apply_change_fec3a354_u_ke19707ea__nm_init) }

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

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_o0(mut a0: Tstrata_types_TenantSchema, mut v_0: Tstrata_types_ObjectTypeId, mut v_1: Arc<String>) -> Tstd_Tuple2_19b4253f {
let mut t_2: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_3: Tstd_Option_c840c1c2;
let mut r_14: Tstrata_types_ObjectTypeDef;
let mut x_15: Tstrata_types_ObjectTypeDef;
let mut t_16: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut x_17: Tstd_Map_8000f1a8;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Tstrata_types_Result_bf59562b;
let mut t_21: Tstrata_types_TenantSchema;
let mut r_882: Tstd_Tuple2_19b4253f;
t_2 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_3 = k_std_map_get_72d7be2b_u(t_2, a0.f_1.clone(), v_0.clone());
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
let mut t_4: Tstd_Map_32c06dab;
let mut t_5: Tstd_Map_59763ed2;
let mut t_6: Tstd_Option_477ee66a;
let mut t_7: Tstd_Option_e79a6ca2;
let mut t_8: Tstd_Option_e67dac91;
let mut t_9: Tstd_Option_e67dac91;
let mut t_10: Tstd_Option_c9be13ba;
let mut t_11: Tstd_Option_a1c65d1b;
let mut t_12: Tstd_Option_eb5e3c8e;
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
let mut v_13: Tstrata_types_ObjectTypeDef;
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
return r_882;
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_o1(mut a0: Tstrata_types_TenantSchema, mut v_22: Tstrata_types_ObjectTypeId, mut v_23: Tstrata_types_FieldDef) -> Tstd_Tuple2_19b4253f {
let mut t_24: Tstrata_types_Result_e536e12a;
let mut r_47: Tstd_Tuple2_19b4253f;
let mut r_882: Tstd_Tuple2_19b4253f;
t_24 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_22.clone());
{ let __nm_s = t_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
let mut v_25: Tstrata_types_ObjectTypeDef;
let mut t_26: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut x_27: Tstd_Option_0e9265c3;
let mut t_28: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut x_29: Tstd_Map_32c06dab;
let mut x_30: Tstrata_types_ObjectTypeDef;
let mut x_31: Tstrata_types_TenantSchema;
let mut r_43: Arc<String>;
let mut t_44: Tstrata_types_Result_bf59562b;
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
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
t_32 = k_strata_kernel_transition_apply_change_fec3a354_u_k6305a851();
t_33 = __nm_cat(t_32, &*{v_22.f_0});
t_34 = k_strata_kernel_transition_apply_change_fec3a354_u_kbad1f2ba();
t_35 = __nm_cat(t_33, &*{t_34});
t_36 = v_23.f_0.f_0;
r_43 = __nm_cat(t_35, &*{t_36});
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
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
let mut v_45: Arc<String>;
let mut t_46: Tstrata_types_Result_bf59562b;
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
return r_882;
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_o10(mut a0: Tstrata_types_TenantSchema, mut v_230: Tstrata_types_QueryId) -> Tstd_Tuple2_19b4253f {
let mut t_231: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut t_232: u8;
let mut r_242: Tstd_Tuple2_19b4253f;
let mut r_882: Tstd_Tuple2_19b4253f;
t_231 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_232 = k_std_map_has_68c960c3_u(t_231, a0.f_8.clone(), v_230.clone());
if (t_232) != 0 {
let mut t_233: Arc<String>;
let mut t_234: Arc<String>;
let mut t_235: Tstrata_types_Result_bf59562b;
let mut t_236: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut t_237: Tstd_Map_83000ed9;
let mut t_238: Tstrata_types_TenantSchema;
t_233 = k_strata_kernel_transition_apply_change_fec3a354_u_k0a651fc5();
t_234 = __nm_cat(t_233, &*{v_230.f_0.clone()});
t_235 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_234)) };
t_236 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_237 = k_std_map_remove_efe48f0d_u(t_236, a0.f_8, v_230);
t_238 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: t_237, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_242 = Tstd_Tuple2_19b4253f { f_0: t_235, f_1: t_238 };
} else {
let mut t_239: Arc<String>;
let mut t_240: Arc<String>;
let mut t_241: Tstrata_types_Result_bf59562b;
t_239 = k_strata_kernel_transition_apply_change_fec3a354_u_k555bae5a();
t_240 = __nm_cat(t_239, &*{v_230.f_0});
t_241 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_240)) };
r_242 = Tstd_Tuple2_19b4253f { f_0: t_241, f_1: a0 };
}
r_882 = r_242;
return r_882;
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_o11(mut a0: Tstrata_types_TenantSchema, mut v_251: Tstrata_types_ViewId) -> Tstd_Tuple2_19b4253f {
let mut t_252: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>;
let mut t_253: u8;
let mut r_263: Tstd_Tuple2_19b4253f;
let mut r_882: Tstd_Tuple2_19b4253f;
t_252 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_253 = k_std_map_has_eacd6021_u(t_252, a0.f_9.clone(), v_251.clone());
if (t_253) != 0 {
let mut t_254: Arc<String>;
let mut t_255: Arc<String>;
let mut t_256: Tstrata_types_Result_bf59562b;
let mut t_257: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>;
let mut t_258: Tstd_Map_2cf67cf9;
let mut t_259: Tstrata_types_TenantSchema;
t_254 = k_strata_kernel_transition_apply_change_fec3a354_u_k7fe1137f();
t_255 = __nm_cat(t_254, &*{v_251.f_0.clone()});
t_256 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_255)) };
t_257 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_258 = k_std_map_remove_bd8bf77f_u(t_257, a0.f_9, v_251);
t_259 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: t_258, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_263 = Tstd_Tuple2_19b4253f { f_0: t_256, f_1: t_259 };
} else {
let mut t_260: Arc<String>;
let mut t_261: Arc<String>;
let mut t_262: Tstrata_types_Result_bf59562b;
t_260 = k_strata_kernel_transition_apply_change_fec3a354_u_k4d211043();
t_261 = __nm_cat(t_260, &*{v_251.f_0});
t_262 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_261)) };
r_263 = Tstd_Tuple2_19b4253f { f_0: t_262, f_1: a0 };
}
r_882 = r_263;
return r_882;
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_o12(mut a0: Tstrata_types_TenantSchema, mut v_264: Tstrata_types_TriggerDef) -> Tstd_Tuple2_19b4253f {
let mut r_271: Tstd_Option_ebc7eed1;
let mut x_272: Tstd_Option_ebc7eed1;
let mut t_273: Arc<String>;
let mut t_274: Arc<String>;
let mut t_275: Arc<String>;
let mut t_276: Tstrata_types_Result_bf59562b;
let mut t_277: Tstrata_types_TenantSchema;
let mut r_882: Tstd_Tuple2_19b4253f;
{ let __nm_s = a0.f_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ebc7eed1::C0 => {
let mut t_265: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>;
let mut t_266: Tstd_Map_a25d6b91;
let mut t_267: Tstd_Map_a25d6b91;
t_265 = { (Arc::new(move |_a0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { k_strata_types_TriggerId_cmp_3c6b0246(_a0) }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>) };
t_266 = k_std_map_empty_2954f082();
t_267 = k_std_map_insert_c0c5a642_u(t_265, t_266, v_264.f_0.clone(), v_264.clone());
r_271 = Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C1(t_267)) };
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
let mut v_268: Tstd_Map_a25d6b91;
let mut t_269: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>;
let mut t_270: Tstd_Map_a25d6b91;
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
return r_882;
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_o13(mut a0: Tstrata_types_TenantSchema, mut v_278: Tstrata_types_TriggerId) -> Tstd_Tuple2_19b4253f {
let mut r_281: Tstd_Option_39bada3f;
let mut x_282: Tstd_Option_39bada3f;
let mut r_290: Tstd_Option_ebc7eed1;
let mut x_291: Tstd_Option_ebc7eed1;
let mut r_301: Tstd_Tuple2_19b4253f;
let mut r_882: Tstd_Tuple2_19b4253f;
{ let __nm_s = a0.f_10.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_281 = k_strata_kernel_transition_apply_change_fec3a354_u_k9b212e16();
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
let mut v_279: Tstd_Map_a25d6b91;
let mut t_280: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>;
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
let mut v_283: Tstd_Map_a25d6b91;
let mut t_284: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>;
let mut x_285: Tstd_Map_a25d6b91;
let mut t_286: Big;
let mut t_287: Big;
let mut t_288: u8;
let mut r_289: Tstd_Option_ebc7eed1;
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
let mut t_292: Arc<String>;
let mut t_293: Arc<String>;
let mut t_294: Tstrata_types_Result_bf59562b;
let mut t_295: Tstrata_types_TenantSchema;
t_292 = k_strata_kernel_transition_apply_change_fec3a354_u_k1960cb11();
t_293 = __nm_cat(t_292, &*{v_278.f_0});
t_294 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_293)) };
t_295 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: x_291, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_301 = Tstd_Tuple2_19b4253f { f_0: t_294, f_1: t_295 };
}
__nm_Tstd_Option_39bada3f::C1(__f0) => {
let mut t_297: Arc<String>;
let mut t_298: Arc<String>;
let mut t_299: Tstrata_types_Result_bf59562b;
let mut t_300: Tstrata_types_TenantSchema;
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
return r_882;
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_o14(mut a0: Tstrata_types_TenantSchema, mut v_302: Tstrata_types_AutomationDef) -> Tstd_Tuple2_19b4253f {
let mut r_309: Tstd_Option_cd1e9084;
let mut x_310: Tstd_Option_cd1e9084;
let mut t_311: Arc<String>;
let mut t_312: Arc<String>;
let mut t_313: Arc<String>;
let mut t_314: Tstrata_types_Result_bf59562b;
let mut t_315: Tstrata_types_TenantSchema;
let mut r_882: Tstd_Tuple2_19b4253f;
{ let __nm_s = a0.f_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd1e9084::C0 => {
let mut t_303: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>;
let mut t_304: Tstd_Map_2d8a65c3;
let mut t_305: Tstd_Map_2d8a65c3;
t_303 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_304 = k_std_map_empty_6e5998d2();
t_305 = k_std_map_insert_7e1520b1_u(t_303, t_304, v_302.f_0.clone(), v_302.clone());
r_309 = Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C1(t_305)) };
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
let mut v_306: Tstd_Map_2d8a65c3;
let mut t_307: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>;
let mut t_308: Tstd_Map_2d8a65c3;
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
return r_882;
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_o15(mut a0: Tstrata_types_TenantSchema, mut v_316: Tstrata_types_WorkflowId) -> Tstd_Tuple2_19b4253f {
let mut r_319: u8;
let mut r_362: Tstd_Tuple2_19b4253f;
let mut r_882: Tstd_Tuple2_19b4253f;
{ let __nm_s = a0.f_11.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_319 = 0u8;
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
let mut v_317: Tstd_Map_2d8a65c3;
let mut t_318: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>;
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
let mut r_321: Arc<Vec<Tstrata_types_TriggerDef>>;
let mut t_322: Tstd_Option_39bada3f;
let mut t_323: Tstd_Option_39bada3f;
let mut t_325: u64;
let mut t_326: u64;
let mut x_332: Tstd_Option_39bada3f;
let mut r_358: Tstd_Tuple2_19b4253f;
{ let __nm_s = a0.f_10.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_321 = k_strata_kernel_transition_apply_change_fec3a354_u_k4e4fe4a5();
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
let mut v_320: Tstd_Map_a25d6b91;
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
let mut t_324: Tstrata_types_TriggerDef;
let mut r_331: Tstd_Option_39bada3f;
if ((((t_325) >= (t_326)) as u8)) != 0 {
break 'l_L_327;
} else {
}
t_324 = r_321[__nm_ix(t_325)].clone();
{ let __nm_s = t_323.clone();
match &*__nm_s.v {
__nm_Tstd_Option_39bada3f::C0 => {
let mut t_328: u8;
let mut r_329: Tstd_Option_39bada3f;
t_328 = k_strata_types_WorkflowId_eq_48098d37_u(t_324.f_3.clone(), v_316.clone());
if (t_328) != 0 {
r_329 = Tstd_Option_39bada3f { v: Arc::new(__nm_Tstd_Option_39bada3f::C1(t_324)) };
} else {
r_329 = k_strata_kernel_transition_apply_change_fec3a354_u_k9b212e16();
}
r_331 = r_329;
}
__nm_Tstd_Option_39bada3f::C1(__f0) => {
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
let mut r_335: Tstd_Option_83b42bd5;
let mut x_336: Tstd_Option_83b42bd5;
let mut r_344: Tstd_Option_cd1e9084;
let mut x_345: Tstd_Option_cd1e9084;
let mut t_346: Arc<String>;
let mut t_347: Arc<String>;
let mut t_348: Tstrata_types_Result_bf59562b;
let mut t_349: Tstrata_types_TenantSchema;
{ let __nm_s = a0.f_11.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_335 = k_strata_kernel_transition_apply_change_fec3a354_u_k09285e52();
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
let mut v_333: Tstd_Map_2d8a65c3;
let mut t_334: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>;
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
let mut v_337: Tstd_Map_2d8a65c3;
let mut t_338: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>;
let mut x_339: Tstd_Map_2d8a65c3;
let mut t_340: Big;
let mut t_341: Big;
let mut t_342: u8;
let mut r_343: Tstd_Option_cd1e9084;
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
let mut v_350: Tstrata_types_TriggerDef;
let mut t_351: Arc<String>;
let mut t_352: Arc<String>;
let mut t_353: Arc<String>;
let mut t_354: Arc<String>;
let mut t_355: Arc<String>;
let mut t_356: Arc<String>;
let mut t_357: Tstrata_types_Result_bf59562b;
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
let mut t_359: Arc<String>;
let mut t_360: Arc<String>;
let mut t_361: Tstrata_types_Result_bf59562b;
t_359 = k_strata_kernel_transition_apply_change_fec3a354_u_k31dbc251();
t_360 = __nm_cat(t_359, &*{v_316.f_0});
t_361 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_360)) };
r_362 = Tstd_Tuple2_19b4253f { f_0: t_361, f_1: a0 };
}
r_882 = r_362;
return r_882;
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_o16(mut a0: Tstrata_types_TenantSchema, mut v_363: Tstrata_types_TenantOperationDef) -> Tstd_Tuple2_19b4253f {
let mut r_370: Tstd_Option_3723395b;
let mut x_371: Tstd_Option_3723395b;
let mut t_372: Arc<String>;
let mut t_373: Arc<String>;
let mut t_374: Arc<String>;
let mut t_375: Tstrata_types_Result_bf59562b;
let mut t_376: Tstrata_types_TenantSchema;
let mut r_882: Tstd_Tuple2_19b4253f;
{ let __nm_s = a0.f_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
let mut t_364: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>;
let mut t_365: Tstd_Map_4319e4a8;
let mut t_366: Tstd_Map_4319e4a8;
t_364 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
t_365 = k_std_map_empty_40674507();
t_366 = k_std_map_insert_80c0a0e4_u(t_364, t_365, v_363.f_0.clone(), v_363.clone());
r_370 = Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C1(t_366)) };
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
let mut v_367: Tstd_Map_4319e4a8;
let mut t_368: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>;
let mut t_369: Tstd_Map_4319e4a8;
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
return r_882;
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_o17(mut a0: Tstrata_types_TenantSchema, mut v_377: Tstrata_types_TenantOperationId) -> Tstd_Tuple2_19b4253f {
let mut r_380: Tstd_Option_113152d7;
let mut x_381: Tstd_Option_113152d7;
let mut r_389: Tstd_Option_3723395b;
let mut x_390: Tstd_Option_3723395b;
let mut r_400: Tstd_Tuple2_19b4253f;
let mut r_882: Tstd_Tuple2_19b4253f;
{ let __nm_s = a0.f_12.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3723395b::C0 => {
r_380 = k_strata_kernel_transition_apply_change_fec3a354_u_k5a9f77b2();
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
let mut v_378: Tstd_Map_4319e4a8;
let mut t_379: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>;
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
let mut v_382: Tstd_Map_4319e4a8;
let mut t_383: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>;
let mut x_384: Tstd_Map_4319e4a8;
let mut t_385: Big;
let mut t_386: Big;
let mut t_387: u8;
let mut r_388: Tstd_Option_3723395b;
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
let mut t_391: Arc<String>;
let mut t_392: Arc<String>;
let mut t_393: Tstrata_types_Result_bf59562b;
let mut t_394: Tstrata_types_TenantSchema;
t_391 = k_strata_kernel_transition_apply_change_fec3a354_u_k5a8b0308();
t_392 = __nm_cat(t_391, &*{v_377.f_0});
t_393 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_392)) };
t_394 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: x_390, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_400 = Tstd_Tuple2_19b4253f { f_0: t_393, f_1: t_394 };
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
let mut t_396: Arc<String>;
let mut t_397: Arc<String>;
let mut t_398: Tstrata_types_Result_bf59562b;
let mut t_399: Tstrata_types_TenantSchema;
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
return r_882;
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_o18(mut a0: Tstrata_types_TenantSchema, mut v_401: Tstrata_types_ObjectTypeId, mut v_402: Tstrata_types_UniqueDef) -> Tstd_Tuple2_19b4253f {
let mut t_403: Tstrata_types_Result_e536e12a;
let mut r_424: Tstd_Tuple2_19b4253f;
let mut r_882: Tstd_Tuple2_19b4253f;
t_403 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_401.clone());
{ let __nm_s = t_403;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
let mut v_404: Tstrata_types_ObjectTypeDef;
let mut r_411: Tstd_Option_c9be13ba;
let mut x_412: Tstd_Option_c9be13ba;
let mut x_413: Tstrata_types_ObjectTypeDef;
let mut x_414: Tstrata_types_TenantSchema;
let mut t_415: Arc<String>;
let mut t_416: Arc<String>;
let mut t_417: Arc<String>;
let mut t_418: Arc<String>;
let mut t_419: Arc<String>;
let mut t_420: Arc<String>;
let mut t_421: Tstrata_types_Result_bf59562b;
v_404 = __f0;
{ let __nm_s = v_404.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c9be13ba::C0 => {
let mut t_405: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>;
let mut t_406: Tstd_Map_0cc11342;
let mut t_407: Tstd_Map_0cc11342;
t_405 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_406 = k_std_map_empty_74140bed();
t_407 = k_std_map_insert_15326956_u(t_405, t_406, v_402.f_0.clone(), v_402.clone());
r_411 = Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C1(t_407)) };
}
__nm_Tstd_Option_c9be13ba::C1(__f0) => {
let mut v_408: Tstd_Map_0cc11342;
let mut t_409: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>;
let mut t_410: Tstd_Map_0cc11342;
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
let mut v_422: Arc<String>;
let mut t_423: Tstrata_types_Result_bf59562b;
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
return r_882;
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_o19(mut a0: Tstrata_types_TenantSchema, mut v_425: Tstrata_types_ObjectTypeId, mut v_426: Tstrata_types_ConstraintId) -> Tstd_Tuple2_19b4253f {
let mut t_427: Tstrata_types_Result_e536e12a;
let mut r_460: Tstd_Tuple2_19b4253f;
let mut r_882: Tstd_Tuple2_19b4253f;
t_427 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_425.clone());
{ let __nm_s = t_427;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
let mut v_428: Tstrata_types_ObjectTypeDef;
let mut r_431: Tstd_Option_6ec737ea;
let mut x_432: Tstd_Option_6ec737ea;
let mut r_440: Tstd_Option_c9be13ba;
let mut x_441: Tstd_Option_c9be13ba;
let mut x_442: Tstrata_types_ObjectTypeDef;
let mut x_443: Tstrata_types_TenantSchema;
let mut r_457: Tstd_Tuple2_19b4253f;
v_428 = __f0;
{ let __nm_s = v_428.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c9be13ba::C0 => {
r_431 = k_strata_kernel_transition_apply_change_fec3a354_u_k5d570ab3();
}
__nm_Tstd_Option_c9be13ba::C1(__f0) => {
let mut v_429: Tstd_Map_0cc11342;
let mut t_430: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>;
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
let mut v_433: Tstd_Map_0cc11342;
let mut t_434: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>;
let mut x_435: Tstd_Map_0cc11342;
let mut t_436: Big;
let mut t_437: Big;
let mut t_438: u8;
let mut r_439: Tstd_Option_c9be13ba;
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
let mut t_444: Arc<String>;
let mut t_445: Arc<String>;
let mut t_446: Arc<String>;
let mut t_447: Arc<String>;
let mut t_448: Arc<String>;
let mut t_449: Tstrata_types_Result_bf59562b;
t_444 = k_strata_kernel_transition_apply_change_fec3a354_u_k7b1d74d2();
t_445 = __nm_cat(t_444, &*{v_425.f_0});
t_446 = k_strata_kernel_transition_apply_change_fec3a354_u_kbad1f2ba();
t_447 = __nm_cat(t_445, &*{t_446});
t_448 = __nm_cat(t_447, &*{v_426.f_0});
t_449 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_448)) };
r_457 = Tstd_Tuple2_19b4253f { f_0: t_449, f_1: x_443 };
}
__nm_Tstd_Option_6ec737ea::C1(__f0) => {
let mut t_451: Arc<String>;
let mut t_452: Arc<String>;
let mut t_453: Arc<String>;
let mut t_454: Arc<String>;
let mut t_455: Arc<String>;
let mut t_456: Tstrata_types_Result_bf59562b;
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
let mut v_458: Arc<String>;
let mut t_459: Tstrata_types_Result_bf59562b;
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
return r_882;
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_o2(mut a0: Tstrata_types_TenantSchema, mut v_48: Tstrata_types_ObjectTypeId, mut v_51: Tstrata_types_ObjectTypeId, mut v_52: Tstrata_types_OnDelete, mut v_49: Tstrata_types_FieldId, mut v_50: Arc<String>, mut v_53: u8) -> Tstd_Tuple2_19b4253f {
let mut t_54: Tstrata_types_Result_e536e12a;
let mut r_78: Tstd_Tuple2_19b4253f;
let mut r_882: Tstd_Tuple2_19b4253f;
t_54 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_48.clone());
{ let __nm_s = t_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
let mut v_55: Tstrata_types_ObjectTypeDef;
let mut t_56: Tstrata_types_FieldType;
let mut t_57: Tstd_Option_28e54c83;
let mut t_58: Tstd_Option_28e54c83;
let mut t_59: Tstd_Option_d492c3dc;
let mut t_60: Tstd_Option_256324a5;
let mut t_61: Tstd_Option_28e54c83;
let mut x_62: Tstrata_types_FieldDef;
let mut t_63: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut x_64: Tstd_Map_32c06dab;
let mut x_65: Tstrata_types_ObjectTypeDef;
let mut x_66: Tstrata_types_TenantSchema;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Tstrata_types_Result_bf59562b;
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
let mut v_76: Arc<String>;
let mut t_77: Tstrata_types_Result_bf59562b;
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
return r_882;
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_o3(mut a0: Tstrata_types_TenantSchema, mut v_79: Tstrata_types_ObjectTypeId, mut v_80: Tstrata_types_FieldId) -> Tstd_Tuple2_19b4253f {
let mut t_81: Tstrata_types_Result_e536e12a;
let mut r_105: Tstd_Tuple2_19b4253f;
let mut r_882: Tstd_Tuple2_19b4253f;
t_81 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_79.clone());
{ let __nm_s = t_81;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
let mut v_82: Tstrata_types_ObjectTypeDef;
let mut t_83: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_84: Tstd_Option_0e9265c3;
let mut r_102: Tstd_Tuple2_19b4253f;
v_82 = __f0;
t_83 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_84 = k_std_map_get_57f6cd71_u(t_83, v_82.f_2.clone(), v_80.clone());
{ let __nm_s = t_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Tstrata_types_Result_bf59562b;
t_85 = k_strata_kernel_transition_apply_change_fec3a354_u_k64c7498d();
t_86 = __nm_cat(t_85, &*{v_79.f_0});
t_87 = k_strata_kernel_transition_apply_change_fec3a354_u_kbad1f2ba();
t_88 = __nm_cat(t_86, &*{t_87});
t_89 = __nm_cat(t_88, &*{v_80.f_0});
t_90 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_89)) };
r_102 = Tstd_Tuple2_19b4253f { f_0: t_90, f_1: a0 };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut t_92: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut x_93: Tstd_Map_32c06dab;
let mut x_94: Tstrata_types_ObjectTypeDef;
let mut x_95: Tstrata_types_TenantSchema;
let mut t_96: Arc<String>;
let mut t_97: Arc<String>;
let mut t_98: Arc<String>;
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Tstrata_types_Result_bf59562b;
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
let mut v_103: Arc<String>;
let mut t_104: Tstrata_types_Result_bf59562b;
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
return r_882;
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_o4(mut a0: Tstrata_types_TenantSchema, mut v_106: Tstrata_types_ObjectTypeId, mut v_107: Tstrata_types_ConstraintDef) -> Tstd_Tuple2_19b4253f {
let mut t_108: Tstrata_types_Result_e536e12a;
let mut r_123: Tstd_Tuple2_19b4253f;
let mut r_882: Tstd_Tuple2_19b4253f;
t_108 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_106.clone());
{ let __nm_s = t_108;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
let mut v_109: Tstrata_types_ObjectTypeDef;
let mut t_110: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>;
let mut x_111: Tstd_Map_59763ed2;
let mut x_112: Tstrata_types_ObjectTypeDef;
let mut x_113: Tstrata_types_TenantSchema;
let mut t_114: Arc<String>;
let mut t_115: Arc<String>;
let mut t_116: Arc<String>;
let mut t_117: Arc<String>;
let mut t_118: Arc<String>;
let mut t_119: Arc<String>;
let mut t_120: Tstrata_types_Result_bf59562b;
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
let mut v_121: Arc<String>;
let mut t_122: Tstrata_types_Result_bf59562b;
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
return r_882;
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_o5(mut a0: Tstrata_types_TenantSchema, mut v_124: Tstrata_types_ObjectTypeId, mut v_125: Tstrata_types_ConstraintId) -> Tstd_Tuple2_19b4253f {
let mut t_126: Tstrata_types_Result_e536e12a;
let mut r_149: Tstd_Tuple2_19b4253f;
let mut r_882: Tstd_Tuple2_19b4253f;
t_126 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_124.clone());
{ let __nm_s = t_126;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
let mut v_127: Tstrata_types_ObjectTypeDef;
let mut t_128: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>;
let mut t_129: u8;
let mut r_146: Tstd_Tuple2_19b4253f;
v_127 = __f0;
t_128 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_129 = k_std_map_has_30de03b5_u(t_128, v_127.f_3.clone(), v_125.clone());
if (t_129) != 0 {
let mut t_130: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>;
let mut x_131: Tstd_Map_59763ed2;
let mut x_132: Tstrata_types_ObjectTypeDef;
let mut x_133: Tstrata_types_TenantSchema;
let mut t_134: Arc<String>;
let mut t_135: Arc<String>;
let mut t_136: Arc<String>;
let mut t_137: Arc<String>;
let mut t_138: Arc<String>;
let mut t_139: Tstrata_types_Result_bf59562b;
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
let mut t_140: Arc<String>;
let mut t_141: Arc<String>;
let mut t_142: Arc<String>;
let mut t_143: Arc<String>;
let mut t_144: Arc<String>;
let mut t_145: Tstrata_types_Result_bf59562b;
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
let mut v_147: Arc<String>;
let mut t_148: Tstrata_types_Result_bf59562b;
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
return r_882;
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_o6(mut v_150: Tstrata_types_RoleDef, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_19b4253f {
let mut t_151: Tstrata_types_RoleId;
let mut t_152: u8;
let mut t_153: Tstrata_types_RoleId;
let mut t_154: u8;
let mut t_155: u8;
let mut r_167: Tstd_Tuple2_19b4253f;
let mut r_882: Tstd_Tuple2_19b4253f;
t_151 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_152 = k_strata_types_RoleId_eq_72a603d0_u(v_150.f_0.clone(), t_151);
t_153 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_154 = k_strata_types_RoleId_eq_72a603d0_u(v_150.f_0.clone(), t_153);
t_155 = ((t_152) | (t_154));
if (t_155) != 0 {
let mut t_156: Arc<String>;
let mut t_157: Arc<String>;
let mut t_158: Arc<String>;
let mut t_159: Tstrata_types_Result_bf59562b;
t_156 = v_150.f_0.f_0;
t_157 = k_strata_kernel_transition_apply_change_fec3a354_u_kd7913e90();
t_158 = __nm_cat(t_156, &*{t_157});
t_159 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_158)) };
r_167 = Tstd_Tuple2_19b4253f { f_0: t_159, f_1: a0 };
} else {
let mut t_160: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut x_161: Tstd_Map_d57eb5a3;
let mut t_162: Arc<String>;
let mut t_163: Arc<String>;
let mut t_164: Arc<String>;
let mut t_165: Tstrata_types_Result_bf59562b;
let mut t_166: Tstrata_types_TenantSchema;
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
return r_882;
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_o7(mut a0: Tstrata_types_TenantSchema, mut v_168: Tstrata_types_RoleId, mut v_169: Arc<Vec<Tstrata_types_Permission>>) -> Tstd_Tuple2_19b4253f {
let mut t_170: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_171: u8;
let mut r_179: Tstd_Tuple2_19b4253f;
let mut r_882: Tstd_Tuple2_19b4253f;
t_170 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_171 = k_std_map_has_17017063_u(t_170, a0.f_2.clone(), v_168.clone());
if (t_171) != 0 {
let mut t_172: Arc<String>;
let mut t_173: Arc<String>;
let mut t_174: Tstrata_types_Result_bf59562b;
let mut t_175: Tstrata_types_TenantSchema;
t_172 = k_strata_kernel_transition_apply_change_fec3a354_u_kcafd1819();
t_173 = __nm_cat(t_172, &*{v_168.f_0.clone()});
t_174 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_173)) };
t_175 = k_strata_kernel_schema_TenantSchema_set_ro_2ac51eba_u(a0, v_168, v_169);
r_179 = Tstd_Tuple2_19b4253f { f_0: t_174, f_1: t_175 };
} else {
let mut t_176: Arc<String>;
let mut t_177: Arc<String>;
let mut t_178: Tstrata_types_Result_bf59562b;
t_176 = k_strata_kernel_transition_apply_change_fec3a354_u_ke8c80253();
t_177 = __nm_cat(t_176, &*{v_168.f_0});
t_178 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_177)) };
r_179 = Tstd_Tuple2_19b4253f { f_0: t_178, f_1: a0 };
}
r_882 = r_179;
return r_882;
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_o8(mut a0: Tstrata_types_TenantSchema, mut v_188: Tstrata_types_PolicyId) -> Tstd_Tuple2_19b4253f {
let mut t_189: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>;
let mut t_190: u8;
let mut r_200: Tstd_Tuple2_19b4253f;
let mut r_882: Tstd_Tuple2_19b4253f;
t_189 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { k_strata_types_PolicyId_cmp_5090e73e(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>) };
t_190 = k_std_map_has_de378564_u(t_189, a0.f_6.clone(), v_188.clone());
if (t_190) != 0 {
let mut t_191: Arc<String>;
let mut t_192: Arc<String>;
let mut t_193: Tstrata_types_Result_bf59562b;
let mut t_194: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>;
let mut t_195: Tstd_Map_c09b7cca;
let mut t_196: Tstrata_types_TenantSchema;
t_191 = k_strata_kernel_transition_apply_change_fec3a354_u_k71d78321();
t_192 = __nm_cat(t_191, &*{v_188.f_0.clone()});
t_193 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_192)) };
t_194 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { k_strata_types_PolicyId_cmp_5090e73e(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>) };
t_195 = k_std_map_remove_fc451507_u(t_194, a0.f_6, v_188);
t_196 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: t_195, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_200 = Tstd_Tuple2_19b4253f { f_0: t_193, f_1: t_196 };
} else {
let mut t_197: Arc<String>;
let mut t_198: Arc<String>;
let mut t_199: Tstrata_types_Result_bf59562b;
t_197 = k_strata_kernel_transition_apply_change_fec3a354_u_k23f48499();
t_198 = __nm_cat(t_197, &*{v_188.f_0});
t_199 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_198)) };
r_200 = Tstd_Tuple2_19b4253f { f_0: t_199, f_1: a0 };
}
r_882 = r_200;
return r_882;
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u_o9(mut a0: Tstrata_types_TenantSchema, mut v_209: Tstrata_types_WorkflowId) -> Tstd_Tuple2_19b4253f {
let mut t_210: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>;
let mut t_211: u8;
let mut r_221: Tstd_Tuple2_19b4253f;
let mut r_882: Tstd_Tuple2_19b4253f;
t_210 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_211 = k_std_map_has_7cb01060_u(t_210, a0.f_7.clone(), v_209.clone());
if (t_211) != 0 {
let mut t_212: Arc<String>;
let mut t_213: Arc<String>;
let mut t_214: Tstrata_types_Result_bf59562b;
let mut t_215: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>;
let mut t_216: Tstd_Map_c971934e;
let mut t_217: Tstrata_types_TenantSchema;
t_212 = k_strata_kernel_transition_apply_change_fec3a354_u_k58d6aa9e();
t_213 = __nm_cat(t_212, &*{v_209.f_0.clone()});
t_214 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_213)) };
t_215 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_216 = k_std_map_remove_42f33e69_u(t_215, a0.f_7, v_209);
t_217 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: t_216, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_221 = Tstd_Tuple2_19b4253f { f_0: t_214, f_1: t_217 };
} else {
let mut t_218: Arc<String>;
let mut t_219: Arc<String>;
let mut t_220: Tstrata_types_Result_bf59562b;
t_218 = k_strata_kernel_transition_apply_change_fec3a354_u_k27271835();
t_219 = __nm_cat(t_218, &*{v_209.f_0});
t_220 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_219)) };
r_221 = Tstd_Tuple2_19b4253f { f_0: t_220, f_1: a0 };
}
r_882 = r_221;
return r_882;
}

fn k_strata_kernel_transition_change_schema_546d09e2_u_k04c66f33__nm_init() -> Tstrata_kernel_rules_Subject {
let mut t_0: Tstd_Option_f8e46209;
let mut t_1: Tstd_Option_f8e46209;
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_1 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
return Tstrata_kernel_rules_Subject { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k04c66f33() -> Tstrata_kernel_rules_Subject { __nm_konst(7063619219762192735u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k04c66f33", k_strata_kernel_transition_change_schema_546d09e2_u_k04c66f33__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_k10390f98__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C17) };
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k10390f98() -> Tstrata_types_ErrorKind { __nm_konst(13954171272965080190u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k10390f98", k_strata_kernel_transition_change_schema_546d09e2_u_k10390f98__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_k2caacd65__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected "));
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k2caacd65() -> Arc<String> { __nm_konst(1777078359959364925u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k2caacd65", k_strata_kernel_transition_change_schema_546d09e2_u_k2caacd65__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_k3a688f71__nm_init() -> Arc<String> {
return Arc::new(String::from(" end (MIG-599)"));
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k3a688f71() -> Arc<String> { __nm_konst(2568511652111191849u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k3a688f71", k_strata_kernel_transition_change_schema_546d09e2_u_k3a688f71__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_k3c24f330__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k3c24f330() -> Arc<String> { __nm_konst(3564998233696277280u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k3c24f330", k_strata_kernel_transition_change_schema_546d09e2_u_k3c24f330__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_k448edf67__nm_init() -> Tstrata_kernel_dependencies_ChangeClass {
return Tstrata_kernel_dependencies_ChangeClass { v: Arc::new(__nm_Tstrata_kernel_dependencies_ChangeClass::C2) };
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k448edf67() -> Tstrata_kernel_dependencies_ChangeClass { __nm_konst(12119106660450550548u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k448edf67", k_strata_kernel_transition_change_schema_546d09e2_u_k448edf67__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_k52e51145__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C4) };
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k52e51145() -> Tstrata_types_Action { __nm_konst(3681368543267132232u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k52e51145", k_strata_kernel_transition_change_schema_546d09e2_u_k52e51145__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_k8a3320c3__nm_init() -> Arc<String> {
return Arc::new(String::from("schema is at version "));
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k8a3320c3() -> Arc<String> { __nm_konst(4734427328836450882u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k8a3320c3", k_strata_kernel_transition_change_schema_546d09e2_u_k8a3320c3__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_k8cf8c652__nm_init() -> Arc<String> {
return Arc::new(String::from("no changes given"));
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_k8cf8c652() -> Arc<String> { __nm_konst(12628186231009809933u64, "k_strata_kernel_transition_change_schema_546d09e2_u_k8cf8c652", k_strata_kernel_transition_change_schema_546d09e2_u_k8cf8c652__nm_init) }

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

fn k_strata_kernel_transition_change_schema_546d09e2_u_ka044cf29__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_ka044cf29() -> Tstd_Option_ac72a09a { __nm_konst(17769670470476431782u64, "k_strata_kernel_transition_change_schema_546d09e2_u_ka044cf29", k_strata_kernel_transition_change_schema_546d09e2_u_ka044cf29__nm_init) }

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

fn k_strata_kernel_transition_change_schema_546d09e2_u_kbd3715f2__nm_init() -> Tstrata_types_Resource {
return Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C2) };
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_kbd3715f2() -> Tstrata_types_Resource { __nm_konst(4092366414973851175u64, "k_strata_kernel_transition_change_schema_546d09e2_u_kbd3715f2", k_strata_kernel_transition_change_schema_546d09e2_u_kbd3715f2__nm_init) }

fn k_strata_kernel_transition_change_schema_546d09e2_u_kd6e9b9c6__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_transition_change_schema_546d09e2_u_kd6e9b9c6() -> Tstrata_types_ErrorKind { __nm_konst(14166702089727554115u64, "k_strata_kernel_transition_change_schema_546d09e2_u_kd6e9b9c6", k_strata_kernel_transition_change_schema_546d09e2_u_kd6e9b9c6__nm_init) }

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

pub fn k_strata_kernel_transition_create_tenant_f30c5cb9_u(mut a0: Tstrata_types_Context, mut a1: Arc<String>, mut a2: Tstrata_types_PrincipalId) -> Tstrata_types_Result_738e0f60 {
let mut x_0: Tstrata_types_StateRevision;
let mut r_2: u8;
let mut r_32: Tstrata_types_Result_738e0f60;
x_0 = Tstrata_types_StateRevision { f_0: 1u64 };
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_2 = 0u8;
}
_ => {
r_2 = 1u8;
}
}
}
if (r_2) != 0 {
r_32 = k_strata_kernel_transition_create_tenant_f30c5cb9_u_k37545ade();
} else {
let mut t_3: Arc<String>;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: u8;
let mut r_31: Tstrata_types_Result_738e0f60;
t_3 = k_std_str_trim_f3b21b62(a1.clone());
t_4 = __nm_bofu(((__nm_sblen(&*{t_3})) as u128));
t_5 = Big::S(0i64);
t_6 = __nm_beq(t_4, t_5);
if (t_6) != 0 {
let mut t_7: Tstrata_types_ErrorKind;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Tstrata_types_DomainError;
t_7 = k_strata_kernel_transition_create_tenant_f30c5cb9_u_kc83ef9cc();
t_8 = k_strata_kernel_transition_create_tenant_f30c5cb9_u_k8177008f();
t_9 = k_strata_kernel_transition_create_tenant_f30c5cb9_u_k7e93f135();
t_10 = k_strata_kernel_transition_refuse_021db25a_u(t_7, t_8, t_9);
r_31 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_10)) };
} else {
let mut t_11: Tstd_Option_41bef1c5;
let mut t_12: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_13: Tstrata_types_DeltaOp;
let mut t_14: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_15: Tstrata_types_TenantSchema;
let mut t_16: Tstrata_types_DeltaOp;
let mut t_17: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_18: Tstrata_types_RoleId;
let mut t_19: Tstd_Set_a4e5261e;
let mut t_20: Tstrata_types_DeltaOp;
let mut t_21: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_22: Tstrata_types_StateDelta;
let mut t_23: Arc<Vec<Tstrata_types_DomainEvent>>;
let mut t_24: Tstrata_types_EventBody;
let mut t_25: Tstrata_types_DomainEvent;
let mut t_26: Arc<Vec<Tstrata_types_DomainEvent>>;
let mut t_27: Arc<Vec<Tstrata_types_Effect>>;
let mut t_28: Arc<Vec<Tstrata_types_Check>>;
let mut t_29: Tstrata_types_Output;
let mut t_30: Tstrata_types_TransitionResult;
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
let mut t_0: Tstrata_types_ErrorKind;
let mut t_1: Arc<Vec<Tstrata_types_Check>>;
let mut t_2: Tstrata_types_Check;
let mut t_3: Arc<Vec<Tstrata_types_Check>>;
let mut t_4: Tstd_Option_d7d56b19;
let mut t_5: Tstrata_types_DomainError;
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
let mut t_0: Arc<Vec<Tstrata_types_Effect>>;
let mut t_1: Tstrata_types_Effect;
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
let mut t_0: Arc<Vec<Tstrata_types_Check>>;
let mut t_1: Tstrata_types_Check;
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

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o3(mut x_84: Tstd_Option_5aae9829, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut r_100: Tstrata_types_Result_0c0a3f10;
let mut r_504: Tstrata_types_Result_0c0a3f10;
{ let __nm_s = x_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_5aae9829::C0 => {
let mut t_90: Tstrata_types_ErrorKind;
let mut t_91: Arc<String>;
let mut t_92: Arc<String>;
let mut t_93: Tstrata_types_DomainError;
t_90 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k7a3a1348();
t_91 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_kd354d551();
t_92 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k26066b7c();
t_93 = k_strata_kernel_transition_refuse_021db25a_u(t_90, t_91, t_92);
r_100 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(t_93)) };
}
__nm_Tstd_Option_5aae9829::C1(__f0) => {
let mut v_94: Tstd_Tuple2_5c9deaf4;
let mut t_95: Tstrata_types_Result_738e0f60;
let mut r_99: Tstrata_types_Result_0c0a3f10;
v_94 = __f0;
t_95 = k_strata_kernel_transition_create_tenant_f30c5cb9_u(a2, v_94.f_0, v_94.f_1);
{ let __nm_s = t_95;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_96: Tstrata_types_TransitionResult;
let mut t_97: Tstd_Tuple2_4c634254;
v_96 = __f0;
t_97 = Tstd_Tuple2_4c634254 { f_0: v_96, f_1: a3 };
r_99 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_97)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_98: Tstrata_types_DomainError;
v_98 = __f0;
r_99 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_98)) };
}
_ => {
__nm_trap();
}
}
}
r_100 = r_99;
}
_ => {
__nm_trap();
}
}
}
r_504 = r_100;
return r_504;
}

pub fn k_strata_kernel_transition_refuse_021db25a_u(mut a0: Tstrata_types_ErrorKind, mut a1: Arc<String>, mut a2: Arc<String>) -> Tstrata_types_DomainError {
let mut t_0: Arc<Vec<Tstrata_types_Check>>;
let mut t_1: Tstrata_types_Check;
let mut t_2: Arc<Vec<Tstrata_types_Check>>;
let mut t_3: Tstd_Option_d7d56b19;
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

